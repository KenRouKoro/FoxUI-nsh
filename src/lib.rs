//! FoxUI STRATOCARD — reusable native controls, independent of studio state.
mod data;
mod edit_menu;
mod fonts;
mod icons;
pub mod layout;
mod scrollbars;
mod surfaces;

pub use data::{color_strip, number, range_field, unit, value_slider, zoom_control};
pub use edit_menu::edit_menu_host;
pub use fonts::{FONT_NOTICES, MONO, SANS, drawing_fonts};
pub use icons::Icon;
pub use layout::{
    Align, Breakpoint, CollapseMode, ContainerSize, Divider, Flex, Grid, GridItem, Justify, Layout,
    LayoutContent, LayoutFooter, LayoutHeader, LayoutSider, Responsive, ResponsiveMode, ScrollMode,
    SiderPlacement, SiderTrigger, Space, SpaceSize, TitlePlacement, container, divider, flex, grid,
    grid_item, h_split, layout, layout_content, layout_footer, layout_header, layout_sider, space,
    spacer, split, split_pane, split_two, v_split,
};
pub use nsh_base::theme;
pub use scrollbars::{FixedTrack, adaptive_scroll};
pub use surfaces::{
    Frame, Palette, TOKENS, appearance, borderless, frame_padding, frame_width, hairline, install,
    install_with_frame, install_with_palette, role, set_frame, set_palette,
};

use nsh_base::{
    ButtonElement, ComboboxElement, ComboboxEvent, OpenChangeReason, SelectEntry, SelectEvent,
    SelectItem, button, input, select,
};
use nsh_core::{
    element::{ImageSrc, StyleRefinement},
    platform::InputModality,
    prelude::*,
};

#[derive(Clone)]
struct Localizer(std::rc::Rc<dyn Fn(&'static str) -> SharedString>);

/// Provide reactive captions for built-in FoxUI controls in the current component subtree.
/// Apps without a localizer keep the default Chinese captions.
pub fn provide_localizer(translate: impl Fn(&'static str) -> SharedString + 'static) {
    provide_context(Localizer(std::rc::Rc::new(translate)));
}

fn control_text(source: &'static str) -> Reactive<SharedString> {
    match use_context::<Localizer>() {
        Some(localizer) => (move || (localizer.0)(source)).into_reactive(),
        None => Reactive::Static(source.into()),
    }
}

// Shared flat paper, motion curve and durations for cards and controls.
const PAPER: (f32, f32, f32, f32) = (0.22, 1., 0.36, 1.);
const PRESS: f32 = 95.;
const FAST: f32 = 170.;
const BASE: f32 = 260.;
const POPUP: f32 = 180.;

fn motion_ms(ms: f32) -> f32 {
    if reduce_motion() { 0. } else { ms }
}

pub fn duration() -> f32 {
    motion_ms(if borderless() { 150. } else { FAST })
}

/// Animate palette and transform changes without touching layout.
pub fn surface_motion<T: Styled>(control: T) -> T {
    transition(control, BASE)
}

/// Run once for the next explicit spacing/frame preference change. Only
/// existing bounds move. No layout animation is registered for live input.
pub fn animate_spacing(frame: Frame) {
    if reduce_motion() {
        return;
    }
    let (a, b, c, d) = PAPER;
    let ms = if frame == Frame::Borderless {
        240.
    } else {
        BASE
    };
    nsh_core::element::animate_layout(nsh_core::LayoutAnimation {
        update: Some(nsh_core::LayoutTransition::new(
            nsh_core::LayoutCurve::bezier(a, b, c, d),
            ms,
        )),
        ..Default::default()
    });
}

pub fn control_motion<T: Styled>(control: T) -> T {
    transition(control, FAST)
}

fn paper<T: Styled>(control: T, ms: f32) -> T {
    transition(control.rounded_none().shadow_none(), ms)
}

fn transition<T: Styled>(control: T, ms: f32) -> T {
    let (x1, y1, x2, y2) = PAPER;
    control
        .transition()
        .duration(move || match ms {
            FAST => duration(),
            BASE if borderless() => motion_ms(240.),
            _ => motion_ms(ms),
        })
        .ease_bezier(x1, y1, x2, y2)
}

/// A short native entrance, only for newly mounted content. NSH handles
/// the reduced-motion preference without a frame-by-frame layout change.
pub fn enter<T: Element>(element: T, ms: f32, offset: f32) -> T {
    use nsh_core::animation::{Easing, KeyframeTiming, MotionChannel, MotionSpec};
    let (a, b, c, d) = PAPER;
    let spec = MotionSpec::new(KeyframeTiming::new(ms).easing(Easing::Bezier(a, b, c, d)))
        .values(MotionChannel::Opacity, [0., 1.])
        .values(MotionChannel::TranslateY, [offset, 0.]);
    element.bind_motion(&motion().entering(spec))
}

pub fn chevron(open: impl Fn() -> bool + 'static, size: f32) -> View {
    surface_motion(view())
        .size(px(size))
        .pointer_events(PointerEvents::None)
        .rotate(move || deg(if open() { 180. } else { 0. }))
        .child(icon(Icon::ChevronDown, size))
}

pub fn icon(i: Icon, size: f32) -> impl IntoElement {
    svg(ImageSrc::svg_markup(i.markup()))
        .size(px(size))
        .flex_shrink_0()
}

/// The FoxUI logo as standalone SVG markup.
pub const LOGO_SVG: &str = include_str!("../assets/FoxDenLab.svg");

/// The FoxUI logo in the theme's ink color, sized in points.
pub fn logo(size: f32) -> impl IntoElement {
    svg(ImageSrc::svg_markup(LOGO_SVG))
        .size(px(size))
        .flex_shrink_0()
        .text_color(|| role("ink"))
        .role(AccessibilityRole::Image)
        .label("FoxUI")
}

pub fn row() -> View {
    view().flex_row().items_center().gap(px(8.))
}

pub fn column() -> View {
    view().min_w(px(0.)).gap(px(6.))
}

pub fn sub(s: impl IntoReactive<SharedString>) -> Text {
    surface_motion(text(s))
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(12.))
        .text_color(|| theme().muted_foreground)
}

pub fn heading(s: impl IntoReactive<SharedString>) -> View {
    // Text shaping can retain the old inset across a palette change. Keep
    // the rule separate and lay out the text in the remaining width.
    surface_motion(view())
        .font_family(SANS)
        .font_weight(FontWeight::BOLD)
        .text_size(px(19.))
        .letter_spacing(px(-0.19))
        .pl(|| px(if borderless() { 12. } else { 0. }))
        .text_color(|| role("ink"))
        .child(
            surface_motion(view())
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .pointer_events(PointerEvents::None)
                .w(px(4.))
                .bg(|| theme().primary)
                .origin_left()
                .scale_x(|| if borderless() { 1_f32 } else { 0. }),
        )
        .child(surface_motion(text(s)))
}

pub fn label(s: impl IntoReactive<SharedString>) -> Text {
    // Inherit ink and weight: selected, pressed and disabled states belong to
    // the enclosing control, not to a fixed foreground on the label.
    surface_motion(text(s)).font_family(SANS).text_size(px(13.))
}

pub fn kicker(s: &'static str) -> Text {
    surface_motion(text(s))
        .font_family(MONO)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(11.))
        .letter_spacing(px(1.1))
        .uppercase()
        .text_color(|| theme().muted_foreground)
}

pub fn form(title: impl IntoReactive<SharedString>, ctl: impl IntoElement) -> View {
    column()
        .flex_1()
        .child(
            label(title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| role("ink")),
        )
        .child(ctl)
}

pub fn group() -> View {
    paper(view(), BASE)
        .gap_3()
        .p_3()
        .border(frame_width)
        .border_color(|| role("line"))
        .bg(|| theme().card)
}

/// A card inside another paper surface, e.g. a sidebar or a sheet.
pub fn inset_group() -> View {
    group().bg(|| role("nested"))
}

pub fn line() -> View {
    surface_motion(view())
        .flex_shrink_0()
        .h(|| px(if borderless() { 1. } else { 2. }))
        .bg(|| role("divider"))
}

pub fn section(english: &'static str, title: &'static str) -> View {
    column()
        .gap(px(6.))
        .child(
            surface_motion(view())
                .self_start()
                .px(|| px(9. - hairline().0))
                .py(|| px(3. - hairline().0))
                .bg(|| role("tag"))
                .border(hairline)
                .border_color(|| role("tag-border"))
                .child(kicker(english).text_color(|| role("tag-ink"))),
        )
        .child(heading(title))
}

fn control(on_press: impl Fn() + 'static) -> ButtonElement {
    paper(button(), FAST)
        .on_press(on_press)
        .h(px(30.))
        .px_2()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .font_family(SANS)
        .text_color(|| role("ink"))
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(2.))
                .outline_color(|| theme().ring)
        })
        .active(|s| s.duration(|| motion_ms(PRESS)))
        .disabled_style(|s| s.opacity(0.48).scale_none())
}

/// Unframed press target for custom rows, previews and toolbars. It does not
/// impose a button-sized frame on an application's own content.
pub fn action(on_press: impl Fn() + 'static) -> ButtonElement {
    control(on_press)
        .hover(|s| {
            s.bg(|| role("plain-hover"))
                .text_color(|| theme().accent_foreground)
        })
        .active(|s| s.bg(|| role("plain-active")))
}

#[derive(Clone, Copy)]
enum Tier {
    Paper,
    Cobalt,
    Earth,
}

// FoxUI flat buttons scale around their centre, without moving the face.
#[derive(Clone, Copy)]
enum Pose {
    Rest,
    Hover,
    Down,
}

impl Pose {
    fn scale(self) -> f32 {
        match self {
            Self::Rest => 1.,
            Self::Hover if borderless() => 1.,
            Self::Hover => 1.02,
            Self::Down if borderless() => 0.955,
            Self::Down => 0.965,
        }
    }
}

fn face(s: StyleRefinement, tier: Tier, pose: Pose) -> StyleRefinement {
    let (surface, edge, ink) = match tier {
        Tier::Paper => (
            match pose {
                Pose::Rest => "button",
                Pose::Hover => "button-hover",
                Pose::Down => "button-active",
            },
            if matches!(pose, Pose::Rest) {
                "line-mid"
            } else {
                "line"
            },
            "ink",
        ),
        Tier::Cobalt => (
            match pose {
                Pose::Rest => "primary",
                Pose::Hover => "hover",
                Pose::Down => "pressed",
            },
            if matches!(pose, Pose::Rest) {
                "primary"
            } else {
                "hover"
            },
            "primary-foreground",
        ),
        Tier::Earth => (
            match pose {
                Pose::Rest => "secondary",
                Pose::Hover => "secondary-hover",
                Pose::Down => "secondary-pressed",
            },
            if matches!(pose, Pose::Rest) {
                "secondary-border"
            } else {
                "line"
            },
            "secondary-foreground",
        ),
    };
    s.bg(role(surface))
        .border_color(role(edge))
        .text_color(role(ink))
        .scale_none()
        .scale(pose.scale())
}

fn press(tier: Tier, cb: impl Fn() + 'static) -> ButtonElement {
    control(cb)
        .border(frame_width)
        .font_weight(FontWeight::SEMIBOLD)
        .letter_spacing(px(0.26))
        .style_with(move |s| face(s, tier, Pose::Rest))
        .hover(move |s| s.style_with(move |s| face(s, tier, Pose::Hover)))
        .active(move |s| s.style_with(move |s| face(s, tier, Pose::Down)))
        .disabled_style(|s| {
            s.border_dashed()
                .border_color(|| role("line-mid"))
                .bg(|| role(if borderless() { "button" } else { "subtle" }))
                .text_color(|| {
                    if borderless() {
                        role("body")
                    } else {
                        theme().muted_foreground
                    }
                })
        })
}

pub fn btn(title: impl IntoReactive<SharedString>, cb: impl Fn() + 'static) -> ButtonElement {
    press(Tier::Paper, cb).child(label(title).number_of_lines(1))
}

pub fn secondary(title: impl IntoReactive<SharedString>, cb: impl Fn() + 'static) -> ButtonElement {
    press(Tier::Earth, cb).child(label(title).number_of_lines(1))
}

pub fn tool(
    i: Icon,
    title: impl IntoReactive<SharedString>,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    let title = title.into_reactive();
    let accessibility = title.clone();
    press(Tier::Paper, cb)
        .accessibility_label(move || Some(accessibility.get()))
        .tooltip(hint(title))
        .w(px(34.))
        .h(px(34.))
        .px_0()
        .child(icon(i, 18.))
}

/// Show the destination mode, without replacing the focused button.
pub fn theme_toggle(
    night: impl Fn() -> bool + Copy + 'static,
    set: impl Fn(bool) + 'static,
) -> ButtonElement {
    theme_toggle_with_titles(night, set, "切换到明亮模式", "切换到暗黑模式")
}

pub fn theme_toggle_with_titles(
    night: impl Fn() -> bool + Copy + 'static,
    set: impl Fn(bool) + 'static,
    light_title: impl IntoReactive<SharedString>,
    dark_title: impl IntoReactive<SharedString>,
) -> ButtonElement {
    let light_title = light_title.into_reactive();
    let dark_title = dark_title.into_reactive();
    let accessibility_title = {
        let light_title = light_title.clone();
        let dark_title = dark_title.clone();
        move || {
            if night() {
                light_title.get()
            } else {
                dark_title.get()
            }
        }
    };
    let tooltip_title = move || {
        if night() {
            light_title.get()
        } else {
            dark_title.get()
        }
    };
    press(Tier::Paper, move || set(!night()))
        .accessibility_label(move || Some(accessibility_title()))
        .tooltip(hint(tooltip_title))
        .size(px(34.))
        .px_0()
        .child(
            view()
                .size(px(18.))
                .pointer_events(PointerEvents::None)
                .child(theme_icon(Icon::Sunny, night, -60.))
                .child(theme_icon(Icon::Moon, move || !night(), 60.)),
        )
}

fn theme_icon(glyph: Icon, visible: impl Fn() -> bool + Copy + 'static, angle: f32) -> View {
    surface_motion(view())
        .absolute()
        .inset_0()
        .opacity(move || if visible() { 1_f32 } else { 0. })
        .scale(move || if visible() { 1_f32 } else { 0.55 })
        .rotate(move || deg(if visible() { 0. } else { angle }))
        .child(icon(glyph, 18.))
}

pub fn primary(
    i: Icon,
    title: impl IntoReactive<SharedString>,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    press(Tier::Cobalt, cb)
        .h(px(40.))
        .px_4()
        .gap_2()
        .child(icon(i, 19.))
        .child(label(title).text_size(px(15.)).number_of_lines(1))
}

fn segment_control(
    selected: impl Fn() -> bool + Copy + 'static,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    control(cb)
        .selected(selected)
        .border(frame_width)
        .border_color(move || {
            if selected() {
                theme().primary
            } else {
                role("line-mid")
            }
        })
        .bg(move || {
            if selected() {
                theme().primary
            } else {
                role("segment")
            }
        })
        .text_color(move || {
            if selected() {
                theme().primary_foreground
            } else {
                role("body")
            }
        })
        .font_weight(FontWeight::MEDIUM)
        .style_when(selected, |s| s.font_weight(FontWeight::SEMIBOLD))
        .hover(move |s| {
            s.bg(move || {
                if selected() {
                    role("hover")
                } else {
                    theme().accent
                }
            })
        })
        .active(move |s| {
            s.bg(move || {
                if selected() {
                    role("pressed")
                } else {
                    role("press-tint")
                }
            })
        })
}

/// Equal-width tabs share one moving selection. Translation is relative to
/// the highlight's own width, so resizing the panel never needs a measurement.
pub fn segments(
    count: impl Fn() -> usize + Copy + 'static,
    index: impl Fn() -> usize + 'static,
) -> View {
    surface_motion(row()).gap_0().bg(|| role("segment")).child(
        surface_motion(view())
            .absolute()
            .left_0()
            .top_0()
            .h_full()
            .w(move || relative(1. / count().max(1) as f32))
            .translate_x(move || relative(index().min(count().saturating_sub(1)) as f32))
            .pointer_events(PointerEvents::None)
            .bg(|| theme().primary),
    )
}

pub fn segment_tab(
    title: impl IntoReactive<SharedString>,
    selected: impl Fn() -> bool + Copy + 'static,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    let title = title.into_reactive();
    control(cb)
        .selected(selected)
        .flex_1()
        .min_w(px(0.))
        .px_1()
        .border(frame_width)
        .border_color(move || {
            if selected() {
                theme().primary
            } else {
                role("line-mid")
            }
        })
        .text_color(move || {
            if selected() {
                theme().primary_foreground
            } else {
                role("body")
            }
        })
        .font_weight(FontWeight::MEDIUM)
        .hover(move |s| {
            s.bg(move || {
                if selected() {
                    role("hover").opacity(0.25)
                } else {
                    theme().accent.opacity(0.55)
                }
            })
        })
        .active(|s| s.bg(|| role("press-tint").opacity(0.55)))
        .child(label(title).number_of_lines(1))
}

pub fn segment(
    title: impl IntoReactive<SharedString>,
    selected: impl Fn() -> bool + Copy + 'static,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    let title = title.into_reactive();
    segment_control(selected, cb)
        .flex_1()
        .min_w(px(0.))
        .px_1()
        .child(label(title).number_of_lines(1))
}

pub fn icon_segment(
    glyph: Icon,
    title: impl IntoReactive<SharedString>,
    selected: impl Fn() -> bool + Copy + 'static,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    let title = title.into_reactive();
    let accessibility = title.clone();
    segment_control(selected, cb)
        .size(px(34.))
        .px_0()
        .accessibility_label(move || Some(accessibility.get()))
        .tooltip(hint(title))
        .child(icon(glyph, 18.))
}

pub fn toggle(
    title: impl IntoReactive<SharedString>,
    checked: impl Fn() -> bool + Copy + 'static,
    cb: impl Fn() + 'static,
) -> ButtonElement {
    let title = title.into_reactive();
    let accessibility = title.clone();
    // Both tracks have 20pt of travel. The smaller borderless thumb is inset by 5pt.
    let thumb = paper(view(), BASE)
        .size(|| px(if borderless() { 10. } else { 14. }))
        .translate_x(move || px(if checked() { 20. } else { 0. }))
        .bg(move || {
            if checked() {
                role("thumb-on")
            } else {
                role("thumb-off")
            }
        });
    let track = paper(view(), BASE)
        .w(|| px(if borderless() { 40. } else { 42. }))
        .h(|| px(if borderless() { 20. } else { 22. }))
        .flex_shrink_0()
        .p(|| px(if borderless() { 5. } else { 2. }))
        .border(frame_width)
        .border_color(move || {
            if checked() {
                theme().primary
            } else {
                role("line-mid")
            }
        })
        .bg(move || {
            if checked() {
                theme().primary
            } else {
                role("control-end")
            }
        })
        .child(thumb);
    control(cb)
        .px_1()
        .justify_between()
        .accessibility_label(move || Some(accessibility.get()))
        .selected(checked)
        .text_color(|| role("body"))
        .hover(|s| {
            s.bg(|| {
                role(if borderless() {
                    "plain-hover"
                } else {
                    "subtle"
                })
            })
        })
        .active(|s| s.bg(|| role("press-tint")))
        .child(label(title).min_w(px(0.)).flex_1().number_of_lines(1))
        .child(track)
}

/// Reserve the same 2pt at all times. A separate non-interactive layer
/// keeps the focus animation independent of the native input and its caret.
pub fn field_box(input: Input) -> View {
    focus_box(input.focus(flat_field_focus))
}

pub fn focus_box(input: impl IntoElement) -> View {
    view()
        .min_w(px(0.))
        .group_named("fox-field")
        .child(input)
        .child(focus_line(|| false))
}

fn focus_line(open: impl Fn() -> bool + 'static) -> View {
    surface_motion(view())
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(2.))
        .pointer_events(PointerEvents::None)
        .bg(|| theme().ring)
        .origin_center()
        .scale_x(move || if borderless() && open() { 1_f32 } else { 0. })
        .group_focus_within_named("fox-field", |s| {
            s.scale_none()
                .scale_x(|| if borderless() { 1_f32 } else { 0. })
        })
}

pub fn flat_field_focus(s: StyleRefinement) -> StyleRefinement {
    field_focus(s).border_color(|| {
        if borderless() {
            theme().input
        } else {
            theme().ring
        }
    })
}

pub fn field_surface(s: StyleRefinement) -> StyleRefinement {
    s.bg(role("field"))
        .border_x(frame_width())
        .border_t(frame_width())
        .border_b(px(2.))
        .border_color(theme().input)
}

pub fn field_hover(s: StyleRefinement) -> StyleRefinement {
    s.border_color(|| role("field-edge-hover"))
        .bg(|| role("field-hover"))
}

pub fn field_focus(s: StyleRefinement) -> StyleRefinement {
    s.border_color(|| theme().ring)
        .bg(|| role("focus-flat"))
        .inset_ring(hairline)
        .inset_ring_color(|| theme().ring)
}

pub fn field(
    hint: impl IntoReactive<String>,
    get: impl Fn() -> String + 'static,
    set: impl Fn(&str) + 'static,
) -> Input {
    masked_field(hint, get, set, || false)
}

pub fn masked_field(
    hint: impl IntoReactive<String>,
    get: impl Fn() -> String + 'static,
    set: impl Fn(&str) + 'static,
    masked: impl Fn() -> bool + Copy + 'static,
) -> Input {
    paper(edit_menu::bind(input(), masked), FAST)
        .masked(masked)
        .value(get)
        .on_change(set)
        .placeholder(hint)
        .placeholder_color(|| {
            color(if borderless() {
                role("body")
            } else {
                theme().muted_foreground.opacity(0.72)
            })
        })
        .caret_color(|| color(theme().primary))
        .font_family(SANS)
        .h(px(30.))
        .px_2()
        .text_size(px(13.))
        .text_color(|| role("ink"))
        .style_with(field_surface)
        .hover(field_hover)
        .focus(field_focus)
        .disabled_style(|s| {
            s.opacity(0.48)
                .bg(|| role("subtle"))
                .text_color(|| theme().muted_foreground)
        })
}

pub fn choose(
    name: impl IntoReactive<SharedString>,
    opts: &'static [(&'static str, &'static str)],
    get: impl Fn() -> String + Copy + 'static,
    set: impl Fn(String) + 'static,
) -> impl IntoElement {
    pick(
        name,
        move || {
            opts.iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        },
        get,
        set,
    )
}

pub fn pick(
    name: impl IntoReactive<SharedString>,
    opts: impl Fn() -> Vec<(String, String)> + Copy + 'static,
    get: impl Fn() -> String + Copy + 'static,
    set: impl Fn(String) + 'static,
) -> impl IntoElement {
    gated_pick(
        name,
        move || {
            opts()
                .into_iter()
                .map(|(k, v)| SelectItem::new(k, v))
                .collect()
        },
        get,
        set,
    )
}

// NSH restores focus to the trigger at the end of the closing commit.
// Keep that stop for keyboard navigation, but release it after pointer use.
fn dropdown_focus(
    open: Signal<bool>,
    blur: impl Fn() + Copy + 'static,
) -> impl Fn(bool, OpenChangeReason) {
    let pointer_opened = stored(false);
    move |next, reason| {
        open.set(next);
        let pointer = input_modality() == Some(InputModality::Pointer);
        if next {
            pointer_opened.replace(pointer);
        } else if reason != OpenChangeReason::Focus && (pointer || pointer_opened.get()) {
            request_animation_frame(move |_| {
                if !open.get_untracked() {
                    blur();
                }
            });
        }
    }
}

/// Editable selector. The full trailing slot toggles the popup, while only
/// the decorative chevron rotates. The caller owns the query and selection.
pub fn combobox_field(picker: ComboboxElement, trigger_id: &str) -> View {
    let open = signal(false);
    // NSH owns the inner input. Only dismiss it while focus is still here,
    // so clicking another field during dismissal leaves that field editing.
    let field = element_ref();
    let focused = stored(false);
    field.on_focus_in(move || {
        focused.replace(true);
    });
    field.on_focus_out(move || {
        focused.replace(false);
    });
    let change = dropdown_focus(open, move || {
        if focused.get() {
            dismiss_keyboard();
        }
    });
    let trigger = view()
        .test_id(trigger_id)
        .w(px(30.))
        .h_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(chevron(move || open.get(), 14.));
    let picker = control_motion(picker)
        .on_open_change(move |e: &ComboboxEvent| {
            if let ComboboxEvent::OpenChange(next, reason) = e {
                change(*next, *reason);
            }
        })
        .min_w(px(0.))
        .h(px(30.))
        .items_center()
        .pl_2()
        .style_with(field_surface)
        .hover(field_hover)
        .focus_within(flat_field_focus)
        .input_class(
            "flex-1 min-w-0 h-7 text-foreground text-[13px] placeholder:text-muted-foreground",
        )
        .trigger_button(trigger)
        .popup_style(|v| popup_surface(v).p_1())
        .popup_starting_style(popup_hidden)
        .popup_ending_style(popup_hidden)
        .item_style(control_motion)
        .item_class("text-body focus:bg-accent focus:text-ink selected:bg-primary selected:text-primary-foreground")
        .render_item(|item: &SelectEntry| column().p_2().child(label(item.title.clone())));
    focus_box(picker).element_ref(&field)
}

/// The same FoxUI selector for lists with capability-dependent disabled items.
pub fn gated_pick(
    name: impl IntoReactive<SharedString>,
    items: impl Fn() -> Vec<SelectItem> + 'static,
    get: impl Fn() -> String + 'static,
    set: impl Fn(String) + 'static,
) -> nsh_base::SelectElement {
    let name = name.into_reactive();
    let accessibility = name.clone();
    let options = computed(items);
    let value = computed(get);
    let open = signal(false);
    let trigger_ref = element_ref();
    let change = dropdown_focus(open, move || trigger_ref.blur());
    let arrow = paper(view(), FAST)
        .self_stretch()
        .w(px(26.))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .border_l(frame_width)
        .border_color(move || {
            if open.get() && !borderless() {
                theme().primary
            } else {
                role("line-soft")
            }
        })
        .bg(move || {
            if open.get() && !borderless() {
                theme().primary
            } else {
                role("control-end")
            }
        })
        .text_color(move || {
            if open.get() && !borderless() {
                theme().primary_foreground
            } else {
                role("body")
            }
        })
        .child(chevron(move || open.get(), 14.));
    let focus = |s: StyleRefinement| {
        flat_field_focus(s).bg(|| {
            if borderless() {
                role("field")
            } else {
                theme().card
            }
        })
    };
    let trigger = paper(row(), FAST)
        .element_ref(&trigger_ref)
        .group_named("fox-field")
        .gap(px(4.))
        .h(px(30.))
        .pl_2()
        .style_with(field_surface)
        .text_color(|| role("ink"))
        .hover(field_hover)
        .focus_visible(focus)
        .style_when(open, focus)
        .disabled_style(|s| s.opacity(0.48))
        .child(
            label(move || {
                let key = value.get();
                options.with(|list| {
                    list.iter()
                        .find(|item| item.value.as_ref() == key.as_str())
                        .map(|item| item.title.to_string())
                        .unwrap_or(key)
                })
            })
            .flex_1()
            .min_w(px(0.))
            .number_of_lines(1),
        )
        .child(arrow)
        .child(focus_line(move || open.get()));
    select().items(move || options.get())
        .value(move || Some(SharedString::from(value.get())))
        .accessibility_label(move || Some(accessibility.get()))
        .on_change(move |v: &Option<SharedString>| if let Some(next) = v { set(next.to_string()) })
        .on_open_change(move |e: &SelectEvent| {
            if let SelectEvent::OpenChange(next, reason) = e {
                change(*next, *reason);
            }
        })
        .offset(px(3.))
        .popup_style(popup_surface)
        .popup_starting_style(popup_hidden)
        .popup_ending_style(popup_hidden)
        .item_style(control_motion)
        .item_class("text-body focus:bg-accent focus:text-ink selected:bg-primary selected:text-primary-foreground disabled:opacity-50")
        .render_item(|e: &SelectEntry| view().px_2().py_2().border_b(frame_width).border_color(|| role("line-soft"))
            .child(label(e.title.clone())))
        .trigger(trigger)
}

pub fn popup_surface(s: StyleRefinement) -> StyleRefinement {
    paper(s, POPUP)
        .border(frame_width)
        .border_color(|| role("line"))
        .bg(|| theme().popover)
        .opacity(1.)
        .translate_y(px(0.))
}

pub fn popup_hidden(s: StyleRefinement) -> StyleRefinement {
    s.opacity(0.).translate_none().translate_y(px(-6.))
}

pub fn hint(title: impl IntoReactive<SharedString>) -> View {
    control_motion(view())
        .rounded_none()
        .bg(|| theme().popover)
        .border(frame_width)
        .border_color(|| role("line"))
        .px_2()
        .py_1()
        .shadow_none()
        .child(label(title).text_color(|| role("ink")))
}

#[test]
fn logo_uses_the_theme_color() {
    use nsh_core::canvas::ViewPaint;

    let drawing = nsh_core::svg::drawing(LOGO_SVG).expect("valid FoxUI logo");
    assert!(
        drawing
            .view_paints
            .iter()
            .any(|(_, paint)| *paint == ViewPaint::FillCurrentColor)
    );
}
