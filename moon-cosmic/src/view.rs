use cosmic::iced::widget::image::Handle;
use moon_core::astronomy::{MoonInfo};
use moon_core::utils::{APP_HOMEPAGE, APP_VERSION, format_age, format_in_tz};
use crate::moon_applet::Msg;
use moon_core::location_utils::CityEntry;
use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use crate::moon_applet::lunation_scroll_id;


// ── Reusable widgets ─────────────────────────────────────────

fn field_row<'a>(label: &'a str, value: String, width: f32) -> cosmic::Element<'a, Msg> {
    cosmic::widget::row![
        cosmic::widget::text(label)
            .width(cosmic::iced::Length::Fixed(width))
            .size(10.0),
        cosmic::widget::text(value).size(10.0),
    ]
    .spacing(8)
    .into()
}

// ── Panel (icon in the bar) ──────────────────────────────────

pub fn view_panel(icon: &Handle) -> cosmic::Element<'_, Msg> {
    let row: cosmic::Element<'_, Msg> =
        cosmic::widget::row![cosmic::widget::image(icon.clone()).width(24).height(24),]
            .spacing(6)
            .align_y(cosmic::iced::Alignment::Center)
            .into();

    cosmic::widget::button::custom(row)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Msg::TogglePopup)
        .into()
}

// ── Popup ────────────────────────────────────────────────────

fn build_event_rows(info: &MoonInfo) -> Vec<cosmic::Element<'_, Msg>> {
    let now_str = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let c = &info.calendar;

    let mut events: Vec<(&str, &str)> = vec![
        ("Next New Moon:", &c.next_new_moon_utc),
        ("Next Full Moon:", &c.full_moon_utc),
        ("Next Half Moon (first):", &c.first_quarter_utc),
        ("Next Half Moon (last):", &c.last_quarter_utc),
    ];

    events.retain(|(_, s)| *s > now_str.as_str());
    events.sort_by(|a, b| a.1.cmp(b.1));

    events
        .iter()
        .map(|(label, dt)| field_row(*label, format_in_tz(dt, &info.tz_name), 113.0).into())
        .collect()
}

fn build_city_picker<'a>(
    open: bool,
    search: &'a str,
    all_cities: &'a [CityEntry],
) -> cosmic::Element<'a, Msg> {
    if !open {
        return cosmic::iced::widget::Space::new().into();
    }

    let query = search.trim().to_lowercase();
    let mut rows: Vec<cosmic::Element<'a, Msg>> = vec![
        cosmic::widget::button::text("Auto (OS Timezone)")
            .on_press(Msg::SelectCity(None))
            .width(cosmic::iced::Length::Fill)
            .into(),
    ];

    for entry in all_cities
        .iter()
        .filter(|c| query.is_empty() || c.display_label.to_lowercase().contains(&query))
        .take(30)
    {
        rows.push(
            cosmic::widget::button::text(&entry.display_label)
                .on_press(Msg::SelectCity(Some(entry.tz_name.clone())))
                .width(cosmic::iced::Length::Fill)
                .into(),
        );
    }

    cosmic::widget::column![
        cosmic::widget::text_input("Search city or country...", search)
            .on_input(Msg::CitySearchChanged),
        cosmic::widget::scrollable(cosmic::widget::column(rows).spacing(2))
            .height(cosmic::iced::Length::Fixed(140.0)),
    ]
    .spacing(4)
    .padding([4, 0])
    .into()
}

pub fn view_popup<'a>(
    info: &'a MoonInfo,
    icon: &'a Handle,
    all_icons: &'a [Handle],
    city_picker_open: bool,
    city_search: &'a str,
    all_cities: &'a [CityEntry],
    is_manual_city: bool,
    notifications_enabled: bool,
    notify_days: u32,
    notify_hours: u32,
    strip_rel_x: f32,
) -> cosmic::Element<'a, Msg> {

    let p = &info.phase;
    let c = &info.calendar;
    let event_rows = build_event_rows(info);
    let mh = &info.moon_horizon;

    let day_options: Vec<String> = (0..=14)
        .map(|d| if d == 1 { "1 day".to_string() } else { format!("{} days", d) })
        .collect();
    let hour_options: Vec<String> = (0..=23)
        .map(|h| if h == 1 { "1 hr".to_string() } else { format!("{} hrs", h) })
        .collect();

    let growing_waxing_str = if info.growing {
        "(increasing)"
    } else {
        "(decreasing)"
    };

    let content = cosmic::iced::widget::column![
        cosmic::iced::widget::row![
            cosmic::widget::image(icon.clone()).width(150).height(150),
            cosmic::widget::divider::vertical::default(),
            cosmic::iced::widget::column![
                cosmic::widget::text(info.phase.phase.name.clone())
                    .width(cosmic::iced::Length::Fill)
                    .align_x(cosmic::iced::Alignment::Center)
                    .size(20.0),
                cosmic::widget::text(" ")
                    .width(cosmic::iced::Length::Fill)
                    .align_x(cosmic::iced::Alignment::Center)
                    .size(10.0),   
                cosmic::iced::widget::rule::horizontal(2),
                cosmic::widget::text(" ")
                    .width(cosmic::iced::Length::Fill)
                    .align_x(cosmic::iced::Alignment::Center)
                    .size(10.0),                  
                field_row("Illumination:", format!("{:.1}% {}", info.illumination, growing_waxing_str), 70.0),
                cosmic::widget::tooltip(
                    field_row("Moon Age:", format_age(p.age), 70.0),
                    cosmic::widget::text("Time passed since the last New Moon").size(10.0),
                    cosmic::widget::tooltip::Position::Top,
                ),                
                cosmic::widget::tooltip(
                    field_row(info.next_state, info.time_remaining.clone(), 70.0),
                    cosmic::widget::text(info.next_state_tooltip).size(10.0),
                    cosmic::widget::tooltip::Position::Top,
                )
            ]
        ]
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center),
        cosmic::iced::widget::rule::horizontal(2),
        build_lunation_strip(info.day, all_icons, strip_rel_x),        
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::iced::widget::row![
            cosmic::iced::widget::column![
                field_row("Moonrise:",format!("{}", mh.today_moonrise), 113.0),
                field_row("Moonset:",format!("{}", mh.today_moonset), 113.0),  
                cosmic::iced::widget::rule::horizontal(1),  
                field_row("Moonrise Tomorrow:",format!("{}", mh.tomorrow_moonrise), 113.0),
                field_row("Moonset Tomorrow:",format!("{}", mh.tomorrow_moonset), 113.0), 
            ].width(150),
            cosmic::widget::divider::vertical::default(),
            cosmic::iced::widget::column![
                field_row("Sunrise:",format!("{}", mh.today_sunrise), 113.0),
                field_row("Sunset:",format!("{}", mh.today_sunset), 113.0),    
                cosmic::iced::widget::rule::horizontal(1),
                field_row("Sunrise Tomorrow:",format!("{}", mh.tomorrow_sunrise), 113.0),
                field_row("Sunset Tomorrow:",format!("{}", mh.tomorrow_sunset), 113.0), 
            ],
        ]        
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::iced::widget::column(event_rows).spacing(2),
        cosmic::iced::widget::rule::horizontal(2),
        field_row(
            "Earth-Moon Distance:",
            format!(
                "{:.1} Moons | {:.1} Earths | {:.0} km",
                &info.moons_between_moon, 
                &info.earths_between_moon,
                p.distance_to_earth_km,
            ), 113.0
        ),
        field_row(
            "Earth-Sun Distance:",
            format!(
                "{:.1} Suns | {:.1} Earths | {:.0} km",
                &info.suns_between_sun, 
                &info.earths_between_sun, p.sun_distance_to_earth_km 
            ), 113.0
        ),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::widget::row![
            cosmic::widget::text("Your Location:")
                .width(cosmic::iced::Length::Fixed(113.0))
                .size(10.0),
            cosmic::widget::text(if is_manual_city {
                mh.location_label.clone()
            } else {
                format!("{} (Auto)", mh.location_label)
            })
            // .width(cosmic::iced::Length::Fill)
            .size(10.0),
            cosmic::widget::button::custom(
                cosmic::widget::text(if city_picker_open { "(Close Location)" } else { "(Change Location)" })
                    .size(10.0)
                    .font(cosmic::font::bold())
            )
            .class(cosmic::theme::Button::Link)
            .padding(0)
            .on_press(Msg::ToggleCityPicker),
        ]
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center),
        build_city_picker(city_picker_open, city_search, all_cities),
        field_row("Local DateTime:", format_in_tz(&c.utc_datetime, &info.tz_name), 113.0),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::widget::row![
            cosmic::widget::checkbox(notifications_enabled)
                .on_toggle(Msg::ToggleNotifications).size(10),
            cosmic::widget::text(" Remind me before New/Full Moon with:")
                .size(10.0),
            cosmic::widget::dropdown(
                day_options,
                Some((notify_days as usize).min(14)),
                Msg::SelectNotifyDays,
            ).text_size(10.0),
            cosmic::widget::dropdown(
                hour_options,
                Some((notify_hours as usize).min(23)),
                Msg::SelectNotifyHours,
            ).text_size(10.0),
        ].align_y(cosmic::iced::Alignment::Center),
        cosmic::iced::widget::rule::horizontal(2),        
        cosmic::widget::row![
            cosmic::iced::widget::Space::new()
                .width(cosmic::iced::Length::Fill),
            cosmic::widget::divider::vertical::default(),
            cosmic::widget::button::link("homepage")
                .on_press(Msg::OpenUrl(APP_HOMEPAGE.to_string()))
                .padding(0)
                .font_size(8),
            cosmic::widget::divider::vertical::default(),
            cosmic::widget::text(APP_VERSION)
                .size(8.0),
        ]
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center)
    ]
    .spacing(2)
    .padding(8);

    content.into()
}

fn build_lunation_strip<'a>(
    current_day: usize,
    all_icons: &'a [Handle],
    strip_rel_x: f32,
) -> cosmic::Element<'a, Msg> {
    let items: Vec<cosmic::Element<'a, Msg>> = all_icons
        .iter()
        .enumerate()
        .map(|(idx, handle)| {
            let day = idx + 1;
            let is_current = day == current_day;

            let img = cosmic::widget::image(handle.clone())
                .width(18)
                .height(18);

            let cell = cosmic::widget::container(img)
                .padding(2)
                .style(move |theme: &cosmic::Theme| {
                    let mut style = cosmic::iced::widget::container::Style::default();
                    if is_current {
                        let accent = theme.cosmic().accent_color();
                        style.border = cosmic::iced::Border {
                            color: accent.into(),
                            width: 1.5,
                            radius: 4.0.into(),
                        };
                    }
                    style
                });

            cosmic::widget::tooltip(
                cell,
                cosmic::widget::text(format!("Day {}", day)).size(10.0),
                cosmic::widget::tooltip::Position::Top,
            )
            .into()
        })
        .collect();

    let strip_row = cosmic::iced::widget::row(items)
        .spacing(4)
        .padding([0, 6, 0, 2])
        .align_y(cosmic::iced::Alignment::Center);

    let scroller = cosmic::widget::scrollable(strip_row)
        .id(lunation_scroll_id())
        .direction(Direction::Horizontal(
            Scrollbar::new().width(0).scroller_width(0),
        ))
        .on_scroll(Msg::StripScrolled)
        .width(cosmic::iced::Length::Fill);

    let can_scroll_left = strip_rel_x > 0.01;
    let can_scroll_right = strip_rel_x < 0.99;

    let left_btn = cosmic::widget::button::icon(
        cosmic::widget::icon::from_name("go-previous-symbolic"),
    )
    .icon_size(14)
    .padding(4)
    .on_press_maybe(can_scroll_left.then_some(Msg::ScrollStripLeft));

    let right_btn = cosmic::widget::button::icon(
        cosmic::widget::icon::from_name("go-next-symbolic"),
    )
    .icon_size(14)
    .padding(4)
    .on_press_maybe(can_scroll_right.then_some(Msg::ScrollStripRight));

    cosmic::iced::widget::row![left_btn, scroller, right_btn]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center)
        .width(cosmic::iced::Length::Fill)
        .into()
}


