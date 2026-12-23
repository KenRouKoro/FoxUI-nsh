//! Flexbox (`Flex`), spacing (`Space`), `spacer`, and centered page `container`.
use super::types::{Align, ContainerSize, Justify, SpaceSize};
use nsh_core::{element::StyleRefinement, prelude::*};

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
        let (gap_x, gap_y) = self.size.gaps();
        let mut inner = self.inner.min_w(px(0.)).gap_x(gap_x).gap_y(gap_y);
        inner = match (self.vertical, self.reverse) {
            (false, false) => inner.flex_row(),
            (false, true) => inner.flex_row_reverse(),
            (true, false) => inner.flex_col(),
            (true, true) => inner.flex_col_reverse(),
        };
        if self.wrap {
            inner = inner.flex_wrap();
        }
        if self.inline {
            inner = inner.self_start();
        }
        if let Some(align) = self.align {
            inner = align.apply(inner);
        }
        if let Some(justify) = self.justify {
            inner = justify.apply(inner);
        }
        inner.into_element()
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
        Flex {
            inner: self.inner,
            vertical: self.vertical,
            reverse: self.reverse,
            wrap: self.wrap,
            inline: self.inline,
            size: self.size,
            align: self.align,
            justify: self.justify,
        }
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
