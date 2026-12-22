//! Flexbox (`Flex`), spacing (`Space`), `spacer`, and centered page `container`.
use super::types::{Align, ContainerSize, Justify, SpaceSize};
use nsh_core::{element::StyleRefinement, prelude::*};

fn apply_flex(
    mut inner: View,
    vertical: bool,
    reverse: bool,
    wrap: bool,
    inline: bool,
    size: SpaceSize,
    align: Option<Align>,
    justify: Option<Justify>,
) -> View {
    let (gap_x, gap_y) = size.gaps();
    inner = inner.min_w(px(0.)).gap_x(gap_x).gap_y(gap_y);
    inner = match (vertical, reverse) {
        (false, false) => inner.flex_row(),
        (false, true) => inner.flex_row_reverse(),
        (true, false) => inner.flex_col(),
        (true, true) => inner.flex_col_reverse(),
    };
    if wrap {
        inner = inner.flex_wrap();
    }
    if inline {
        inner = inner.self_start();
    }
    if let Some(align) = align {
        inner = align.apply(inner);
    }
    if let Some(justify) = justify {
        inner = justify.apply(inner);
    }
    inner
}

/// Native flex container aligned with Naive UI `NFlex`.
/// Defaults to horizontal row, wrapping enabled, `SpaceSize::Medium` gap.
pub struct Flex {
    inner: View,
    vertical: bool,
    reverse: bool,
    wrap: bool,
    inline: bool,
    size: SpaceSize,
    align: Option<Align>,
    justify: Option<Justify>,
}

/// Create a horizontal wrapping flex container with `SpaceSize::Medium` spacing.
pub fn flex() -> Flex {
    Flex {
        inner: view(),
        vertical: false,
        reverse: false,
        wrap: true,
        inline: false,
        size: SpaceSize::Medium,
        align: None,
        justify: None,
    }
}

impl Flex {
    pub fn horizontal(mut self) -> Self {
        self.vertical = false;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn nowrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    pub fn size(mut self, size: impl Into<SpaceSize>) -> Self {
        self.size = size.into();
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = Some(justify);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.inner = self.inner.child(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        for child in children {
            self.inner = self.inner.child(child);
        }
        self
    }
}

impl Styled for Flex {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for Flex {
    fn into_element(self) -> AnyElement {
        apply_flex(
            self.inner,
            self.vertical,
            self.reverse,
            self.wrap,
            self.inline,
            self.size,
            self.align,
            self.justify,
        )
        .into_element()
    }
}

/// Native spacing helper aligned with Naive UI `NSpace`.
/// Defaults to horizontal row, wrapping enabled, `Align::Center`, `SpaceSize::Medium`.
pub struct Space {
    inner: View,
    vertical: bool,
    reverse: bool,
    wrap: bool,
    inline: bool,
    size: SpaceSize,
    align: Option<Align>,
    justify: Option<Justify>,
}

/// Create a horizontal wrapping control group aligned on the center cross-axis.
pub fn space() -> Space {
    Space {
        inner: view(),
        vertical: false,
        reverse: false,
        wrap: true,
        inline: false,
        size: SpaceSize::Medium,
        align: Some(Align::Center),
        justify: None,
    }
}

impl Space {
    pub fn horizontal(mut self) -> Self {
        self.vertical = false;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn nowrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    pub fn size(mut self, size: impl Into<SpaceSize>) -> Self {
        self.size = size.into();
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = Some(justify);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.inner = self.inner.child(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        for child in children {
            self.inner = self.inner.child(child);
        }
        self
    }
}

impl Styled for Space {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for Space {
    fn into_element(self) -> AnyElement {
        apply_flex(
            self.inner,
            self.vertical,
            self.reverse,
            self.wrap,
            self.inline,
            self.size,
            self.align,
            self.justify,
        )
        .into_element()
    }
}

/// Flexible empty spacer that absorbs remaining space along its parent's main axis.
pub fn spacer() -> View {
    view().flex_1().min_w(px(0.)).min_h(px(0.))
}

/// Centered max-width page container with consistent horizontal padding.
pub fn container(size: ContainerSize) -> View {
    let shell = view().w_full().min_w(px(0.)).self_center().px_4();
    match size.max_width() {
        Some(width) => shell.max_w(px(width)),
        None => shell,
    }
}
