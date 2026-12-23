//! Responsive CSS Grid (`Grid` and `GridItem`) aligned with Naive UI `NGrid` / `NGi`.
use super::types::{Responsive, ResponsiveMode};
use nsh_core::{element::StyleRefinement, geometry::Bounds, prelude::*};

enum GridEntry {
    Item(GridItem),
    Raw(AnyElement),
}

/// Grid container backed directly by NSH's Taffy CSS Grid engine.
/// Defaults to 24 columns, 0pt gaps, and `ResponsiveMode::SelfWidth`.
pub struct Grid {
    inner: View,
    cols: Responsive<u16>,
    x_gap: f32,
    y_gap: f32,
    responsive: ResponsiveMode,
    auto_fill_min: Option<f32>,
    dense: bool,
    entries: Vec<GridEntry>,
}

/// Create a 24-column responsive grid container (Naive UI default).
pub fn grid() -> Grid {
    Grid {
        inner: view(),
        cols: Responsive::new(24),
        x_gap: 0.,
        y_gap: 0.,
        responsive: ResponsiveMode::SelfWidth,
        auto_fill_min: None,
        dense: false,
        entries: Vec::new(),
    }
}

impl Grid {
    /// Set column count, accepting a fixed `u16` or a `Responsive<u16>`.
    pub fn cols(mut self, cols: impl Into<Responsive<u16>>) -> Self {
        self.cols = cols.into();
        self.auto_fill_min = None;
        self
    }

    /// Set column count using a Naive UI responsive string such as `"1 s:2 m:3 l:4"`.
    pub fn cols_spec(mut self, spec: &str) -> Self {
        self.cols = Responsive::parse(spec);
        self.auto_fill_min = None;
        self
    }

    /// Use `repeat(auto-fill, minmax(<min_col_width>px, 1fr))` responsive tracks.
    pub fn auto_fill(mut self, min_col_width: f32) -> Self {
        self.auto_fill_min = Some(min_col_width.max(1.));
        self
    }

    /// Set horizontal gap between columns in points.
    pub fn x_gap(mut self, gap: f32) -> Self {
        self.x_gap = gap.max(0.);
        self
    }

    /// Set vertical gap between rows in points.
    pub fn y_gap(mut self, gap: f32) -> Self {
        self.y_gap = gap.max(0.);
        self
    }

    /// Set equal horizontal and vertical gaps in points.
    pub fn gap(mut self, gap: f32) -> Self {
        let gap = gap.max(0.);
        self.x_gap = gap;
        self.y_gap = gap;
        self
    }

    /// Select whether responsive breakpoints observe container width or window width.
    pub fn responsive(mut self, mode: ResponsiveMode) -> Self {
        self.responsive = mode;
        self
    }

    /// Enable dense auto-flow packing to backfill gaps left by wide items.
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// Append a `GridItem` whose `span`, `offset`, and `suffix` bind to this grid.
    pub fn item(mut self, item: GridItem) -> Self {
        self.entries.push(GridEntry::Item(item));
        self
    }

    /// Append any raw element as a single-track grid child.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.entries.push(GridEntry::Raw(child.into_element()));
        self
    }

    fn is_dynamic(&self) -> bool {
        (self.auto_fill_min.is_none() && !self.cols.is_static())
            || self.entries.iter().any(|entry| match entry {
                GridEntry::Item(item) => !item.span.is_static() || !item.offset.is_static(),
                GridEntry::Raw(_) => false,
            })
    }
}

impl Styled for Grid {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for Grid {
    fn into_element(self) -> AnyElement {
        let dynamic = self.is_dynamic();
        let cols_spec = self.cols;
        let x_gap = self.x_gap;
        let y_gap = self.y_gap;
        let mode = self.responsive;

        let mut root = self
            .inner
            .grid()
            .min_w(px(0.))
            .gap_x(px(x_gap))
            .gap_y(px(y_gap));

        if self.dense {
            root = root.grid_flow_dense();
        }

        let measured = if dynamic && mode == ResponsiveMode::SelfWidth {
            let width = signal(window().width.0);
            root = root.on_layout(move |bounds: &Bounds<Points>| {
                let w = bounds.size.width.0;
                if w > 0. && (width.get_untracked() - w).abs() > 0.5 {
                    width.set(w);
                }
            });
            Some(width)
        } else {
            None
        };

        let width_of = move || match measured {
            Some(sig) => sig.get(),
            None => window().width.0,
        };

        let resolve_cols = move || cols_spec.resolve(width_of()).max(1);

        if let Some(min_w) = self.auto_fill_min {
            root = root.grid_template_columns(format!("repeat(auto-fill, minmax({min_w}px, 1fr))"));
        } else if cols_spec.is_static() {
            root = root.grid_cols(cols_spec.base().max(1));
        } else {
            root = root.grid_cols(resolve_cols);
        }

        let is_auto_fill = self.auto_fill_min.is_some();

        for entry in self.entries {
            let child = match entry {
                GridEntry::Raw(el) => el,
                GridEntry::Item(item) => {
                    item.materialize(is_auto_fill, x_gap, cols_spec, width_of, dynamic)
                }
            };
            root = root.child(child);
        }

        root.into_element()
    }
}

/// Grid cell aligned with Naive UI `NGi` (`NGridItem`).
pub struct GridItem {
    inner: View,
    span: Responsive<u16>,
    offset: Responsive<u16>,
    suffix: bool,
}

/// Create a grid item defaulting to `span = 1` and `offset = 0`.
pub fn grid_item() -> GridItem {
    GridItem {
        inner: view(),
        span: Responsive::new(1),
        offset: Responsive::new(0),
        suffix: false,
    }
}

impl GridItem {
    /// Column span (accepts fixed `u16` or `Responsive<u16>`; `0` hides the item).
    pub fn span(mut self, span: impl Into<Responsive<u16>>) -> Self {
        self.span = span.into();
        self
    }

    /// Column span parsed from a Naive UI responsive string such as `"0 m:6 l:8"`.
    pub fn span_spec(mut self, spec: &str) -> Self {
        self.span = Responsive::parse(spec);
        self
    }

    /// Leading column offset before this item.
    pub fn offset(mut self, offset: impl Into<Responsive<u16>>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Leading column offset parsed from a Naive UI responsive string.
    pub fn offset_spec(mut self, spec: &str) -> Self {
        self.offset = Responsive::parse(spec);
        self
    }

    /// Align this item to the trailing end of the current grid row.
    pub fn suffix(mut self) -> Self {
        self.suffix = true;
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

    fn materialize(
        self,
        is_auto_fill: bool,
        x_gap: f32,
        cols_spec: Responsive<u16>,
        width_of: impl Fn() -> f32 + Copy + 'static,
        grid_dynamic: bool,
    ) -> AnyElement {
        let span_spec = self.span;
        let offset_spec = self.offset;
        let content = self.inner.min_w(px(0.));

        let static_mode = !grid_dynamic && span_spec.is_static() && offset_spec.is_static();

        let span_at = move || {
            let w = width_of();
            let raw = span_spec.resolve(w);
            if is_auto_fill {
                raw
            } else {
                raw.min(cols_spec.resolve(w).max(1))
            }
        };

        let offset_at = move || {
            let w = width_of();
            let raw = offset_spec.resolve(w);
            if is_auto_fill {
                raw
            } else {
                let cols = cols_spec.resolve(w).max(1);
                raw.min(cols.saturating_sub(1))
            }
        };

        let total_at = move || {
            let w = width_of();
            let s = span_spec.resolve(w);
            let o = offset_spec.resolve(w);
            let sum = s.saturating_add(o).max(1);
            if is_auto_fill {
                sum
            } else {
                sum.min(cols_spec.resolve(w).max(1))
            }
        };

        let has_offset = !offset_spec.is_static() || offset_spec.base() > 0;

        if has_offset {
            let outer = if static_mode {
                let s = span_spec.base();
                let o = offset_spec.base();
                let cols = cols_spec.base().max(1);
                let eff_s = if is_auto_fill { s } else { s.min(cols) };
                let eff_o = if is_auto_fill {
                    o
                } else {
                    o.min(cols.saturating_sub(1))
                };
                let total = eff_s.saturating_add(eff_o).max(1);
                let total = if is_auto_fill { total } else { total.min(cols) };
                let base = view()
                    .grid()
                    .min_w(px(0.))
                    .gap_x(px(x_gap))
                    .grid_cols(total);
                if eff_s == 0 {
                    base.hidden().child(content)
                } else {
                    base.col_span(total).child(
                        content
                            .col_start((eff_o.saturating_add(1)) as i16)
                            .col_span(eff_s.max(1)),
                    )
                }
            } else {
                view()
                    .grid()
                    .min_w(px(0.))
                    .gap_x(px(x_gap))
                    .grid_cols(total_at)
                    .col_span(total_at)
                    .style_when(move || span_at() == 0, |s| s.hidden())
                    .child(
                        content
                            .col_start(move || (offset_at().saturating_add(1)) as i16)
                            .col_span(move || span_at().max(1)),
                    )
            };
            return outer.into_element();
        }

        if self.suffix {
            let item = if static_mode {
                let s = span_spec.base();
                let cols = cols_spec.base().max(1);
                let eff = if is_auto_fill { s } else { s.min(cols) };
                if eff == 0 {
                    content.hidden()
                } else {
                    content.col_start(-(eff as i16) - 1).col_end(-1_i16)
                }
            } else {
                content
                    .style_when(move || span_at() == 0, |s| s.hidden())
                    .col_start(move || -(span_at().max(1) as i16) - 1)
                    .col_end(-1_i16)
            };
            return item.into_element();
        }

        let item = if static_mode {
            let s = span_spec.base();
            let cols = cols_spec.base().max(1);
            let eff = if is_auto_fill { s } else { s.min(cols) };
            if eff == 0 {
                content.hidden()
            } else {
                content.col_span(eff.max(1))
            }
        } else {
            content
                .style_when(move || span_at() == 0, |s| s.hidden())
                .col_span(move || span_at().max(1))
        };
        item.into_element()
    }
}

impl Styled for GridItem {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl IntoElement for GridItem {
    fn into_element(self) -> AnyElement {
        let content = self.inner.min_w(px(0.));
        if self.span.base() == 0 {
            content.hidden().into_element()
        } else {
            content.into_element()
        }
    }
}
