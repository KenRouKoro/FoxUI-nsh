//! Structural divider aligned with Naive UI `NDivider` (horizontal/vertical, dashed, titled).
use super::{shell::section_border_width, types::TitlePlacement};
use crate::{label, role, row, surface_motion, theme};
use nsh_core::{element::StyleRefinement, prelude::*};

/// Structural rule that follows FoxUI's active frame stroke (2pt outlined / 1pt borderless).
pub struct Divider {
    inner: View,
    vertical: bool,
    dashed: bool,
    title: Option<Reactive<SharedString>>,
    title_placement: TitlePlacement,
}

/// Create a horizontal solid divider.
pub fn divider() -> Divider {
    Divider {
        inner: view(),
        vertical: false,
        dashed: false,
        title: None,
        title_placement: TitlePlacement::Center,
    }
}

impl Divider {
    /// Switch to an inline vertical divider suitable for `space()` / `flex()` rows.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Render a dashed stroke instead of a solid rule.
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    /// Display a title label embedded inside a horizontal divider.
    pub fn title(mut self, title: impl IntoReactive<SharedString>) -> Self {
        self.title = Some(title.into_reactive());
        self
    }

    /// Align the embedded title (`Left`, `Center`, or `Right`).
    pub fn title_placement(mut self, placement: TitlePlacement) -> Self {
        self.title_placement = placement;
        self
    }
}

impl Styled for Divider {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for Divider {
    fn into_element(self) -> AnyElement {
        let dashed = self.dashed;
        let segment = move || {
            let line = surface_motion(view())
                .flex_shrink_0()
                .h(section_border_width)
                .border_t(section_border_width)
                .border_color(|| role("divider"));
            if dashed {
                line.border_dashed()
            } else {
                line.border_solid()
            }
        };

        if self.vertical {
            let rule = surface_motion(self.inner)
                .flex_shrink_0()
                .self_stretch()
                .min_h(px(14.))
                .mx(px(4.))
                .w(section_border_width)
                .border_l(section_border_width)
                .border_color(|| role("divider"));
            return if dashed {
                rule.border_dashed().into_element()
            } else {
                rule.border_solid().into_element()
            };
        }

        let Some(title) = self.title else {
            let rule = surface_motion(self.inner)
                .w_full()
                .flex_shrink_0()
                .h(section_border_width)
                .border_t(section_border_width)
                .border_color(|| role("divider"));
            return if dashed {
                rule.border_dashed().into_element()
            } else {
                rule.border_solid().into_element()
            };
        };

        let left = match self.title_placement {
            TitlePlacement::Left => segment().w(px(24.)),
            TitlePlacement::Center | TitlePlacement::Right => segment().flex_1().min_w(px(12.)),
        };
        let right = match self.title_placement {
            TitlePlacement::Right => segment().w(px(24.)),
            TitlePlacement::Left | TitlePlacement::Center => segment().flex_1().min_w(px(12.)),
        };

        row()
            .w_full()
            .min_w(px(0.))
            .gap(px(12.))
            .child(left)
            .child(
                label(title)
                    .flex_shrink_0()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(|| theme().muted_foreground)
                    .number_of_lines(1),
            )
            .child(right)
            .into_element()
    }
}
