// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    Element,
    applet::padded_control,
    iced::{Alignment, Length, widget::row},
    theme,
    widget::{Column, container, radio, text, toggler},
};

use crate::config::{BadgeColor, IconColor, StatusAreaConfig};

const VERSION_TEXT_SIZE: u16 = 11;
/// Opacity of the version number, so it stays in the background
const VERSION_OPACITY: f32 = 0.5;

/// Controls for every option. Using one sends the whole config with that option changed.
pub fn view(config: StatusAreaConfig) -> Element<'static, StatusAreaConfig> {
    let monochrome = option_toggle("Monochrome icons", config.monochrome, move |monochrome| {
        StatusAreaConfig {
            monochrome,
            ..config
        }
    });
    if !config.monochrome {
        return Column::with_children([monochrome, version()]).into();
    }

    let normalize = option_toggle("Normalize contrast", config.normalize, move |normalize| {
        StatusAreaConfig {
            normalize,
            ..config
        }
    });
    let icon_color = option_choice(
        "Icon color",
        &[
            ("Foreground", IconColor::Foreground),
            ("Accent", IconColor::Accent),
        ],
        config.icon_color,
        move |icon_color| StatusAreaConfig {
            icon_color,
            ..config
        },
    );
    let badge_color = option_choice(
        "Badge color",
        &[
            ("Original", BadgeColor::Original),
            ("Accent", BadgeColor::Accent),
            ("Same as icon", BadgeColor::SameAsIcon),
        ],
        config.badge_color,
        move |badge_color| StatusAreaConfig {
            badge_color,
            ..config
        },
    );

    Column::with_children([monochrome, normalize, icon_color, badge_color, version()]).into()
}

fn option_toggle(
    label: &'static str,
    value: bool,
    on_toggle: impl Fn(bool) -> StatusAreaConfig + 'static,
) -> Element<'static, StatusAreaConfig> {
    padded_control(
        toggler(value)
            .on_toggle(on_toggle)
            .label(label.to_string())
            .text_size(14)
            .width(Length::Fill),
    )
    .into()
}

/// Radio buttons for a color. None is selected if the config file has a custom one.
fn option_choice<T: Copy + Eq + 'static>(
    label: &'static str,
    choices: &[(&'static str, T)],
    selected: T,
    on_select: impl Fn(T) -> StatusAreaConfig,
) -> Element<'static, StatusAreaConfig> {
    let spacing = theme::active().cosmic().spacing;
    let buttons = choices
        .iter()
        .map(|&(name, value)| radio(text::body(name), value, Some(selected), &on_select).into());

    padded_control(
        Column::with_children([
            text::body(label).into(),
            row(buttons).spacing(spacing.space_s).into(),
        ])
        .spacing(spacing.space_xxs),
    )
    .into()
}

fn version() -> Element<'static, StatusAreaConfig> {
    let label = concat!("Version ", env!("CARGO_PKG_VERSION"));
    padded_control(text(label).size(VERSION_TEXT_SIZE))
        .align_x(Alignment::End)
        .class(theme::Container::custom(|theme| {
            let mut color: cosmic::iced::Color =
                theme.cosmic().background(theme.transparent).on.into();
            color.a *= VERSION_OPACITY;
            container::Style {
                text_color: Some(color),
                ..Default::default()
            }
        }))
        .into()
}
