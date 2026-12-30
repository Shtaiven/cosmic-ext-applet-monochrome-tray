// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    Element,
    applet::padded_control,
    iced::{Alignment, Color, Length, widget::row},
    theme,
    widget::{
        ColorPickerModel, Column, button,
        color_picker::{ColorPickerUpdate, color_button},
        container, icon, radio, text, toggler,
    },
};

use crate::config::{BadgeColor, IconColor, StatusAreaConfig};

const OPTIONS_TITLE: &str = "Monochrome Tray Settings";
/// Height of the color area, the same as in COSMIC Settings
const PICKER_HEIGHT: f32 = 158.0;
const VERSION_TEXT_SIZE: u16 = 11;
/// Opacity of the version number, so it stays in the background
const VERSION_OPACITY: f32 = 0.5;

#[derive(Clone, Debug)]
pub enum Msg {
    /// The whole config with one option changed
    Edit(StatusAreaConfig),
    PickColor(ColorTarget),
    Picker(ColorPickerUpdate),
    Close,
}

pub enum Page {
    Options,
    ColorPicker(ColorTarget, Box<ColorPickerModel>),
}

/// The option a custom color is picked for
#[derive(Clone, Copy, Debug)]
pub enum ColorTarget {
    Icon,
    Badge,
}

impl ColorTarget {
    fn label(self) -> &'static str {
        match self {
            Self::Icon => "Icon color",
            Self::Badge => "Badge color",
        }
    }

    fn custom_color(self, config: &StatusAreaConfig) -> Option<Color> {
        match (self, config.icon_color, config.badge_color) {
            (Self::Icon, IconColor::Custom(r, g, b), _)
            | (Self::Badge, _, BadgeColor::Custom(r, g, b)) => Some(Color::from_rgb8(r, g, b)),
            _ => None,
        }
    }

    pub fn with_default_color(self, config: StatusAreaConfig) -> StatusAreaConfig {
        let default = StatusAreaConfig::default();
        match self {
            Self::Icon => StatusAreaConfig {
                icon_color: default.icon_color,
                ..config
            },
            Self::Badge => StatusAreaConfig {
                badge_color: default.badge_color,
                ..config
            },
        }
    }

    pub fn with_custom_color(self, config: StatusAreaConfig, color: Color) -> StatusAreaConfig {
        let [r, g, b, _] = color.into_rgba8();
        match self {
            Self::Icon => StatusAreaConfig {
                icon_color: IconColor::Custom(r, g, b),
                ..config
            },
            Self::Badge => StatusAreaConfig {
                badge_color: BadgeColor::Custom(r, g, b),
                ..config
            },
        }
    }
}

impl Page {
    /// A color picker that starts at the current custom color, or else the theme's accent.
    pub fn color_picker(target: ColorTarget, config: &StatusAreaConfig) -> Self {
        let accent = theme::active().cosmic().accent_color().into();
        let initial = target.custom_color(config).unwrap_or(accent);
        let model = ColorPickerModel::new("Hex", "RGB", None, Some(initial));
        Self::ColorPicker(target, Box::new(model))
    }

    pub fn view(&self, config: StatusAreaConfig) -> Element<'_, Msg> {
        let (previous, title, content) = match self {
            Self::Options => ("Back", OPTIONS_TITLE, view_options(config)),
            Self::ColorPicker(target, model) => {
                (OPTIONS_TITLE, target.label(), view_color_picker(model))
            }
        };
        Column::with_children([view_header(previous, title), content]).into()
    }
}

/// A link to the previous page above the title, like on sub-pages in COSMIC Settings
fn view_header(previous: &'static str, title: &'static str) -> Element<'static, Msg> {
    let back = button::icon(icon::from_name("go-previous-symbolic"))
        .extra_small()
        .padding(0)
        .label(previous)
        .spacing(4)
        .class(button::ButtonClass::Link)
        .on_press(Msg::Close);

    padded_control(
        Column::with_children([back.into(), text::title4(title).into()])
            .spacing(theme::active().cosmic().space_xxs()),
    )
    .into()
}

fn view_color_picker(model: &ColorPickerModel) -> Element<'_, Msg> {
    let picker = model
        .builder(Msg::Picker)
        .width(Length::Fill)
        .height(Length::Fixed(PICKER_HEIGHT))
        .reset_label("Reset to default")
        .build("Recent colors", "Copy to clipboard", "Copied");

    padded_control(picker).into()
}

fn view_options(config: StatusAreaConfig) -> Element<'static, Msg> {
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
    let icon_color = color_choice(
        ColorTarget::Icon,
        &[
            ("Foreground", IconColor::Foreground),
            ("Accent", IconColor::Accent),
        ],
        config.icon_color,
        ColorTarget::Icon.custom_color(&config),
        |icon_color| StatusAreaConfig {
            icon_color,
            ..config
        },
    );
    let badge_color = color_choice(
        ColorTarget::Badge,
        &[
            ("Original", BadgeColor::Original),
            ("Accent", BadgeColor::Accent),
            ("Same as icon", BadgeColor::SameAsIcon),
        ],
        config.badge_color,
        ColorTarget::Badge.custom_color(&config),
        |badge_color| StatusAreaConfig {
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
) -> Element<'static, Msg> {
    padded_control(
        toggler(value)
            .on_toggle(move |value| Msg::Edit(on_toggle(value)))
            .label(label.to_string())
            .text_size(14)
            .width(Length::Fill),
    )
    .into()
}

/// Radio buttons for the theme's colors, and one that opens the color picker.
fn color_choice<T: Copy + Eq + 'static>(
    target: ColorTarget,
    choices: &[(&'static str, T)],
    selected: T,
    custom: Option<Color>,
    on_select: impl Fn(T) -> StatusAreaConfig,
) -> Element<'static, Msg> {
    let spacing = theme::active().cosmic().spacing;
    let theme_colors = choices.iter().map(|&(name, value)| {
        radio(text::body(name), value, Some(selected), |value| {
            Msg::Edit(on_select(value))
        })
        .into()
    });
    let pick_color = Msg::PickColor(target);
    let custom_color = [
        radio(text::body("Custom"), true, Some(custom.is_some()), |_| {
            pick_color.clone()
        })
        .into(),
        color_button(Some(pick_color.clone()), custom, Length::FillPortion(12))
            .width(spacing.space_m)
            .height(spacing.space_m)
            .into(),
    ];

    padded_control(
        Column::with_children([
            text::body(target.label()).into(),
            row(theme_colors).spacing(spacing.space_s).into(),
            row(custom_color)
                .spacing(spacing.space_xxs)
                .align_y(Alignment::Center)
                .into(),
        ])
        .spacing(spacing.space_xxs),
    )
    .into()
}

fn version() -> Element<'static, Msg> {
    let label = concat!("Version ", env!("CARGO_PKG_VERSION"));
    padded_control(text(label).size(VERSION_TEXT_SIZE))
        .align_x(Alignment::End)
        .class(theme::Container::custom(|theme| {
            let mut color: Color = theme.cosmic().background(theme.transparent).on.into();
            color.a *= VERSION_OPACITY;
            container::Style {
                text_color: Some(color),
                ..Default::default()
            }
        }))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picked_color_is_stored_for_its_own_option_only() {
        let config = StatusAreaConfig::default();
        let picked = Color::from_rgb8(234, 105, 98);

        let icon = ColorTarget::Icon.with_custom_color(config, picked);
        assert_eq!(icon.icon_color, IconColor::Custom(234, 105, 98));
        assert_eq!(icon.badge_color, config.badge_color);

        let badge = ColorTarget::Badge.with_custom_color(config, picked);
        assert_eq!(badge.badge_color, BadgeColor::Custom(234, 105, 98));
        assert_eq!(badge.icon_color, config.icon_color);
        assert_eq!(ColorTarget::Badge.custom_color(&badge), Some(picked));
    }
}
