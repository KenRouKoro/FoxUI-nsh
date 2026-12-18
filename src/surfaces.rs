//! FoxUI Mist and Night share one adaptive theme. A mode change only selects
//! the other half of the existing palette, without reloading fonts or tokens.
use nsh_base::theme;
use nsh_core::{
    element::{AdaptiveColor, Tokens},
    prelude::*,
};

pub const TOKENS: &str = include_str!("../theme.json");
const BORDERLESS: &str = include_str!("../borderless.json");

/// Decoration is independent of the light/dark surface and never adds elevation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame {
    #[default]
    Outlined,
    Borderless,
}

impl Frame {
    pub fn tokens(self) -> Tokens {
        let base = nsh_base::tokens_of(Some(TOKENS)).expect("invalid FoxUI theme");
        match self {
            Self::Outlined => base,
            Self::Borderless => nsh_base::theme_overrides(BORDERLESS)
                .expect("invalid FoxUI borderless overrides")
                .over(&base),
        }
    }
}

pub fn install(night: bool) {
    install_with_frame(night, Frame::Outlined);
}

pub fn install_with_frame(night: bool, frame: Frame) {
    super::fonts::install();
    set_frame(frame);
    nsh_base::set_scrollbar_theme(Some(super::FixedTrack::Panel.theme()));
    appearance(night);
}

pub fn set_frame(frame: Frame) {
    set_tokens(frame.tokens());
}

/// Use these in reactive styles so mounted controls, including popups, follow the frame.
pub fn frame_width() -> Points {
    px(theme().number("frame-width").unwrap_or(2.))
}

pub fn borderless() -> bool {
    frame_width().0 == 0.
}

/// For surfaces hosting a fitted image, reserve the removed stroke as
/// padding so a frame change does not alter the image-to-screen transform.
pub fn frame_padding(inset: f32) -> Points {
    px(inset + 2. - frame_width().0)
}

pub fn hairline() -> Points {
    px(frame_width().0 * 0.5)
}

pub fn appearance(night: bool) {
    set_color_scheme(if night {
        Appearance::Dark
    } else {
        Appearance::Light
    });
}

pub fn role(name: &str) -> AdaptiveColor {
    let t = theme();
    t.color(name).unwrap_or(t.foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_theme_is_complete() {
        let (t, ignored) = nsh_base::Theme::from_json_lenient(TOKENS).unwrap();
        assert!(ignored.is_empty(), "unparsed theme entries: {ignored:?}");
        assert_eq!(t.radius.0, 0.);
        assert_eq!(t.font_sans.as_deref(), Some(crate::SANS));
        assert_eq!(t.font_mono.as_deref(), Some(crate::MONO));
        for name in [
            "ink",
            "line",
            "focus-flat",
            "inset",
            "subtle",
            "secondary",
            "tag",
            "tag-ink",
            "field",
            "strong",
            "checker",
            "sb-track",
            "sb-track-border",
            "sb-thumb",
            "sb-thumb-hover",
            "sb-thumb-active",
        ] {
            assert!(t.color(name).is_some(), "missing {name}");
        }
    }

    #[test]
    fn both_modes_share_paper_aliases_without_elevation_tokens() {
        let palette = nsh_base::tokens_of(Some(TOKENS)).unwrap();
        for (alias, role) in [
            ("header", "card"),
            ("popover", "card"),
            ("field", "subtle"),
            ("muted", "inset"),
            ("checker", "line-soft"),
        ] {
            assert_eq!(palette.color(alias), palette.color(role), "{alias}");
        }
        for key in ["shade", "shade-ctrl", "accent-shadow", "focus-offset"] {
            assert!(palette.color(key).is_none(), "unexpected {key}");
        }
    }

    #[test]
    fn borderless_is_a_partial_layer_over_both_surfaces() {
        let base = Frame::Outlined.tokens();
        let flat = Frame::Borderless.tokens();
        assert_eq!(base.number("frame-width"), Some(2.));
        assert_eq!(flat.number("frame-width"), Some(0.));
        for key in ["primary", "ink", "body", "ring", "secondary", "destructive"] {
            assert_eq!(base.color(key), flat.color(key), "{key}");
        }
        for (alias, role) in [
            ("header", "card"),
            ("muted", "inset"),
            ("focus-flat", "field"),
            ("control-end", "button"),
            ("field-hover", "button-hover"),
            ("nested", "subtle"),
            ("slider-thumb", "primary"),
            ("slider-hover", "hover"),
            ("slider-active", "pressed"),
        ] {
            assert_eq!(flat.color(alias), flat.color(role), "{alias}");
        }
        for key in ["sb-track", "sb-track-border", "resizer", "input"] {
            assert_eq!(flat.color(key), Some(AdaptiveColor::TRANSPARENT), "{key}");
        }
        for key in [
            "background",
            "card",
            "field",
            "button",
            "button-hover",
            "button-active",
            "plain-hover",
            "sb-thumb",
            "sb-thumb-hover",
            "divider",
        ] {
            let a = base.color(key).unwrap();
            let b = flat.color(key).unwrap();
            assert_ne!(a.light, b.light, "{key}");
            assert_ne!(a.dark, b.dark, "{key}");
        }
        assert_eq!(flat.font("font-sans"), base.font("font-sans"));
        assert_eq!(flat.font("font-mono"), base.font("font-mono"));
        assert_eq!(flat.number("radius"), Some(0.));
    }
}
