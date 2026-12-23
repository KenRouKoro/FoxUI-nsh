//! Structural application shell aligned with Naive UI `NLayout`, `NLayoutHeader`,
//! `NLayoutSider`, `NLayoutContent`, and `NLayoutFooter`.
use super::types::{CollapseMode, ScrollMode, SiderPlacement, SiderTrigger};
use crate::{
    FixedTrack, Icon, adaptive_scroll, borderless, control_motion, frame_width, icon, role,
    surface_motion, theme,
};
use nsh_base::button;
use nsh_core::{element::StyleRefinement, geometry::Axis, prelude::*};

pub(crate) fn section_border_width() -> Points {
    if borderless() { px(1.) } else { frame_width() }
}

pub(crate) fn section_border_color() -> AdaptiveColor {
    role(if borderless() { "divider" } else { "line-mid" })
}

fn wrap_scroll(content: View, mode: ScrollMode, label: &'static str) -> View {
    match mode {
        ScrollMode::None => content,
        ScrollMode::Fixed => view()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .child(scroll().flex_1().min_w(px(0.)).min_h(px(0.)).child(content)),
        ScrollMode::Page => view().flex_1().min_w(px(0.)).min_h(px(0.)).child(
            scroll()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .scrollbar(FixedTrack::Page.theme())
                .child(content),
        ),
        ScrollMode::Adaptive => {
            adaptive_scroll(scroll().child(content), Axis::Vertical, label).flex_1()
        }
    }
}

/// Root or nested layout container (aligned with Naive UI `NLayout`).
/// Call `.has_sider()` when placing a `layout_sider()` directly inside.
pub struct Layout {
    inner: View,
    has_sider: bool,
    embedded: bool,
    scroll: ScrollMode,
}

/// Create a vertical layout shell container.
pub fn layout() -> Layout {
    Layout {
        inner: view(),
        has_sider: false,
        embedded: false,
        scroll: ScrollMode::None,
    }
}

impl Layout {
    /// Lay direct children out horizontally so a `layout_sider()` sits beside content.
    pub fn has_sider(mut self) -> Self {
        self.has_sider = true;
        self
    }

    /// Conditionally enable horizontal sider layout.
    pub fn has_sider_if(mut self, has_sider: bool) -> Self {
        self.has_sider = has_sider;
        self
    }

    /// Use the darker inset surface role for nested or embedded layouts.
    pub fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }

    /// Configure scrolling for single-axis (non-sider) layouts.
    pub fn scroll(mut self, mode: ScrollMode) -> Self {
        self.scroll = mode;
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

impl Styled for Layout {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for Layout {
    fn into_element(self) -> AnyElement {
        let embedded = self.embedded;
        let base = if !self.has_sider && self.scroll != ScrollMode::None {
            wrap_scroll(
                self.inner.min_w(px(0.)).flex_col(),
                self.scroll,
                "布局滚动条",
            )
        } else {
            self.inner
                .map(|v| {
                    if self.has_sider {
                        v.flex_row()
                    } else {
                        v.flex_col()
                    }
                })
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
        };
        surface_motion(base)
            .bg(move || role(if embedded { "inset" } else { "card" }))
            .into_element()
    }
}

/// Top structural bar (aligned with Naive UI `NLayoutHeader`).
pub struct LayoutHeader {
    inner: View,
    bordered: bool,
    inverted: bool,
}

/// Create a 52pt horizontal layout header bar.
pub fn layout_header() -> LayoutHeader {
    LayoutHeader {
        inner: view(),
        bordered: false,
        inverted: false,
    }
}

impl LayoutHeader {
    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    pub fn inverted(mut self) -> Self {
        self.inverted = true;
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

impl Styled for LayoutHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for LayoutHeader {
    fn into_element(self) -> AnyElement {
        let inverted = self.inverted;
        let mut el = surface_motion(self.inner)
            .flex_row()
            .items_center()
            .gap(px(12.))
            .flex_shrink_0()
            .min_w(px(0.))
            .h(px(52.))
            .px_4()
            .bg(move || {
                if inverted {
                    theme().primary
                } else {
                    theme().card
                }
            })
            .text_color(move || {
                if inverted {
                    theme().primary_foreground
                } else {
                    role("ink")
                }
            });
        if self.bordered {
            el = el
                .border_b(section_border_width)
                .border_color(section_border_color);
        }
        el.into_element()
    }
}

/// Bottom structural bar (aligned with Naive UI `NLayoutFooter`).
pub struct LayoutFooter {
    inner: View,
    bordered: bool,
    inverted: bool,
}

/// Create a 44pt horizontal layout footer bar.
pub fn layout_footer() -> LayoutFooter {
    LayoutFooter {
        inner: view(),
        bordered: false,
        inverted: false,
    }
}

impl LayoutFooter {
    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    pub fn inverted(mut self) -> Self {
        self.inverted = true;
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

impl Styled for LayoutFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for LayoutFooter {
    fn into_element(self) -> AnyElement {
        let inverted = self.inverted;
        let mut el = surface_motion(self.inner)
            .flex_row()
            .items_center()
            .gap(px(12.))
            .flex_shrink_0()
            .min_w(px(0.))
            .h(px(44.))
            .px_4()
            .bg(move || {
                if inverted {
                    theme().primary
                } else {
                    theme().card
                }
            })
            .text_color(move || {
                if inverted {
                    theme().primary_foreground
                } else {
                    theme().muted_foreground
                }
            });
        if self.bordered {
            el = el
                .border_t(section_border_width)
                .border_color(section_border_color);
        }
        el.into_element()
    }
}

/// Collapsible sidebar panel (aligned with Naive UI `NLayoutSider`).
/// Supports both controlled (`.collapsed(getter)`) and uncontrolled (`.default_collapsed(...)`) modes.
pub struct LayoutSider {
    inner: View,
    width: Reactive<f32>,
    collapsed_width: f32,
    collapse_mode: CollapseMode,
    placement: SiderPlacement,
    bordered: bool,
    inverted: bool,
    show_collapsed_content: bool,
    trigger: SiderTrigger,
    scroll: ScrollMode,
    default_collapsed: bool,
    collapsed: Option<Box<dyn Fn() -> bool + 'static>>,
    on_collapse: Option<Box<dyn Fn(bool) + 'static>>,
    content_transform: Option<Box<dyn Fn(View) -> View + 'static>>,
}

/// Create a collapsible sidebar defaulting to 272pt expanded / 48pt collapsed (Naive UI defaults).
pub fn layout_sider() -> LayoutSider {
    LayoutSider {
        inner: view(),
        width: Reactive::Static(272.),
        collapsed_width: 48.,
        collapse_mode: CollapseMode::Width,
        placement: SiderPlacement::Left,
        bordered: false,
        inverted: false,
        show_collapsed_content: true,
        trigger: SiderTrigger::None,
        scroll: ScrollMode::Fixed,
        default_collapsed: false,
        collapsed: None,
        on_collapse: None,
        content_transform: None,
    }
}

impl LayoutSider {
    pub fn width(mut self, width: impl IntoReactive<f32>) -> Self {
        self.width = width.into_reactive();
        self
    }

    pub fn collapsed_width(mut self, width: f32) -> Self {
        self.collapsed_width = width.max(0.);
        self
    }

    pub fn collapse_mode(mut self, mode: CollapseMode) -> Self {
        self.collapse_mode = mode;
        self
    }

    pub fn placement(mut self, placement: SiderPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    pub fn inverted(mut self) -> Self {
        self.inverted = true;
        self
    }

    pub fn show_collapsed_content(mut self, show: bool) -> Self {
        self.show_collapsed_content = show;
        self
    }

    pub fn trigger(mut self, trigger: SiderTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn scroll(mut self, mode: ScrollMode) -> Self {
        self.scroll = mode;
        self
    }

    pub fn default_collapsed(mut self, collapsed: bool) -> Self {
        self.default_collapsed = collapsed;
        self
    }

    /// Bind a controlled collapsed state.
    pub fn collapsed(mut self, get: impl Fn() -> bool + 'static) -> Self {
        self.collapsed = Some(Box::new(get));
        self
    }

    /// Callback invoked when the built-in trigger toggles collapsed state.
    pub fn on_collapse(mut self, cb: impl Fn(bool) + 'static) -> Self {
        self.on_collapse = Some(Box::new(cb));
        self
    }

    /// Customize the inner scrollable content container.
    pub fn content_style(mut self, f: impl Fn(View) -> View + 'static) -> Self {
        self.content_transform = Some(Box::new(f));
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

impl Styled for LayoutSider {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for LayoutSider {
    fn into_element(self) -> AnyElement {
        let local_state = signal(self.default_collapsed);
        let controlled = self.collapsed.map(std::rc::Rc::new);
        let on_collapse = self.on_collapse.map(std::rc::Rc::new);

        let is_collapsed = {
            let controlled = controlled.clone();
            move || match &controlled {
                Some(get) => get(),
                None => local_state.get(),
            }
        };

        let toggle_action = {
            let controlled = controlled.clone();
            let on_collapse = on_collapse.clone();
            move || {
                let next = match &controlled {
                    Some(get) => !get(),
                    None => {
                        let next = !local_state.get_untracked();
                        local_state.set(next);
                        next
                    }
                };
                if let Some(cb) = &on_collapse {
                    cb(next);
                }
            }
        };

        let width = move || self.width.get().max(0.);
        let collapsed_width = self.collapsed_width;
        let placement = self.placement;
        let inverted = self.inverted;
        let show_collapsed = self.show_collapsed_content;
        let collapse_mode = self.collapse_mode;

        let mut content = self.inner.min_w(px(0.));
        if let Some(transform) = self.content_transform {
            content = transform(content);
        }
        let body = wrap_scroll(content, self.scroll, "侧栏滚动条");

        let body_wrap = {
            let is_collapsed = is_collapsed.clone();
            let mut wrap = surface_motion(view()).flex_1().min_h(px(0.)).min_w(px(0.));
            if collapse_mode == CollapseMode::Transform {
                let is_collapsed_tx = is_collapsed.clone();
                let inner_width = width.clone();
                let shift_width = width.clone();
                wrap = wrap.w(move || px(inner_width())).translate_x(move || {
                    if !is_collapsed_tx() {
                        px(0.)
                    } else {
                        let shift = (shift_width() - collapsed_width).max(0.);
                        match placement {
                            SiderPlacement::Left => px(-shift),
                            SiderPlacement::Right => px(shift),
                        }
                    }
                });
            }
            if !show_collapsed {
                let is_collapsed_op = is_collapsed.clone();
                let is_collapsed_pe = is_collapsed.clone();
                wrap = wrap
                    .opacity(move || if is_collapsed_op() { 0_f32 } else { 1. })
                    .pointer_events(move || {
                        if is_collapsed_pe() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    });
            }
            wrap.child(body)
        };

        let is_collapsed_w = is_collapsed.clone();
        let mut outer = surface_motion(view())
            .flex_shrink_0()
            .min_h(px(0.))
            .overflow_hidden()
            .w(move || {
                px(if is_collapsed_w() {
                    collapsed_width
                } else {
                    width()
                })
            })
            .bg(move || {
                if inverted {
                    theme().primary
                } else if borderless() {
                    role("subtle")
                } else {
                    theme().card
                }
            })
            .text_color(move || {
                if inverted {
                    theme().primary_foreground
                } else {
                    role("body")
                }
            })
            .child(body_wrap);

        if self.bordered {
            outer = match placement {
                SiderPlacement::Left => outer
                    .border_r(section_border_width)
                    .border_color(section_border_color),
                SiderPlacement::Right => outer
                    .border_l(section_border_width)
                    .border_color(section_border_color),
            };
        }

        if self.trigger != SiderTrigger::None {
            let label_fn = {
                let is_collapsed = is_collapsed.clone();
                let expand = crate::control_text("展开侧栏");
                let collapse = crate::control_text("收起侧栏");
                move || {
                    Some(if is_collapsed() {
                        expand.get()
                    } else {
                        collapse.get()
                    })
                }
            };
            let btn = match self.trigger {
                SiderTrigger::Bar => control_motion(button())
                    .on_press(toggle_action)
                    .accessibility_label(label_fn)
                    .absolute()
                    .top(relative(0.5))
                    .translate_y(px(-18.))
                    .w(px(6.))
                    .h(px(36.))
                    .rounded_none()
                    .shadow_none()
                    .bg(|| role("line-mid"))
                    .hover(|s| s.bg(|| theme().primary))
                    .active(|s| s.bg(|| role("pressed")))
                    .focus_visible(|s| {
                        s.outline(px(2.))
                            .outline_offset(px(2.))
                            .outline_color(|| theme().ring)
                    })
                    .map(|b| match placement {
                        SiderPlacement::Left => b.right(px(0.)),
                        SiderPlacement::Right => b.left(px(0.)),
                    }),
                SiderTrigger::Arrow => {
                    let glyph = match placement {
                        SiderPlacement::Left => Icon::ChevronBack,
                        SiderPlacement::Right => Icon::ChevronForward,
                    };
                    control_motion(button())
                        .on_press(toggle_action)
                        .accessibility_label(label_fn)
                        .absolute()
                        .bottom(px(12.))
                        .size(px(24.))
                        .items_center()
                        .justify_center()
                        .rounded_none()
                        .shadow_none()
                        .border(frame_width)
                        .border_color(|| role("line-mid"))
                        .bg(|| role("button"))
                        .text_color(|| role("ink"))
                        .hover(|s| s.bg(|| role("button-hover")).border_color(|| role("line")))
                        .active(|s| s.bg(|| role("button-active")))
                        .focus_visible(|s| {
                            s.outline(px(2.))
                                .outline_offset(px(2.))
                                .outline_color(|| theme().ring)
                        })
                        .map(|b| match placement {
                            SiderPlacement::Left => b.right(px(8.)),
                            SiderPlacement::Right => b.left(px(8.)),
                        })
                        .child(
                            surface_motion(view())
                                .size(px(14.))
                                .pointer_events(PointerEvents::None)
                                .rotate(move || deg(if is_collapsed() { 180. } else { 0. }))
                                .child(icon(glyph, 14.)),
                        )
                }
                SiderTrigger::None => unreachable!(),
            };
            outer = outer.child(btn);
        }

        outer.into_element()
    }
}

/// Primary scrollable content region (aligned with Naive UI `NLayoutContent`).
/// Padding is placed inside the scroll viewport so scrollbars always anchor to the edge.
pub struct LayoutContent {
    inner: View,
    embedded: bool,
    padded: bool,
    padding: f32,
    scroll: ScrollMode,
    content_transform: Option<Box<dyn Fn(View) -> View + 'static>>,
}

/// Create a flexible content region with 16pt inner padding and panel scrollbar.
pub fn layout_content() -> LayoutContent {
    LayoutContent {
        inner: view(),
        embedded: false,
        padded: true,
        padding: 16.,
        scroll: ScrollMode::Fixed,
        content_transform: None,
    }
}

impl LayoutContent {
    pub fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }

    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padded = true;
        self.padding = padding.max(0.);
        self
    }

    pub fn scroll(mut self, mode: ScrollMode) -> Self {
        self.scroll = mode;
        self
    }

    /// Customize the inner content wrapper inside the scroll viewport.
    pub fn content_style(mut self, f: impl Fn(View) -> View + 'static) -> Self {
        self.content_transform = Some(Box::new(f));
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

impl Styled for LayoutContent {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for LayoutContent {
    fn into_element(self) -> AnyElement {
        let embedded = self.embedded;
        let mut content = view().min_w(px(0.)).flex_1();
        if self.padded {
            content = content.p(px(self.padding));
        }
        if let Some(transform) = self.content_transform {
            content = transform(content);
        }
        let body = if self.scroll == ScrollMode::None {
            let mut host = self.inner.flex_1().min_w(px(0.)).min_h(px(0.));
            if self.padded {
                host = host.p(px(self.padding));
            }
            host
        } else {
            let inner = self.inner.min_w(px(0.));
            wrap_scroll(content.child(inner), self.scroll, "内容滚动条")
        };

        surface_motion(body)
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .bg(move || role(if embedded { "inset" } else { "card" }))
            .into_element()
    }
}
