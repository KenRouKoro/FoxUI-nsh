//! FoxUI square rails. NSH owns overflow, offset, thumb geometry and gestures.
use super::{PAPER, motion_ms};
use nsh_base::{
    ScrollbarLook, ScrollbarMode, ScrollbarMotion, ScrollbarTarget, ScrollbarTheme, scrollbar,
};
use nsh_core::{geometry::Axis, prelude::*};

/// Permanent tracks when content overflows. The panel look is the app default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedTrack {
    Page,
    Panel,
}

impl FixedTrack {
    fn look(self, axis: Axis) -> ScrollbarLook {
        let mut look = ScrollbarLook::default();
        let (edge, label) = match axis {
            Axis::Vertical => (
                "inset-y-0 right-0 border-l-(length:--frame-width)",
                "纵向滚动条",
            ),
            Axis::Horizontal => (
                "inset-x-0 bottom-0 border-t-(length:--frame-width)",
                "横向滚动条",
            ),
        };
        let size = match (axis, self) {
            (Axis::Vertical, Self::Page) => "w-[10px]",
            (Axis::Horizontal, Self::Page) => "h-[10px]",
            (Axis::Vertical, Self::Panel) => "w-[8px]",
            (Axis::Horizontal, Self::Panel) => "h-[8px]",
        };
        look.class = Some(
            format!(
                "absolute {edge} {size} bg-sb-track border-sb-track-border rounded-none shadow-none transition-colors duration-150"
            )
            .into(),
        );
        look.thumb_class = Some(
            "rounded-none shadow-none transition-colors duration-150 bg-sb-thumb hover:bg-sb-thumb-hover active:bg-sb-thumb-active"
                .into(),
        );
        look.accessibility_label = Some(match self {
            Self::Page => format!("页面{label}").into(),
            Self::Panel => label.into(),
        });
        look
    }

    /// Pass to `scroll().scrollbar(...)` or install as an application theme.
    pub fn theme(self) -> ScrollbarTheme {
        let mut theme = ScrollbarTheme::default();
        theme.mode = ScrollbarMode::Always;
        theme.min_thumb_length = px(28.);
        theme.vertical = Some(self.look(Axis::Vertical));
        theme.horizontal = Some(self.look(Axis::Horizontal));
        theme
    }
}

const FADE_MS: f64 = 220.;
const EXPAND_MS: f32 = 150.;
const IDLE_MS: f64 = 900.;

/// Overlay the viewport, without taking space from its content. Pass an
/// unsized `scroll()`; this sets its axis, indicator and element ref. Size
/// the returned container, not the viewport, on the scroll axis.
pub fn adaptive_scroll(viewport: Scroll, axis: Axis, label: &'static str) -> View {
    let target = element_ref();
    let hovered = signal(false);
    let focused = signal(false);
    target.on_focus_in(move || focused.set(true));
    target.on_focus_out(move || focused.set(false));
    let mut motion = ScrollbarMotion::default();
    motion.idle = IDLE_MS;
    motion.enter = FADE_MS;
    motion.exit = FADE_MS;
    let (viewport, min, thumb) = match axis {
        Axis::Vertical => (viewport, 28., "w-[7px] origin-right"),
        Axis::Horizontal => (viewport.horizontal(), 36., "h-[7px] origin-bottom"),
    };
    let (x1, y1, x2, y2) = PAPER;
    let thumb = format!(
        "self-end rounded-none shadow-none cursor-pointer bg-sb-thumb \
         group-hover:bg-sb-thumb-hover active:bg-sb-thumb-active {thumb}"
    );
    let label = super::control_text(label);
    let bar = scrollbar()
        .scroll(ScrollbarTarget::Ref(target))
        .axis(axis)
        .accessibility_label(move || Some(label.get()))
        // NSH keeps showing during a drag or a recent scroll, even outside
        // the viewport. Changing mode doesn't replace the scroll view.
        .mode(move || {
            if hovered.get() || focused.get() {
                ScrollbarMode::Always
            } else {
                ScrollbarMode::Scrolling
            }
        })
        .motion(motion)
        .min_thumb_length(px(min))
        .absolute()
        .rounded_none()
        .shadow_none()
        .map(|bar| match axis {
            Axis::Vertical => bar
                .top(px(2.))
                .bottom(px(2.))
                .right(px(2.))
                .w(px(9.))
                .pr(px(1.)),
            Axis::Horizontal => bar
                .left(px(2.))
                .right(px(2.))
                .bottom(px(2.))
                .h(px(9.))
                .pb(px(1.)),
        })
        .thumb_class(thumb)
        // The thumb holder (owned by NSH) follows the pointer without easing.
        .thumb_style(move |s| {
            // Width and height snap on the Windows renderer. Scale only the
            // visible thumb across the rail, keeping its outer edge fixed.
            let expand = move |s: nsh_core::element::StyleRefinement| match axis {
                Axis::Vertical => s.scale_none().scale_x(1.),
                Axis::Horizontal => s.scale_none().scale_y(1.),
            };
            let resting = match axis {
                Axis::Vertical => s.scale_x(4. / 7.),
                Axis::Horizontal => s.scale_y(4. / 7.),
            };
            resting
                .group_hover(expand)
                .group_active(expand)
                .transition()
                .duration(|| motion_ms(EXPAND_MS))
                .ease_bezier(x1, y1, x2, y2)
        });
    view()
        .min_w(px(0.))
        .min_h(px(0.))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(viewport.flex_1().scrollbar(false).element_ref(&target))
        .child(bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_rails_are_sized_and_anchored_on_both_axes() {
        for (variant, size) in [(FixedTrack::Page, 10), (FixedTrack::Panel, 8)] {
            let theme = variant.theme();
            assert_eq!(theme.mode, ScrollbarMode::Always);
            for (look, dimension, edge) in [
                (theme.vertical.unwrap(), "w", "right-0"),
                (theme.horizontal.unwrap(), "h", "bottom-0"),
            ] {
                let track = look.class.unwrap();
                assert!(track.contains(&format!("{dimension}-[{size}px]")));
                assert!(track.contains(edge));
                assert!(track.contains("(length:--frame-width)"));
                assert!(look.accessibility_label.is_some());
            }
        }
    }
}
