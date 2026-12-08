//! The desktop's colors, worked out the same way as the bar's theme
//! (github.com/ThEeLxD192/bar, src/theme.rs) from
//! `$XDG_STATE_HOME/wallpaper-theme/colors.json`, and its font: apps drawn
//! with egui look like the bar.
//!
//! On Windows the same palette is made from the accent color and light or
//! dark mode chosen in Settings → Personalization → Colors (`windows`).
//! Elsewhere without that file, the defaults (Catppuccin Mocha). `watch`
//! tells when they change. An app that is not sure to find the font
//! installed can bring its own with `fonts_from`.

use egui::Color32;
use std::collections::HashMap;

#[cfg(windows)]
mod windows;

#[derive(Clone, Copy, PartialEq)]
pub struct Colors {
    /// Dark mode (light text on dark surfaces); only Windows in light mode
    /// is not.
    pub dark: bool,
    pub bg_popup: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub hover_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub disabled: Color32,
    pub accent: Color32,
    pub pink: Color32,
    /// Filled accent shapes (buttons), with `on_accent` text on them.
    pub accent_fill: Color32,
    pub on_accent: Color32,
    pub red: Color32,
    pub blue: Color32,
}

fn hex(value: &str) -> Option<Color32> {
    let v = value.strip_prefix('#')?;
    // ASCII only: slicing a multi-byte character would panic.
    if v.len() != 6 || !v.is_ascii() {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&v[i..i + 2], 16).ok();
    Some(Color32::from_rgb(c(0)?, c(2)?, c(4)?))
}

/// Qt.tint: `tint` over `base` with `amount` opacity.
fn tint(base: Color32, tint: Color32, amount: f32) -> Color32 {
    let mix = |a: u8, b: u8| (a as f32 * (1.0 - amount) + b as f32 * amount).round() as u8;
    Color32::from_rgb(mix(base.r(), tint.r()), mix(base.g(), tint.g()), mix(base.b(), tint.b()))
}

/// The wallpaper palette's file (written by the bar's set-wallpaper.sh).
#[cfg(not(windows))]
fn palette_file() -> std::path::PathBuf {
    let state = std::env::var("XDG_STATE_HOME")
        .unwrap_or_else(|_| format!("{}/.local/state", std::env::var("HOME").unwrap_or_default()));
    std::path::PathBuf::from(state).join("wallpaper-theme/colors.json")
}

/// The current colors: Windows' accent and mode there, the bar's palette
/// elsewhere.
///
/// `EGUI_THEME_ACCENT=#rrggbb` (or `#rrggbb:light`) makes the Windows-style
/// palette from that accent on any system: to see how an app will look there.
pub fn load() -> Colors {
    if let Ok(value) = std::env::var("EGUI_THEME_ACCENT")
        && let Some(accent) = hex(value.split(':').next().unwrap_or_default())
    {
        let dark = !value.ends_with(":light");
        return from_palette(&accent_palette(accent, dark), dark);
    }
    #[cfg(windows)]
    {
        let (accent, dark) = windows::accent_and_mode();
        from_palette(&accent_palette(accent, dark), dark)
    }
    #[cfg(not(windows))]
    {
        let palette: HashMap<String, String> = std::fs::read_to_string(palette_file())
            .ok()
            .and_then(|t| serde_json::from_str::<HashMap<String, serde_json::Value>>(&t).ok())
            .map(|m| m.into_iter().filter_map(|(k, v)| Some((k, v.as_str()?.to_owned()))).collect())
            .unwrap_or_default();
        from_palette(&palette, true)
    }
}

/// The bar's rules over a palette with matugen's role names.
fn from_palette(palette: &HashMap<String, String>, dark: bool) -> Colors {
    let pick = |role: &str, fallback: &str| palette.get(role).and_then(|v| hex(v)).unwrap_or_else(|| hex(fallback).unwrap());
    let accent = pick("accent_text", "#cba6f7");
    // The bar mixes 8% of the accent into the surfaces.
    let surface = |role: &str, fallback: &str| tint(pick(role, fallback), accent, 0.08);
    let surface1 = surface("outline_variant", "#45475a");
    Colors {
        dark,
        bg_popup: surface("surface_container", "#1e1e2e"),
        border: tint(surface1, accent, 0.5),
        hover: surface("surface_container_highest", "#313244"),
        hover_strong: surface1,
        text: pick("on_surface", "#cdd6f4"),
        muted: pick("on_surface_variant", "#a6adc8"),
        disabled: surface("outline_variant_light", "#585b70"),
        accent,
        pink: pick("secondary_text", "#f5c2e7"),
        accent_fill: pick("accent_fill", "#cba6f7"),
        on_accent: pick("on_accent_fill", "#11111b"),
        red: pick("red", "#f38ba8"),
        blue: pick("blue", "#89b4fa"),
    }
}

fn to_hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio (1 to 21).
fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Text on `fill`: black or white, whichever reads better.
fn readable_on(fill: Color32) -> Color32 {
    // Where black and white contrast the same.
    if luminance(fill) > 0.179 { Color32::from_rgb(0x11, 0x11, 0x11) } else { Color32::WHITE }
}

/// `color` moved toward `target` (black or white) until it stands out from
/// `background` at least `ratio` times, starting with `start` of the way.
fn standing_out(color: Color32, target: Color32, background: Color32, start: f32, ratio: f32) -> Color32 {
    let mut amount = start;
    let mut c = tint(color, target, amount);
    while contrast(c, background) < ratio && amount < 1.0 {
        amount += 0.05;
        c = tint(color, target, amount.min(1.0));
    }
    c
}

/// The same hue, turned (in turns: 0.1 = 36°).
fn hue_shift(c: Color32, turn: f32) -> Color32 {
    let mut h = egui::ecolor::HsvaGamma::from(c);
    h.h = (h.h + turn).rem_euclid(1.0);
    h.into()
}

/// A palette with matugen's role names made from one accent color, over
/// Windows 11's neutral surfaces for dark or light mode.
pub fn accent_palette(accent: Color32, dark: bool) -> HashMap<String, String> {
    let white = Color32::WHITE;
    let black = Color32::BLACK;
    let roles: Vec<(&str, Color32)> = if dark {
        // Text in the accent must be light enough on dark surfaces.
        let base = hex("#202020").unwrap();
        let text = standing_out(accent, white, base, 0.35, 5.0);
        let fill = standing_out(accent, white, base, 0.15, 3.0);
        vec![
            ("surface_container", hex("#202020").unwrap()),
            ("surface_container_highest", hex("#2d2d2d").unwrap()),
            ("outline_variant", hex("#3d3d3d").unwrap()),
            ("outline_variant_light", hex("#6e6e6e").unwrap()),
            ("on_surface", hex("#f3f3f3").unwrap()),
            ("on_surface_variant", hex("#c5c5c5").unwrap()),
            ("accent_text", text),
            ("accent_fill", fill),
            ("on_accent_fill", readable_on(fill)),
            ("secondary_text", standing_out(hue_shift(text, 0.12), white, base, 0.0, 5.0)),
            ("red", hex("#ff99a4").unwrap()),
            ("blue", hex("#60cdff").unwrap()),
        ]
    } else {
        let base = hex("#f3f3f3").unwrap();
        let text = standing_out(accent, black, base, 0.2, 5.0);
        let fill = standing_out(accent, black, base, 0.05, 3.0);
        vec![
            ("surface_container", hex("#f3f3f3").unwrap()),
            ("surface_container_highest", hex("#e5e5e5").unwrap()),
            ("outline_variant", hex("#d1d1d1").unwrap()),
            ("outline_variant_light", hex("#8a8a8a").unwrap()),
            ("on_surface", hex("#1b1b1b").unwrap()),
            ("on_surface_variant", hex("#5d5d5d").unwrap()),
            ("accent_text", text),
            ("accent_fill", fill),
            ("on_accent_fill", readable_on(fill)),
            ("secondary_text", standing_out(hue_shift(text, 0.12), black, base, 0.0, 5.0)),
            ("red", hex("#c42b1c").unwrap()),
            ("blue", hex("#0067c0").unwrap()),
        ]
    };
    roles.into_iter().map(|(k, v)| (k.to_owned(), to_hex(v))).collect()
}

/// Calls `on_change` (on a thread of its own) whenever the colors may have
/// changed: Windows' accent or mode, or a new wallpaper palette. Runs for
/// the life of the program.
pub fn watch(on_change: impl Fn() + Send + Sync + 'static) {
    #[cfg(windows)]
    windows::watch(on_change);
    #[cfg(not(windows))]
    {
        // A new wallpaper is rare: a look every two seconds is plenty.
        let file = palette_file();
        std::thread::spawn(move || {
            let stamp = || std::fs::metadata(&file).and_then(|m| m.modified()).ok();
            let mut last = stamp();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let now = stamp();
                if now != last {
                    last = now;
                    on_change();
                }
            }
        });
    }
}

/// Name of the bold family set up by `fonts()`: `FontFamily::Name(BOLD.into())`.
pub const BOLD: &str = "bold";

fn font_file(pattern: &str) -> Option<Vec<u8>> {
    let out = std::process::Command::new("fc-match").args(["-f", "%{file}", pattern]).output().ok()?;
    std::fs::read(String::from_utf8(out.stdout).ok()?.trim()).ok()
}

/// The bar's font (JetBrainsMono Nerd Font, found with fontconfig) for
/// everything, so the glyph icons work, plus its bold as the `BOLD` family;
/// egui's own fonts as fallback.
///
/// Found and read once per program: apps call this for every new surface
/// (each popup, each toast), and the copies share the font bytes instead of
/// running fc-match and loading 5 MB again each time.
pub fn fonts() -> egui::FontDefinitions {
    static FONTS: std::sync::OnceLock<egui::FontDefinitions> = std::sync::OnceLock::new();
    FONTS.get_or_init(find_fonts).clone()
}

fn find_fonts() -> egui::FontDefinitions {
    let mut fonts = fonts_from(font_file("JetBrainsMono Nerd Font"), font_file("JetBrainsMono Nerd Font:bold"));
    // Symbols the Nerd Font lacks (↵, ⏎...): Qt finds them in other fonts on
    // its own; egui only looks in the ones listed, so add one, last.
    if let Some(bytes) = font_file("DejaVu Sans Mono") {
        fonts.font_data.insert("fallback".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        for (_, list) in fonts.families.iter_mut() {
            list.push("fallback".into());
        }
    }
    fonts
}

/// Like `fonts`, with the font files given (e.g. built into the program).
pub fn fonts_from(regular: Option<Vec<u8>>, bold_face: Option<Vec<u8>>) -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(bytes) = regular {
        fonts.font_data.insert("jetbrains".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().insert(0, "jetbrains".into());
        }
    }
    let mut bold = Vec::new();
    if let Some(bytes) = bold_face {
        fonts.font_data.insert("jetbrains-bold".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        bold.push("jetbrains-bold".to_owned());
    }
    // Glyphs the bold face lacks come from the regular ones.
    bold.extend(fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default());
    fonts.families.insert(egui::FontFamily::Name(BOLD.into()), bold);
    fonts
}

/// Font sizes given in points (as the Qt bar had them) to egui's pixels
/// (96 DPI).
pub fn pt(points: f32) -> f32 {
    points * 96.0 / 72.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_palettes_read_well_in_both_modes() {
        // Windows' default blue, a dark accent and a very light one.
        for accent in ["#0078d4", "#2d0a4e", "#ffe680"] {
            let accent = hex(accent).unwrap();
            for dark in [true, false] {
                let c = from_palette(&accent_palette(accent, dark), dark);
                assert_eq!(c.dark, dark);
                assert!(contrast(c.text, c.bg_popup) > 7.0, "text {accent:?} dark={dark}");
                assert!(contrast(c.muted, c.bg_popup) > 4.5, "muted {accent:?} dark={dark}");
                assert!(contrast(c.accent, c.bg_popup) > 2.5, "accent {accent:?} dark={dark}");
                assert!(contrast(c.on_accent, c.accent_fill) > 4.5, "button {accent:?} dark={dark}");
                assert!(contrast(c.text, c.hover_strong) > 4.5, "hovered row {accent:?} dark={dark}");
            }
        }
    }

    #[test]
    fn the_bar_palette_is_unchanged() {
        let mut p = HashMap::new();
        p.insert("accent_text".to_owned(), "#98bfff".to_owned());
        p.insert("surface_container".to_owned(), "#1d2026".to_owned());
        let c = from_palette(&p, true);
        assert_eq!(c.accent, hex("#98bfff").unwrap());
        assert_eq!(c.bg_popup, tint(hex("#1d2026").unwrap(), hex("#98bfff").unwrap(), 0.08));
    }
}
