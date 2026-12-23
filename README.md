<p align="center">
  <img src="assets/FoxDenLab.svg" alt="FoxUI 徽标" width="192" height="192">
</p>

# FoxUI-nsh

FoxUI · STRATOCARD 的原生 Rust 组件库。桌面优先，依赖 `nsh-core` / `nsh-base` 0.9，无业务状态、图像引擎或网络依赖。冰川和 Koro 两套配色均支持明亮、暗黑、描边与无边框。字体、图标与主题在编译时嵌入，无需在系统安装字体。

## 在同级项目中使用

先将仓库克隆到宿主项目的同级目录。在包含宿主项目的父目录执行 `gh repo clone KenRouKoro/FoxUI-nsh foxui-nsh`，然后在宿主的 `Cargo.toml` 中加入依赖。

```toml
[dependencies]
foxui-nsh = { path = "../foxui-nsh" }
```

默认内嵌 Departure Mono 和 IBM Plex Sans SC 的 Regular、Medium、Bold、Text、Light 五档字重。只使用组件库常规字重的应用可在依赖中设置 `default-features = false`，省去 Text 和 Light 两个字重，保留所有字形和绘图字体。需要单独启用这两个字重时可打开 `extra-font-weights`。

将应用 `nsh.json` 的 `theme` 指向 `../foxui-nsh/theme.json`。在根组件初始化时调用一次 `foxui_nsh::install(false)`，之后调用 `foxui_nsh::appearance(true)` 切换暗黑。`true` 表示暗黑，`false` 表示明亮。

```rust
use foxui_nsh::{column, form, number, unit};
use nsh_core::prelude::*;

fn inspector() -> impl IntoElement {
    let width = signal(28_u32);
    column().child(form("线宽", number(
        "线宽", || (2, 160, 1), move || width.get(), move |v| width.set(v),
    ).suffix(unit("px"))))
}
```

在关于页等位置用 `foxui_nsh::logo(192.)` 显示 [FoxUI 徽标](assets/FoxDenLab.svg)。徽标随主题切换颜色，也可以通过 `foxui_nsh::LOGO_SVG` 读取内嵌的 SVG 源码。

界面图标取自 [Google Material Icons Outlined](https://github.com/google/material-design-icons/tree/10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7/src)。用 `foxui_nsh::icon(Icon::Search, 18.)` 显示图标，或用 `Icon::Search.markup()` 获取 SVG。[icons](icons) 中的文件以 `Icon` 枚举项命名，文件内注释记录上游目录，对应 `src/<目录>/materialiconsoutlined/24px.svg`。原始图形保留，根元素添加 `fill="currentColor"` 以跟随控件文字颜色。

## Koro 暖橙配色

Koro 参考 [KoroStudio](https://korostudio.cn/zh_cn) 的默认配色，明亮模式用白色卡片和暖灰画布，暗黑模式用深棕纸面。保留 `nsh.json` 中的 `theme.json` 路径，在根组件初始化时选用 Koro。

```rust
use foxui_nsh::{Frame, Palette, install_with_palette};

install_with_palette(false, Frame::Borderless, Palette::Koro);
```

已初始化的应用可直接调用 `foxui_nsh::set_palette(Palette::Koro)`，用 `Palette::Glacier` 恢复默认蓝色。切换配色保留当前明暗和边框，`appearance` 和 `set_frame` 也会保留当前配色。需要单独获取完整主题时，使用 `Palette::Koro.tokens(Frame::Outlined)`。

## 描边与无边框

`install(night)` 继续使用默认描边。要从偏好初始化，改用 `install_with_frame(night, Frame::Borderless)`。运行中调用 `set_frame(Frame::Outlined)` 或 `set_frame(Frame::Borderless)` 切换，不需要重建控件或重新加载字体。`appearance(night)` 单独控制明暗。

[borderless.json](borderless.json) 以 `theme_overrides` 叠加到 [theme.json](theme.json)，根据 Web FoxUI 的冰川和暗夜变体切换底色、控件反馈和滚动条。自定义容器使用 `.border(frame_width)` 或 `.border(hairline)`，通过 `.bg(|| role("nested"))` 设置卡片内的次级表面。嵌套于纸面的卡片可直接使用 `inset_group()`。要求切换时保持内部可用尺寸的画布容器可配合 `.p(|| frame_padding(8.))`，将省去的边框换成等宽留白。原生输入使用 `field_box(field(...).label(...))`，宽度、弹性和最小尺寸设置在外层，编辑、选择和输入法事件仍由原生输入处理。无边框聚焦时底部 2pt 强调线从中心展开。自定义组合输入可用 `focus_box(control_motion(control).style_with(field_surface).hover(field_hover).focus_within(flat_field_focus))`。

## 过渡

`surface_motion` 用于纸面和主题变换，`control_motion` 用于控件变色。连续的等宽分段使用 `segments(count, index)`，内部放置 `segment_tab`，每个按钮保留选中、禁用和键盘操作。独立按钮可继续使用 `segment`。菜单通过 `popup_surface` 和 `popup_hidden` 设置进入及退出，新增内容可用 `enter(view(), 180., 6.)`。组件遵循宿主 NSH 渲染环境的 `reduce_motion`，无须应用逐帧驱动。

## 布局系统

见 [src/layout](src/layout/mod.rs)。参考 Naive UI 的布局控件与默认约定，全套保持 FoxUI 直角、无阴影、双框架自适应。

| 组件 / 工具 | 默认行为与用途 |
| --- | --- |
| `flex()` / `space()` | 默认横向、自动换行、`SpaceSize::Medium`（列 12pt / 行 8pt）；`space()` 默认交叉轴居中对齐。提供 `spacer()` 与 `container(ContainerSize::Lg)`。 |
| `grid()` / `grid_item()` | 默认 24 列、`ResponsiveMode::SelfWidth`（断点 `0/640/1024/1280/1536/1920`），支持 `.cols_spec("1 s:2 m:3 l:4")`、`.auto_fill(min_w)`、`.dense()`、`span=0` 隐藏、精确 `offset` 与 `suffix`。 |
| `layout()` / `layout_header()` / `layout_sider()` / `layout_content()` / `layout_footer()` | 支持任意嵌套，含侧栏时调用 `.has_sider()`。侧栏默认 272pt / 48pt，支持受控与非受控、`Width`/`Transform` 折叠、`Bar`/`Arrow` 触发器、`bordered` 与 `inverted`。 |
| `split()` / `h_split()` / `v_split()` / `split_pane()` / `split_two()` | 封装 `nsh_base::resizable`，提供直角拖拽手柄、悬停/按压高亮与键盘无障碍调节。 |
| `divider()` | 水平/垂直分隔线，支持 `.dashed()`、`.title(...)` 与 `.title_placement(TitlePlacement::Left/Center/Right)`；随框架自动切换 2pt / 1pt。 |

## 滚动条

[滚动条](src/scrollbars.rs) 使用 `nsh-base` 的 Scrollbar，位置、长度、拖动、点击轨道定位和无溢出时隐藏均由 NSH 处理。明暗共用 `sb-track`、`sb-track-border`、`sb-thumb`、`sb-thumb-hover`、`sb-thumb-active` 五个语义色。`install` 一次性设置 8pt 容器轨道，普通滚动视图、列表和多行输入无需重复配置；显式关闭滚动条的视图不受影响。

| 使用场景 | 方式 |
| --- | --- |
| 页面常驻 10pt | `scroll().scrollbar(FixedTrack::Page.theme())` |
| 容器常驻 8pt | 默认，也可显式 `.scrollbar(FixedTrack::Panel.theme())`，两种固定轨道均支持 `.horizontal()` |
| 自适应浮条 | `adaptive_scroll(scroll().child(content), Axis::Vertical, "结果滚动条").flex_1()`，横向改用 `Axis::Horizontal` 并给外层定高 |

`Axis` 来自 `nsh_core::geometry`。自适应封装会绑定滚动视图的轴向、引用和指示器，勿另设 `.element_ref()`、`.scrollbar()` 或 `.horizontal()`。尺寸与外距给返回的容器，内容内距给滚动视图内的子项。浮条不占布局空间，交互控件应避开边缘的 9pt 轨道和 2pt 内缩。固定轨道同样由 NSH 叠在视口边缘，文本右侧要留足内距。

## 数据控件

固定选项使用 `choose`、`pick` 或 `gated_pick`。可输入的下拉框使用 `combobox_field(picker, trigger_id)`，传入已配置选项、值、名称和查询回调的 `nsh_base::combobox()`。组件负责 `on_open_change` 和右侧整块箭头按钮，`trigger_id` 用于测试命中范围。鼠标展开或点选后收起时释放焦点，纯键盘操作保留焦点。Tab 和 Shift+Tab 继续交给 NSH 移动焦点。

见 [src/data.rs](src/data.rs)。调用方传入数值读取函数和更新函数，不要在读取函数内写状态。

| 组件 | 契约 |
| --- | --- |
| `number` | 受控非负整数输入。边界回调给出 `(min, max, step)`，支持上下键、Page Up/Down、右侧步进区；输入态可暂时为空，回车或失焦时按边界收敛。可用 `.disabled(...)` 和 `.suffix(unit("px"))`。 |
| `value_slider` / `range_field` | 数值滑杆 / 自带字段名与读数的零起点滑杆。调用方指定步长或上限。 |
| `zoom_control` | 以整数百分比绑定，滑杆按 1% 移动，数字输入按指定步长增减。最后一个回调交给宿主重置缩放和平移。父容器需给滑杆预留宽度。 |
| `color_strip` | 预设色、当前色与 HEX 输入。颜色为 `0xRRGGBB`，不含透明度。无效输入回退，调用方提供提示回调。 |

[基本控件](src/lib.rs) 包括卡片、按钮、图标、分段、开关、输入框、选择器及文字等级。颜色、字体和动效遵循 [DESIGN.md](DESIGN.md)。分发时附上 `fonts/*-LICENSE.txt` 和 `icons/LICENSE`。

`theme_toggle` 用单个日月按钮切换明暗，图标与可访问名称表示目标模式。`edit_menu_host()` 在窗口根组件里、创建字段前调用一次，返回的浮层挂在该窗口下。`field`、`masked_field` 和色板 HEX 框会直接在输入控件上接管右键事件，保留输入法、快捷键与粘贴处理。密钥字段用 `masked_field` 传入遮蔽状态，遮蔽时禁用剪切与复制。不要另行覆盖这些字段的 `element_ref` 和 `on_selection_change`。NSH NumberInput、ComboBox 内部的字段不经过这个绑定。

## 独立验证

```powershell
cargo fmt -- --check
cargo check --locked
cargo test --locked
```

库不要求 FoxImage 源码。宿主使用自己的 `Cargo.lock`；布局和输入联调由宿主的 NSH 无窗口测试覆盖。

## 许可证

FoxUI-nsh 的原创代码和主题采用 GNU 宽通用公共许可证第 3 版（`LGPL-3.0-only`）。请一并阅读 [LGPLv3](LICENSE) 和它引用的 [GPLv3](licenses/GPL-3.0.txt)。分发静态链接本库的应用时，请参阅 LGPLv3 第 4 条，保留许可说明，并提供用户修改本库后重新链接应用所需的材料。

以下内嵌资源保留原许可，分发时请随附各自的声明。

| 资源 | 许可证 |
| --- | --- |
| IBM Plex Sans SC | [SIL Open Font License 1.1](fonts/IBMPlexSansSC-LICENSE.txt) |
| Departure Mono | [SIL Open Font License 1.1](fonts/DepartureMono-LICENSE.txt) |
| Google Material Icons Outlined | [Apache-2.0](icons/LICENSE) |
