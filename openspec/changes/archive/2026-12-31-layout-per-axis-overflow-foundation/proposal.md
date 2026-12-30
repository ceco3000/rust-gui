# Change: 建立逐轴 Overflow 与确定性逐轴滚动基础

## Why

当前布局系统已经具备四变体 `Overflow`、显式 `ScrollOffset`、确定性滚动布局入口、粘性与固定定位、最终视觉裁剪、显示列表、命中测试以及无窗口运行时滚轮处理，但每个容器只能通过单个 `overflow` 同时控制两个轴。调用方无法表达“仅横向滚动”或“横向裁剪、纵向可见”等常见布局约束，滚轮事件也只能把两个增量交给同一个可滚动祖先。

蓝图与上一轮滚动容器变更把分轴 `overflow-x` / `overflow-y` 明确列为下一项基础缺口。本轮建立逐轴样式、逐轴滚动范围与钳制、逐轴裁剪交集、逐轴粘性与固定隔离，以及按滚轮分量分别查找祖先的确定性语义，同时保持旧单值 API 和零偏移场景兼容。本轮不绘制滚动条，也不扩展为完整 CSS 滚动系统。

## What Changes

- 在 `rgui_lang::Style` 新增 `overflow_x: Option<Overflow>` 与 `overflow_y: Option<Overflow>`，保留 `overflow: Option<Overflow>` 作为两轴简写；程序化解析遵循轴字段 → `overflow` 简写 → `Visible`。
- 明确跨规则级联顺序：后出现的长属性只覆盖对应轴，后出现的 `overflow` 简写覆盖两轴并重置较早的轴值；同一条 `style!` 规则按源码顺序执行相同覆盖关系。
- 扩展 `style!` 编译期解析，大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible|hidden|scroll|auto`，继续拒绝 `clip`、空值、错误大小写、额外 token 与未知关键字，不引入运行期解析。
- 在 `LayoutNode` 新增权威字段 `overflow_x` 与 `overflow_y`；保留 `overflow` 作为确定性的兼容聚合投影，混合轴消费方必须读取轴字段。
- 定义四变体的逐轴语义：`Visible` 该轴不裁剪不滚动；`Hidden` 该轴只裁剪不滚动；`Scroll` 与 `Auto` 该轴裁剪并滚动且不绘制滚动条。
- 保持 `ScrollOffset { x, y }`、单个 `Rect` 型 `clip_rect`、`compute_layout` 与 `compute_layout_with_scroll_offsets` 的公开签名不变；滚动范围、偏移归一化、累计、粘性约束与固定隔离按轴独立计算。
- 有效裁剪从目标视口开始，对每个裁剪祖先只在其需要裁剪的轴上与最终边框盒逐轴求交，再合成为单个 `clip_rect`；单轴裁剪不得用普通二维 `Rect::intersection` 误裁另一轴。节点可见要求最终边框盒与有效裁剪在两轴均具有正面积交集。
- 滚轮 `Wheel.delta.x` 与 `delta.y` 分别沿目标父链查找最近的可滚动祖先，二者可以是不同容器；任一坐标字段非有限时整个事件无效。滚轮始终返回空消息，不形成点击、不改变焦点、不清除按下状态。
- `sync` 中只要节点的任一轴仍为 `Scroll`/`Auto`，就保留其 `source_path` 滚动键并按新布局逐轴重新钳制；两轴均不可滚动或节点消失时移除该键。
- 补充样式与宏、布局逐轴滚动、嵌套累计、单轴裁剪、粘性/固定组合、显示/命中、滚轮独立轴、同步、极端数值与 CPU/GPU 双后端测试；实现后更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`，推进版本至 `1.11` 并修正其中仍把已归档滚动变更描述为 active 的过期声明。

明确不纳入本轮：滚动条绘制与尺寸占位、惯性/平滑/吸附滚动、滚动事件或键盘滚动、`overflow: clip`、`clip-path`、CSS `transform`/`translate`、完整 CSS scroll coupling 与滚动链、网格布局、增量布局、稳定跨修订节点身份、原生窗口、IME、pointer capture、异步调度与完整无障碍；不引入新 crate/第三方依赖、运行期解析器、JIT、tracing GC、`unsafe` 或反向依赖。

## Capabilities

### New Capabilities

- `layout-per-axis-overflow`: 定义 `overflow_x`/`overflow_y` 公开字段与编译期语法、单规则和跨规则级联顺序、逐轴四变体语义、逐轴滚动范围与偏移、逐轴裁剪与可见性、逐轴滚轮目标选择、同步键存活规则、兼容投影、数值安全、双后端一致性与版本 `1.11` 文档证据。

### Modified Capabilities

- `layout-overflow-clipping`: 纳入逐轴裁剪、单轴求交与单 `clip_rect` 合成，确保另一轴可见时不被普通二维交集误裁。
- `layout-scroll-container`: 将滚动范围、偏移归一化、累计、粘性、固定隔离、显示与命中改为逐轴独立，并更新运行时滚轮与 `sync` 语义。
- `layout-tree-foundation`: 公开 `LayoutNode` 轴字段与兼容投影，统一表达逐轴有效裁剪、可见性、最终几何和数值安全约束。
- `layout-sticky-positioning`: 粘性求解按轴选择同轴最近可滚动祖先、滚动后视口与父内容盒约束，并保持逐轴裁剪和固定隔离。
- `layout-fixed-positioning`: 固定节点在进入时同时重置两轴裁剪基准并隔离祖先两轴滚动偏移，自身内部 overflow 仍按轴独立生效。
- `layout-relative-positioning`: 相对视觉平移与祖先逐轴滚动累计独立组合，不回写正常流，并驱动逐轴裁剪、显示与命中。
- `layout-absolute-positioning`: 绝对定位包含块与求解输入不受逐轴滚动影响，非固定后代在最终视觉阶段按轴累计并消费逐轴裁剪。
- `headless-interaction-runtime`: 更新有限滚轮输入、分轴祖先查找、按 `source_path` 保存与重放逐轴偏移，以及 `sync` 对任一轴仍可滚动键的保留规则。

## Impact

- `rgui-lang`: 扩展 `Style` 与 `LayoutNode` 的轴字段；更新样式解析与 `apply_over` 级联；将滚动范围、偏移归一化、滚动累计、粘性求解、固定隔离、有效裁剪与可见性改为逐轴计算，保持既有公开布局函数签名。
- `rgui-macros`: 扩展 `style!` 对 `overflow-x`、`overflow-y` 的编译期解析和规则内源码顺序覆盖，保持非法输入诊断。
- `rgui-runtime`: 保持 `InputEvent::Wheel` 与 `BTreeMap<Vec<usize>, ScrollOffset>` 公开形态，改为按增量分量分别查找祖先、更新并钳制，更新同步存活判断。
- 测试与组件: 新增逐轴样式级联、宏覆盖顺序、每轴独立范围/偏移/裁剪、跨轴不同祖先滚轮、单轴粘性与固定、同步保留规则、极端数值与 CPU/GPU 一致性测试；保持既有单值 `overflow` 用例兼容。
- 文档与治理: 更新语言、几何、架构、蓝图、版本与验证文档至 `1.11`，清理过期 active 声明，并明确滚动条、惯性与完整 CSS 滚动耦合等仍不在范围内。
