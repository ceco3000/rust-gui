# Change: 建立滚动容器与确定性滚动偏移基础

## Why

当前布局系统已经具备 `LayoutTree`、正常流像素盒模型、静态 `overflow: hidden` 裁剪、基础 `z-index` 层叠、相对/绝对/固定/粘性定位以及无窗口交互运行时，但 `Overflow` 仍只有 `Visible` 与 `Hidden`，没有滚动容器、滚动偏移输入、滚动范围或滚轮驱动的滚动状态。粘性定位也因此只能依据静态目标视口和未滚动正常流几何求解，蓝图第 6.4 节与已归档变更仍把完整滚动容器语义列为缺口。

本轮建立确定、可验证的无滚动条滚动容器基础：扩展 `Overflow` 与 `style!` 编译期语法，公开 `ScrollOffset` 与显式滚动布局入口，按稳定 `source_path` 对 `Scroll`/`Auto` 容器施加有限、可钳制的滚动偏移，并让滚动后的最终几何统一驱动裁剪、可见性、显示列表、命中、粘性求解和交互运行时滚轮事件。本轮不实现滚动条、惯性/吸附、滚动事件消息、分轴 overflow 或完整 CSS 滚动系统。

缺省 `overflow`、`Visible`、`Hidden` 与零滚动偏移场景的正常流布局、最终几何、显示列表、命中与 CPU/GPU 像素基线必须保持兼容。

## What Changes

- 将 `rgui_lang::Overflow` 扩展为 `{Visible, Hidden, Scroll, Auto}`，保持 `Debug + Clone + Copy + PartialEq + Eq`、根模块重导出、`Style.overflow: Option<Overflow>` 与逐字段 `apply_over` 级联契约不变。
- 扩展 `style!` 编译期解析，大小写敏感地接受 `overflow: visible|hidden|scroll|auto` 并直接展开枚举字面量；空值、`clip`、错误大小写、额外 token、`overflow-x`/`overflow-y` 与未知关键字继续编译失败，不引入运行期解析。
- 在 `rgui_lang` 公开 `ScrollOffset { x: f32, y: f32 }` 并由根模块重导出，支持 `Debug + Clone + Copy + PartialEq + Default`；非有限分量归一化为 `0.0`，负值钳制为 `0.0`，正值按 `MAX_LAYOUT_EXTENT` 与容器滚动范围钳制。
- 保持 `compute_layout` 兼容并等价于零滚动偏移；新增显式入口 `compute_layout_with_scroll_offsets`，使用确定有序的 `BTreeMap<Vec<usize>, ScrollOffset>` 以稳定 `source_path` 指定滚动偏移，不依赖 `LayoutNodeId` 或无序迭代。
- 定义 `Visible` 不裁剪不滚动、`Hidden` 只裁剪不滚动、`Scroll` 与 `Auto` 可滚动并裁剪后代的统一语义；本轮不绘制滚动条，`Scroll` 与 `Auto` 使用相同可滚动容器规则。
- 滚动范围由容器正常流后代的基础 `border_box` 几何确定并排除固定子树、绝对脱离正常流子树及所有相对/粘性视觉偏移；范围为 `[0, max_scroll]`，无溢出、空范围或禁用滚动的容器产生零偏移；滚动端口与裁剪沿用最终 `border_box` 近似。
- 滚动偏移只进入最终视觉阶段：平移容器内正常流、相对、绝对与粘性后代，嵌套滚动偏移逐层累计，容器自身不因自身偏移移动；不改变正常流输入、父子关系、`children`、`source_path`、节点身份、`stacking_order`、正常流尺寸或兄弟位置。
- 粘性节点位于滚动容器内时，以最近滚动容器滚动后的视口、滚动后的节点正常流几何与滚动后的父内容盒约束求解，仍受该滚动容器裁剪；无滚动容器时保持现有目标视口与未滚动正常流求解规则。
- `Position::Fixed` 节点及其固定子树不继承祖先滚动偏移和滚动容器裁剪，嵌套固定节点重新以目标视口为包含块；固定子树内部自己的滚动容器仍独立生效。
- 裁剪、可见性、显示列表与命中统一消费滚动后的最终几何；`Scroll`/`Auto` 容器不裁剪自身，仅用最终 `border_box` 裁剪后代，固定节点仍重置裁剪基准。
- 交互运行时新增 `InputEvent::Wheel { position: Point, delta: Point }`：非有限输入安全忽略；命中后沿父链查找最近的可滚动容器，按 `source_path` 累加并钳制滚动偏移、重算布局，返回空消息；滚轮不形成点击、不改变焦点；`sync` 保留仍存在且仍可滚动的滚动键并清除消失键。
- 补充公开类型、宏通过/失败、滚动范围与钳制、嵌套累计、正常流不变量、粘性与固定组合、裁剪/显示/命中、滚轮重放、极端数值与 CPU/GPU 双后端测试；实现完成后更新语言、几何、架构、蓝图第 6.1/6.4 节、成熟度/版本表（推进到 `1.10`）和验证文档。

明确不纳入本轮：滚动条绘制与尺寸占位、惯性滚动、平滑动画、滚轮加速/平台映射、滚动链传播、滚动吸附、滚动事件绑定或消息、`scroll` 键盘控制、分轴 `overflow-x`/`overflow-y`、`clip-path`、完整 CSS 滚动包含块条件、`transform`/`translate`、网格布局、增量布局、稳定跨修订节点身份、原生窗口、IME、pointer capture、异步调度与完整无障碍；不引入新 crate/第三方依赖、运行期 HTML/CSS/JS 解析器、JIT、tracing GC、`unsafe` 或反向依赖。

## Capabilities

### New Capabilities

- `layout-scroll-container`: 定义四变体 `Overflow` 与 `style!` 扩展、公开 `ScrollOffset` 与归一化、显式滚动布局入口、`Hidden`/`Scroll`/`Auto` 语义、滚动范围与嵌套累计、滚动后最终几何、粘性与固定组合、裁剪/显示/命中一致性、无窗口滚轮交互、数值安全、双后端一致性与版本 `1.10` 文档证据。

### Modified Capabilities

- `layout-overflow-clipping`: 将 `Overflow` 与宏语法扩展到四个变体，明确 `Hidden` 仅裁剪、`Scroll`/`Auto` 在最终边框盒裁剪前施加滚动偏移，并更新显示、命中与迭代边界。
- `layout-tree-foundation`: 将零偏移兼容入口、显式有序滚动布局入口、滚动后最终裁剪/可见性/层叠、显示与命中消费、双后端兼容和版本 `1.10` 纳入布局树真值契约。
- `layout-sticky-positioning`: 明确滚动容器内粘性求解使用滚动后的视口、节点正常流几何与父内容盒，滚动偏移与粘性位移在最终视觉阶段共同累计并受滚动容器裁剪。
- `layout-fixed-positioning`: 明确固定节点及固定子树隔离祖先滚动偏移与滚动容器裁剪，固定子树内部自己的滚动容器仍独立工作。
- `layout-relative-positioning`: 明确相对偏移与祖先滚动偏移在最终视觉阶段共同累计而不回写正常流，并更新滚动后的裁剪与可见性契约。
- `layout-absolute-positioning`: 明确滚动偏移不改变绝对定位包含块与求解输入，只在最终视觉阶段作用于非固定绝对后代。
- `headless-interaction-runtime`: 新增有限 `Wheel` 输入、最近可滚动祖先选择、按 `source_path` 保存并钳制滚动偏移、重算布局、跨 `sync` 保留/清理滚动键，以及滚轮不点击不改焦点的契约。

## Impact

- `rgui-lang`: `style.rs` 扩展 `Overflow` 并公开 `ScrollOffset`；`layout.rs` 增加滚动范围求解、确定性偏移钳制、滚动累计、粘性滚动组合、固定隔离与最终几何消费；`lib.rs` 重导出 `ScrollOffset` 与 `compute_layout_with_scroll_offsets`。
- `rgui-macros`: `css.rs` 扩展 `OverflowSpec` 与 `overflow` 编译期解析以接受 `scroll`/`auto`，保持非法输入诊断与重复声明覆盖顺序。
- `rgui-runtime`: `input.rs` 增加 `Wheel` 事件；`runtime.rs` 持有按 `source_path` 索引的滚动偏移表，在创建、同步、滚轮派发与布局复核时调用滚动布局入口。
- 测试与组件: 新增样式/宏、滚动布局、嵌套滚动、粘性组合、固定逃逸、裁剪/显示/命中、运行时重放、数值安全与 CPU/GPU 一致性测试；更新原先断言 `overflow: scroll` 或 `overflow: auto` 编译失败的测试。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，将版本推进到 `1.10`，明确滚动容器基础能力和仍未实现的滚动条、分轴溢出与完整 CSS 滚动能力；依赖方向、组件边界和安全红线保持不变。
