//! Shared layout types, spacing tiers and Naive UI-aligned responsive breakpoints.
use nsh_core::prelude::*;

/// Spacing tier matching FoxUI's existing `row()` (8pt) / `column()` (6pt) baseline
/// and Naive UI's `small` / `medium` / `large` scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SpaceSize {
    Small,
    #[default]
    Medium,
    Large,
    Px(f32),
    /// `(horizontal_gap, vertical_gap)` in points.
    Pair(f32, f32),
}

impl SpaceSize {
    /// Returns `(column_gap, row_gap)` in points.
    pub fn gaps(self) -> (Points, Points) {
        match self {
            Self::Small => (px(8.), px(6.)),
            Self::Medium => (px(12.), px(8.)),
            Self::Large => (px(16.), px(12.)),
            Self::Px(v) => {
                let v = v.max(0.);
                (px(v), px(v))
            }
            Self::Pair(x, y) => (px(x.max(0.)), px(y.max(0.))),
        }
    }
}

impl From<f32> for SpaceSize {
    fn from(value: f32) -> Self {
        Self::Px(value)
    }
}

impl From<(f32, f32)> for SpaceSize {
    fn from((x, y): (f32, f32)) -> Self {
        Self::Pair(x, y)
    }
}

/// Cross-axis alignment matching CSS `align-items` and Naive UI `NFlex`/`NSpace`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
    Stretch,
    Baseline,
}

impl Align {
    pub(crate) fn apply<T: Styled>(self, el: T) -> T {
        match self {
            Self::Start => el.items_start(),
            Self::Center => el.items_center(),
            Self::End => el.items_end(),
            Self::Stretch => el.items_stretch(),
            Self::Baseline => el.items_baseline(),
        }
    }
}

/// Main-axis distribution matching CSS `justify-content` and Naive UI `NFlex`/`NSpace`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl Justify {
    pub(crate) fn apply<T: Styled>(self, el: T) -> T {
        match self {
            Self::Start => el.justify_start(),
            Self::Center => el.justify_center(),
            Self::End => el.justify_end(),
            Self::SpaceBetween => el.justify_between(),
            Self::SpaceAround => el.justify_around(),
            Self::SpaceEvenly => el.justify_evenly(),
        }
    }
}

/// Breakpoints aligned with Naive UI defaults (`xs/s/m/l/xl/xxl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Breakpoint {
    #[default]
    Xs,
    S,
    M,
    L,
    Xl,
    Xxl,
}

impl Breakpoint {
    /// Minimum width in points for this breakpoint.
    pub const fn min_width(self) -> f32 {
        match self {
            Self::Xs => 0.,
            Self::S => 640.,
            Self::M => 1024.,
            Self::L => 1280.,
            Self::Xl => 1536.,
            Self::Xxl => 1920.,
        }
    }

    /// Resolve the active breakpoint for a measured width in points.
    pub fn for_width(width: f32) -> Self {
        if width >= Self::Xxl.min_width() {
            Self::Xxl
        } else if width >= Self::Xl.min_width() {
            Self::Xl
        } else if width >= Self::L.min_width() {
            Self::L
        } else if width >= Self::M.min_width() {
            Self::M
        } else if width >= Self::S.min_width() {
            Self::S
        } else {
            Self::Xs
        }
    }
}

/// Responsive value that cascades downward across Naive UI breakpoints down to `xs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Responsive<T: Copy> {
    xs: T,
    s: Option<T>,
    m: Option<T>,
    l: Option<T>,
    xl: Option<T>,
    xxl: Option<T>,
}

impl<T: Copy> Responsive<T> {
    /// Create a base value applying at `xs` and above unless overridden.
    pub const fn new(xs: T) -> Self {
        Self {
            xs,
            s: None,
            m: None,
            l: None,
            xl: None,
            xxl: None,
        }
    }

    /// Set the value from `s` (640pt) upward.
    pub const fn s(mut self, value: T) -> Self {
        self.s = Some(value);
        self
    }

    /// Set the value from `m` (1024pt) upward.
    pub const fn m(mut self, value: T) -> Self {
        self.m = Some(value);
        self
    }

    /// Set the value from `l` (1280pt) upward.
    pub const fn l(mut self, value: T) -> Self {
        self.l = Some(value);
        self
    }

    /// Set the value from `xl` (1536pt) upward.
    pub const fn xl(mut self, value: T) -> Self {
        self.xl = Some(value);
        self
    }

    /// Set the value from `xxl` (1920pt) upward.
    pub const fn xxl(mut self, value: T) -> Self {
        self.xxl = Some(value);
        self
    }

    /// Resolve the value at `width`, falling back to the nearest smaller breakpoint.
    pub fn resolve(self, width: f32) -> T {
        let bp = Breakpoint::for_width(width);
        let at_xxl = if bp >= Breakpoint::Xxl {
            self.xxl
        } else {
            None
        };
        let at_xl = if bp >= Breakpoint::Xl { self.xl } else { None };
        let at_l = if bp >= Breakpoint::L { self.l } else { None };
        let at_m = if bp >= Breakpoint::M { self.m } else { None };
        let at_s = if bp >= Breakpoint::S { self.s } else { None };
        at_xxl
            .or(at_xl)
            .or(at_l)
            .or(at_m)
            .or(at_s)
            .unwrap_or(self.xs)
    }

    /// Returns `true` if no breakpoint overrides are present.
    pub const fn is_static(&self) -> bool {
        self.s.is_none()
            && self.m.is_none()
            && self.l.is_none()
            && self.xl.is_none()
            && self.xxl.is_none()
    }

    pub(crate) const fn base(&self) -> T {
        self.xs
    }
}

impl<T: Copy> From<T> for Responsive<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl Responsive<u16> {
    /// Parse a Naive UI responsive specification such as `"1 s:2 m:3 l:4"`,
    /// `"24 m:12"`, or `"0 m:6"`. Supports `xs`, `s`/`sm`, `m`/`md`, `l`/`lg`,
    /// `xl`, and `xxl`/`2xl`. Invalid tokens are safely ignored.
    pub fn parse(spec: &str) -> Self {
        let mut xs: Option<u16> = None;
        let mut value = Self::new(1);
        for token in spec.split_whitespace() {
            if let Some((key, raw)) = token.split_once(':') {
                let Ok(n) = raw.parse::<u16>() else {
                    continue;
                };
                match key.to_ascii_lowercase().as_str() {
                    "xs" => {
                        xs = Some(n);
                        value.xs = n;
                    }
                    "s" | "sm" => value.s = Some(n),
                    "m" | "md" => value.m = Some(n),
                    "l" | "lg" => value.l = Some(n),
                    "xl" => value.xl = Some(n),
                    "xxl" | "2xl" => value.xxl = Some(n),
                    _ => {}
                }
            } else if let Ok(n) = token.parse::<u16>() {
                xs = Some(n);
                value.xs = n;
            }
        }
        if xs.is_none() {
            // Keep default 1 when no xs/bare token was provided.
            value.xs = 1;
        }
        value
    }
}

/// Width measurement mode for responsive grids (matches Naive UI `responsive`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResponsiveMode {
    /// Track the grid container's own rendered width (`responsive="self"`).
    #[default]
    SelfWidth,
    /// Track the window viewport width (`responsive="screen"`).
    Screen,
}

/// Collapse animation strategy for `LayoutSider` (matches Naive UI `collapse-mode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollapseMode {
    /// Shrinks the sider width directly so adjacent content expands smoothly.
    #[default]
    Width,
    /// Slides inner content off-edge while clipping inside the shrinking container.
    Transform,
}

/// Built-in collapse trigger style for `LayoutSider` (matches Naive UI `show-trigger`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SiderTrigger {
    #[default]
    None,
    Bar,
    Arrow,
}

/// Side on which a `LayoutSider` sits inside a `Layout`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SiderPlacement {
    #[default]
    Left,
    Right,
}

/// Scrollbar mode for `Layout`, `LayoutSider`, and `LayoutContent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollMode {
    None,
    /// Permanent 8pt panel scrollbar (`FixedTrack::Panel`).
    #[default]
    Fixed,
    /// Permanent 10pt page scrollbar (`FixedTrack::Page`).
    Page,
    /// Overlay adaptive floating scrollbar (`adaptive_scroll`).
    Adaptive,
}

/// Horizontal title alignment for `Divider` (matches Naive UI `title-placement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitlePlacement {
    Left,
    #[default]
    Center,
    Right,
}

/// Preset maximum widths for centered page `container(...)` wrappers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContainerSize {
    Sm,
    Md,
    #[default]
    Lg,
    Xl,
    Full,
}

impl ContainerSize {
    pub const fn max_width(self) -> Option<f32> {
        match self {
            Self::Sm => Some(720.),
            Self::Md => Some(960.),
            Self::Lg => Some(1200.),
            Self::Xl => Some(1440.),
            Self::Full => None,
        }
    }
}
