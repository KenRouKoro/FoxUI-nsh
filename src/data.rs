//! Native data controls. Callers own values and domain constraints; the
//! controls own focus, text drafts, keyboard stepping and pointer capture.
use super::{
    FAST, Icon, MONO, SANS, btn, column, field_hover, field_surface, hairline, icon, paper, role,
    row, sub, theme,
};
use nsh_base::{
    ColorPickerEvent, NumberInputElement, SliderValue, color_picker, color_swatch, input,
    number_input, slider,
};
use nsh_core::{Color, prelude::*};

/// A single integer spinbox. Bounds are (minimum, maximum, keyboard step).
/// Step does not restrict typed values to multiples of that step.
pub fn number(
    title: impl IntoReactive<SharedString>,
    bounds: impl Fn() -> (u32, u32, u32) + Copy + 'static,
    get: impl Fn() -> u32 + 'static,
    set: impl Fn(u32) + 'static,
) -> NumberInputElement {
    const ARROW: &str = "flex-1 items-center justify-center text-body hover:bg-accent hover:text-ink active:bg-press-tint disabled:opacity-30";
    let limits = computed(bounds);
    let value = computed(get);
    let title = title.into_reactive();
    paper(number_input(), FAST)
        .accessibility_label(move || Some(title.get()))
        .min(move || Some(f64::from(limits.get().0)))
        .max(move || Some(f64::from(limits.get().1)))
        .step(move || f64::from(limits.get().2))
        .value(move || Some(f64::from(value.get())))
        .on_change(move |n: &Option<f64>| {
            // NumberInput owns intermediate text and clamps it on blur/Enter.
            let (min, max, _) = limits.get_untracked();
            if let Some(n) = *n
                && n.fract() == 0.
                && (f64::from(min)..=f64::from(max)).contains(&n)
                && n as u32 != value.get_untracked()
            {
                set(n as u32);
            }
        })
        .flex_row()
        .items_center()
        .min_w(px(0.))
        .h(px(30.))
        .style_with(field_surface)
        .hover(field_hover)
        .group_named("fox-field")
        .prefix(super::focus_line(|| false))
        .focus_within(super::flat_field_focus)
        .disabled_style(|s| s.opacity(0.5))
        .input_class("flex-1 min-w-0 h-full px-1 text-center text-[13px] text-foreground")
        .input_style(|s| s.font_family(MONO))
        .controls_right(true)
        .controls_class("w-6 h-full border-line-mid bg-control-end")
        .controls_style(|s| super::control_motion(s).border_l(hairline))
        .increment_button_style(super::control_motion)
        .decrement_button_style(super::control_motion)
        .increment_button_class(ARROW)
        .decrement_button_class(ARROW)
        .increment_button(icon(Icon::ChevronUp, 12.))
        .decrement_button(icon(Icon::ChevronDown, 12.))
}

/// A unit outside the editable text, for `number(...).suffix(unit("px"))`.
pub fn unit(s: &'static str) -> Text {
    sub(s).pr(px(6.)).font_family(SANS)
}

/// An integer rail with a 30pt hit area and room for the thumb at both ends.
pub fn value_slider(
    name: &'static str,
    (min, max, step): (u32, u32, u32),
    get: impl Fn() -> u32 + 'static,
    set: impl Fn(u32) + 'static,
) -> View {
    let value = computed(get);
    let rail = slider()
        .accessibility_label(name)
        .min(f64::from(min)).max(f64::from(max)).step(f64::from(step))
        .value(move || Some(SliderValue::Single(f64::from(value.get()))))
        .on_change(move |v: &SliderValue| set(v.start().round() as u32))
        .track_class("h-[30px] justify-center")
        .indicator_style(super::control_motion)
        .range_style(super::control_motion)
        .thumb_style(super::control_motion)
        .indicator_class("h-1 bg-line-soft")
        .range_class("bg-primary")
        .thumb_class("size-4 border-(length:--frame-width) border-primary bg-slider-thumb hover:bg-slider-hover active:bg-slider-active data-dragging:bg-slider-active focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring");
    column().px_2().child(rail)
}

/// A labelled field for small integer ranges.
pub fn range_field(
    name: &'static str,
    max: u32,
    get: impl Fn() -> u32 + Copy + 'static,
    set: impl Fn(u32) + 'static,
) -> View {
    column()
        .gap_0()
        .child(sub(move || format!("{name} · {}", get())))
        .child(value_slider(name, (0, max, 1), get, set))
}

/// Drag in whole percentages, type exactly, or nudge by the caller's step.
/// The host decides what fitting means (including resetting pan).
pub fn zoom_control(
    (min, max, step): (u32, u32, u32),
    get: impl Fn() -> u32 + Copy + 'static,
    set: impl Fn(u32) + Copy + 'static,
    fit: impl Fn() + 'static,
) -> View {
    row()
        .gap(px(6.))
        .min_w(px(0.))
        .child(value_slider("缩放滑杆", (min, max, 1), get, set).flex_1())
        .child(
            number("缩放百分比", move || (min, max, step), get, set)
                .w(px(84.))
                .suffix(unit("%")),
        )
        .child(btn("适应", fit).accessibility_label("适应窗口"))
}

fn parse_rgb(text: &str) -> Option<u32> {
    let text = text.trim();
    let digits = text.strip_prefix('#').unwrap_or(text);
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

fn mark_ink(hex: u32) -> &'static str {
    let [_, r, g, b] = hex.to_be_bytes();
    let channel = |v: u8| {
        let v = f32::from(v) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
    if luminance > 0.2 {
        "brand-stratos"
    } else {
        "brand-cloud"
    }
}

/// Compact opaque RGB picker. Presets, preview and typed values use 0xRRGGBB.
/// A draft is committed once, not once per keystroke or again on blur.
pub fn color_strip(
    name: &'static str,
    presets: &'static [(u32, &'static str)],
    get: impl Fn() -> u32 + 'static,
    set: impl Fn(u32) + Copy + 'static,
    invalid: impl Fn() + Copy + 'static,
) -> impl IntoElement {
    let value = computed(get);
    let draft = signal(None::<String>);
    let commit = move || {
        let Some(text) = draft.get_untracked() else {
            return;
        };
        draft.set(None);
        match parse_rgb(&text) {
            Some(ink) if ink != value.get_untracked() => set(ink),
            None => invalid(),
            _ => (),
        }
    };
    let mut chips = row().gap(px(2.)).px_1();
    for &(hex, title) in presets {
        let ink = mark_ink(hex);
        chips = chips.child(
            paper(color_swatch(), FAST)
                .color(Some(rgb(hex).into()))
                .accessibility_label(title)
                .size(px(20.))
                .items_center()
                .justify_center()
                .border(hairline)
                .border_color(|| role("line-soft"))
                .hover(|s| s.border_color(|| role("line")))
                .active(|s| s.opacity(0.75))
                .focus_visible(|s| s.outline(px(2.)).outline_color(|| theme().ring))
                .child(
                    paper(view(), FAST)
                        .scale(move || if value.get() == hex { 1_f32 } else { 0.65 })
                        .pointer_events(PointerEvents::None)
                        .text_color(move || role(ink))
                        .opacity(move || if value.get() == hex { 1_f32 } else { 0. })
                        .child(icon(Icon::Checkmark, 16.)),
                ),
        );
    }
    let hex_field = super::edit_menu::bind(input(), || false)
        .label(name)
        .font_family(MONO)
        .text_size(px(12.))
        .text_color(|| role("ink"))
        .caret_color(|| color(theme().primary))
        .w(px(72.))
        .h_full()
        .px_1()
        .value(move || {
            draft
                .get()
                .unwrap_or_else(|| format!("#{:06X}", value.get()))
        })
        .on_change(move |text: &str| draft.set(Some(text.into())))
        .on_submit(move |_: &str| commit())
        .on_blur(commit);
    let preview = row()
        .gap_0()
        .h_full()
        .pl_1()
        .border_l(hairline)
        .border_color(|| role("line-mid"))
        .child(
            color_swatch()
                .accessibility_label("当前颜色")
                .size(px(14.))
                .border(hairline)
                .border_color(|| role("line-mid")),
        )
        .child(hex_field);
    color_picker()
        .value(move || Some(rgb(value.get()).into()))
        .on_change(move |event: &ColorPickerEvent| {
            if let ColorPickerEvent::Change(color, _) = event {
                set(Color::from(*color).0 >> 8);
            }
        })
        .child(
            paper(row(), FAST)
                .gap_0()
                .h(px(30.))
                .self_start()
                .style_with(field_surface)
                .hover(field_hover)
                .group_named("fox-field")
                .focus_within(super::flat_field_focus)
                .child(super::focus_line(|| false))
                .child(chips)
                .child(preview),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_opaque_six_digit_hex() {
        assert_eq!(parse_rgb(" #007AfF "), Some(0x007aff));
        assert_eq!(parse_rgb("000000"), Some(0));
        for bad in ["", "#abc", "##ca1e55", "#00000000", "+00000", "#gggggg"] {
            assert_eq!(parse_rgb(bad), None, "{bad}");
        }
    }
    #[test]
    fn selection_mark_contrasts_with_data_not_appearance() {
        assert_eq!(mark_ink(0x007aff), "brand-stratos");
        assert_eq!(mark_ink(0xff9500), "brand-stratos");
        assert_eq!(mark_ink(0), "brand-cloud");
        assert_eq!(mark_ink(0xffffff), "brand-stratos");
    }
}
