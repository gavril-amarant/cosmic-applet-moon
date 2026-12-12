#![windows_subsystem = "windows"]

mod view;
mod autostart;

use iced::widget::image::Handle;
use iced::widget::scrollable::{self, AbsoluteOffset, RelativeOffset};
use iced::window::{self, Id, Level, Position};
use iced::{Element, Point, Size, Subscription, Task, Theme, time};
use moon_core::astronomy::MoonInfo;
use moon_core::config::MoonConfig;
use moon_core::location_utils::{CityEntry, all_cities};
use moon_core::utils::{APP_ID, format_age, format_in_tz, get_moon_phase_bytes};
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use image::imageops::FilterType;
#[cfg(target_os = "windows")]
use iced::window::settings::PlatformSpecific;

const POPUP_WIDTH: f32 = 470.0;
const POPUP_HEIGHT: f32 = 565.0;

#[derive(Debug, Clone)]
pub enum Msg {
    InitTray,
    Tick,
    PollTray,
    OpenPopup(Option<Point>),
    ClosePopup,
    WindowEvent(Id, window::Event),
    ToggleCityPicker,
    CitySearchChanged(String),
    SelectCity(Option<String>),
    ToggleNotifications(bool),
    SelectNotifyDays(u32),
    SelectNotifyHours(u32),
    OpenUrl(String),
    ScrollStripLeft,
    ScrollStripRight,
    StripScrolled(scrollable::Viewport),
    ScrollStripToCurrent,
    Quit,
    ToggleAutostart(bool),
}

struct MoonWindowsApp {
    tray_icon: Option<TrayIcon>,
    menu_open_id: tray_icon::menu::MenuId,
    menu_quit_id: tray_icon::menu::MenuId,
    popup: Option<Id>,
    info: MoonInfo,
    icon: Handle,
    all_phase_icons: Vec<Handle>,
    config: MoonConfig,
    city_picker_open: bool,
    city_search: String,
    all_cities: Vec<CityEntry>,
    strip_offset_x: f32,
    strip_rel_x: f32,
    strip_max_x: f32,
    autostart_enabled: bool,
    last_tray_pos: Option<Point>,
}

#[cfg(windows)]
fn get_dpi_scale() -> f32 {
    unsafe {
        let hdc = windows_sys::Win32::Graphics::Gdi::GetDC(std::ptr::null_mut());
        let dpi = windows_sys::Win32::Graphics::Gdi::GetDeviceCaps(
            hdc,
            windows_sys::Win32::Graphics::Gdi::LOGPIXELSX as i32,
        );

        windows_sys::Win32::Graphics::Gdi::ReleaseDC(std::ptr::null_mut(), hdc);
        (dpi as f32 / 96.0).max(1.0)
    }
}

fn build_tray_icon(day: usize) -> Icon {
    let rgba_img = image::load_from_memory(get_moon_phase_bytes(day))
        .expect("valid moon PNG")
        .resize_exact(32, 32, FilterType::Lanczos3)
        .to_rgba8();
    let (w, h) = rgba_img.dimensions();
    Icon::from_rgba(rgba_img.into_raw(), w, h).expect("valid tray icon RGBA")
}


#[cfg(windows)]
fn get_work_area() -> (f32, f32) {
    unsafe {
        let mut rect = windows_sys::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: 1280,
            bottom: 720,
        };
        windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
            windows_sys::Win32::UI::WindowsAndMessaging::SPI_GETWORKAREA,
            0,
            &mut rect as *mut _ as *mut _,
            0,
        );
        let scale = get_dpi_scale();
        (rect.right as f32 / scale, rect.bottom as f32 / scale)
    }
}

#[cfg(not(windows))]
fn get_work_area() -> (f32, f32) {
    (1280.0, 720.0)
}

fn default_bottom_right_pos() -> Point {
    let (work_right, work_bottom) = get_work_area();
    Point::new(
        (work_right - POPUP_WIDTH - 12.0).max(8.0),
        (work_bottom - POPUP_HEIGHT - 12.0).max(8.0),
    )
}

fn compute_popup_pos(phys_x: f64, phys_y: f64) -> Point {
    let scale = get_dpi_scale();
    let (work_right, work_bottom) = get_work_area();
    let logical_x = phys_x as f32 / scale;
    let logical_y = phys_y as f32 / scale;
    Point::new(
        (logical_x - POPUP_WIDTH * 0.5).clamp(8.0, (work_right - POPUP_WIDTH - 12.0).max(8.0)),
        (logical_y - POPUP_HEIGHT - 16.0).clamp(8.0, (work_bottom - POPUP_HEIGHT - 12.0).max(8.0)),
    )
}


impl MoonWindowsApp {
    fn new() -> (Self, Task<Msg>) {
        let is_first_run = !moon_core::config::has_saved_config(APP_ID);
        let config = MoonConfig::load(APP_ID);

        if is_first_run {
            autostart::set_autostart(true);
            config.persist(APP_ID);
        }
        let autostart_enabled = autostart::is_autostart_enabled();
        if autostart_enabled {
            // Keeps the Run registry path up-to-date if the user moved the .exe
            autostart::set_autostart(true);
        }

        let config = MoonConfig::load(APP_ID);
        let info = MoonInfo::compute(config.manual_tz.as_deref());

        let all_phase_icons: Vec<Handle> = (1..=29)
            .map(|d| Handle::from_bytes(get_moon_phase_bytes(d).to_vec()))
            .collect();
        let icon = all_phase_icons[info.day - 1].clone();

        // Build native Windows right-click context menu
        let menu = Menu::new();
        let open_item = MenuItem::new("Open Moon Phase", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        let menu_open_id = open_item.id().clone();
        let menu_quit_id = quit_item.id().clone();
        let _ = menu.append_items(&[&open_item, &quit_item]);

        let mut app = Self {
            tray_icon: None,
            menu_open_id,
            menu_quit_id,
            popup: None,
            info,
            icon,
            all_phase_icons,
            config,
            city_picker_open: false,
            city_search: String::new(),
            all_cities: all_cities(),
            strip_offset_x: 0.0,
            strip_rel_x: 0.0,
            strip_max_x: 500.0,
            autostart_enabled,
            last_tray_pos: None,
        };

        app.check_moon_notifications();
        let startup_task = if is_first_run {
            Task::batch([
                Task::done(Msg::InitTray),
                Task::done(Msg::OpenPopup(Some(default_bottom_right_pos()))),
            ])
        } else {
            Task::done(Msg::InitTray)
        };

        (app, startup_task)

    }

    fn refresh_moon(&mut self) {
        self.info = MoonInfo::compute(self.config.manual_tz.as_deref());
        self.icon = self.all_phase_icons[self.info.day - 1].clone();

    if let Some(tray) = &self.tray_icon {
        let _ = tray.set_icon(Some(build_tray_icon(self.info.day)));
        let _ = tray.set_tooltip(Some(format!(
            "{} ({:.1}%)",
            self.info.phase.phase.name, self.info.illumination
        )));
    }

    }

    fn check_moon_notifications(&mut self) {
        let total_lead_hours = (self.config.notify_days * 24 + self.config.notify_hours) as f64;
        if !self.config.notifications_enabled || total_lead_hours <= 0.0 {
            return;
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
                    let _ = notify_rust::Notification::new()
                        .summary(&format!("Upcoming {}", label))
                        .body(&format!(
                            "{} occurs in {} ({}).",
                            label,
                            format_age(target_jd - now_jd),
                            local_time
                        ))
                        .show();

                    self.config.last_notified_event = Some(event_key);
                    self.config.persist(APP_ID);
                }
            }
        }
    }

    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::InitTray => {
                let menu = Menu::new();
                let open_item = MenuItem::with_id(self.menu_open_id.clone(), "Open Moon Phase", true, None);
                let quit_item = MenuItem::with_id(self.menu_quit_id.clone(), "Quit", true, None);
                let _ = menu.append_items(&[&open_item, &quit_item]);

                if let Ok(tray) = TrayIconBuilder::new()
                    .with_id(APP_ID)
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(false) // Right-click = menu, Left-click = popup!
                    .with_tooltip(format!(
                        "{} ({:.1}%)",
                        self.info.phase.phase.name, self.info.illumination
                    ))
                    .with_icon(build_tray_icon(self.info.day))
                    .build()
                {
                    self.tray_icon = Some(tray);
                }
                self.check_moon_notifications();
            }

            Msg::Tick => {
                self.refresh_moon();
                self.check_moon_notifications();
            }
            Msg::PollTray => {
                // 1st while loop: handles mouse events on the tray icon itself
                while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                    match event {
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            position,
                            ..
                        } => {
                            let pos = compute_popup_pos(position.x, position.y);
                            self.last_tray_pos = Some(pos);
                            if self.popup.is_some() {
                                return self.update(Msg::ClosePopup);
                            }
                            return self.update(Msg::OpenPopup(Some(pos)));
                        }
                        TrayIconEvent::Enter { position, .. } | TrayIconEvent::Move { position, .. } => {
                            self.last_tray_pos = Some(compute_popup_pos(position.x, position.y));
                        }
                        _ => {}
                    }
                }

                // 2nd while loop: handles clicks on the right-click context menu items
                while let Ok(event) = MenuEvent::receiver().try_recv() {
                    if event.id == self.menu_open_id {
                        return self.update(Msg::OpenPopup(self.last_tray_pos));
                    } else if event.id == self.menu_quit_id {
                        return self.update(Msg::Quit);
                    }
                }
            }

            Msg::OpenPopup(pos) => {
                if let Some(id) = self.popup {
                    return window::gain_focus(id);
                }
                let target_pos = pos.or(self.last_tray_pos).unwrap_or_else(default_bottom_right_pos);
                let position = Position::Specific(target_pos);
                let (id, open_task) = window::open(window::Settings {
                    size: Size::new(POPUP_WIDTH, POPUP_HEIGHT),
                    position,
                    decorations: false,
                    resizable: false,
                    level: Level::AlwaysOnTop,
                    exit_on_close_request: false,
                    #[cfg(target_os = "windows")]
                    platform_specific: PlatformSpecific {
                        skip_taskbar: true,
                        ..Default::default()
                    },                    
                    ..Default::default()
                });
                self.popup = Some(id);

                let progress = ((self.info.day.saturating_sub(6)) as f32 / 18.0).clamp(0.0, 1.0);
                let scroll_task = scrollable::snap_to(
                    view::lunation_scroll_id(),
                    RelativeOffset { x: progress, y: 0.0 },
                );
                return Task::batch([
                    open_task.discard(),
                    window::gain_focus(id),
                    scroll_task,
                ]);
            }
            Msg::ClosePopup => {
                if let Some(id) = self.popup.take() {
                    self.city_picker_open = false;
                    return window::close(id);
                }
            }
            Msg::WindowEvent(id, event) => {
                if Some(id) == self.popup {
                    match event {
                        // Dismiss popup when clicking outside on Windows desktop
                        window::Event::Unfocused | window::Event::CloseRequested => {
                            return self.update(Msg::ClosePopup);
                        }
                        _ => {}
                    }
                }
            }
            Msg::ToggleCityPicker => {
                self.city_picker_open = !self.city_picker_open;
                self.city_search.clear();
            }
            Msg::CitySearchChanged(q) => self.city_search = q,
            Msg::SelectCity(tz_opt) => {
                self.config.manual_tz = tz_opt;
                self.config.persist(APP_ID);
                self.city_picker_open = false;
                self.city_search.clear();
                self.refresh_moon();
            }
            Msg::ToggleNotifications(enabled) => {
                self.config.notifications_enabled = enabled;
                self.config.persist(APP_ID);
                if enabled {
                    self.check_moon_notifications();
                }
            }
            Msg::SelectNotifyDays(days) => {
                self.config.notify_days = days.min(14);
                self.config.last_notified_event = None;
                self.config.persist(APP_ID);
                self.check_moon_notifications();
            }
            Msg::SelectNotifyHours(hours) => {
                self.config.notify_hours = hours.min(23);
                self.config.last_notified_event = None;
                self.config.persist(APP_ID);
                self.check_moon_notifications();
            }
            Msg::OpenUrl(url) => {
                let _ = open::that(&url);
            }
            Msg::StripScrolled(viewport) => {
                let abs_x = viewport.absolute_offset().x;
                let rel_x = viewport.relative_offset().x;
                self.strip_offset_x = abs_x;
                self.strip_rel_x = rel_x;
                if rel_x > 0.01 {
                    self.strip_max_x = abs_x / rel_x;
                }
            }
            Msg::ScrollStripLeft => {
                self.strip_offset_x = (self.strip_offset_x - 130.0).max(0.0);
                return scrollable::scroll_to(
                    view::lunation_scroll_id(),
                    AbsoluteOffset { x: self.strip_offset_x, y: 0.0 },
                );
            }
            Msg::ScrollStripRight => {
                self.strip_offset_x = (self.strip_offset_x + 130.0).min(self.strip_max_x);
                return scrollable::scroll_to(
                    view::lunation_scroll_id(),
                    AbsoluteOffset { x: self.strip_offset_x, y: 0.0 },
                );
            }
            Msg::ScrollStripToCurrent => {
                let progress = ((self.info.day.saturating_sub(6)) as f32 / 18.0).clamp(0.0, 1.0);
                return scrollable::snap_to(
                    view::lunation_scroll_id(),
                    RelativeOffset { x: progress, y: 0.0 },
                );
            }
            Msg::Quit => return iced::exit(),
            Msg::ToggleAutostart(enabled) => {
                autostart::set_autostart(enabled);
                self.autostart_enabled = enabled;
            },

        }
        Task::none()
    }
    fn view(&self, id: Id) -> Element<'_, Msg> {
        if Some(id) == self.popup {
            view::view_popup(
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
                self.autostart_enabled,
            )
        } else {
            iced::widget::Space::new(0, 0).into()
        }
    }
    fn subscription(&self) -> Subscription<Msg> {
        Subscription::batch([
            time::every(Duration::from_secs(60)).map(|_| Msg::Tick),
            time::every(Duration::from_millis(50)).map(|_| Msg::PollTray),
            window::events().map(|(id, event)| Msg::WindowEvent(id, event)),
        ])
    }

    fn theme(&self, _id: Id) -> Theme {
        Theme::Dark
    }
}
pub fn main() -> iced::Result {
    iced::daemon("Moon Phase", MoonWindowsApp::update, MoonWindowsApp::view)
        .subscription(MoonWindowsApp::subscription)
        .theme(MoonWindowsApp::theme)
        .run_with(MoonWindowsApp::new)
}
