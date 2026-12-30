// SPDX-License-Identifier: GPL-3.0-only

use cosmic::cosmic_config::{self, CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum IconColor {
    /// The theme's text and symbolic icon colour
    Foreground,
    /// The theme's accent colour
    Accent,
    /// A fixed RGB colour
    Custom(u8, u8, u8),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BadgeColor {
    /// The colour the app chose
    Original,
    /// The theme's accent colour
    Accent,
    /// A fixed RGB colour
    Custom(u8, u8, u8),
    /// Same colour as the rest of the icon
    SameAsIcon,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, CosmicConfigEntry, PartialEq, Eq)]
#[version = 1]
pub struct StatusAreaConfig {
    /// Draw icons in shades of `icon_color`
    pub monochrome: bool,
    /// Stretch each icon's shades so its darkest part is transparent and its brightest is solid
    pub normalize: bool,
    pub icon_color: IconColor,
    pub badge_color: BadgeColor,
}

impl Default for StatusAreaConfig {
    fn default() -> Self {
        Self {
            monochrome: true,
            normalize: false,
            icon_color: IconColor::Foreground,
            badge_color: BadgeColor::Accent,
        }
    }
}
