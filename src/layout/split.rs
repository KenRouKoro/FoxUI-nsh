//! Resizable split panes wrapping `nsh_base::resizable` with FoxUI square styling.
use nsh_base::{
    ResizablePanelElement, ResizablePanelGroupElement, h_resizable, resizable_panel, v_resizable,
};
use nsh_core::{geometry::Axis, prelude::*};

const HANDLE_CLASS: &str = "rounded-none shadow-none bg-resizer group-hover:bg-primary group-active:bg-primary transition-colors duration-150";
const HANDLE_THUMB_CLASS: &str = "w-[3px] h-6 rounded-none bg-line-mid opacity-45 group-hover:opacity-100 group-hover:bg-primary group-active:opacity-100 group-active:bg-primary transition";

/// Create a resizable split container along `axis` with FoxUI right-angle handles.
pub fn split(axis: Axis) -> ResizablePanelGroupElement {
    let group = match axis {
        Axis::Horizontal => h_resizable(),
        Axis::Vertical => v_resizable(),
    };
    let label = crate::control_text("调整分栏大小");
    group
        .min_w(px(0.))
        .min_h(px(0.))
        .handle_class(HANDLE_CLASS)
        .handle_thumb_class(HANDLE_THUMB_CLASS)
        .handle_accessibility_label(move || Some(label.get()))
}

/// Create a horizontal (left / right) resizable split container.
pub fn h_split() -> ResizablePanelGroupElement {
    split(Axis::Horizontal)
}

/// Create a vertical (top / bottom) resizable split container.
pub fn v_split() -> ResizablePanelGroupElement {
    split(Axis::Vertical)
}

/// Create a single resizable pane inside a `split` / `h_split` / `v_split` group.
pub fn split_pane() -> ResizablePanelElement {
    resizable_panel().min_w(px(0.)).min_h(px(0.))
}

/// Convenience two-pane split with an initial size for the leading pane.
pub fn split_two(
    axis: Axis,
    first_size: Points,
    first: impl IntoElement,
    second: impl IntoElement,
) -> ResizablePanelGroupElement {
    split(axis)
        .child(split_pane().size(first_size).child(first))
        .child(split_pane().child(second))
}
