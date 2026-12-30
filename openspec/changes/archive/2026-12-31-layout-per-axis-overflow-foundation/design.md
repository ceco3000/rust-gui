# Design

## Context

上一轮已公开四变体 `Overflow::{Visible, Hidden, Scroll, Auto}`、`ScrollOffset { x, y }` 与 `compute_layout_with_scroll_offsets`，并建立正常流滚动端口、嵌套滚动、粘性/固定组合、最终视觉裁剪和运行时 `Wheel` 状态。当前限制是 `Style`、`LayoutNode` 与全部滚动/裁剪路径只保留单个 `overflow` 值，无法让两个轴采用不同模式。

本轮在不破坏既有单值 API、单个 `clip_rect: Rect` 和现有 CPU/GPU 消费契约的前提下，把样式声明、布局计算与交互状态改成逐轴权威语义；旧 `overflow` 字段继续保留为兼容入口和聚合投影。

## Goals / Non-Goals

**Goals:**

- 公开 `Style.overflow_x` / `Style.overflow_y` 与 `LayoutNode.overflow_x` / `LayoutNode.overflow_y`，并定义旧字段的确定投影。
- 以编译期宏处理和确定性的 `apply_over` 顺序实现 `overflow` 简写与轴长属性的级联覆盖。
- 让每轴独立决定裁剪、滚动范围、偏移归一化、嵌套累计、粘性求解、固定隔离与可见性。
- 用逐轴区间求交合成单个 `clip_rect`，避免单轴裁剪误裁另一轴。
- 让 `Wheel.delta.x` 与 `delta.y` 可分别滚动两个不同祖先，并保持事件整体有限性、无点击和无焦点副作用。
- 保持零偏移、单值 `overflow`、既有定位、垂直切片与双后端像素基线兼容。

**Non-Goals:**

- 不实现滚动条、滚动条占位、惯性、平滑、吸附、滚轮平台映射、滚动链传播、滚动事件消息或键盘滚动。
- 不实现 `overflow: clip`、`clip-path`、CSS `transform`/`translate`、网格、增量布局、稳定跨修订节点身份、原生窗口、IME、pointer capture 或完整无障碍。
- 不改变 `Overflow` 四变体、`ScrollOffset` 字段与有限归一化上限，也不引入运行期解析器、新依赖、反向边、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 逐轴样式字段与单条 Style 解析

`Style` 保持 `overflow: Option<Overflow>`，并新增：

```rust
pub overflow_x: Option<Overflow>,
pub overflow_y: Option<Overflow>,
```

三个字段缺省为 `None`。当调用方直接构造或查询一条 `Style` 时，权威轴值按以下顺序解析：

1. 该轴长属性 `overflow_x` / `overflow_y`；
2. `overflow` 简写；
3. `Overflow::Visible`。

因此程序化设置 `Style { overflow: Some(Hidden), overflow_x: Some(Visible), .. }` 在同一条样式内得到 x=`Visible`、y=`Hidden`。如只设置 `overflow: Some(Scroll)`，两轴均为 `Scroll`。不增加新的枚举或非公开时间戳字段。

### 2. 跨规则与规则内覆盖顺序

`Style::apply_over` 按规则出现顺序合并：后规则设置某轴长属性时只覆盖该轴并保留另一轴；后规则设置 `overflow` 简写时覆盖两轴并重置较早的轴值，若该后规则同时带轴长属性，则在同一 `Style` 内仍由轴长属性优先。实现必须把后出现简写后的有效两轴都更新，不能简单保留旧的 `overflow_x` / `overflow_y` 而让旧长属性泄漏。

`style!` 在编译期看到同一条规则内的声明顺序，并按源码顺序折叠：遇到 `overflow` 简写即同时更新两轴，遇到 `overflow-x` / `overflow-y` 只更新对应轴。例如 `overflow-x: visible; overflow: hidden` 最终两轴均为 `Hidden`，而 `overflow: hidden; overflow-x: visible` 得到 x=`Visible`、y=`Hidden`。宏把折叠后的结果展开为 `Style` 字段字面量与 `None`；不接受 `clip`、空值、大小写偏差、额外 token、未知关键字或运行期解析。

### 3. LayoutNode 权威字段与兼容投影

`LayoutNode` 新增 `pub overflow_x: Overflow` 与 `pub overflow_y: Overflow`，二者是布局计算、裁剪、滚动、粘性、固定、显示和命中的唯一权威来源。保留 `pub overflow: Overflow` 供旧调用方读取，并定义为确定性的保守聚合投影：

- 两轴相同时，投影为该值；
- 两轴不同时，按 `Scroll > Auto > Hidden > Visible` 的优先级选择较强的行为，确保旧读者不会把任一轴的裁剪或滚动误报为完全可见。

混合轴场景的规格与测试必须读取 `overflow_x` / `overflow_y`；`overflow` 不得反向驱动布局行为，也不得在每次查询时重新解析样式。

### 4. 四变体逐轴语义

每个轴独立按以下规则判定：

- `Visible`：该轴不裁剪、不滚动，该轴最大滚动范围恒为 `0`。
- `Hidden`：该轴只裁剪，不滚动，该轴最大滚动范围恒为 `0`。
- `Scroll` / `Auto`：该轴可裁剪并滚动，无滚动条；本轮两者采用相同几何与交互规则。

容器自身永远不应用自己的 overflow，只影响后代；容器一个轴为 `Visible` 时，即使后代沿该轴超出其边框也不会被该容器在该轴裁剪。

### 5. 逐轴滚动范围、偏移与嵌套累计

`ScrollOffset` 仍为 `{ x, y }`，`compute_layout` 仍等价零偏移，公开显式入口仍为 `compute_layout_with_scroll_offsets(&BTreeMap<Vec<usize>, ScrollOffset>)`。对每个容器分别计算两轴：

- 仅当该轴为 `Scroll` 或 `Auto` 时，以容器该轴正常流边框范围为滚动端口，统计参与正常流的后代在该轴的基础边框范围，得到 `max_scroll = max(0, content_extent - port_extent)`；排除固定子树、绝对脱离正常流子树与所有相对/粘性视觉偏移。
- 对传入偏移逐轴归一化：非有限值归零、负值归零、正值先钳制到 `MAX_LAYOUT_EXTENT`，再钳制到该轴 `max_scroll`；不可滚动轴强制为 `0`。
- 偏移只进入最终视觉阶段，按轴沿嵌套祖先累计；容器自身不因自己的偏移移动，另一个轴保持该轴的累计结果。正常流输入、尺寸、兄弟、父子关系、`source_path`、节点身份与层叠顺序不变。

### 6. 逐轴有效裁剪与单个 clip_rect

有效裁剪内部以 x、y 两个区间分别维护，初始均为目标视口区间。沿祖先路径传播时，对每个裁剪容器：

- x 轴非 `Visible` 时，才把当前 x 区间与该祖先最终视觉 `border_box` 的 x 区间求交；x 为 `Visible` 时保留当前 x 区间。
- y 轴非 `Visible` 时，才把当前 y 区间与同一祖先边框盒的 y 区间求交；y 为 `Visible` 时保留当前 y 区间。
- `Position::Sticky` 不重置区间；进入 `Position::Fixed` 时两轴区间同时重置为目标视口，从而隔离祖先两轴裁剪。

节点自身的裁剪不作用于节点自身。最终把两个区间合成为唯一的 `Rect` 型 `clip_rect`；任一轴交集宽度或高度非正时归一化为确定空矩形。节点可见要求最终视觉 `border_box` 与有效裁剪在 x、y 两轴均具有正面积交集。由于单轴裁剪必须保留另一轴区间，内建实现不能用普通二维 `Rect::intersection` 直接与只裁剪一个轴的祖先边框盒求交；应使用逐轴条件求交或等价的安全辅助逻辑。

### 7. 粘性与固定定位的逐轴组合

粘性节点在每个轴上独立寻找最近的同轴可滚动祖先：找到时使用该祖先的该轴滚动后视口、滚动后节点正常流几何、滚动后父内容盒与该轴偏移；未找到时使用目标视口和零滚动。既有同轴优先级、百分比、空区间零位移与非有限 inset 规则不变。粘性节点不重置裁剪基准，最终视觉位移只在最终阶段累计并受各轴裁剪约束。

固定节点始终以目标视口为包含块，进入固定节点时同时重置 x/y 裁剪基准与滚动隔离。固定子树逃逸祖先两轴滚动与裁剪；固定节点自身的 `overflow_x` / `overflow_y` 仍按轴裁剪和滚动其内部后代，内部嵌套固定节点再次重置。

### 8. 运行时滚轮与同步

`InputEvent::Wheel { position, delta }` 保持公开签名。处理顺序：

1. 检查 `position.x`、`position.y`、`delta.x`、`delta.y` 全部有限；任一非有限则整个 `Wheel` 无效且不改变任何状态或布局。
2. 通过当前 `LayoutTree::hit_test(position)` 获取目标；无命中则不改变状态。
3. 对 x 轴从目标自身沿 `parent` 链查找最近 `overflow_x` 为 `Scroll`/`Auto` 的节点；对 y 轴独立执行同样查找。两个轴可以选中不同容器。
4. 对有命中祖先且非零的有限增量，按 `source_path` 累加对应轴，按该轴滚动范围重新归一化并重算布局；正的 `delta.x` / `delta.y` 增加该轴滚动偏移，使内容沿负轴方向移动。一个轴没有可滚动祖先不影响另一轴。
5. `Wheel` 始终返回空消息，不形成点击、不改变焦点、不清除或替换按下状态，也不生成滚动事件消息。

运行时继续以 `BTreeMap<Vec<usize>, ScrollOffset>` 保存状态。`sync` 对每个旧 `source_path`：若新视图中节点存在且至少一个轴为 `Scroll`/`Auto`，保留键并逐轴按新范围重新钳制，其中不可滚动轴归零；若节点消失或两轴均不可滚动，则移除该键。旧 `LayoutNodeId` 不作为键。

### 9. 数值安全、兼容性与文档

所有范围、偏移累计、区间求交与最终几何继续使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`；任何公开几何不得含 `NaN`/无穷、负宽高或越界内容盒。默认、单值 `overflow` 与零偏移结果必须与改动前一致；混合轴场景生成同一 `DisplayList` 供 CPU/GPU 消费并在既有容差内一致。

实现完成后将语言、几何、架构、蓝图与验证文档同步到版本 `1.11`，记录逐轴语法、级联顺序、兼容投影、逐轴裁剪/滚动/滚轮规则、实际验证结果与未实现边界，并移除把已归档滚动变更仍称为 active 的过期声明。

## Risks / Trade-offs

- [兼容投影可能掩盖混合轴细节] → 文档与规格明确 `LayoutNode.overflow` 仅为保守聚合，混合轴调用方必须读取权威轴字段，并通过测试锁定投影规则。
- [单个 `clip_rect` 表达两轴裁剪] → 使用逐轴区间求交再合成单个矩形，不改变公开类型；若任一轴为空则统一归一化为空交集。
- [不同轴命中不同滚动祖先] → 两个增量独立更新，调用方无法用单一容器解释一次滚轮；这是逐轴语义的直接结果，按轴查询布局与偏移即可确定。
- [逐轴粘性视口不同] → x/y 可分别参考不同滚动祖先，复杂度高于单容器模型，但保持每轴独立、有限且可重复验证。
- [无滚动条与完整 CSS 耦合] → 本轮只补齐基础逐轴几何与滚轮状态，不将能力夸大为完整 CSS 溢出系统或产品级控件。
