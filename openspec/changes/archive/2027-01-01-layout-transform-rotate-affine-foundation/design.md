# Design

## Context

版本 `1.15` 的最终视觉阶段位于 `rgui-lang/src/layout.rs` 的 `apply_visual_geometry`。它以未缩放布局和滚动基准为输入，使用 `AxisAffine`/`TransformChain` 对 `Rect` 做逐轴缩放与平移，并把继承裁剪压缩为单个 `Rect`。显示列表只携带最终轴对齐矩形，CPU/GPU 直接在屏幕坐标计算裁剪与圆角 SDF。

旋转与非均匀缩放组合后，元素、后代、裁剪区和命中区域不再是轴对齐矩形；继续使用旋转后 AABB 会把角外区域误判为可见或可命中，也无法精确表达祖先旋转裁剪交集。本轮将最终视觉真值升级为受限二维仿射与凸多边形，同时保留 1.15 的布局隔离、层叠、定位、滚动和粘性不变量。

## Goals / Non-Goals

**Goals:**

- 在现有零新增依赖基线上公开受限 `Affine2D`、`ConvexPolygon` 与 `Transform::Rotate { degrees }`，并把 `LayoutNode` 扩展为精确局部几何、局部到最终仿射、精确最终多边形与保守 AABB。
- 精确规定 `rotate(...)` 编译期语法、角度归一化、`outer.after(inner)` 组合、`transform-origin`、父级仿射传播及不写回布局的边界。
- 用精确凸多边形裁剪替代旋转 AABB 近似，统一定义 `overflow-clip-margin`、`visible`、显示列表、命中测试和无窗口交互。
- 让 CPU/GPU 共享同一逆仿射与局部空间圆角/描边 SDF，并用 GPU 半平面精确裁剪保证与 CPU 语义一致。
- 对非法/非有限/极端值、奇异矩阵、负零、零缩放和重复布局提供有限、确定、无 panic 的公开结果，并记录 1.15 断言与 `Clip` 兼容迁移。

**Non-Goals:**

- 不实现 `skew`、多函数 `transform` 列表、百分比/`calc` 变换、三维变换、`clip-path`、完整 CSS transform/包含块规则或运行期 CSS 解析器。
- 不引入文本/字形变换、grid、文本测量、增量布局、滚动条、IME、原生窗口、pointer capture 或完整无障碍。
- 不改变五变体 `Position`/`Overflow`、相对偏移、滚动范围/偏移、粘性求解输入、绝对/固定包含块求解或既有公开布局入口签名。
- 不引入新 crate/第三方依赖、反向/循环依赖、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 公开几何模型与精确字段名

`rgui_graphics_core` 新增并在 `rgui_lang` 根模块重导出 `Affine2D`：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2D {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}
```

它表示 2×3 仿射矩阵：

```text
x' = a * x + c * y + tx
y' = b * x + d * y + ty
```

提供 `IDENTITY`、`translation(x, y)`、`scaling(x, y)`、`rotation_degrees(degrees)`、`map_point(point) -> Option<Point>`、`outer.after(inner)` 与 `inverse() -> Option<Affine2D>`。`after` 先应用 `inner` 再应用 `outer`。内部使用 `f64` 计算并检查有限性；非有限输入、奇异矩阵或逆矩阵系数非有限时 `inverse` 返回 `None`。所有公开结果将 `-0.0` 归一为 `+0.0`。

新增公开 `ConvexPolygon` 表示最终世界坐标系中的有限凸多边形，内部保存规范化的逆时针顶点序列；零面积或退化结果允许为空/退化，并提供顶点、保守 `bounds()`、`contains(point)`、`transformed(affine)` 与精确凸求交。多边形裁剪采用确定顺序的半平面逐边裁剪（Sutherland–Hodgman），输出清理连续重复点并规范化绕序，不把 AABB 当作真值。

`Clip` 有意从 `Copy` 迁移为仅 `Clone`：

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub rect: Rect,
    pub polygon: ConvexPolygon,
}
```

`rect` 是该精确多边形的保守 AABB/scissor 提示；`Clip::new(rect)` 仍按矩形生成精确多边形，`Clip::from_polygon(rect, polygon)` 供布局和变换管线使用。由于动态凸多边形顶点数不固定，不采用固定容量近似且不再保留 `Copy`；`Debug + Clone + PartialEq` 保持。既有按值复制 `Clip` 的调用点迁移为 `.clone()`，`const` 构造迁移为普通构造；`FillRect`/`StrokeRect` 仍可派生 `Clone + PartialEq`。

`LayoutNode` 保留以下字段名但更新语义：

```rust
pub border_box: Rect,    // border_polygon 的保守最终 AABB
pub content_box: Rect,   // content_polygon 的保守最终 AABB
pub clip_rect: Rect,     // clip_polygon 的保守最终 AABB / scissor
```

并新增精确公开字段：

```rust
pub rotate: f32,                 // 仅自身 Rotate；否则 0.0
pub local_border_box: Rect,      // 本地未缩放边框盒，局部原点为 (0, 0)
pub local_content_box: Rect,     // 本地未缩放内容盒
pub local_to_final: Affine2D,    // 本地未缩放坐标到最终世界坐标
pub border_polygon: ConvexPolygon,  // 精确最终边框凸多边形
pub content_polygon: ConvexPolygon, // 精确最终内容凸多边形
pub clip_polygon: ConvexPolygon,    // 视口与祖先裁剪的精确最终凸交集
```

`local_border_box` 的宽高等于未缩放布局边框尺寸；`local_content_box` 按 padding 派生并在本地空间钳制到非负尺寸。显示列表直接消费 `local_border_box`、`local_to_final` 和 `local_content_box`，命中测试通过 `local_to_final.inverse()` 回到 `local_border_box`，不重新计算布局或样式。

### 2. `Transform::Rotate`、角度与编译期语法

```rust
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
}
```

`Style.transform` 仍是单函数 `Option<Transform>`，字段级联保持 `other.transform.or(self.transform)`；`transform_origin` 独立级联，单独声明不触发有效 transform。有效 transform 继续严格由 `Style.transform.is_some()` 判定，因此 `rotate(0deg)`、`scale(0)` 与 `translate(0, 0)` 都保持 `Some` 并建立包含块/层叠上下文。

`style!` 严格、大小写敏感地接受 `rotate(<angle>)`，其中 `<angle>` 是带小写 `deg` 的有符号/无符号十进制有限 `f32`：

```css
transform: rotate(45deg);
transform: rotate(-0.5deg);
transform: rotate(+90deg);
```

拒绝裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、`NaN`、`infinite`、错误大小写、多函数列表、额外 token 和畸形括号。角度 `-0.0` 归为 `0.0`；有限角度在 `f64` 中归一到 `(-180, 180]`；程序化非有限角度归为 `0.0`。`±0`、`±90`、`±180` 使用精确矩阵常量，不依赖浮点三角函数的尾差。屏幕坐标 `+x` 向右、`+y` 向下时，正角度按 CSS 视觉方向顺时针旋转。

### 3. 未缩放基准、原点与 `parent ∘ own` 传播

每个节点的未缩放基准仍由正常流/定位求解、祖先滚动、相对偏移与粘性位移组成；固定节点仅在不存在有效 transform 祖先时把祖先滚动/位移/仿射/裁剪重置到目标视口。令节点本地未缩放坐标原点为本地边框盒左上角，`O_i` 为解析后的本地 `transform_origin`（缺省为本地边框盒中心）。自身局部仿射为：

```text
Translate(tx, ty): M_i = T(tx, ty)                       // 不使用原点
Scale(sx, sy):     M_i = T(O_i) * S(sx, sy) * T(-O_i)
Rotate(deg):       M_i = T(O_i) * R(deg) * T(-O_i)
None:              M_i = Identity
```

`local_to_final` 按祖先顺序组合：

```text
A_i = A_parent * T(base_origin_i_in_parent_local) * M_i
```

即最终先应用自身局部变换，再按父到根逆序应用祖先仿射，严格满足 `parent ∘ own`。`base_origin_i_in_parent_local` 已包含未缩放正常流/定位结果、祖先滚动、相对偏移和粘性视觉位移，不得在子链重复累加。父级仿射影响后代最终位置、形状、裁剪与命中，但不写回正常流、flex、尺寸、滚动范围/偏移、粘性求解输入或绝对/固定未缩放包含块。

### 4. 精确凸裁剪、边距、固定隔离与可见性

每个节点的 `clip_polygon` 是目标视口与所有有效祖先裁剪的精确凸交集，不包含节点自身的 `overflow`（节点自身 overflow 只裁剪后代）。对视口或无有效 transform 祖先的固定节点，裁剪从目标视口矩形多边形开始；有有效 transform 候选祖先时沿祖先仿射与裁剪链继续。

节点给后代的裁剪从当前继承 `clip_polygon` 出发：对每个非 `Visible` 轴，取节点本地边框在该轴的边界半平面；若为 `Overflow::Clip`，先在本地轴上扩展非负 `overflow-clip-margin`，再随节点 `local_to_final` 仿射变换该半平面/裁剪边界，最后与继承凸多边形精确求交。`Overflow::Hidden`/`Scroll`/`Auto` 不扩展边距。一次仅裁剪一轴时只加入该轴的两条半平面，另一轴保持继承凸区域，不错误构造有限矩形。`clip_rect` 始终等于 `clip_polygon.bounds()`，仅作保守 AABB/scissor。

`visible` 要求本地宽高为正、`local_to_final` 非奇异、`border_polygon` 与 `clip_polygon` 的精确交集为正面积，且 `content_box` 宽高非负；不得用旋转后 `border_box`/`clip_rect` 的 AABB 相交代替。零缩放轴使仿射奇异且边框多边形面积为零，因此节点不可见且不可命中；负缩放与旋转通过精确多边形和绕序归一化处理。

### 5. 显示列表、局部 SDF 与命中

`FillRect` 与 `StrokeRect` 新增：

```rust
pub affine: Affine2D,
```

`DisplayList::fill_rect`/`stroke_rect` 保持既有签名并用 `Affine2D::IDENTITY` 委托；新增带 `Affine2D` 的显式方法供布局使用。布局生成的 `FillRect.rect`/`StrokeRect.rect` 为 `local_border_box`，`affine` 为 `local_to_final`，`clip` 为精确继承 `Clip`。因此 1.15 的“显示命令矩形等于最终 `border_box`”断言迁移为“命令矩形为本地几何，经仿射映射后精确等于最终多边形/边框”。

圆角半径与描边宽度保持为 `Style` 的局部单位值，不再保持屏幕恒定：它们与局部矩形一起经 `Affine2D` 旋转、缩放和非均匀变形。1.15 中“缩放不改变边框宽度/圆角半径”的断言显式迁移：`scale(2)` 使最终描边宽度与圆角几何按同一仿射放大，旋转使圆角/描边方向随形状旋转。

CPU 与 GPU 共用同一数学流程：先用保守 scissor/AABB 限定扫描或绘制区域；对每个屏幕像素中心检查精确 `clip_polygon` 半平面；再用 `local_to_final.inverse()` 映射到局部空间；最后在局部空间计算圆角矩形/描边 SDF 与覆盖率。奇异/不可逆命令不渲染。GPU scissor 只裁剪到 `Clip.rect ∩ viewport`，精确旋转裁剪由 shader 对 `Clip.polygon` 的全部边生成半平面逐一判断，不能退回 AABB。

命中测试首选 `visible` 节点按逆 `stacking_order` 排序，对每个候选依次：检查点位于精确 `clip_polygon` 内；调用 `local_to_final.inverse()`（`None` 则跳过）；映射点到局部坐标；检查 `local_border_box.contains(local_point)`。命中不重新解析 `rotate`/`transform-origin`，不使用旋转后 AABB，不命中圆角之外但仍在本地边框盒内的区域（与 1.15 矩形命中语义保持一致）。

### 6. GPU uniform 与半平面 storage buffer

当前 GPU `UNIFORM_SIZE = 80`。本轮把 `DrawUniforms` 扩展为 112 字节（7 个 `vec4`）：

- `viewport: vec4<f32>`、`rect: vec4<f32>`、`color: vec4<f32>`、`shape: vec4<f32>`；
- 逆仿射两行 `inv_x: vec4<f32>` 与 `inv_y: vec4<f32>`；
- `clip_meta: vec4<u32>`，其中 `x` 为精确半平面数量。

凸多边形顶点数随祖先裁剪链变化，不能固定为 4 条或 8 条而不近似。因此 bind group 新增 binding 1：片元阶段可读的只读 storage buffer `array<vec4<f32>>`，每条记录编码最终世界空间半平面 `a*x + b*y <= c`（第四分量为 0 填充）。每个命令按实际 `Clip.polygon` 边数生成半平面；无裁剪时 `clip_meta.x = 0` 并绑定最小占位 buffer。`prepare_fill`/`prepare_stroke` 从同一 `Affine2D::inverse()` 打包矩阵，逆仿射失败则跳过命令；scissor 仅由保守 `Clip.rect` 计算。`UNIFORM_SIZE`、绑定布局和 WGSL 结构同步更新，不以截断多边形或 AABB 代替精确裁剪。

### 7. 数值安全、确定性与依赖选型

程序化 `Translate` 非有限分量归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`；`Scale` 非有限分量归 `1.0`、有限值钳制到既有安全上限；`Rotate` 非有限角度归 `0.0` 并按角度规则归一；`transform_origin` 非有限分量归 `0.0`、有限极端值钳制到安全范围。仿射组合、逆矩阵、点映射、凸求交与 AABB 使用 `f64` 中间精度并做相对奇异阈值和有限检查；公开坐标、矩阵、多边形、AABB 与裁剪保持有限、负零归正零。极值或退化结果按有限安全边界钳制，极端嵌套、零视口、零缩放与奇异矩阵不得产生 `NaN`、无穷或 panic，相同输入重复布局逐项确定。

实现前评估 Rust 生态成熟几何/解析方案：

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `euclid` | MPL-2.0 | Servo 生态长期活跃、使用广 | 提供完整二维/三维变换与投影，超出受限二维仿射与现有公开几何模型，仍缺少与 `LayoutNode`/`Clip` 精确对接 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，广泛用于二维几何 | 含仿射与曲线/路径体系，但本轮不需要曲线/描边路径引擎，引入会增加依赖与公开 API 面 | 不引入 |
| `glam` | MIT OR Apache-2.0 OR Zlib | 游戏/图形生态活跃、使用广 | 通用 SIMD/矩阵类型，不直接提供保守多边形裁剪与现有 `f64` 中间精度安全规则 | 不引入 |
| `nalgebra` | Apache-2.0 | 线性代数库成熟、使用广 | 通用矩阵/线性代数显著超出本轮 2×3 仿射需求，编译与语义成本高 | 不引入 |
| `cssparser` | MPL-2.0 | Servo 生态成熟、使用广 | 运行期 CSS token 解析，与 `style!` 编译期展开及“无运行期 CSS 解析器”红线冲突 | 不引入 |

现有 `Point`/`Rect`/`Clip` 与受限变换模型已由 workspace 持有，本轮只需要 2×3 仿射、逆变换和凸多边形半平面裁剪；在标准库 `Vec` 上实现可保持零新增依赖、编译期宏展开、`unsafe_code = "deny"` 与现有审计/许可证门禁完全兼容。因此自研受限 `Affine2D`、`ConvexPolygon` 与裁剪组合，不新增依赖。

### 8. 兼容性与测试迁移

- `Clip` 移除 `Copy` 与 `const` 构造是有意兼容变化：保留 `Clip::new(rect)` 调用形式与 `Debug + Clone + PartialEq`，调用点按 `.clone()` 迁移；在变更说明和文档中明确记录，不采用固定顶点上限或 `unsafe` 静态存储。
- 1.15 显示测试中“命令 `rect == final border_box`”迁移为局部几何、仿射映射结果与最终多边形/AABB 的一致性断言；无变换/单位仿射的旧的矩形结果仍须逐像素保持基线。
- 1.15 中“缩放不改变边框宽度/圆角半径”的断言迁移为局部 SDF 随仿射旋转/缩放/非均匀变形的测试，并在设计、任务、文档与验证记录中显式列出，不能静默删除。
- `Clip::new(rect)` 对轴对齐矩形保持既有裁剪区域；旧无 transform 场景的几何、显示与命中基线不得回归。所有 1.15 的布局隔离、包含块、层叠、滚动、粘性、固定条件隔离与五变体溢出断言继续由 1.16 规格覆盖。

## Risks / Trade-offs

- [旋转后多边形顶点数随祖先裁剪增长] -> 使用动态 `Vec<Point>` 凸多边形与 GPU storage buffer，不设固定上限；CPU 与 GPU 共享半平面约定，并以祖先旋转裁剪测试验证交点稳定。
- [`Clip` 失去 `Copy` 可能影响既有调用] -> 明确作为有意的兼容迁移，保留 `Clone` 与 `Clip::new(rect)` 构造，批量迁移调用点并加入编译验证。
- [GPU 与 CPU 的浮点差异导致裁剪边缘不一致] -> 两端都从同一最终 `Clip.polygon` 生成半平面，使用一致方向/容差与局部逆仿射 SDF，并用旋转/非均匀缩放/嵌套裁剪像素测试校验既有容差。
- [描边宽度/圆角随缩放变形会改变 1.15 外观] -> 明确列为 1.16 语义变更，迁移旧断言与文档，并保留单位仿射/无变换基线。
- [极端矩阵、近奇异矩阵或多边形数值不稳定] -> `f64` 中间精度、相对奇异阈值、逆结果有限检查与公开结果钳制；加入非有限/极端嵌套/重复布局测试。
- [若引入成熟几何库会增加依赖与语义冲突] -> 记录候选评估并选择受限自研，接受为零新增依赖维护小幅几何算法的成本。

