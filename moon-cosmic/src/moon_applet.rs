use cosmic::app::Core;
use cosmic::iced::Limits;
use cosmic::iced::window::Id;
use cosmic::{Action, Element, Task};
use moon_core::astronomy::MoonInfo;
use moon_core::config::MoonConfig;
use moon_core::location_utils::{CityEntry, all_cities};
use crate::view::{view_panel, view_popup};
use moon_core::utils::{APP_ID, format_in_tz, format_age, get_moon_phase_bytes};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::iced::widget::scrollable::{self, AbsoluteOffset, RelativeOffset};


#[derive(Debug, Clone)]
pub enum Msg {
    Tick,
    TogglePopup,
    // Surface(cosmic::surface::Action<Msg>),
    PopupClosed(Id),
    ToggleCityPicker,
    CitySearchChanged(String),
    SelectCity(Option<String>),
    ToggleNotifications(bool),
    SelectNotifyDays(usize),
    SelectNotifyHours(usize),
    OpenUrl(String),
    ScrollStripLeft,
    ScrollStripRight,
    StripScrolled(scrollable::Viewport),
    ScrollStripToCurrent,
}

pub struct MoonApplet {
    pub core: Core,
    pub popup: Option<Id>,
    pub info: MoonInfo,
    pub icon: cosmic::iced::widget::image::Handle,
    pub all_phase_icons: Vec<cosmic::iced::widget::image::Handle>,
    pub config: MoonConfig,
    pub city_picker_open: bool,
    pub city_search: String,
    pub all_cities: Vec<CityEntry>,
    pub strip_offset_x: f32,    
    pub strip_rel_x: f32,
    pub strip_max_x: f32,
}




impl cosmic::Application for MoonApplet {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Msg;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core { &self.core }
    fn core_mut(&mut self) -> &mut Core { &mut self.core }

    fn init(core: Core, _flags: ()) -> (Self, Task<Action<Msg>>) {
        let config = MoonConfig::load(APP_ID);
        let info = MoonInfo::compute(config.manual_tz.as_deref());

        let all_phase_icons: Vec<_> = (1..=29)
            .map(get_moon_phase_image)
            .collect();
        let icon = all_phase_icons[info.day - 1].clone();

        let all_cities = all_cities();
        

        let mut app = Self {
            core,
            popup: None,
            info,
            icon,
            all_phase_icons,
            config,
            city_picker_open: false,
            city_search: String::new(),
            all_cities,
            strip_offset_x: 0.0,
            strip_rel_x: 0.0,
            strip_max_x: 500.0,

        };
        let notify_task = app.check_moon_notifications();

        (app, notify_task)
    }



    fn view(&self) -> Element<'_, Msg> {
        self.core.applet.autosize_window(view_panel(&self.icon)).into()
    }

    fn view_window(&self, id: Id) -> Element<'_, Msg> {
        if Some(id) == self.popup {
            self.core.applet
                .popup_container(view_popup(
                    &self.info,
                    &self.icon,
                    &self.all_phase_icons,
                    self.city_picker_open,
                    &self.city_search,
                    &self.all_cities,
                    self.config.manual_tz.is_some(),
                    self.config.notifications_enabled,
                    self.config.notify_days,
                    self.config.notify_hours,
                    self.strip_rel_x,
                ))
                .max_width(580.0)
                .into()
        } else {
            cosmic::widget::text("").into()
        }
    }



    fn update(&mut self, msg: Msg) -> Task<Action<Msg>> {
        match msg {
            Msg::SelectNotifyDays(days_idx) => {
                let days = (days_idx as u32).min(14);
                self.config.notify_days = days;
                self.config.last_notified_event = None;
                self.config.persist(APP_ID);
                return self.check_moon_notifications();
            }
            Msg::SelectNotifyHours(hours_idx) => {
                let hours = (hours_idx as u32).min(23);
                self.config.notify_hours = hours;
                self.config.last_notified_event = None;
                self.config.persist(APP_ID);
                return self.check_moon_notifications();
            }            
            Msg::Tick => {
                self.info = MoonInfo::compute(self.config.manual_tz.as_deref());
                self.icon = self.all_phase_icons[self.info.day - 1].clone();
                return self.check_moon_notifications();
            }
            Msg::ToggleCityPicker => {
                self.city_picker_open = !self.city_picker_open;
                self.city_search.clear();
            }
            Msg::CitySearchChanged(query) => {
                self.city_search = query;
            }
            Msg::SelectCity(tz_opt) => {
                self.config.manual_tz = tz_opt;
                self.config.save();
                self.city_picker_open = false;
                self.city_search.clear();
                self.info = MoonInfo::compute(self.config.manual_tz.as_deref());
                self.icon = self.all_phase_icons[self.info.day - 1].clone();
            }      
            Msg::ToggleNotifications(enabled) => {
                self.config.notifications_enabled = enabled;
                self.config.persist(APP_ID);
                if enabled { return self.check_moon_notifications(); }
            }

            Msg::TogglePopup => {

                if let Some(p) = self.popup.take() {
                    return cosmic::surface::surface_task(destroy_popup(p));
                }

                let open_task =  cosmic::surface::surface_task(app_popup(

                    |_| Default::default(),
                    |app: &mut Self| {
                        let new_id = Id::unique();
                        app.popup = Some(new_id);

                        let mut popup_settings = app.core.applet.get_popup_settings(
                            app.core.main_window_id().unwrap(),
                            new_id,
                            Some((420, 400)),
                            None,
                            None,
                        );
                        popup_settings.positioner.size_limits = Limits::NONE
                            .min_width(200.0)
                            .min_height(80.0)
                            .max_width(600.0)
                            .max_height(500.0);

                        popup_settings
                    },
                    None,
                ));
                let delay_scroll_task = Task::perform(
                    async {
                        tokio::time::sleep(std::time::Duration::from_millis(30)).await;
                    },

                    |_| cosmic::Action::App(Msg::ScrollStripToCurrent),
                );

                return Task::batch([open_task, delay_scroll_task]);

            }
            // Msg::Surface(action) => {
            //     return cosmic::surface::surface_task(action);
            // }   
            Msg::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }

            Msg::OpenUrl(url) => {
                let _ = open::that(&url);
            }

            Msg::StripScrolled(viewport) => {
                let abs_x = viewport.absolute_offset().x;
                let rel_x = viewport.relative_offset().x;

                self.strip_offset_x = abs_x;
                self.strip_rel_x = rel_x;

                // Derive exact max scrollable pixels whenever rel_x > 0
                if rel_x > 0.01 {
                    self.strip_max_x = abs_x / rel_x;
                }
            }
            Msg::ScrollStripLeft => {
                self.strip_offset_x = (self.strip_offset_x - 130.0).max(0.0);
                return scrollable::scroll_to(
                    lunation_scroll_id(),
                    AbsoluteOffset {
                        x: Some(self.strip_offset_x),
                        y: None,
                    },
                );
            }
            Msg::ScrollStripRight => {
                self.strip_offset_x = (self.strip_offset_x + 130.0).min(self.strip_max_x);
                return scrollable::scroll_to(
                    lunation_scroll_id(),
                    AbsoluteOffset {
                        x: Some(self.strip_offset_x),
                        y: None,
                    },
                );
            }

            Msg::ScrollStripToCurrent => {
                // Keep days 1..=6 at 0.0 (far left), days 24..=29 at 1.0 (far right),
                // and smoothly center everything in between (days 7..=23)
                let progress = ((self.info.day.saturating_sub(6)) as f32 / 18.0).clamp(0.0, 1.0);

                return scrollable::snap_to(
                    lunation_scroll_id(),
                    RelativeOffset {
                        x: Some(progress),
                        y: None,
                    },
                );
            }


        }
        Task::none()
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Msg> {
        cosmic::iced::time::every(std::time::Duration::from_secs(60)).map(|_| Msg::Tick)
    }   

    fn on_close_requested(&self, id: Id) -> Option<Msg> {
        Some(Msg::PopupClosed(id))
    }
    
}   

fn get_moon_phase_image(day: usize) -> cosmic::iced::widget::image::Handle {
    cosmic::iced::widget::image::Handle::from_bytes(moon_core::utils::get_moon_phase_bytes(day))
}

impl MoonApplet {

    fn check_moon_notifications(&mut self) -> Task<Action<Msg>> {
        let total_lead_hours = (self.config.notify_days * 24 + self.config.notify_hours) as f64;
        if !self.config.notifications_enabled || total_lead_hours <= 0.0 {
            return Task::none();
        }

        let now_jd = self.info.calendar.julian_date;
        let c = &self.info.calendar;

        let candidates = [
            ("Full Moon", c.full_moon, &c.full_moon_utc),
            ("New Moon", c.next_new_moon, &c.next_new_moon_utc),
        ];

        for (label, target_jd, utc_str) in candidates {
            let hours_until = (target_jd - now_jd) * 24.0;

            if hours_until > 0.0 && hours_until <= total_lead_hours {
                let event_key = format!(
                    "{}:{}:{}:{}",
                    label, utc_str, self.config.notify_days, self.config.notify_hours
                );

                if self.config.last_notified_event.as_deref() != Some(&event_key) {
                    let local_time = format_in_tz(utc_str, &self.info.tz_name);
                    let summary = format!("Upcoming {}", label);
                    let body = format!(
                        "{} occurs in {} ({}).",
                        label,
                        format_age(target_jd - now_jd),
                        local_time
                    );

                    self.config.set_notified(event_key);

                    let icon_bytes = get_moon_phase_bytes(self.info.day);

                    return Task::future(async move {
                        send_desktop_notification(summary, body, icon_bytes).await;
                        Action::None
                    });

                }
            }
        }

        Task::none()
    }


}

async fn send_desktop_notification(summary: String, body: String, icon_bytes: &'static [u8]) {
    let Ok(conn) = zbus::Connection::session().await else {
        return;
    };

    let empty_actions: Vec<&str> = Vec::new();
    let mut hints: std::collections::HashMap<&str, zbus::Variant<'_>> =
        std::collections::HashMap::new();

    if let Ok(img) = image::load_from_memory(icon_bytes) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let rowstride = (w * 4) as i32;
        let data = rgba.into_raw();
        let image_struct = zbus::Structure::from((
            w as i32,
            h as i32,
            rowstride,
            true,  // has_alpha
            8i32,  // bits_per_sample
            4i32,  // channels
            data,
        ));
        hints.insert("image-data", zbus::Variant::Structure(image_struct));
    }

    let _ = conn
        .call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "Moon Phase",
                0u32,
                "",
                summary.as_str(),
                body.as_str(),
                empty_actions,
                hints,
                -1i32,
            ),
        )
        .await;
}

// Define a static ID for the lunation strip scrollable
pub fn lunation_scroll_id() -> cosmic::iced::widget::Id {
    cosmic::iced::widget::Id::new("lunation-strip-scroll")
}