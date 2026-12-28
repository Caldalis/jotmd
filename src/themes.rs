use gpui::{Hsla, Rgba, rgb, rgba};

use crate::core::settings::AppearanceSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingStyle {
    Ruled,
    Centered,
    Uppercase,
    Editorial,
    Clean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeScheme {
    Auto,
    LightOnly,
    DarkOnly,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg: Hsla,
    pub sidebar_bg: Hsla,
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub text: Hsla,
    pub heading: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub link: Hsla,
    pub syntax_marker: Hsla,
    pub border: Hsla,
    pub heading_rule: Hsla,
    pub code_bg: Hsla,
    pub inline_code_bg: Hsla,
    pub code_border: Hsla,
    pub code_ink: Hsla,
    pub quote_bar: Hsla,
    pub quote_text: Hsla,
    pub highlight_bg: Hsla,
    pub selection_bg: Hsla,
    pub caret: Hsla,
    pub th_bg: Hsla,
    pub is_dark: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct BuiltinTheme {
    pub id: &'static str,
    pub name: &'static str,
    pub scheme: ThemeScheme,
    pub body_font: &'static str,
    pub mono_font: &'static str,
    pub heading_style: HeadingStyle,
    pub light: ThemePalette,
    pub dark: ThemePalette,
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedTheme {
    pub id: &'static str,
    pub name: &'static str,
    pub body_font: &'static str,
    pub mono_font: &'static str,
    pub heading_style: HeadingStyle,
    pub palette: ThemePalette,
    pub is_dark: bool,
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn ca(hex_rgba: u32) -> Hsla {
    rgba(hex_rgba).into()
}

pub fn color_to_css_hex(color: Hsla) -> String {
    let r: Rgba = color.into();
    format!(
        "#{:02x}{:02x}{:02x}",
        (r.r * 255.0).round() as u8,
        (r.g * 255.0).round() as u8,
        (r.b * 255.0).round() as u8
    )
}

#[allow(dead_code)]
pub fn hsla_to_rgb_u8(color: Hsla) -> [u8; 3] {
    let r: Rgba = color.into();
    [
        (r.r * 255.0).round() as u8,
        (r.g * 255.0).round() as u8,
        (r.b * 255.0).round() as u8,
    ]
}

#[cfg(target_os = "macos")]
const SANS_FONT: &str = ".SystemUIFont";
#[cfg(target_os = "windows")]
const SANS_FONT: &str = "Segoe UI";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const SANS_FONT: &str = "sans-serif";

#[cfg(target_os = "macos")]
const SERIF_FONT: &str = "Georgia";
#[cfg(not(target_os = "macos"))]
const SERIF_FONT: &str = "serif";

#[cfg(target_os = "macos")]
const PALATINO_FONT: &str = "Palatino";
#[cfg(not(target_os = "macos"))]
const PALATINO_FONT: &str = "serif";

#[cfg(target_os = "macos")]
const MONO_FONT: &str = "Menlo";
#[cfg(target_os = "windows")]
const MONO_FONT: &str = "Consolas";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const MONO_FONT: &str = "monospace";

pub fn builtin_themes() -> Vec<BuiltinTheme> {
    vec![
        BuiltinTheme {
            id: "github",
            name: "GitHub",
            scheme: ThemeScheme::Auto,
            body_font: SANS_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Ruled,
            light: ThemePalette {
                bg: c(0xffffff),
                sidebar_bg: c(0xf7f8fa),
                surface: c(0xf5f6f8),
                surface_hover: c(0xecedf1),
                text: c(0x2c2c2e),
                heading: c(0x1a1a1c),
                muted: c(0x76787e),
                accent: c(0x4c8adf),
                link: c(0x3a7bd5),
                syntax_marker: c(0xa5a7ae),
                border: c(0xe8eaef),
                heading_rule: c(0xebedf2),
                code_bg: c(0xf8f9fb),
                inline_code_bg: ca(0x2c2c2e12),
                code_border: c(0xe6e8ee),
                code_ink: c(0x2c2c2e),
                quote_bar: c(0x4c8adf),
                quote_text: c(0x63656c),
                highlight_bg: ca(0xffd43b59),
                selection_bg: ca(0x4c8adf33),
                caret: c(0x4c8adf),
                th_bg: c(0xf6f7f9),
                is_dark: false,
            },
            dark: ThemePalette {
                bg: c(0x1e1e20),
                sidebar_bg: c(0x161618),
                surface: c(0x262629),
                surface_hover: c(0x2f2f34),
                text: c(0xdadade),
                heading: c(0xf2f2f5),
                muted: c(0x8e8e96),
                accent: c(0x6cb6ff),
                link: c(0x79befd),
                syntax_marker: c(0x63636b),
                border: c(0x2e2e33),
                heading_rule: c(0x2c2c31),
                code_bg: c(0x242428),
                inline_code_bg: ca(0xffffff14),
                code_border: c(0x323238),
                code_ink: c(0xe6e6ec),
                quote_bar: c(0x6cb6ff),
                quote_text: c(0x9a9aa2),
                highlight_bg: ca(0xeab30840),
                selection_bg: ca(0x6cb6ff3d),
                caret: c(0x6cb6ff),
                th_bg: c(0x242428),
                is_dark: true,
            },
        },
        BuiltinTheme {
            id: "night",
            name: "Night",
            scheme: ThemeScheme::DarkOnly,
            body_font: SANS_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Clean,
            light: ThemePalette {
                bg: c(0x25282c),
                sidebar_bg: c(0x1d2024),
                surface: c(0x2c3036),
                surface_hover: c(0x343940),
                text: c(0xc7cdd4),
                heading: c(0xebeff3),
                muted: c(0x868f99),
                accent: c(0x6cb6ff),
                link: c(0x82c4ff),
                syntax_marker: c(0x6b747e),
                border: c(0x343940),
                heading_rule: c(0x343940),
                code_bg: c(0x202327),
                inline_code_bg: ca(0xffffff14),
                code_border: c(0x343940),
                code_ink: c(0xdde3ea),
                quote_bar: c(0x5d6b7a),
                quote_text: c(0x9aa3ad),
                highlight_bg: ca(0xeab30840),
                selection_bg: ca(0x6cb6ff3f),
                caret: c(0x6cb6ff),
                th_bg: c(0x2a2e33),
                is_dark: true,
            },
            dark: ThemePalette {
                bg: c(0x25282c),
                sidebar_bg: c(0x1d2024),
                surface: c(0x2c3036),
                surface_hover: c(0x343940),
                text: c(0xc7cdd4),
                heading: c(0xebeff3),
                muted: c(0x868f99),
                accent: c(0x6cb6ff),
                link: c(0x82c4ff),
                syntax_marker: c(0x6b747e),
                border: c(0x343940),
                heading_rule: c(0x343940),
                code_bg: c(0x202327),
                inline_code_bg: ca(0xffffff14),
                code_border: c(0x343940),
                code_ink: c(0xdde3ea),
                quote_bar: c(0x5d6b7a),
                quote_text: c(0x9aa3ad),
                highlight_bg: ca(0xeab30840),
                selection_bg: ca(0x6cb6ff3f),
                caret: c(0x6cb6ff),
                th_bg: c(0x2a2e33),
                is_dark: true,
            },
        },
        BuiltinTheme {
            id: "gothic",
            name: "Gothic",
            scheme: ThemeScheme::Auto,
            body_font: SANS_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Uppercase,
            light: ThemePalette {
                bg: c(0xfcfcfc),
                sidebar_bg: c(0xf5f5f5),
                surface: c(0xf5f5f5),
                surface_hover: c(0xebebeb),
                text: c(0x111111),
                heading: c(0x111111),
                muted: c(0x777777),
                accent: c(0x990000),
                link: c(0x990000),
                syntax_marker: c(0x999999),
                border: c(0xdddddd),
                heading_rule: c(0xdddddd),
                code_bg: c(0xf7f7f7),
                inline_code_bg: ca(0x99000014),
                code_border: c(0xcccccc),
                code_ink: c(0x333333),
                quote_bar: c(0x808080),
                quote_text: c(0x6f6f6f),
                highlight_bg: ca(0xffdc7880),
                selection_bg: ca(0x99000024),
                caret: c(0x990000),
                th_bg: c(0xf4f4f4),
                is_dark: false,
            },
            dark: ThemePalette {
                bg: c(0x2c2c2c),
                sidebar_bg: c(0x242424),
                surface: c(0x353535),
                surface_hover: c(0x404040),
                text: c(0xe2e2e2),
                heading: c(0xf5f5f5),
                muted: c(0x999999),
                accent: c(0xe57373),
                link: c(0xffb3b3),
                syntax_marker: c(0x8a8a8a),
                border: c(0x4a4a4a),
                heading_rule: c(0x4a4a4a),
                code_bg: c(0x252525),
                inline_code_bg: ca(0xe5737324),
                code_border: c(0x4d4d4d),
                code_ink: c(0xe8e8e8),
                quote_bar: c(0x888888),
                quote_text: c(0xb5b5b5),
                highlight_bg: ca(0xe5737340),
                selection_bg: ca(0xe5737348),
                caret: c(0xe57373),
                th_bg: c(0x333333),
                is_dark: true,
            },
        },
        BuiltinTheme {
            id: "newsprint",
            name: "Newsprint",
            scheme: ThemeScheme::Auto,
            body_font: SERIF_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Editorial,
            light: ThemePalette {
                bg: c(0xf3f2ee),
                sidebar_bg: c(0xeae8e1),
                surface: c(0xe8e6df),
                surface_hover: c(0xdedbd2),
                text: c(0x1f0909),
                heading: c(0x1f0909),
                muted: c(0x656565),
                accent: c(0x065588),
                link: c(0x065588),
                syntax_marker: c(0x999999),
                border: c(0xc9c6bc),
                heading_rule: c(0xc9c6bc),
                code_bg: c(0xe4e2da),
                inline_code_bg: c(0xe0ded5),
                code_border: c(0xcbc8be),
                code_ink: c(0x2a1c1c),
                quote_bar: c(0xb0ada4),
                quote_text: c(0x554d48),
                highlight_bg: ca(0xf5c84c73),
                selection_bg: ca(0x202b3333),
                caret: c(0x1f0909),
                th_bg: c(0xe6e4dc),
                is_dark: false,
            },
            dark: ThemePalette {
                bg: c(0x22201d),
                sidebar_bg: c(0x1c1a17),
                surface: c(0x2c2926),
                surface_hover: c(0x35312d),
                text: c(0xdcd6cc),
                heading: c(0xebe5da),
                muted: c(0x9a948a),
                accent: c(0x7fb3dc),
                link: c(0x7fb3dc),
                syntax_marker: c(0x6e685f),
                border: c(0x4a453e),
                heading_rule: c(0x4a453e),
                code_bg: c(0x2c2925),
                inline_code_bg: c(0x35322e),
                code_border: c(0x4a453e),
                code_ink: c(0xe0d9ce),
                quote_bar: c(0x6e685f),
                quote_text: c(0xada69b),
                highlight_bg: ca(0xdaaf4448),
                selection_bg: ca(0xdcd6cc33),
                caret: c(0xdcd6cc),
                th_bg: c(0x2c2926),
                is_dark: true,
            },
        },
        BuiltinTheme {
            id: "pixyll",
            name: "Pixyll",
            scheme: ThemeScheme::Auto,
            body_font: SERIF_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Clean,
            light: ThemePalette {
                bg: c(0xffffff),
                sidebar_bg: c(0xf9f9fb),
                surface: c(0xf5f4f8),
                surface_hover: c(0xeae8f0),
                text: c(0x333333),
                heading: c(0x222222),
                muted: c(0x7a7a7a),
                accent: c(0x463f5c),
                link: c(0x463f5c),
                syntax_marker: c(0x9a95aa),
                border: c(0xdedce6),
                heading_rule: c(0xe5e3ec),
                code_bg: c(0xf7f6fa),
                inline_code_bg: c(0xf1eff6),
                code_border: c(0xe2dfec),
                code_ink: c(0x3d3652),
                quote_bar: c(0x463f5c),
                quote_text: c(0x555555),
                highlight_bg: ca(0xffe28280),
                selection_bg: ca(0x463f5c29),
                caret: c(0x463f5c),
                th_bg: c(0xf4f3f8),
                is_dark: false,
            },
            dark: ThemePalette {
                bg: c(0x1c1c1e),
                sidebar_bg: c(0x161618),
                surface: c(0x262628),
                surface_hover: c(0x2e2e31),
                text: c(0xd4d4d6),
                heading: c(0xededee),
                muted: c(0x8e8e93),
                accent: c(0xb4a9d6),
                link: c(0xb4a9d6),
                syntax_marker: c(0x6c6c70),
                border: c(0x3a3a3e),
                heading_rule: c(0x3a3a3e),
                code_bg: c(0x232326),
                inline_code_bg: c(0x2c2c30),
                code_border: c(0x3a3a3e),
                code_ink: c(0xdcd6ec),
                quote_bar: c(0xb4a9d6),
                quote_text: c(0xaeaeb2),
                highlight_bg: ca(0xb4a9d640),
                selection_bg: ca(0xb4a9d648),
                caret: c(0xb4a9d6),
                th_bg: c(0x262628),
                is_dark: true,
            },
        },
        BuiltinTheme {
            id: "whitey",
            name: "Whitey",
            scheme: ThemeScheme::LightOnly,
            body_font: PALATINO_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Centered,
            light: ThemePalette {
                bg: c(0xfefefe),
                sidebar_bg: c(0xf7f7f7),
                surface: c(0xf5f5f5),
                surface_hover: c(0xececec),
                text: c(0x333333),
                heading: c(0x222222),
                muted: c(0x888888),
                accent: c(0x2484c1),
                link: c(0x2484c1),
                syntax_marker: c(0xaaaaaa),
                border: c(0xdddddd),
                heading_rule: c(0x2f2f2f),
                code_bg: c(0xf9f9f9),
                inline_code_bg: c(0xf3f3f3),
                code_border: c(0xe2e2e2),
                code_ink: c(0x333333),
                quote_bar: c(0xcccccc),
                quote_text: c(0x666666),
                highlight_bg: ca(0xffe8828c),
                selection_bg: ca(0x2484c12e),
                caret: c(0x2484c1),
                th_bg: c(0xf6f6f6),
                is_dark: false,
            },
            dark: ThemePalette {
                bg: c(0xfefefe),
                sidebar_bg: c(0xf7f7f7),
                surface: c(0xf5f5f5),
                surface_hover: c(0xececec),
                text: c(0x333333),
                heading: c(0x222222),
                muted: c(0x888888),
                accent: c(0x2484c1),
                link: c(0x2484c1),
                syntax_marker: c(0xaaaaaa),
                border: c(0xdddddd),
                heading_rule: c(0x2f2f2f),
                code_bg: c(0xf9f9f9),
                inline_code_bg: c(0xf3f3f3),
                code_border: c(0xe2e2e2),
                code_ink: c(0x333333),
                quote_bar: c(0xcccccc),
                quote_text: c(0x666666),
                highlight_bg: ca(0xffe8828c),
                selection_bg: ca(0x2484c12e),
                caret: c(0x2484c1),
                th_bg: c(0xf6f6f6),
                is_dark: false,
            },
        },
        BuiltinTheme {
            id: "pastel",
            name: "Pastel",
            scheme: ThemeScheme::Auto,
            body_font: SANS_FONT,
            mono_font: MONO_FONT,
            heading_style: HeadingStyle::Clean,
            light: ThemePalette {
                bg: c(0xffffff),
                sidebar_bg: c(0xf8f4fa),
                surface: c(0xf8f4fa),
                surface_hover: c(0xefe7f4),
                text: c(0x414047),
                heading: c(0x34323b),
                muted: c(0x99919e),
                accent: c(0xac83b9),
                link: c(0x748dca),
                syntax_marker: c(0xb5a5bd),
                border: c(0xeee8ef),
                heading_rule: c(0xeee8ef),
                code_bg: c(0xfaf8fc),
                inline_code_bg: c(0xf6f0f8),
                code_border: c(0xeae0ef),
                code_ink: c(0x9364a3),
                quote_bar: c(0xd6bfe2),
                quote_text: c(0x8c7d94),
                highlight_bg: ca(0xe6c4f57a),
                selection_bg: ca(0xd9c8e580),
                caret: c(0x8e639e),
                th_bg: c(0xf8f4fa),
                is_dark: false,
            },
            dark: ThemePalette {
                bg: c(0x211e26),
                sidebar_bg: c(0x1b1820),
                surface: c(0x2a2630),
                surface_hover: c(0x332e3a),
                text: c(0xd8d2dd),
                heading: c(0xece6f0),
                muted: c(0x8f8696),
                accent: c(0xc29dd0),
                link: c(0x94a9dd),
                syntax_marker: c(0x6d6176),
                border: c(0x38323e),
                heading_rule: c(0x38323e),
                code_bg: c(0x27232c),
                inline_code_bg: c(0x342d3b),
                code_border: c(0x3c3544),
                code_ink: c(0xd2b0df),
                quote_bar: c(0x6e5a7c),
                quote_text: c(0xa59aad),
                highlight_bg: ca(0xc29dd040),
                selection_bg: ca(0x9a78b059),
                caret: c(0xc9a3d8),
                th_bg: c(0x2a2630),
                is_dark: true,
            },
        },
    ]
}

pub fn resolve_theme(appearance: &AppearanceSettings, system_dark: bool) -> ResolvedTheme {
    let themes = builtin_themes();
    let prefer_dark =
        appearance.mode == "dark" || (appearance.mode == "auto" && system_dark);

    let chosen_id = appearance.theme.as_str();

    let theme = themes
        .into_iter()
        .find(|t| t.id == chosen_id)
        .unwrap_or_else(|| builtin_themes().remove(0));

    let palette = match theme.scheme {
        ThemeScheme::DarkOnly => theme.dark,
        ThemeScheme::LightOnly => theme.light,
        ThemeScheme::Auto => {
            if prefer_dark {
                theme.dark
            } else {
                theme.light
            }
        }
    };

    ResolvedTheme {
        id: theme.id,
        name: theme.name,
        body_font: theme.body_font,
        mono_font: theme.mono_font,
        heading_style: theme.heading_style,
        palette,
        is_dark: palette.is_dark,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_all_seven_builtin_themes() {
        assert_eq!(builtin_themes().len(), 7);
        let mut a = AppearanceSettings::default();
        a.mode = "light".into();
        let light = resolve_theme(&a, true);
        assert!(!light.is_dark);
        a.mode = "dark".into();
        let dark = resolve_theme(&a, false);
        assert!(dark.is_dark);
    }

    #[test]
    fn github_theme_selectable_in_auto_mode_even_with_legacy_dark_theme() {
        let mut a = AppearanceSettings::default();
        a.mode = "auto".into();
        a.theme = "github".into();
        a.dark_theme = "night".into();

        let dark_auto = resolve_theme(&a, true);
        assert_eq!(dark_auto.id, "github");
        assert!(dark_auto.is_dark);

        let light_auto = resolve_theme(&a, false);
        assert_eq!(light_auto.id, "github");
        assert!(!light_auto.is_dark);
    }

    #[test]
    fn every_builtin_theme_resolves_to_itself_in_all_modes() {
        for mode in ["auto", "light", "dark"] {
            for system_dark in [false, true] {
                for t in builtin_themes() {
                    let mut a = AppearanceSettings::default();
                    a.mode = mode.into();
                    a.theme = t.id.into();
                    a.dark_theme = "night".into();
                    let resolved = resolve_theme(&a, system_dark);
                    assert_eq!(resolved.id, t.id);
                }
            }
        }
    }
}
