# Design

## Context

版本 `1.16` 的最终视觉真值已经统一为局部未缩放几何、节点自身单函数变换、祖先 `parent ∘ own` 仿射链、精确凸多边形和保守 AABB。`Affine2D` 已提供 2×3 矩阵组合、逆变换与 `ConvexPolygon` 精确裁剪；显示列表、CPU/GPU 局部 SDF 与命中测试均以逆仿射和精确裁剪为真值。

因此 `skew` 不应另建布局或渲染路径，而应作为第四个单函数仿射分支接入现有管线。实现重点是四件事：锁定公开字段名、严格编译期语法与拒绝矩阵、CSS 风格切变矩阵与原心组合、以及双轴切变可能奇异时的无可见/无命中一致性。

## Goals / Non-Goals

**Goals:**

- 新增 `Transform::Skew { x_degrees, y_degrees }`、`Affine2D::skew_degrees(x_degrees, y_degrees)` 与 `LayoutNode.skew_x_degrees`/`skew_y_degrees`，保持既有类型派生与零变换存在性。
- 严格支持 `style!` 的 `skew(<angle>deg)` 与 `skew(<angle>deg, <angle>deg)`，编译期拒绝所有未支持单位和畸形参数，不增加运行期解析。
- 以 `T(origin) ∘ Skew(ax, ay) ∘ T(-origin)` 定义原心 skew，并以 `parent ∘ own` 传播到后代、裁剪、显示和命中；不写回任何布局或包含块求解。
- 让奇异/近奇异 skew 节点在布局树、显示列表、CPU/GPU 与命中中一致不可见、不可命中、不可渲染。
- 保持零新增依赖、`unsafe_code = "deny"`、有限确定结果与既有 1.16 无变换/旋转/缩放基线。

**Non-Goals:**

- 不实现 `skewX(...)`/`skewY(...)` 独立函数别名、多函数 `transform` 列表、百分比/`calc` 变换、三维变换、`clip-path` 或完整 CSS transform 引擎。
- 不改变 `translate`/`scale`/`rotate` 语义、不重命名既有公开字段、不调整 `Style.transform` 的 `Option<Transform>` 单函数表达。
- 不引入文本/字形变换、grid、文本测量、增量布局、滚动条、IME、原生窗口、pointer capture 或完整无障碍。
- 不新增 crate/第三方依赖、反向/循环依赖、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 公开类型与字段名

`Transform` 增加第四变体并保持现有派生：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
}
```

字段名显式携带 `degrees`，避免与 `Translate`/`Scale` 的无量纲分量混淆。`LayoutNode` 增加：

```rust
pub skew_x_degrees: f32, // 仅自身 Skew 的 X 角度；否则 0.0
pub skew_y_degrees: f32, // 仅自身 Skew 的 Y 角度；否则 0.0
```

两个字段只记录节点自身规范化角度，不包含祖先累计，缺省均为 `0.0`。`Affine2D` 新增：

```rust
impl Affine2D {
    #[must_use]
    pub fn skew_degrees(x_degrees: f32, y_degrees: f32) -> Self;
}
```

它复用 `Affine2D` 的 2×3 公开字段 `(a, b, c, d, tx, ty)`，不新增矩阵或几何类型。由于 `Transform` 是公开枚举，新增变体会影响下游穷尽匹配；workspace 内所有匹配同步扩展，并在变更说明中记录该兼容影响。`LayoutNode` 只新增公开字段，不删除或重命名既有字段；workspace 内结构体字面量构造统一更新，外部构造视为 additive 兼容变化之外的有意迁移点。

### 2. 编译期 `skew` 语法与诊断

`style!` 的 `transform` 仍只允许单个函数。合法语法大小写敏感：

```text
skew(<angle>deg)
skew(<angle>deg, <angle>deg)
```

- `<angle>` 只允许可选 `+`/`-`、ASCII 数字与至多一个小数点，且至少包含一个数字；允许参数首尾及逗号后的 ASCII 空白，禁止数字与 `deg` 之间含空白。
- 单参数设置 `x_degrees = angle`、`y_degrees = 0.0`；双参数分别设置 X、Y 角。
- `deg` 必须为紧邻数值的小写；`-0.0` 归一为 `0.0`。有限十进制必须能表示为有限 `f32`；不经运行期解析或降级。
- 拒绝裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、任意表达式、科学计数法、`NaN`/`inf`/`infinity`、`DEG`/`SKEW` 等错误大小写、空参数、缺失逗号、尾随逗号、双逗号、超过两个参数、`skewX`/`skewY`、多函数列表、额外 token 与畸形括号。
- 诊断由 `rgui-macros` 在编译期产生，包含 `transform` 与 `skew` 语境，指出缺失单位、单位错误、参数数量或非有限值等具体原因，不生成部分可执行样式。

宏内新增 `TransformSpec::Skew` 并展开为 `rgui_lang::Transform::Skew { x_degrees, y_degrees }`。`skew(0deg)` 与 `skew(0deg, 0deg)` 仍生成 `Some(Transform::Skew { .. })`，与缺省 `None` 可区分。

### 3. Skew 矩阵、角度与数值安全

`Affine2D::skew_degrees(x_degrees, y_degrees)` 采用 CSS 风格切变：

```text
x' = x + tan(x_degrees) * y
y' = y + tan(y_degrees) * x

[ 1          tan(y)  0 ] [x]
[ tan(x)     1       0 ] [y]
[ 0          0       1 ] [1]
```

即公开字段 `a = 1.0`、`b = tan(y)`、`c = tan(x)`、`d = 1.0`、`tx = 0.0`、`ty = 0.0`。该矩阵与现有 `after`/`inverse`/`map_point` 完全兼容。

角度与切变系数采用以下确定规则：

- 两个输入角度任一非有限时，该轴按 `0.0deg` 处理；负零归为正零。
- 有限角度以 `f64` 对 `180.0` 取欧几里得余数得到 `[0, 180)` 的等价切变角，再以 `f64` 计算正切；切变系数钳制到现有 `MAX_AFFINE_COMPONENT`，确保公开矩阵有限。精确 `0deg`、`45deg`、`135deg` 分别返回 `0.0`、`1.0`、`-1.0`；精确 `90deg` 作为无穷极限使用正向 `MAX_AFFINE_COMPONENT` 安全钳制。
- 组合、映射、求逆继续使用现有 `Affine2D` 的 `f64` 中间精度、有限检查和相对奇异阈值；所有公开输出负零归零，不产生 `NaN` 或无穷。
- 程序化 `Transform::Skew` 在布局归一化阶段把非有限分量归为 `0.0`，有限极端角度钳制到 `±MAX_LAYOUT_EXTENT`；`LayoutNode.skew_x_degrees`/`skew_y_degrees` 记录该有限规范值。编译期正常十进制输入不按模 `180` 改写 `Transform` 的存储角度，仅在构造矩阵时执行等价切变角计算。

skew 不归一到旋转的 `(-180, 180]` 区间，因为 `tan` 周期为 `180deg` 且 `±90deg` 附近是无穷极限；上述规则直接给出有限、可重复的矩阵结果。单轴 `skew(90deg, 0deg)` 的矩阵有限且行列式为 `1`，但极端系数可能使点映射溢出而返回 `None`，此时多边形安全退化为空且节点不可见，不 panic。

### 4. 原点、祖先传播与布局隔离

最终视觉自身矩阵复用现有组合顺序：

```text
own = T(origin.x, origin.y) ∘ skew_degrees(skew_x_degrees, skew_y_degrees) ∘ T(-origin.x, -origin.y)
```

缺省 `transform_origin` 仍解析为本地未缩放边框盒中心 `(width / 2, height / 2)`，显式原点保持本地有限坐标。`Translate` 不读取原点；`Scale`、`Rotate` 与 `Skew` 围绕原点执行。`local_to_final` 继续按 `parent ∘ base_translation ∘ own` 生成，因此 skew 祖先会精确倾斜后代最终位置、形状、裁剪和命中，但绝不写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解输入或绝对/固定未缩放包含块。

有效 transform 仍严格由原始 `Style.transform.is_some()` 判定。`skew(0deg)` 与 `skew(0deg, 0deg)` 建立原子层叠上下文并成为绝对/固定包含块候选；仅声明 `transform-origin` 仍不构成有效 transform。不存在有效 transform 祖先的固定节点继续重置祖先滚动、相对/粘性位移、继承仿射与裁剪。

`NormalizedStyle` 与 `own_visual_affine` 从三元组扩展为可读的自身变换表示（可为具名内部结构或枚举），集中归一 translate/scale/rotate/skew，避免用多组并列参数和优先级分支表达四变体。核心逻辑保持纯函数，不在 `LayoutBuilder` 或渲染阶段加入可变临时状态。

### 5. 奇异矩阵、精确几何、显示与命中

双轴 skew 矩阵行列式为 `1 - tan(x) * tan(y)`。例如 `skew(45deg, 45deg)` 与 `skew(30deg, 60deg)` 会奇异或落入现有相对奇异阈值，`Affine2D::inverse()` 返回 `None`：

- 布局阶段照常产生有限的 `local_to_final` 与保守多边形字段，但 `node_is_visibly_intersecting` 必须因不可逆矩阵令 `visible = false`。
- `LayoutTree::display_list` 跳过所有 `visible = false` 或 `local_to_final.inverse().is_none()` 的节点，不生成填充/描边命令。
- `hit_test` 保持“精确 `clip_polygon` → 逆仿射到局部 → `local_border_box`”；奇异节点不可命中。
- CPU 与 GPU 本身已按逆仿射失败跳过命令，不改变 uniform、storage buffer、shader 或显示契约；新增 skew 显示测试直接验证逆仿射、局部圆角/描边与精确半平面裁剪一致。

单轴或非奇异双轴 skew 保持精确凸多边形：矩形映射为平行四边形，`border_polygon`/`content_polygon` 与祖先裁剪做精确凸求交，`border_box` 等继续仅为保守 AABB。不可用 AABB 代替裁剪、可见性或命中。`overflow-clip-margin` 仍先本地扩展，再随 skew/祖先仿射变换。圆角与描边仍定义在局部空间并随 skew 产生仿射变形。

### 6. 成熟库评估与自研边界

本轮只给现有受限 `Affine2D` 增加一个 2×3 切变构造，并沿用现有精确与安全规则。实现前评估候选：

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `euclid` | MPL-2.0 | Servo 生态长期活跃、使用广 | 提供完整二维/三维变换与投影，超出受限二维仿射和现有公开矩阵，仍需适配 `LayoutNode`/`Clip` | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，广泛用于二维几何 | 含仿射与曲线路径体系，本轮不需要曲线路径引擎，会扩大依赖与 API 面 | 不引入 |
| `glam` | MIT OR Apache-2.0 OR Zlib | 游戏/图形生态活跃、使用广 | 通用 SIMD/矩阵类型不直接满足现有 `f64` 中间精度、有限钳制与精确凸裁剪规则 | 不引入 |
| `nalgebra` | Apache-2.0 | 线性代数库成熟、使用广 | 通用矩阵库显著超出 2×3 仿射需求，编译与语义成本高 | 不引入 |
| `cssparser` | MPL-2.0 | Servo 生态成熟、使用广 | 运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |

项目已有 `Affine2D` 与编译期宏解析器，新增切变仅需一个纯函数构造和一组严格参数分支；自研成本低且能保持零新增依赖、`unsafe_code = "deny"` 与现有审计/许可证门禁。因此继续自研，不新增依赖。

### 7. 兼容性、测试迁移与版本证据

- 新增枚举变体与公开字段是有意 additive API 变化：`Transform` 保持全部既有派生，现有 `Translate`/`Scale`/`Rotate` 字段不变；workspace 内所有穷尽匹配和结构体构造同步更新。
- `style!` 对 `skew(...)` 从“拒绝”迁移为“仅上述受限语法接受”；原拒绝夹具按具体非法输入拆分保留，不能整项删除。
- 1.16 的无变换、translate、scale、rotate、精确仿射/凸裁剪、局部 SDF、GPU 半平面与命中基线继续回归；新增针对 `skew` 的编译期、矩阵、原点、传播、奇异、显示与双后端测试。
- 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.17`，移除 `skew` 未实现表述，保留 `skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path` 等全部剩余非目标，并记录真实验证命令与结果。

## Risks / Trade-offs

- [双轴 skew 易产生奇异或极端矩阵] -> 复用相对奇异阈值逆检查，令不可逆节点不可见、不可命中并跳过命令；对 90 度极限和溢出采用有限钳制/空多边形降级，增加 45/45、30/60、90 度与重复布局测试。
- [新增公开枚举变体和公开字段影响下游穷尽匹配/结构体构造] -> 明确列为 1.17 additive API 迁移，保持既有变体与字段名不变，批量更新 workspace 调用点和文档。
- [切变角周期与旋转角归一化不同，易误用角度规则] -> 将 `Transform` 存储角度与矩阵切变角计算分层，`tan` 使用 `180deg` 欧几里得余数与 `f64` 计算，并指定 0/45/90/135 精确规则。
- [GPU 若另写 skew 分支会与 CPU 漂移] -> 不新增后端特异的 skew 逻辑，只验证既有共享仿射/逆仿射/半平面/局部 SDF 管线；沿用既有 CPU/GPU 容差比较像素。
- [误改包容块、滚动或粘性求解] -> 仅扩展最终视觉自身仿射与节点元数据，通过布局输入快照与条件固定/绝对/粘性回归测试证明未写回。
