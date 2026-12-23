//! A shared, pointer-anchored edit menu. The listener must be on the input
//! itself: a parent listener loses to the platform's own field menu.
use super::{MONO, label, role, row, theme};
use nsh_core::{desktop::MenuRole, element::desktop::perform_menu_role, prelude::*};

#[derive(Clone, Copy)]
struct Target {
    field: ElementRef,
    range: Selection,
    at: Point<Points>,
    masked: bool,
    keyed: bool,
}
#[derive(Clone, Copy)]
struct Host(Signal<Option<Target>>);

pub(super) fn bind(input: Input, masked: impl Fn() -> bool + 'static) -> Input {
    let Some(host) = use_context::<Host>() else {
        return input;
    };
    let field = element_ref();
    let range = stored(Selection::default());
    cleanup(move || {
        if host.0.try_get().flatten().is_some_and(|t| t.field == field) {
            host.0.set(None);
        }
    });
    input
        .element_ref(&field)
        .on_selection_change(move |s: &Selection| {
            range.replace(*s);
            // A keyboard edit while the menu is up invalidates its selection.
            if host
                .0
                .get_untracked()
                .is_some_and(|t| t.field == field && t.range != *s)
            {
                host.0.set(None);
            }
        })
        .on_context_menu(move |event: &ContextMenuEvent| {
            field.focus();
            host.0.set(Some(Target {
                field,
                range: range.get(),
                at: event.page_position,
                masked: masked(),
                keyed: event.pointer_type.is_none(),
            }));
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edit {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
}
use Edit::*;
const ITEMS: [(Edit, &str, &str); 7] = [
    (Undo, "撤销", "Ctrl+Z"),
    (Redo, "重做", "Ctrl+Y"),
    (Cut, "剪切", "Ctrl+X"),
    (Copy, "复制", "Ctrl+C"),
    (Paste, "粘贴", "Ctrl+V"),
    (Delete, "删除", "Del"),
    (SelectAll, "全选", "Ctrl+A"),
];
impl Edit {
    fn enabled(self, selected: bool, masked: bool) -> bool {
        match self {
            Cut | Copy => selected && !masked,
            Delete => selected,
            _ => true,
        }
    }
    fn run(self, target: Target) {
        let field = target.field;
        if field.node().is_none() {
            return;
        }
        field.focus();
        field.set_selection(target.range.start, target.range.end);
        // The platform keeps the undo stack, IME state and paste handlers
        // (including file/image paste). Never copy a field value ourselves.
        match self {
            Delete => field.insert_text(""),
            SelectAll => perform_menu_role(MenuRole::SelectAll),
            Undo => perform_menu_role(MenuRole::Undo),
            Redo => perform_menu_role(MenuRole::Redo),
            Cut => perform_menu_role(MenuRole::Cut),
            Copy => perform_menu_role(MenuRole::Copy),
            Paste => perform_menu_role(MenuRole::Paste),
        }
    }
}

/// Create once before constructing fields; mount as a child of the window.
pub fn edit_menu_host() -> impl IntoElement {
    let host = Host(signal_with(None, SignalEquals::Never));
    provide_context(host);
    dynamic(move || host.0.get().map(move |target| popup(host, target)))
}

fn popup(host: Host, target: Target) -> impl IntoElement {
    let enabled = move |i: usize| {
        ITEMS[i]
            .0
            .enabled(target.range.start != target.range.end, target.masked)
    };
    let active = signal(target.keyed.then_some(0usize));
    let choose = move |i: usize| {
        if enabled(i) {
            host.0.set(None);
            ITEMS[i].0.run(target);
        }
    };
    // Keep focus and selection in the editor. These bindings last exactly
    // as long as the overlay, and skip disabled commands.
    for key in ["up", "down", "enter", "tab", "shift+tab"] {
        on_key_with(
            key,
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                ..Default::default()
            },
            move |_| {
                if key == "enter" {
                    if let Some(i) = active.get_untracked() {
                        choose(i);
                    }
                    return;
                }
                let count = ITEMS.len();
                let back = matches!(key, "up" | "shift+tab");
                let mut i = active
                    .get_untracked()
                    .unwrap_or(if back { 0 } else { count - 1 });
                loop {
                    i = (i + if back { count - 1 } else { 1 }) % count;
                    if enabled(i) {
                        active.set(Some(i));
                        break;
                    }
                }
            },
        );
    }
    let mut menu = super::enter(overlay(), 120., -4.)
        .anchor_point(move || target.at)
        .margin(px(6.))
        .test_id("field-edit-menu")
        .role(AccessibilityRole::Menu)
        .w(px(184.))
        .p_1()
        .rounded_none()
        .shadow_none()
        .border(super::frame_width)
        .border_color(|| role("line"))
        .bg(|| theme().popover)
        .on_press_outside(move |_: &Point<Points>| host.0.set(None))
        .on_cancel(move || {
            host.0.set(None);
            target.field.focus();
        });
    for (i, (op, name, shortcut)) in ITEMS.into_iter().enumerate() {
        if matches!(op, Cut | SelectAll) {
            menu = menu.child(view().h(px(1.)).my_1().bg(|| role("divider")));
        }
        let highlighted = move || active.get() == Some(i);
        let name = super::control_text(name);
        menu = menu.child(
            super::control_motion(row())
                .role(AccessibilityRole::Menuitem)
                .label(name.clone())
                .focusable(false)
                .disabled(!enabled(i))
                .h(px(30.))
                .px_2()
                .justify_between()
                .bg(move || {
                    if highlighted() {
                        theme().primary
                    } else {
                        theme().popover
                    }
                })
                .text_color(move || {
                    if !enabled(i) {
                        theme().muted_foreground
                    } else if highlighted() {
                        theme().primary_foreground
                    } else {
                        role("ink")
                    }
                })
                .on_mouse_enter(move |_: &MouseEvent| active.set(enabled(i).then_some(i)))
                .active(|v| v.bg(|| role("press-tint")).text_color(|| role("ink")))
                .on_press(move || choose(i))
                .child(label(name))
                .child(label(shortcut).font_family(MONO).text_size(px(11.))),
        );
    }
    menu
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masked_fields_and_empty_selections_cannot_export_text() {
        for edit in [Cut, Copy] {
            assert!(!edit.enabled(true, true));
            assert!(!edit.enabled(false, false));
            assert!(edit.enabled(true, false));
        }
        assert!(!Delete.enabled(false, false));
        assert!(Delete.enabled(true, true));
        assert!(Paste.enabled(false, true));
    }
}
