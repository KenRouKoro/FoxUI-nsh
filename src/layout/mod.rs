//! Naive UI-inspired layout primitives, responsive grid, resizable split panes,
//! application shell, and structural dividers styled with FoxUI STRATOCARD tokens.
mod divider;
mod flex;
mod grid;
mod shell;
mod split;
mod types;

pub use divider::{Divider, divider};
pub use flex::{Flex, Space, container, flex, space, spacer};
pub use grid::{Grid, GridItem, grid, grid_item};
pub use shell::{
    Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutSider, layout, layout_content,
    layout_footer, layout_header, layout_sider,
};
pub use split::{h_split, split, split_pane, split_two, v_split};
pub use types::{
    Align, Breakpoint, CollapseMode, ContainerSize, Justify, Responsive, ResponsiveMode,
    ScrollMode, SiderPlacement, SiderTrigger, SpaceSize, TitlePlacement,
};

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::{
        ApproxTextEngine, Core, EventKind, EventPayload, MountItem, element::Root, geometry::size,
        prelude::*,
    };

    #[test]
    fn space_size_tiers_match_foxui_and_naive_defaults() {
        assert_eq!(SpaceSize::Small.gaps(), (px(8.), px(6.)));
        assert_eq!(SpaceSize::Medium.gaps(), (px(12.), px(8.)));
        assert_eq!(SpaceSize::Large.gaps(), (px(16.), px(12.)));
        assert_eq!(SpaceSize::from(10.).gaps(), (px(10.), px(10.)));
        assert_eq!(SpaceSize::from((20., 4.)).gaps(), (px(20.), px(4.)));
        assert_eq!(SpaceSize::Pair(-5., 8.).gaps(), (px(0.), px(8.)));
    }

    #[test]
    fn responsive_parse_and_cascade_match_naive_breakpoints() {
        let cols = Responsive::parse("1 s:2 m:3 l:4 xl:6 xxl:8");
        assert_eq!(cols.resolve(320.), 1);
        assert_eq!(cols.resolve(639.), 1);
        assert_eq!(cols.resolve(640.), 2);
        assert_eq!(cols.resolve(1024.), 3);
        assert_eq!(cols.resolve(1280.), 4);
        assert_eq!(cols.resolve(1536.), 6);
        assert_eq!(cols.resolve(1920.), 8);

        let aliases = Responsive::parse("0 sm:2 md:4 lg:6 2xl:12 bad:99 nope");
        assert_eq!(aliases.resolve(400.), 0);
        assert_eq!(aliases.resolve(700.), 2);
        assert_eq!(aliases.resolve(1100.), 4);
        assert_eq!(aliases.resolve(1400.), 6);
        assert_eq!(aliases.resolve(1700.), 6);
        assert_eq!(aliases.resolve(2000.), 12);

        let sparse = Responsive::parse("m:4");
        assert_eq!(sparse.resolve(500.), 1);
        assert_eq!(sparse.resolve(1024.), 4);
        assert!(!sparse.is_static());
        assert!(Responsive::new(24_u16).is_static());
    }

    #[component]
    fn FlexSpaceAndContainer() -> impl IntoElement {
        container(ContainerSize::Lg).child(
            flex()
                .vertical()
                .size(SpaceSize::Large)
                .child(
                    space()
                        .size(SpaceSize::Small)
                        .justify(Justify::SpaceBetween)
                        .nowrap()
                        .child(text("左"))
                        .child(spacer())
                        .child(text("右")),
                )
                .child(flex().reverse().inline().child(text("反转"))),
        )
    }

    #[component]
    fn GridVariants() -> impl IntoElement {
        view()
            .child(
                grid()
                    .cols_spec("1 s:2 m:4")
                    .x_gap(12.)
                    .y_gap(8.)
                    .dense()
                    .item(grid_item().span_spec("1 m:2").child(text("主区")))
                    .item(grid_item().span(1).offset(1).child(text("偏移")))
                    .item(grid_item().span_spec("0 s:1").child(text("响应式隐藏")))
                    .item(grid_item().span(1).suffix().child(text("尾项"))),
            )
            .child(
                grid()
                    .auto_fill(160.)
                    .gap(8.)
                    .responsive(ResponsiveMode::Screen)
                    .child(text("自动填充 A"))
                    .child(text("自动填充 B")),
            )
            .child(
                grid()
                    .cols(12)
                    .x_gap(8.)
                    .item(grid_item().span(4).offset(2).child(text("静态偏移")))
                    .item(grid_item().span(0).child(text("静态隐藏"))),
            )
    }

    #[component]
    fn ShellWithCollapsibleSider() -> impl IntoElement {
        let collapsed = signal(false);
        layout()
            .child(
                layout_header()
                    .bordered()
                    .child(text("顶栏"))
                    .child(spacer())
                    .child(text(move || {
                        if collapsed.get() {
                            "已收起"
                        } else {
                            "已展开"
                        }
                    })),
            )
            .child(
                layout()
                    .has_sider()
                    .child(
                        layout_sider()
                            .width(220.)
                            .collapsed_width(48.)
                            .bordered()
                            .collapse_mode(CollapseMode::Transform)
                            .show_collapsed_content(false)
                            .trigger(SiderTrigger::Arrow)
                            .scroll(ScrollMode::Adaptive)
                            .collapsed(move || collapsed.get())
                            .on_collapse(move |next| collapsed.set(next))
                            .child(text("导航")),
                    )
                    .child(
                        layout_content()
                            .embedded()
                            .padding(20.)
                            .scroll(ScrollMode::Page)
                            .child(text("主内容")),
                    ),
            )
            .child(layout_footer().bordered().inverted().child(text("页脚")))
    }

    #[component]
    fn SplitAndDividerVariants() -> impl IntoElement {
        view()
            .size_full()
            .child(
                h_split()
                    .flex_1()
                    .child(
                        split_pane()
                            .size(px(200.))
                            .size_range(px(120.)..px(360.))
                            .child(text("左栏")),
                    )
                    .child(split_pane().child(split_two(
                        nsh_core::geometry::Axis::Vertical,
                        px(140.),
                        text("上栏"),
                        text("下栏"),
                    ))),
            )
            .child(divider())
            .child(
                divider()
                    .dashed()
                    .title("左标题")
                    .title_placement(TitlePlacement::Left),
            )
            .child(
                divider()
                    .title("居中标题")
                    .title_placement(TitlePlacement::Center),
            )
            .child(
                divider()
                    .dashed()
                    .title("右标题")
                    .title_placement(TitlePlacement::Right),
            )
            .child(
                space()
                    .child(text("A"))
                    .child(divider().vertical())
                    .child(text("B")),
            )
    }

    #[test]
    fn all_layout_primitives_mount_and_sider_trigger_toggles_state() {
        let mut core = Core::new(ApproxTextEngine, size(px(1024.), px(768.)));
        core.mount_root(&Root::new::<FlexSpaceAndContainer>(|| ()));
        assert!(core.commit().is_some());

        let mut core = Core::new(ApproxTextEngine, size(px(1024.), px(768.)));
        core.mount_root(&Root::new::<GridVariants>(|| ()));
        assert!(core.commit().is_some());

        let mut core = Core::new(ApproxTextEngine, size(px(1024.), px(768.)));
        core.mount_root(&Root::new::<SplitAndDividerVariants>(|| ()));
        assert!(core.commit().is_some());

        let mut core = Core::new(ApproxTextEngine, size(px(1024.), px(768.)));
        core.mount_root(&Root::new::<ShellWithCollapsibleSider>(|| ()));
        let batch = core.commit().unwrap();
        let trigger_id = batch
            .items
            .iter()
            .find_map(|item| match item {
                MountItem::Events { id, events } if events.contains(EventKind::Press) => Some(*id),
                _ => None,
            })
            .expect("sider trigger should mount with Press event");
        assert!(core.component_event(trigger_id, EventKind::Press, &EventPayload::None));
        let updated = core.commit().unwrap();
        assert!(!updated.items.is_empty());
    }
}
