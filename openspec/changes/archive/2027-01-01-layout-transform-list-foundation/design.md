# Design

## Context

版本 `1.17` 的最终视觉真值统一为局部未缩放几何、单函数自身变换、祖先 `parent ∘ own` 仿射链、精确凸多边形与保守 AABB。`Affine2D::after` 已提供清晰的“先内后外”组合语义，`inverse()`、相对奇异阈值、有限钳制与 `ConvexPolygon` 精确裁剪已覆盖 rotate、scale、skew 的奇异和退化路径。布局、滚动、粘性、相对定位与未缩放包含块求解不读取最终仿射。

因此多函数列表不应新建一套布局或渲染路径，而应作为有序的受限函数序列接入同一自身仿射计算：公开模型必须保持 Copy 与既有单函数 API，宏解析必须在编译期严格划定语法边界，矩阵组合与原点语义必须无歧义，列表奇异必须继续服从统一的不可见/不可命中/跳过显示不变量。

## Goals / Non-Goals

**Goals:**

- 以 `TransformFunction`、固定容量 `TransformList`、`MAX_TRANSFORM_FUNCTIONS = 8` 与 `Transform::List` 表达 1 至 8 个受限二维函数，保持 `Debug + Clone + Copy + PartialEq` 与既有单函数字段兼容。
- 让 `style!` 在编译期接受严格空白分隔的 `translate`、`scale`、`rotate`、`skew` 列表，复用每个单函数原有参数规则并拒绝所有未支持语法。
- 锁定 `F1 F2 ... Fn = F1 ∘ F2 ∘ ... ∘ Fn`，最右侧函数先作用于点；整个列表只应用一次 `transform-origin`，祖先链继续为 `parent ∘ own`。
- 公开完整的规范化列表元数据，保留顺序与显式单位/零值存在性，同时明确旧单函数字段在多函数情况下的默认值。
- 复用现有布局隔离、精确裁剪、逆仿射命中、局部 SDF 与 CPU/GPU 显示契约，覆盖奇异/近奇异及退化输入。
- 保持零新增依赖、`unsafe_code = "deny"`、有限确定结果与 1.17 基线。

**Non-Goals:**

- 不实现 `skewX(...)`/`skewY(...)` 别名、百分比或 `calc()` 变换、三维变换、独立 `perspective`、`matrix`/`matrix3d`、`clip-path`、动画、过渡或完整 CSS transform。
- 不新增运行期 CSS/几何/样式字符串解析器，不解析动态表达式或变量，不支持列表中的注释、转义函数名或任意空白之外的分隔符。
- 不改变单函数既有数值与视觉语义，不重命名既有 `Transform` 变体与字段，不改变 `Style.transform` 的 `Option` 级联替换语义。
- 不引入文本/字形变换、grid、文本测量、增量布局、滚动条、IME、原生窗口、pointer capture 或完整无障碍。
- 不新增 crate/第三方依赖、反向或循环依赖、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 公开类型、容量与兼容策略

在 `rgui-lang` 公开并重导出以下受限模型，所有公开值类型保持 `Debug + Clone + Copy + PartialEq`：

```rust
pub const MAX_TRANSFORM_FUNCTIONS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransformFunction {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformList {
    functions: [TransformFunction; MAX_TRANSFORM_FUNCTIONS],
    len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformListError {
    Empty,
    TooMany,
}

impl TransformList {
    pub fn new(functions: &[TransformFunction]) -> Result<Self, TransformListError>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[TransformFunction];
}
```

内部固定数组无堆分配，`len` 始终为 1..=8；未使用槽位只存放私有占位值，不参与 `len`、`as_slice` 或 `PartialEq` 的可见语义。`new` 对空切片返回 `Empty`、超过 8 项返回 `TooMany`，对合法项按顺序应用与 1.17 单函数一致的归一化：Translate 非有限分量为 `0`，Scale 非有限分量为 `1`，Rotate 非有限角为 `0` 并归一化到 `(-180, 180]`，Skew 非有限角为 `0`，有限极端值按既有边界钳制，负零归一。程序化列表允许 1 项；宏对单函数继续使用旧变体，对 2 至 8 项生成 `Transform::List`。

`Transform` 保留原四变体及字段，仅新增 `List(TransformList)`：

```rust
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
    List(TransformList),
}
```

新增枚举变体对下游穷尽匹配是有意 additive 兼容变化；workspace 内所有穷尽匹配同步迁移，既有变体名、字段名、派生与 `Style.transform: Option<Transform>` 保持不变。不新增递归或几何类型，列表项复用 `TransformFunction` 以避免 `Transform::List` 递归。

### 2. 编译期列表语法与诊断

`style!` 继续要求 `transform` 为静态字符串。顶层先将整个值去除首尾 ASCII 空白，再从左到右解析 1 至 8 个函数调用；每个函数名必须严格为小写 `translate`、`scale`、`rotate` 或 `skew`，名称与 `(` 之间不得有空白。函数之间的分隔规则与函数内部参数规则分开处理：

- 上一函数 `)` 之后必须至少有一个 ASCII 空白字符，再出现下一个函数名；缺少空白（如 `rotate(10deg)translate(1px, 0)`）、逗号分隔（如 `rotate(10deg), translate(...)`）或尾随逗号全部拒绝。
- 每个函数括号内的参数语法完全复用 1.17 既有解析：`translate` 的 1/2 个 `px` 或裸零坐标、`scale` 的 1/2 个普通十进制、`rotate`/`skew` 的可选符号十进制与紧邻小写 `deg`、`skew` 的 1/2 参数规则及负零归一；函数内部逗号仍只作参数分隔符。
- 扫描必须维持括号层级；`calc()`、嵌套或额外括号、未闭合/多余括号在结束对应函数或列表时判错，不得把内层空白误当函数分隔符。函数内部引号、斜杠、分号、注释及其他非参数 token 均拒绝。
- 列表解析在发现第 9 个函数时以最大数量错误拒绝；末尾残留任意额外 token、空项、`translate()`/`rotate()` 等空参数、尾随/双逗号、参数数量错误、错误单位、百分比、科学计数法、`NaN`/`inf`/`infinity`、错误大小写、`skewX`/`skewY` 均编译失败。
- 诊断由 `rgui-macros` 在源码调用位置产生，包含属性 `transform`、出错函数名或列表分隔语境及具体原因，不生成部分可执行样式、降级值或运行期解析回退。

单函数列表仍展开为 `Transform::Translate`、`Scale`、`Rotate` 或 `Skew`；2 至 8 个函数展开为 `Transform::List`，并保证生成的列表只含已编译期验证的字面量，不调用任何字符串解析器。`translate(0, 0) rotate(0deg)` 等显式单位列表仍为 `Some`。

### 3. 列表顺序与原点语义

对列表 `[F1, F2, ..., Fn]`，自身列表仿射定义为：

```text
M_list = F1 ∘ F2 ∘ ... ∘ Fn
```

最右侧 `Fn` 先作用于局部点，结果再由 `F_{n-1}` 直至 `F1` 处理。实现从 `Affine2D::IDENTITY` 开始按列表顺序累积：`acc = acc.after(Fi)`，因为 `outer.after(inner)` 表示先 `inner` 后 `outer`。不得按逆序构造，也不得将平移与线性函数拆开重排。示例：`translate(10px, 0px) rotate(90deg)` 生成 `T(10, 0) ∘ R(90)`，点先旋转再平移；`rotate(90deg) translate(10px, 0px)` 则先平移再旋转。

`transform-origin` 只对完整列表应用一次：

```text
M_own = T(origin) ∘ M_list ∘ T(-origin)
```

其中 `origin` 是本地未缩放节点解析后的变换原点（缺省为本地边框盒中心，显式值保持本地有限坐标）。不得对列表中每个函数分别包裹一次原点；单函数 `Translate` 保持既有不读取原点的等价结果，`Scale`/`Rotate`/`Skew` 保持既有原心公式。`M_own` 再与祖先严格组合为 `local_to_final = parent_local_to_final ∘ M_own`。所有单函数和列表计算统一使用 `Affine2D` 的 `f64` 中间精度、有限钳制、负零归一与相对奇异阈值，不新增几何类型或第三方依赖。

### 4. 节点列表元数据与旧字段兼容

`LayoutNode` 新增：

```rust
pub transform_list: Option<TransformList>, // 仅自身完整规范化列表；不累计祖先
```

`Style.transform == None` 时该字段为 `None`；任意 `Some` 单函数归一化为单元素列表，`Some(Transform::List(list))` 保留其顺序与项，显式零/单位列表仍为 `Some`。字段不得合并、化简或移除单位函数，也不得读取祖先仿射。

旧单函数标量字段按解析后的列表长度记录：列表恰有 1 项时，继续沿用 `translate=(x,y)`、`scale=(x,y)`、`rotate=degrees`、`skew_x_degrees`/`skew_y_degrees` 的 1.17 规则，其余默认；列表有 2 至 8 项时，全部旧字段回退默认值：`translate=(0, 0)`、`scale=(1, 1)`、`rotate=0.0`、`skew_x_degrees=0.0`、`skew_y_degrees=0.0`。旧字段仅作为兼容投影，不能反推 `has_transform` 或列表内容。

有效 transform、原子层叠上下文与包含块候选仍严格由原始 `Style.transform.is_some()` 判定，覆盖 `Transform::List`（含全零/单位列表）。`transform_origin` 单独声明不构成有效 transform；`NormalizedStyle.has_transform` 不依赖节点旧字段或仿射是否等于单位矩阵。

### 5. 布局、包含块与视觉隔离

正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、相对偏移、粘性求解与绝对/固定未缩放包含块求解 MUST NOT 读取 `transform_list`、任一函数或最终列表仿射。列表只参与最终视觉自身仿射、精确多边形、裁剪、可见性、显示和命中。绝对/固定候选仍取最近满足定位条件或原始有效 transform 的未缩放 `content_box`；固定边界仅在不存在有效 transform 祖先时重置祖先滚动、位移、继承仿射与裁剪。祖先列表通过 `parent ∘ own` 传播到后代最终几何，但不写回任何布局输入。

### 6. 奇异列表、精确几何、显示与双后端

列表中任一项为奇异/近奇异，或列表组合、`transform-origin` 包裹、祖先传播后不可逆，均遵循统一降级：公开 `local_to_final`、AABB 与安全退化多边形保持有限且确定，`local_to_final.inverse()` 为 `None`，`visible = false`，`display_list` 跳过该节点，`hit_test` 不命中且无 panic。显式空列表无法构造；显式单位列表（如 `translate(0, 0) rotate(0deg)`）自身仿射为单位矩阵，但仍是有效 transform 并建立上下文/包含块候选。

非奇异列表仍以精确凸多边形为真值：`border_polygon`/`content_polygon` 是本地盒经完整列表仿射映射的精确凸多边形，`clip_polygon` 是视口与有效祖先裁剪的精确凸交集，`clip_rect`/`border_box`/`content_box` 仅为保守 AABB，不可替代可见性、裁剪或命中。`overflow-clip-margin` 先本地扩展再随组合仿射变换；命中维持“精确 `clip_polygon` → `local_to_final.inverse()` → 本地边框盒”。显示列表继续携带局部矩形与最终仿射，圆角/描边在局部空间随列表仿射变形；CPU/GPU 复用逆仿射局部 SDF 与全部凸半平面，GPU scissor 仅作保守优化，不新增后端特定列表分支或 uniform/storage 字段。

### 7. 成熟库评估与自研边界

实现前评估二维仿射与 CSS 解析候选：

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `euclid` | MPL-2.0 | Servo 生态长期活跃、二维/三维几何使用面广 | 提供通用变换类型，但不直接承载现有 `Affine2D` 字段、有限钳制、相对奇异阈值与 `LayoutNode`/`Clip` 契约，仍需适配与依赖审计 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃、二维几何库广泛使用 | 含仿射与曲线路径体系；本轮不需要路径引擎，替换现有仿射会扩大 API 与依赖面 | 不引入 |
| `glam` | MIT OR Apache-2.0 OR Zlib | 图形/游戏生态活跃、SIMD 矩阵使用广 | 通用 SIMD 矩阵不匹配当前 `f64` 中间精度、有限输出钳制、负零归一与精确凸裁剪语义 | 不引入 |
| `nalgebra` | Apache-2.0 | 成熟线性代数库、泛型矩阵使用广 | 通用矩阵能力远超 2×3 仿射需求，编译成本与语义适配不划算 | 不引入 |
| `cssparser` | MPL-2.0 | Servo 生态成熟、运行期 CSS token 解析使用广 | 面向运行期 CSS token 解析，与本项目 `style!` 编译期展开及禁止运行期 CSS 解析器红线直接冲突 | 不引入 |

项目已有 `Affine2D`、精确凸裁剪和过程宏编译期解析器。本轮仅需在 `rgui-lang` 增加固定内联序列模型并在 `rgui-macros` 组合现有单函数参数解析器，复用成熟几何算法与现有数值安全规则；自研范围小、无 `unsafe`、无新依赖，能与 workspace 审计及许可证门禁保持一致。因此选择自研组合层，不引入上述库。

### 8. 测试迁移与版本证据

- 公开 API 测试覆盖 0、1、2、8、9 项构造结果、容量、Copy/PartialEq、顺序保留、归一化、显式零/单位列表、单函数宏展开兼容和 `Transform::List` 穷尽匹配迁移。
- 编译期测试覆盖 1/2/8 项合法列表及所有非法语法矩阵；原先以“多函数列表”为由拒绝的夹具拆分为合法列表测试与具体畸形分隔、逗号、括号、参数和超限拒绝测试，不得简单删除。
- 几何测试覆盖 `translate rotate` 与 `rotate translate` 的顺序差异、混合 scale/rotate/skew/translate、负缩放、负角度、原点单次应用、祖先链、列表自身或组合后奇异/近奇异、极端/非有限输入及重复布局确定。
- 视觉与交互测试证明列表不写回正常流、flex、尺寸、滚动、粘性、相对偏移或未缩放包含块；精确凸裁剪、AABB 角外不误命中、局部圆角/描边 SDF 与 CPU/GPU 既有容差一致；1.17 单函数基线全部回归。
- 验证通过后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.18`，记录真实命令结果、夹具迁移、成熟库评估与剩余非目标。

## Risks / Trade-offs

- [列表顺序容易与逐项视觉描述混淆] -> 规格和测试统一锁定 `F1 ∘ ... ∘ Fn` 与 `acc = acc.after(Fi)`，用 `translate rotate` / `rotate translate` 顺序差异回归。
- [把原点分别应用到每个函数可能偏离完整列表语义] -> 代码保持单一 `T(origin) ∘ M_list ∘ T(-origin)` 公式，并用含 translate 与线性函数的列表测试验证。
- [新增 `Transform::List` 影响下游穷尽匹配] -> 明确记录 additive 枚举迁移，保留旧变体/字段与 `Copy` 派生，workspace 内同步更新。
- [固定容量与无堆约束增加 API 细节] -> 使用私有固定数组和只读切片访问，构造统一拒绝空与超限，宏与程序化入口共享常量上限。
- [多函数组合更易奇异或溢出] -> 完整复用相对奇异阈值、有限钳制与退化多边形降级，奇异节点不可见/无命令/不可命中且重复布局确定。
- [GPU 若另写列表分支会漂移] -> 布局阶段仅输出一个最终 `Affine2D`，CPU/GPU 与命中继续消费同一显示契约，不改变 uniform、storage buffer 或 shader 布局。
