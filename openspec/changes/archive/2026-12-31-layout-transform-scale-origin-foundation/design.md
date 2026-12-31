# Design

## Context

版本 `1.14` 的最终视觉阶段位于 `rgui-lang/src/layout.rs` 的 `apply_visual_geometry`。它以 `compute_scrolled_base_borders` 生成的 `scrolled_base` 为输入，用后进先出遍历传递 `(node, parent_x, parent_y, inherited_clip)`：固定节点在无有效 `transform` 祖先时重置祖先滚动、视觉位移与裁剪；普通路径把祖先累计平移、相对偏移、粘性位移和自身 `translate` 相加，然后计算最终 `border_box`/`content_box`、祖先裁剪交集中的 `clip_rect` 与 `visible`，并由 `overflow`/`overflow_clip_margin` 生成子级裁剪。

加入 `Scale` 与 `transform-origin` 后，平移与缩放不再可以只表示为单一加法累计。需要在同一最终视觉阶段把标量平移累计扩展为受限轴对齐变换链，同时保持正常流求解、绝对/固定包含块求解、滚动范围/偏移、粘性求解和五变体布局继续读取未缩放几何。显示列表与命中测试仍只消费最终 `LayoutNode` 字段；CPU/GPU 仍只消费同一 `DisplayList`。

## Goals / Non-Goals

**Goals:**

- 公开 `Transform::Scale { x, y }`、`Style.transform_origin: Option<Point>`、`LayoutNode.translate/scale/transform_origin`，并保持既有 API 与级联字段兼容。
- 在 `style!` 编译期接受受限 `scale(...)` 与 `transform-origin: <x> <y>`，拒绝所有非约定语法与非有限值。
- 精确规定缩放、平移、滚动、相对定位、粘性与祖先链的非交换组合顺序，围绕节点本地解析原点产生轴对齐归一化最终矩形。
- 保持有效 transform 判定、包含块候选、原子层叠上下文与固定隔离条件；包含块和滚动/粘性求解始终使用未缩放几何。
- 让缩放后的最终几何统一驱动裁剪、`overflow-clip-margin`、可见性、显示列表、命中测试与无窗口交互运行时。
- 对程序化非有限/极值、负零、零缩放、负缩放和极端嵌套提供安全、确定、无 panic 的结果，并记录 `1.15` 文档与双后端证据。

**Non-Goals:**

- 不实现 `rotate`、`skew`、多函数 transform 列表、百分比/`calc` 变换、三维或任意仿射矩阵。
- 不缩放边框宽度、圆角半径、文本字形或描边宽度；不实现 `clip-path`、精确圆角裁剪或滚动条。
- 不改变五变体 `Position`/`Overflow`、`Clip`、`ScrollOffset`、`ZIndex`、绝对/固定包含块求解或既有公开布局入口签名。
- 不引入新 crate/依赖、运行期 CSS 解析器、反向/循环依赖、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 公开 API、默认值与级联

`rgui_lang` 根模块公开并重导出 `Point`，并扩展：

```rust
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
}
```

`Style` 新增 `pub transform_origin: Option<Point>`，缺省 `None`。`Style::apply_over` 对 `transform` 与 `transform_origin` 分别独立执行 `other.transform.or(self.transform)` 与 `other.transform_origin.or(self.transform_origin)`，保持既有字段级联和重复声明取最后一次。

`LayoutNode` 新增公开归一化字段：

```rust
pub translate: Point,       // 仅自身 Translate；Scale/None 为 (0, 0)
pub scale: Point,           // 仅自身 Scale；Translate/None 为 (1, 1)
pub transform_origin: Point, // 本地边框盒坐标系中的已解析原点
```

`Style.transform_origin == None` 时，在布局阶段按节点自身未缩放本地边框盒尺寸解析为 `(width / 2, height / 2)`；`Some(Point { x, y })` 经有限归一化后原样作为本地原点。`transform_origin` 单独存在不改变 `Style.transform.is_some()`，不建立包含块或层叠上下文。

### 2. 编译期 `style!` 语法与诊断

`style!` 精确、大小写敏感地接受：

```css
transform: scale(1.5);
transform: scale(1.5, -0.5);
transform-origin: 10px -4.5px;
transform-origin: 10 20;
```

`scale` 单参数等价于 `x = y = s`。每个缩放参数只允许可选 `+`/`-`、ASCII 数字和至多一个小数点；不得带单位，不接受百分比、关键字、`calc()`、表达式、科学计数法、`NaN`、`infinite` 或超出 `f32` 的值。`transform-origin` 必须恰好有两个由 ASCII 空白分隔的坐标，每个坐标允许可选 `+`/`-`、裸数字或小写 `px`，不接受单值、三值、百分比、关键字、表达式或科学计数法。重复声明取最后一次，`-0.0` 归一化为 `0.0`。所有诊断包含 `transform` 或 `transform-origin` 属性语境，且不生成运行期解析代码。

### 3. 原点解析、自身变换与祖先链的精确顺序

令节点 `i` 的未缩放输入边框盒为 `B_i`，其中包含正常流/定位求解结果；`S_i` 为 `compute_scrolled_base_borders` 累积的祖先滚动位移，`R_i` 为相对偏移，`Q_i` 为粘性视觉位移，`T_i` 为自身 `Translate`。定义**未缩放视觉基准盒**：

```text
P_i = B_i + S_i + R_i + Q_i
```

其中固定节点在不存在有效 `transform` 祖先时按既有规则把 `S_i/R_i/Q_i` 及祖先链重置。节点本地原点 `o_i` 解析为 `P_i.top_left + local_origin_i`（默认 `(B_i.width / 2, B_i.height / 2)`）。每个节点自身变换 `L_i` 在 `P_i` 所在坐标系中定义为：

```text
Translate(t):  L_i(p) = p + t                       // 原点无效
Scale(s):      L_i(p) = o_i + ((p - o_i) * s)      // 逐轴乘
None:          L_i(p) = p
```

每个后代点先应用自身变换 `L_i`，再按从直接父到根的逆序应用祖先变换：`M_i = L_root ∘ ... ∘ L_parent ∘ L_i`。因此非交换顺序被固定为：**未缩放基准（布局 + 祖先滚动 + 相对 + 粘性）→ 自身变换（平移或围绕自身原点缩放）→ 最近祖先变换 → … → 根祖先变换**。父级缩放因此作用于后代的滚动后位置、相对/粘性视觉位移、自身平移与自身缩放结果；`Translate` 始终不读取原点。相对偏移与粘性位移先在 `P_i` 中确定，不受节点自身缩放反向改写，但会随祖先缩放链在最终坐标系中缩放。

多个祖先缩放逐轴相乘，负缩放反射；计算出的四角点逐轴取 min/max 得到非负宽高的轴对齐最终边框盒。`scale(0)` 对应轴首尾坐标相等、宽高为 `0`；节点最终 `visible = false` 且不可命中。最终 `content_box` 由最终 `border_box` 按现有 padding 内缩规则得到，不缩放 padding 数值本身之外的边界语义。`transform_origin` 的实际视觉位置也随祖先变换链移动；不引入矩阵或通用仿射类型。

### 4. 正常流、包含块、滚动、粘性、相对与固定边界

所有布局与求解阶段继续只读未缩放几何：正常流尺寸、flex、margin、padding、滚动范围、滚动偏移、粘性活动区间与参考框、相对偏移解析、绝对/固定包含块候选及其 `content_box` 均不写入缩放结果。`Scale` 与 `Translate` 同样由原始 `Style.transform.is_some()` 触发有效 transform、原子层叠上下文和绝对/固定包含块候选，但包含块使用未缩放 `content_box`，不因祖先或自身缩放而改变。

固定节点仅在不存在有效 `transform` 祖先时重置 `S_i/R_i/Q_i`、继承变换链与裁剪基准到目标视口；存在有效 transform 祖先时继续按普通链消费祖先滚动、相对/粘性位移、缩放/平移与裁剪。固定节点自身缩放只作用于自身与其后代；嵌套固定按最近有效 transform 候选重复判定。

### 5. 裁剪、`overflow-clip-margin`、可见性、显示与命中

节点最终 `clip_rect` SHALL 由视口与所有缩放后的祖先最终边框盒在相应 `overflow` 轴逐层求交得到，仍为单个 `Rect`。节点自身裁剪非固定后代时，先在节点本地未缩放边框盒上按 `overflow-clip-margin`（仅对 `Clip` 轴）扩展，再把该本地裁剪几何与节点自身缩放、祖先缩放链一起变换，最后与继承裁剪求交；不得在最终缩放矩形上直接相加未缩放边距。固定节点无有效 transform 祖先时继续重置为视口裁剪。

`visible` 仍要求最终宽高为正、有效裁剪交集为正且内容盒非负宽高；零缩放轴使节点不可见且不可命中，负缩放归一化后按最终覆盖范围参与显示与命中。`display_list` 与 `hit_test` 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，不重新解析 `scale`/`transform-origin` 或重算祖先链。显示列表仍只输出矩形裁剪节点，不增加通用 `Affine` 绘制命令；边框宽度、圆角半径、文本与描边不随缩放做各向异性变形。

### 6. 数值安全、确定性与双后端一致

程序化 `Transform::Translate` 继续用 `normalize_signed` 归零非有限值并把有限极端值钳制到 `±MAX_LAYOUT_EXTENT`。程序化 `Scale` 的非有限分量归一化为 `1.0`，有限极端值钳制到明确安全上限；`transform_origin` 的非有限分量归一化为 `0.0`，有限极端值钳制到安全上限。缩放、原点平移、裁剪与祖先组合使用 `f64` 中间精度并做有限检查/钳制；所有公开坐标、尺寸、缩放、原点与裁剪保持有限、负零归零、宽高非负，极端嵌套无 panic 且重复布局逐项确定。

CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 并在既有容差内产生一致的矩形、裁剪与像素结果；旧无 transform、零平移与零缩放缺省基线不得回归。实现完成后须用真实命令验证宏、布局、查询、交互、CPU/GPU、格式、clippy、全量测试、元数据与 OpenSpec strict。

### 7. 依赖选型与自研理由

实现前评估了 Rust 生态成熟几何/解析方案：

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `euclid` | MPL-2.0 | Servo 生态，长期活跃且使用广 | 提供完整二维/三维变换与投影类型，API 面远大于本轮受限轴对齐缩放；可能鼓励未实现的通用变换语义 | 不引入 |
| `kurbo` | Apache-2.0 / MIT | Linebender 生态活跃，广泛用于曲线与二维几何 | `Affine`/曲线框架完整，但本轮只需要两个轴的比例与原点运算，引入增加依赖与公开模型面 | 不引入 |
| `cssparser` | MPL-2.0 | Servo 生态成熟、使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及“无运行期 CSS 解析器”红线和现有宏 token 体系冲突 | 不引入 |
| `glam` / `nalgebra` | MIT / Apache-2.0（各 crate 依其声明） | 使用广、维护活跃 | 通用线性代数/矩阵库，超出受限轴对齐矩形模型，增加编译与语义复杂度 | 不引入 |

现有 workspace 已定义 `Point`/`Rect` 与受限 `Transform` 模型；本轮算法只需可选原点、逐轴乘法和 min/max 归一化，体量小、可编译期展开且与无 `unsafe`/无通用仿射命令架构完全一致。因此选择在现有类型上自研受限轴对齐实现，不新增依赖；后续依赖审计与许可证门禁保持现有零新增依赖基线。

## Risks / Trade-offs

- [缩放破坏平移加法累计的不变量] -> 在 `apply_visual_geometry` 中引入确定顺序的受限变换链与轴对齐归一化，保留 `scrolled_base`、相对、粘性与固定边界的未缩放输入。
- [负缩放或零缩放导致负宽高、错误命中或除零] -> 统一用端点 min/max 归一化、显式零轴宽度与不可见规则，并加入极端/负零/重复布局测试。
- [`overflow-clip-margin` 在缩放后边距是否跟随不明确] -> 规格固定为“本地先扩展、再随自身和祖先缩放”，以裁剪边距与缩放组合测试锁定。
- [引入成熟几何库可能越过本轮 API 红线] -> 评估后保持零新依赖，自研受限轴对齐逻辑，并在设计文档记录候选与选择理由。
- [双后端出现不同缩放语义] -> 所有缩放仅在布局最终视觉阶段完成，CPU/GPU 继续消费同一最终 `DisplayList`，不添加后端特定分支。
