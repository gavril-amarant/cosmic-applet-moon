use crate::Msg;
use iced::widget::image::Handle;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{
    Space, button, checkbox, column, container, horizontal_rule, image, pick_list, row,
    scrollable, text, text_input, tooltip, vertical_rule,
};

use iced::{Alignment, Border, Color, Element, Length, Padding};
use moon_core::astronomy::MoonInfo;
use moon_core::location_utils::CityEntry;
use moon_core::utils::{APP_HOMEPAGE, APP_VERSION, format_age, format_in_tz};

pub fn lunation_scroll_id() -> scrollable::Id {
    scrollable::Id::new("lunation-strip-scroll")
}

fn field_row<'a>(label: &'a str, value: String, width: f32) -> Element<'a, Msg> {
    row![
        text(label).width(Length::Fixed(width)).size(11.0),
        text(value).size(11.0),
    ]
    .spacing(8)
    .into()
}

fn tooltip_box<'a>(label: impl Into<String>) -> Element<'a, Msg> {
    container(text(label.into()).size(11.0))
        .padding([4, 8])
        .style(|_theme| container::Style {
            background: Some(Color::from_rgb8(20, 20, 24).into()),
            text_color: Some(Color::from_rgb8(240, 240, 245)),
            border: Border {
                color: Color::from_rgb8(65, 65, 84),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
}


fn build_event_rows(info: &MoonInfo) -> Vec<Element<'_, Msg>> {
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
        .map(|(label, dt)| field_row(label, format_in_tz(dt, &info.tz_name), 125.0))
        .collect()
}

fn build_city_picker<'a>(
    open: bool,
    search: &'a str,
    all_cities: &'a [CityEntry],
) -> Element<'a, Msg> {
    if !open {
        return Space::new(0, 0).into();
    }

    let query = search.trim().to_lowercase();
    let mut rows: Vec<Element<'a, Msg>> = vec![
        button(text("Auto (OS Timezone)").size(11.0))
            .on_press(Msg::SelectCity(None))
            .width(Length::Fill)
            .into(),
    ];

    for entry in all_cities
        .iter()
        .filter(|c| query.is_empty() || c.display_label.to_lowercase().contains(&query))
        .take(30)
    {
        rows.push(
            button(text(&entry.display_label).size(11.0))
                .on_press(Msg::SelectCity(Some(entry.tz_name.clone())))
                .width(Length::Fill)
                .into(),
        );
    }

    column![
        text_input("Search city or country...", search)
            .on_input(Msg::CitySearchChanged)
            .size(11.0),
        scrollable(column(rows).spacing(2)).height(Length::Fixed(120.0)),
    ]
    .spacing(4)
    .padding(Padding::from([4, 0]))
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
    autostart_enabled: bool,
) -> Element<'a, Msg> {
    let p = &info.phase;
    let c = &info.calendar;
    let event_rows = build_event_rows(info);
    let mh = &info.moon_horizon;

    let day_options: Vec<u32> = (0..=14).collect();
    let hour_options: Vec<u32> = (0..=23).collect();

    let growing_waxing_str = if info.growing {
        "(increasing)"
    } else {
        "(decreasing)"
    };

    let content = column![
        row![
            image(icon.clone()).width(140).height(140),
            container(vertical_rule(1)).height(130),
            column![
                text(&info.phase.phase.name)
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .size(20.0),
                Space::new(0, 6),
                horizontal_rule(1),
                Space::new(0, 6),
                field_row(
                    "Illumination:",
                    format!("{:.1}% {}", info.illumination, growing_waxing_str),
                    80.0
                ),
                tooltip(
                    field_row("Moon Age:", format_age(p.age), 80.0),
                    tooltip_box("Time passed since the last New Moon"),
                    tooltip::Position::Top,
                ),
                tooltip(
                    field_row(info.next_state, info.time_remaining.clone(), 80.0),
                    tooltip_box(info.next_state_tooltip),
                    tooltip::Position::Top,
                )
            ]
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        build_lunation_strip(info.day, all_icons, strip_rel_x),
        horizontal_rule(1),
        row![
            column![
                field_row("Moonrise:", mh.today_moonrise.clone(), 120.0),
                field_row("Moonset:", mh.today_moonset.clone(), 120.0),
                horizontal_rule(1),
                field_row("Moonrise Tomorrow:", mh.tomorrow_moonrise.clone(), 120.0),
                field_row("Moonset Tomorrow:", mh.tomorrow_moonset.clone(), 120.0),
            ]
            .width(Length::FillPortion(1))
            .spacing(2),
            container(vertical_rule(1)).height(78),
            column![
                field_row("Sunrise:", mh.today_sunrise.clone(), 120.0),
                field_row("Sunset:", mh.today_sunset.clone(), 120.0),
                horizontal_rule(1),
                field_row("Sunrise Tomorrow:", mh.tomorrow_sunrise.clone(), 120.0),
                field_row("Sunset Tomorrow:", mh.tomorrow_sunset.clone(), 120.0),
            ]
            .width(Length::FillPortion(1))
            .spacing(2),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        column(event_rows).spacing(2),
        horizontal_rule(1),
        field_row(
            "Earth-Moon Distance:",
            format!(
                "{:.1} Moons | {:.1} Earths | {:.0} km",
                info.moons_between_moon, info.earths_between_moon, p.distance_to_earth_km,
            ),
            125.0
        ),
        field_row(
            "Earth-Sun Distance:",
            format!(
                "{:.1} Suns | {:.1} Earths | {:.0} km",
                info.suns_between_sun, info.earths_between_sun, p.sun_distance_to_earth_km
            ),
            125.0
        ),
        horizontal_rule(1),
        row![
            text("Your Location:")
                .width(Length::Fixed(125.0))
                .size(11.0),
            text(if is_manual_city {
                mh.location_label.clone()
            } else {
                format!("{} (Auto)", mh.location_label)
            })
            .size(11.0),
            button(
                text(if city_picker_open {
                    "(Close Location)"
                } else {
                    "(Change Location)"
                })
                .size(11.0)
            )
            .style(button::text)
            .padding(0)
            .on_press(Msg::ToggleCityPicker),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        build_city_picker(city_picker_open, city_search, all_cities),
        field_row(
            "Local DateTime:",
            format_in_tz(&c.utc_datetime, &info.tz_name),
            125.0
        ),
        horizontal_rule(1),
        row![
            checkbox("", notifications_enabled)
                .on_toggle(Msg::ToggleNotifications)
                .size(14),
            text("Remind me before New/Full Moon with:").size(11.0),
            pick_list(day_options, Some(notify_days), Msg::SelectNotifyDays).text_size(11.0),
            text("days").size(11.0),
            pick_list(hour_options, Some(notify_hours), Msg::SelectNotifyHours).text_size(11.0),
            text("hrs").size(11.0),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        row![
            checkbox("", autostart_enabled)
                .on_toggle(Msg::ToggleAutostart)
                .size(14),
            text("Start automatically with Windows").size(11.0),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        row![
            Space::new(Length::Fill, 0),
            button(text("homepage").size(10.0))
                .style(button::text)
                .on_press(Msg::OpenUrl(APP_HOMEPAGE.to_string()))
                .padding(0),
            container(vertical_rule(1)).height(14),
            text(APP_VERSION).size(10.0),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
    ]
    .spacing(5)
    .padding(12);

    // Rounded dark card container with border (replaces COSMIC popup_container)
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Color::from_rgb8(28, 28, 32).into()),
            border: Border {
                color: Color::from_rgb8(70, 70, 80),
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn build_lunation_strip<'a>(
    current_day: usize,
    all_icons: &'a [Handle],
    strip_rel_x: f32,
) -> Element<'a, Msg> {
    let items: Vec<Element<'a, Msg>> = all_icons
        .iter()
        .enumerate()
        .map(|(idx, handle)| {
            let day = idx + 1;
            let is_current = day == current_day;

            let img = image(handle.clone()).width(18).height(18);
            let cell = container(img).padding(2).style(move |_theme| {
                let mut style = container::Style::default();
                if is_current {
                    style.border = Border {
                        color: Color::from_rgb8(130, 180, 255),
                        width: 1.5,
                        radius: 4.0.into(),
                    };
                }
                style
            });

            tooltip(
                cell,
                tooltip_box(format!("Day {}", day)),
                tooltip::Position::Top,
            )
            .into()
        })
        .collect();
    let strip_row = row(items)
        .spacing(4)
        .padding(Padding::from([0, 6]))
        .align_y(Alignment::Center);
    let scroller = scrollable(strip_row)
        .id(lunation_scroll_id())
        .direction(Direction::Horizontal(
            Scrollbar::new().width(0).scroller_width(0),
        ))
        .on_scroll(Msg::StripScrolled)
        .width(Length::Fill);
    let can_scroll_left = strip_rel_x > 0.01;
    let can_scroll_right = strip_rel_x < 0.99;
    let left_btn = button(text("<").size(12.0))
        .padding([2, 6])
        .on_press_maybe(can_scroll_left.then_some(Msg::ScrollStripLeft));
    let right_btn = button(text(">").size(12.0))
        .padding([2, 6])
        .on_press_maybe(can_scroll_right.then_some(Msg::ScrollStripRight));
    row![left_btn, scroller, right_btn]
        .spacing(4)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}
