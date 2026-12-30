// SPDX-License-Identifier: GPL-3.0-only

//! Redraws tray icons in shades of one colour, optionally with badges in another colour.
//! Darker shades are more transparent, like the secondary parts of symbolic icons.

use std::{fs, ops::RangeInclusive, sync::Arc};

use cosmic::{
    iced::advanced::{
        graphics::{self, text::font_system},
        image, svg,
    },
    widget::icon,
};
use resvg::{
    tiny_skia::{ColorU8, Pixmap, PremultipliedColorU8, Transform},
    usvg,
};

use crate::config::{BadgeColor, IconColor, StatusAreaConfig};

type Rgb = [u8; 3];

/// Size SVG icons are rasterised at, enough for a large panel on a HiDPI screen
const SVG_RASTER_SIZE: u32 = 64;
/// Alpha below which a pixel is treated as an edge or shadow, not as icon content
const OPAQUE_ALPHA: u8 = 128;
/// Difference between the strongest and weakest channel that counts as fully coloured
const SATURATED_CHROMA: u8 = 80;
/// Icons with less contrast than this are drawn solid when normalizing
const MIN_CONTRAST: u8 = 32;
/// Largest badge, as a fraction of the icon's width and height
const MAX_BADGE_SIZE: f32 = 0.65;
/// Furthest a badge can be from the icon's corner, as a fraction of its size
const MAX_BADGE_INSET: f32 = 0.15;
/// How much of its bounding box a badge fills. A disc fills 0.79, a ring or line far less
const MIN_BADGE_FILL: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconStyle {
    normalize: bool,
    icon_color: Rgb,
    /// `None` keeps the app's own colours
    badge_color: Option<Rgb>,
}

impl IconStyle {
    /// `None` if icons should keep their original look
    pub fn from_active_theme(config: &StatusAreaConfig) -> Option<Self> {
        if !config.monochrome {
            return None;
        }

        let theme = cosmic::theme::active();
        let cosmic = theme.cosmic();
        let accent = to_rgb(cosmic.accent_color());
        let icon_color = match config.icon_color {
            IconColor::Foreground => to_rgb(cosmic.background(theme.transparent).on),
            IconColor::Accent => accent,
            IconColor::Custom(r, g, b) => [r, g, b],
        };

        Some(Self {
            normalize: config.normalize,
            icon_color,
            badge_color: match config.badge_color {
                BadgeColor::Original => None,
                BadgeColor::Accent => Some(accent),
                BadgeColor::Custom(r, g, b) => Some([r, g, b]),
                BadgeColor::SameAsIcon => Some(icon_color),
            },
        })
    }
}

fn to_rgb(color: impl Into<cosmic::iced::Color>) -> Rgb {
    let [r, g, b, _] = color.into().into_rgba8();
    [r, g, b]
}

/// The icon redrawn in one colour, or `None` if it can't be loaded.
pub fn redraw(icon: &icon::Handle, style: &IconStyle) -> Option<icon::Handle> {
    let mut image = match &icon.data {
        icon::Data::Image(handle) => load_image(handle)?,
        icon::Data::Svg(handle) => load_svg(handle)?,
    };
    recolor(&mut image, style);
    Some(icon::from_raster_pixels(
        image.width(),
        image.height(),
        into_rgba(&image),
    ))
}

fn load_image(handle: &image::Handle) -> Option<Pixmap> {
    let source = graphics::image::load(handle).ok()?;
    let mut image = Pixmap::new(source.width(), source.height())?;
    for (pixel, source) in image.pixels_mut().iter_mut().zip(source.pixels()) {
        let [r, g, b, a] = source.0;
        *pixel = ColorU8::from_rgba(r, g, b, a).premultiply();
    }
    Some(image)
}

/// Draw an SVG centred in a square, keeping its proportions.
fn load_svg(handle: &svg::Handle) -> Option<Pixmap> {
    let tree = parse_svg(handle)?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let canvas_size = SVG_RASTER_SIZE as f32;
    let scale = canvas_size / width.max(height);
    let transform = Transform::from_scale(scale, scale).post_translate(
        (canvas_size - width * scale) / 2.0,
        (canvas_size - height * scale) / 2.0,
    );

    let mut image = Pixmap::new(SVG_RASTER_SIZE, SVG_RASTER_SIZE)?;
    resvg::render(&tree, transform, &mut image.as_mut());
    Some(image)
}

/// Parse an SVG the way iced's renderer does, with the fonts already loaded by `cosmic-text`.
fn parse_svg(handle: &svg::Handle) -> Option<usvg::Tree> {
    let fontdb = font_system().read().ok()?.db().clone();
    let options = usvg::Options {
        fontdb: Arc::new(fontdb),
        ..usvg::Options::default()
    };

    match handle.data() {
        svg::Data::Path(path) => {
            usvg::Tree::from_str(&fs::read_to_string(path).ok()?, &options).ok()
        }
        svg::Data::Bytes(bytes) => usvg::Tree::from_data(bytes, &options).ok(),
    }
}

/// Redraw an icon in shades of the icon colour, and its badge in the badge colour.
fn recolor(image: &mut Pixmap, style: &IconStyle) {
    let badge = find_badge(image);
    let shades = if style.normalize {
        Shades::of(image, badge.as_ref())
    } else {
        Shades::FULL_RANGE
    };

    for_each_pixel(image, |x, y, color| {
        let badge_amount = match &badge {
            Some(badge) if badge.contains(x, y) => badge_amount(color),
            _ => 0.0,
        };
        let badge_color = style.badge_color.unwrap_or(rgb(color));
        with_opacity(
            mix(style.icon_color, badge_color, badge_amount),
            color.alpha(),
            lerp(shades.opacity(color), 1.0, badge_amount),
        )
    });
}

/// Convert to the straight-alpha RGBA bytes that image handles expect.
fn into_rgba(image: &Pixmap) -> Vec<u8> {
    image
        .pixels()
        .iter()
        .map(|pixel| pixel.demultiply())
        .flat_map(|c| [c.red(), c.green(), c.blue(), c.alpha()])
        .collect()
}

/// Bounding box of a notification badge
#[derive(Debug, PartialEq, Eq)]
struct Badge {
    x: RangeInclusive<u32>,
    y: RangeInclusive<u32>,
}

impl Badge {
    fn contains(&self, x: u32, y: u32) -> bool {
        self.x.contains(&x) && self.y.contains(&y)
    }
}

/// Find a compact, coloured blob in one corner of the icon:
///
/// ```text
///   badge       not a badge (logo colours)
///  ┌──────┐     ┌──────┐
///  │ ▒▒▒  │     │ ████ │
///  │ ▒▒██ │     │ █▒▒  │
///  │   ██ │     │ █▒▒  │
///  └──────┘     └──────┘
/// ```
fn find_badge(image: &Pixmap) -> Option<Badge> {
    let colored: Vec<(u32, u32)> = pixels(image)
        .filter(|(_, _, color)| is_opaque(*color) && chroma(*color) >= SATURATED_CHROMA)
        .map(|(x, y, _)| (x, y))
        .collect();

    let x = bounds(colored.iter().map(|p| p.0))?;
    let y = bounds(colored.iter().map(|p| p.1))?;
    let area = length(&x) * length(&y);
    let is_compact = colored.len() as f32 >= area as f32 * MIN_BADGE_FILL;

    (is_compact && is_at_edge(&x, image.width()) && is_at_edge(&y, image.height()))
        .then_some(Badge { x, y })
}

fn bounds(values: impl Iterator<Item = u32> + Clone) -> Option<RangeInclusive<u32>> {
    Some(values.clone().min()?..=values.max()?)
}

fn length(range: &RangeInclusive<u32>) -> u32 {
    range.end() - range.start() + 1
}

fn is_at_edge(range: &RangeInclusive<u32>, size: u32) -> bool {
    let inset = (*range.start()).min(size - 1 - range.end());
    length(range) as f32 <= size as f32 * MAX_BADGE_SIZE
        && inset as f32 <= size as f32 * MAX_BADGE_INSET
}

/// The brightness range that is mapped to opacity, from transparent to solid
struct Shades {
    darkest: u8,
    brightest: u8,
}

impl Shades {
    const FULL_RANGE: Self = Self {
        darkest: u8::MIN,
        brightest: u8::MAX,
    };

    fn of(image: &Pixmap, badge: Option<&Badge>) -> Self {
        let (darkest, brightest) = pixels(image)
            .filter(|(x, y, color)| is_opaque(*color) && !badge.is_some_and(|b| b.contains(*x, *y)))
            .map(|(_, _, color)| luminance(color))
            .fold((u8::MAX, u8::MIN), |(low, high), l| {
                (low.min(l), high.max(l))
            });
        Self { darkest, brightest }
    }

    fn opacity(&self, color: ColorU8) -> f32 {
        let contrast = self.brightest.saturating_sub(self.darkest);
        if contrast < MIN_CONTRAST {
            return 1.0;
        }
        let shade = luminance(color).saturating_sub(self.darkest) as f32 / contrast as f32;
        shade.min(1.0)
    }
}

fn pixels(image: &Pixmap) -> impl Iterator<Item = (u32, u32, ColorU8)> {
    let width = image.width();
    (0..)
        .zip(image.pixels())
        .map(move |(i, pixel)| (i % width, i / width, pixel.demultiply()))
}

fn for_each_pixel(image: &mut Pixmap, recolor: impl Fn(u32, u32, ColorU8) -> PremultipliedColorU8) {
    let width = image.width();
    for (i, pixel) in (0..).zip(image.pixels_mut()) {
        *pixel = recolor(i % width, i / width, pixel.demultiply());
    }
}

fn with_opacity([r, g, b]: Rgb, alpha: u8, opacity: f32) -> PremultipliedColorU8 {
    let alpha = (f32::from(alpha) * opacity).round() as u8;
    ColorU8::from_rgba(r, g, b, alpha).premultiply()
}

fn rgb(color: ColorU8) -> Rgb {
    [color.red(), color.green(), color.blue()]
}

fn is_opaque(color: ColorU8) -> bool {
    color.alpha() >= OPAQUE_ALPHA
}

fn chroma(color: ColorU8) -> u8 {
    let [r, g, b] = rgb(color);
    r.max(g).max(b) - r.min(g).min(b)
}

/// 0 for grey, 1 for fully coloured, in between for a badge's smoothed edge
fn badge_amount(color: ColorU8) -> f32 {
    (f32::from(chroma(color)) / f32::from(SATURATED_CHROMA)).min(1.0)
}

/// Perceived brightness (Rec. 709)
fn luminance(color: ColorU8) -> u8 {
    let [r, g, b] = rgb(color).map(f32::from);
    (0.2126 * r + 0.7152 * g + 0.0722 * b).round() as u8
}

fn mix(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    std::array::from_fn(|i| lerp(f32::from(from[i]), f32::from(to[i]), amount).round() as u8)
}

fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: u32 = 20;
    const WHITE: Rgb = [255, 255, 255];
    const RED: Rgb = [230, 20, 40];
    const GREY: Rgb = [100, 100, 100];
    const ICON_COLOR: Rgb = [200, 190, 180];
    const BADGE_COLOR: Rgb = [0, 100, 200];
    const STYLE: IconStyle = IconStyle {
        normalize: true,
        icon_color: ICON_COLOR,
        badge_color: Some(BADGE_COLOR),
    };

    fn icon(color_at: impl Fn(u32, u32) -> Rgb) -> Pixmap {
        let mut image = Pixmap::new(SIZE, SIZE).unwrap();
        for_each_pixel(&mut image, |x, y, _| {
            with_opacity(color_at(x, y), u8::MAX, 1.0)
        });
        image
    }

    fn color_at(image: &Pixmap, x: u32, y: u32) -> Rgb {
        rgb(image.pixel(x, y).unwrap().demultiply())
    }

    #[test]
    fn corner_badge_gets_badge_color_or_keeps_its_own() {
        for (badge_color, expected) in [(Some(BADGE_COLOR), BADGE_COLOR), (None, RED)] {
            let mut image = icon(|x, y| if x >= 10 && y >= 10 { RED } else { WHITE });
            let style = IconStyle {
                badge_color,
                ..STYLE
            };
            recolor(&mut image, &style);
            assert_eq!(color_at(&image, 2, 2), ICON_COLOR);
            assert_eq!(color_at(&image, 15, 15), expected);
        }
    }

    #[test]
    fn logo_colors_are_not_a_badge() {
        let half_red = icon(|x, _| if x >= 10 { RED } else { WHITE });
        let thin_corner_line = icon(|x, y| if x == y && x >= 10 { RED } else { WHITE });
        assert_eq!(find_badge(&half_red), None);
        assert_eq!(find_badge(&thin_corner_line), None);
    }

    #[test]
    fn normalizing_stretches_shades_to_full_opacity() {
        let opacities = |normalize| {
            let mut image = icon(|x, _| if x < 10 { [0, 0, 0] } else { GREY });
            recolor(&mut image, &IconStyle { normalize, ..STYLE });
            [2, 15].map(|x| image.pixel(x, 5).unwrap().alpha())
        };
        assert_eq!(opacities(true), [0, 255]);
        assert_eq!(opacities(false), [0, 100]);
    }

    #[test]
    fn normalized_flat_icon_is_solid() {
        let mut image = icon(|_, _| [10, 10, 10]);
        recolor(&mut image, &STYLE);
        assert_eq!(image.pixel(5, 5).unwrap().alpha(), u8::MAX);
    }

    #[test]
    fn image_with_wrong_size_is_rejected() {
        let icon = icon::from_raster_pixels(300_000, 300_000, vec![0; 4]);
        assert!(redraw(&icon, &STYLE).is_none());
    }

    #[test]
    fn tall_svg_is_centred_and_keeps_its_proportions() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="20"><rect width="10" height="20"/></svg>"#;
        let image = load_svg(&svg::Handle::from_memory(svg.as_slice())).unwrap();
        let opaque = pixels(&image).filter(|(_, _, color)| is_opaque(*color));
        let columns = bounds(opaque.map(|(x, _, _)| x).collect::<Vec<_>>().into_iter());
        assert_eq!(columns, Some(16..=47));
    }
}
