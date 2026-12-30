# Design

## Context

上一轮逐轴溢出基础已经把 `Overflow` 消费改为轴权威语义，并支持 `Visible`、`Hidden`、`Scroll`、`Auto` 的逐轴裁剪、滚动、粘性参考、固定隔离、显示、命中与滚轮更新。当前系统缺少一种明确不建立滚动机制、也不参与任何滚动交互的静态裁剪模式，同时缺少仅在静态裁剪轴上扩展裁剪区域的稳定基础能力。

本轮在保持 `Style`/`LayoutNode` 既有兼容字段、单个 `Rect` 型 `clip_rect`、`ScrollOffset` 与全部公开布局入口签名不变的前提下，加入第五变体 `Clip` 与基础 `overflow-clip-margin`。所有最终效果仍汇总到现有权威 `clip_rect`，不再为显示或命中引入第二套裁剪计算。

## Goals / Non-Goals

**Goals:**

- 公开 `Overflow::Clip` 与 `overflow_clip_margin` 样式/布局字段，定义确定级联、归一化与聚合投影。
- 让 `Clip` 只裁剪非固定后代且不滚动、不成为滚动容器、不参与滚轮、同步保留或粘性同轴滚动参考。
- 让基础 `overflow-clip-margin` 仅扩展有效 `Clip` 轴的最终裁剪区间，并在嵌套裁剪、视口、定位与固定子树中保持逐轴交集。
- 让 `style!` 在编译期接受 `clip` 与无符号有限非负像素裁剪边距，并保持属性语境诊断。
- 保持既有四变体、默认样式、零偏移、显示列表、命中与 CPU/GPU 基线兼容，并覆盖极端数值与双后端一致性。

**Non-Goals:**

- 不实现 `clip-path`、圆角精确裁剪、通过 `clip` 建立可滚动容器、滚动条、惯性/吸附、滚动事件或完整 CSS scroll coupling。
- 不实现完整 CSS `overflow-clip-margin` 语法（例如 `content-box`、`padding-box`、百分比、表达式或按轴独立边距）。
- 不实现 `transform`/`translate`、grid、文本测量、增量布局、稳定跨修订节点身份、原生窗口、IME、pointer capture 或完整无障碍。
- 不引入运行期样式解析、新 crate、反向/循环依赖、`unsafe`、JIT、动态解释器或 tracing GC。

## Decisions

### 1. 五变体与兼容聚合

`rgui_lang::Overflow` 的公开变体扩展为 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto`，继续支持 `Debug + Clone + Copy + PartialEq + Eq` 并由根模块重导出。所有裁剪、滚动、粘性、固定、运行时和查询逻辑继续读取 `Style.overflow_x`/`overflow_y` 解析出的 `LayoutNode.overflow_x`/`overflow_y` 权威轴字段。

保留 `LayoutNode.overflow` 作为确定性的保守聚合投影，优先级更新为：

`Visible < Clip < Hidden < Auto < Scroll`

两轴相同时投影为该值；不同时取较强值。例如 `Clip + Visible` 投影为 `Clip`，`Clip + Hidden` 投影为 `Hidden`，`Clip + Scroll` 投影为 `Scroll`。旧读者不会把任一轴的静态或活动裁剪误报为 `Visible`。公开兼容投影不得反向决定布局、裁剪、滚动、显示或命中。

### 2. `overflow_clip_margin` 字段与级联

`Style` 新增 `overflow_clip_margin: Option<f32>`，缺省 `None`；`Style::apply_over` 对该字段独立执行 `other.overflow_clip_margin.or(self.overflow_clip_margin)`。`overflow`、`overflow-x`、`overflow-y` 的简写或长属性均不重置该字段，因为裁剪边距是独立长属性，不是溢出模式的修饰值。

`LayoutNode` 新增权威字段 `overflow_clip_margin: f32`，缺省为 `0.0`。程序化值在布局归一化阶段处理：`NaN`、正负无穷和负有限值归为 `0.0`；正有限值先保留有限精度，再安全钳制到 `MAX_LAYOUT_EXTENT`。中间区间扩展与交集使用 `f64`，所有公开几何保持有限。

### 3. `style!` 编译期语法与诊断

`overflow`、`overflow-x`、`overflow-y` 在原有四个关键字之外，大小写敏感地接受 `clip`，直接展开为 `Some(Overflow::Clip)`；同规则仍按源码顺序折叠，后出现的简写更新两轴，后出现的轴长属性只更新对应轴。

新增 `overflow-clip-margin` 声明，接受无符号有限非负像素值：至少一个 ASCII 数字、至多一个小数点、可选小写 `px` 后缀；裸数字按像素解释。合法值展开为 `Some(margin)`，重复声明保留最后一次。拒绝空值、前导符号、负号、百分比、非有限数值、指数记法、错误大小写、`content-box`/`padding-box`、额外 token 与任何畸形格式；错误信息必须包含 `overflow-clip-margin` 属性语境，不生成任何运行期解析。

### 4. `Clip` 的静态裁剪与滚动隔离

每个轴独立解析语义：

- `Visible`：不裁剪、不滚动，最大滚动范围 `0`。
- `Clip`：裁剪非固定后代、不滚动，最大滚动范围 `0`，不建立滚动容器。
- `Hidden`：裁剪非固定后代、不滚动，最大滚动范围 `0`。
- `Scroll` / `Auto`：裁剪非固定后代并允许现有确定性滚动，仍不绘制滚动条。

容器自身不被自己的任意轴溢出裁剪或移动。`Clip` 与 `Hidden` 的差别是能力身份而非“保存偏移是否会立即生效”：`Clip` 明确属于静态裁剪模式，不参与滚动容器范围计算、滚轮祖先查找、`source_path` 滚动键保留、粘性同轴滚动参考与任何滚动偏移累计。运行时代码仍以显式 `Scroll`/`Auto` 判定可滚动性，不能把 `Clip` 作为可滚动容器。

### 5. `overflow-clip-margin` 的逐轴扩展规则

对某祖先的每个轴，先依据该轴权威溢出和局部计算得到布局裁剪模式：

1. 若该轴为 `Clip`，以祖先最终视觉 `border_box` 的该轴区间为基准，向起点与远端各扩展归一化 `overflow_clip_margin`；结果安全钳制并在 `f64` 中与当前继承裁剪区间求交。
2. 若该轴为 `Hidden`、`Scroll` 或 `Auto`，仍仅使用最终视觉 `border_box` 原区间求交，不应用裁剪边距。
3. 若该轴为 `Visible`，保留当前继承区间，不裁剪也不扩展。

因此一个轴为 `Clip`、另一轴为 `Hidden` 时，只扩展 `Clip` 轴；两个轴都为 `Clip` 时，两轴都按同一标量边距扩展。扩展只改变后代有效裁剪区间，不改变祖先或后代的 `border_box`、`content_box`、正常流尺寸、位置、滚动范围或父子关系。嵌套 `Clip` 祖先各自先扩展自身最终边框盒区间，再逐轴求交；仍与目标视口及其他裁剪祖先求交，任一轴无正长度时统一归一化为确定空交集 `(0, 0, 0, 0)`、`visible = false` 且不可命中。

### 6. 与定位、固定子树和粘性的组合

相对与绝对非固定后代在最终视觉阶段先应用允许累计的滚动、相对或粘性位移，再继承路径上的有效裁剪；`Clip` 与扩展区间只作用于这些后代的裁剪结果，不改变定位包含块、尺寸、原点或求解输入。

固定节点及其固定子树在进入固定边界时同时将 x、y 裁剪区间重置为目标视口，并隔离祖先滚动、相对/粘性视觉位移、`Clip` 裁剪和裁剪边距。固定节点自身或其内部祖先的有效 `Clip` 与 `overflow-clip-margin` 仍按逐轴规则裁剪内部非固定后代；后续嵌套固定节点再次重置两轴。

粘性节点不重置继承裁剪，因此可被祖先 `Clip` 及扩展区间裁剪；其最终视觉位移参与交互。`Clip` 节点不是粘性定位的同轴可滚动参考；粘性求解仍只选择轴为 `Scroll`/`Auto` 的最近祖先。粘性容器自身若设置 `Clip`，使用其最终视觉 `border_box` 按边距扩展后的区间裁剪内部非固定后代。

### 7. 显示、命中与数值安全

`clip_rect` 仍是唯一公开裁剪几何。`display_list` 为可见节点生成命令时使用最终 `border_box` 和与节点一致的 `clip_rect`；`hit_test` 同样只检查最终 `border_box` 与 `clip_rect`，绝不重新解释 `Clip` 或重新扩展边距。被裁后代保留完整最终几何与树关系；空有效裁剪或任意轴无正面积时不生成绘制命令且不参与命中。

裁剪边距归一化、两端扩展、区间求交与空交集处理均使用有限且确定的无 panic 算法。零视口、极大或非有限边距、嵌套 `Clip`、混合轴、粘性/相对/绝对位移和固定重置必须重复布局逐项一致；CPU 与 GPU 后端消费同一 `DisplayList` 并在既有容差内一致。既有四变体、默认样式与零偏移像素基线保持兼容。

### 8. 文档与治理

实现完成后将语言、几何、架构、框架蓝图第 6.1/6.4 节与成熟度/版本表、验证文档推进到版本 `1.12`，记录五变体、裁剪边距语法、静态裁剪与非滚动身份、嵌套扩展求交、定位/固定组合、实际验证结果与剩余能力差距。删除“`overflow: clip` 尚未实现”的过期声明，同时继续准确列出 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS 裁剪边距/滚动耦合、transform、grid 与增量布局等非目标。

## Risks / Trade-offs

- [五变体可能影响旧匹配] → `Overflow` 枚举新增变体会要求穷尽匹配的调用方适配；保持 trait、既有变体名称和四变体行为不变，并在宏与文档中明确新增 `Clip`。
- [`Clip` 与 `Hidden` 均不滚动，语义容易混淆] → 以“是否具有滚动容器身份”区分：两者滚动范围都为零，但 `Clip` 永不参与滚轮、同步保留、粘性滚动参考或 CSS 滚动机制，并通过独立测试锁定。
- [裁剪边距可能被期望按轴独立或提供 box 关键字] → 本轮只提供公开的单一 `Option<f32>` 标量基础子集，按有效 `Clip` 轴复用；完整 CSS 语法明确非目标。
- [极大边距导致区间溢出] → 归一化 clamp 与 `f64` 安全区间运算共同保证公开矩形有限、非负长度与确定空交集，不改变正常几何。
- [固定与嵌套裁剪组合复杂] → 继续通过共享最终视觉阶段按轴区间栈求解，固定重置和目标视口求交保持单一权威路径，避免在显示或命中处重复计算。
