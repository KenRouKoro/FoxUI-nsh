//! Each palette contains both appearances. Switching light/dark does not
//! reload the tokens, and changing colors or frames does not reload fonts.
use nsh_base::theme;
use nsh_core::{
    element::{AdaptiveColor, Tokens},
    prelude::*,
};

pub const TOKENS: &str = include_str!("../theme.json");
const BORDERLESS: &str = include_str!("../borderless.json");
const KORO: &str = include_str!("../koro.json");
const KORO_BORDERLESS: &str = include_str!("../koro-borderless.json");

/// Color families shared by light and dark appearances and both frame styles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    #[default]
    Glacier,
    Koro,
}

impl Palette {
    /// Resolve the palette first so frame-specific aliases follow its colors.
    pub fn tokens(self, frame: Frame) -> Tokens {
        let layers: &[&str] = match (self, frame) {
            (Self::Glacier, Frame::Outlined) => &[],
            (Self::Glacier, Frame::Borderless) => &[BORDERLESS],
            (Self::Koro, Frame::Outlined) => &[KORO],
            (Self::Koro, Frame::Borderless) => &[KORO, BORDERLESS, KORO_BORDERLESS],
        };
        let mut tokens = nsh_base::tokens_of(Some(TOKENS)).expect("invalid FoxUI theme");
        for layer in layers {
            tokens = nsh_base::theme_overrides(layer)
                .expect("invalid FoxUI theme overrides")
                .over(&tokens);
        }
        tokens
    }
}

/// Decoration is independent of the light/dark surface and never adds elevation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame {
    #[default]
    Outlined,
    Borderless,
}

impl Frame {
    /// Tokens for this frame in the default palette.
    pub fn tokens(self) -> Tokens {
        Palette::default().tokens(self)
    }
}

// Token updates are queued by NSH. Keep both choices together per engine so
// consecutive setters in the same callback see each other's changes.
#[derive(Clone, Copy, Default)]
struct ThemeSettings {
    frame: Frame,
    palette: Palette,
}

fn apply(frame: Frame, palette: Palette) {
    global::<ThemeSettings>().set(ThemeSettings { frame, palette });
    set_tokens(palette.tokens(frame));
}

pub fn install(night: bool) {
    install_with_frame(night, Frame::Outlined);
}

pub fn install_with_frame(night: bool, frame: Frame) {
    install_with_palette(night, frame, Palette::default());
}

/// Install FoxUI once at the root with the application's initial preferences.
pub fn install_with_palette(night: bool, frame: Frame, palette: Palette) {
    super::fonts::install();
    apply(frame, palette);
    nsh_base::set_scrollbar_theme(Some(super::FixedTrack::Panel.theme()));
    appearance(night);
}

pub fn set_frame(frame: Frame) {
    apply(frame, global::<ThemeSettings>().get_untracked().palette);
}

/// Recolor mounted controls, preserving the current frame and appearance.
pub fn set_palette(palette: Palette) {
    apply(global::<ThemeSettings>().get_untracked().frame, palette);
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

    #[test]
    fn koro_recolors_both_frames_without_changing_geometry() {
        for frame in [Frame::Outlined, Frame::Borderless] {
            let original = frame.tokens();
            let koro = Palette::Koro.tokens(frame);
            assert_eq!(koro.number("frame-width"), original.number("frame-width"));
            assert_eq!(koro.number("radius"), Some(0.));
            assert_eq!(koro.font("font-sans"), original.font("font-sans"));
            assert_eq!(koro.font("font-mono"), original.font("font-mono"));
            assert_eq!(
                koro.color("primary"),
                Some(AdaptiveColor::rgb(0xe0843e, 0xf1944f))
            );
            assert_eq!(koro.color("header"), koro.color("card"));
            assert_eq!(koro.color("foreground"), koro.color("ink"));
            for key in [
                "background",
                "card",
                "button",
                "button-hover",
                "field",
                "sb-thumb",
            ] {
                let a = original.color(key).unwrap();
                let b = koro.color(key).unwrap();
                assert_ne!(a.light, b.light, "{key}");
                assert_ne!(a.dark, b.dark, "{key}");
            }
        }
    }

    #[test]
    fn koro_text_contrast_in_both_appearances() {
        for frame in [Frame::Outlined, Frame::Borderless] {
            let t = Palette::Koro.tokens(frame);
            let check = |ink: &str, surfaces: &[&str]| {
                let fg = t.color(ink).unwrap();
                for &surface in surfaces {
                    let bg = t.color(surface).unwrap();
                    assert!(
                        fg.light.contrast_ratio(bg.light) >= 4.5,
                        "light {ink} on {surface}"
                    );
                    assert!(
                        fg.dark.contrast_ratio(bg.dark) >= 4.5,
                        "dark {ink} on {surface}"
                    );
                }
            };
            check("primary-foreground", &["primary", "hover", "pressed"]);
            check(
                "secondary-foreground",
                &["secondary", "secondary-hover", "secondary-pressed"],
            );
            check(
                "ink",
                &[
                    "button",
                    "button-hover",
                    "button-active",
                    "field",
                    "popover",
                ],
            );
            check("body", &["segment", "accent", "press-tint"]);
            check("muted-foreground", &["card", "background", "field"]);
            check("tag-ink", &["tag"]);
        }
    }

    #[component]
    fn SwitchTheme() -> impl IntoElement {
        set_frame(Frame::Borderless);
        set_palette(Palette::Koro);
        crate::btn("描边", || set_frame(Frame::Outlined))
    }

    #[test]
    fn switching_frame_keeps_the_selected_palette() {
        use nsh_core::{
            ApproxTextEngine, Core, EventKind, EventPayload, MountItem, element::Root,
            geometry::size,
        };
        let mut core = Core::new(ApproxTextEngine, size(px(320.), px(240.)));
        core.mount_root(&Root::new::<SwitchTheme>(|| ()));
        let button = core
            .commit()
            .unwrap()
            .items
            .into_iter()
            .find_map(|item| match item {
                MountItem::Events { id, events } if events.contains(EventKind::Press) => Some(id),
                _ => None,
            })
            .unwrap();
        assert_eq!(**core.tokens(), Palette::Koro.tokens(Frame::Borderless));
        assert!(core.component_event(button, EventKind::Press, &EventPayload::None));
        core.commit();
        assert_eq!(**core.tokens(), Palette::Koro.tokens(Frame::Outlined));
    }
}
