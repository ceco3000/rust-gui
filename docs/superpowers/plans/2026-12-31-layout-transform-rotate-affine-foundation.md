# 受限二维通用仿射、rotate 与精确凸裁剪基础实现计划

> **For agentic workers:** 必须按本计划逐任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不得模拟批准、不得改写已批准规格，也不得跳过任何人工门禁。

> **执行状态：已完成并归档。**

**Goal:** 在版本 `1.15` 的样式、编译期宏、未缩放布局、定位、滚动、粘性、裁剪、层叠、显示列表、命中测试、无窗口交互与 CPU/GPU 离屏渲染基础上，交付版本 `1.16` 的受限二维通用仿射基础闭环：公开 `Affine2D`、`ConvexPolygon`、`Transform::Rotate`、局部/最终 `LayoutNode` 几何与 `Clip { rect, polygon }`，实现严格 `rotate(<angle>deg)` 编译期语法、围绕解析本地原点的单函数变换、`parent ∘ own` 最终传播、精确凸多边形裁剪、逆仿射命中、局部空间圆角/描边 SDF、GPU 半平面 storage buffer、奇异矩阵安全、1.15 显式迁移、ECC 审查及真实验证证据。

**Architecture:** `rgui-graphics-core/src/geometry.rs` 定义公开 `Affine2D`、`ConvexPolygon` 与仅 `Clone` 的 `Clip`；`Affine2D` 使用 `f64` 中间计算并在写出 `f32` 前做有限性与负零规范化。`rgui-lang/src/style.rs` 扩展单函数 `Transform::{Translate, Scale, Rotate}`，`rgui-macros/src/css.rs` 只在编译期解析 `rotate(<angle>deg)`。`rgui-lang/src/layout.rs` 继续以未缩放几何完成正常流、flex、包含块、滚动、粘性和固定求解，随后在唯一最终视觉阶段解析本地 `transform_origin`、构造自身仿射，并严格按 `parent ∘ own` 生成 `local_to_final`、精确多边形和保守 AABB；`overflow-clip-margin` 先在本地轴扩展，再随节点仿射变换并与继承裁剪精确求交。`Clip.rect`、`border_box`、`content_box` 与 `clip_rect` 仅作为精确多边形的保守 AABB/scissor。`display_list`、`hit_test`、`InteractionRuntime`、CPU 与 GPU 只消费最终局部几何、仿射、精确裁剪与局部半径/描边宽度，不维护第二套近似。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-graphics-core`、`rgui-lang`、`rgui-macros`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-workspace-checks`、`rgui-vertical-slice`；使用单元测试、集成测试、`trybuild` 编译失败测试、CPU 离屏像素测试与带明确 `GpuUnavailable` 语义的 GPU 测试。零新增 crate、第三方依赖、`unsafe`、运行期 CSS/几何字符串解析器、JIT、动态解释器或 tracing GC。

**Spec:** `openspec/changes/layout-transform-rotate-affine-foundation/proposal.md`、`design.md`、`tasks.md` 及该变更下全部 17 份 delta specs：`compile-time-language`、`headless-interaction-runtime`、`layout-absolute-positioning`、`layout-fixed-positioning`、`layout-overflow-clip`、`layout-overflow-clipping`、`layout-per-axis-overflow`、`layout-relative-positioning`、`layout-scroll-container`、`layout-stacking-contexts`、`layout-sticky-positioning`、`layout-transform-containment`、`layout-transform-rotate-affine`、`layout-transform-scale-origin`、`layout-transform-translate`、`layout-tree-foundation`、`rendering-foundation`。

**Route:** `T3 | OpenSpec + Superpowers + ECC`

## Global Constraints

- `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、测试、宏、`Cargo.toml`、实现文档或 `.codex/`。本计划处于待批准状态，所有复选框保持 `- [ ]`，不得提前执行验证或实现命令。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若与已批准规格冲突，立即停止并走规格重新确认，不得用代码静默覆盖契约。
- 在首个 Rust 编辑前，先用 `cat` 完整读取 ECC `rust-patterns` 与 `rust-testing` 技能；实现后执行 ECC Rust 代码审查与 `security-review`，发现必须用失败测试复现、修复并重跑后关闭。
- 公开 API 精确为：`rgui_graphics_core::{Affine2D, ConvexPolygon, Clip}`，`rgui_lang` 根模块重导出 `Affine2D`、`Point`、`Transform`；`Affine2D { a, b, c, d, tx, ty: f32 }` 满足 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`；`Transform::{Translate { x, y }, Scale { x, y }, Rotate { degrees }}`；`Clip { rect: Rect, polygon: ConvexPolygon }` 仅派生 `Debug, Clone, PartialEq`。
- `Affine2D` 必须提供 `IDENTITY`、`translation(x, y)`、`scaling(x, y)`、`rotation_degrees(degrees)`、`map_point(point) -> Option<Point>`、`outer.after(inner)`、`inverse() -> Option<Affine2D>`；`after` 先应用 `inner` 再应用 `outer`。`f64` 中间计算、相对奇异阈值、有限检查、逆失败返回 `None`、公开结果负零归 `+0.0`。
- `ConvexPolygon` 表示最终世界坐标中的有限凸多边形，规范化顶点绕序，提供顶点读取、保守 `bounds()`、`contains(point)`、`area()`、`transformed(affine)`、`intersection(&other)` 与统一半平面导出；Sutherland–Hodgman 逐边裁剪按确定顺序执行并清理连续重复点，零面积/退化允许为空或退化，禁止以 AABB 代替真值。
- `Clip::new(rect)` 保留并生成矩形精确多边形；新增 `Clip::from_polygon(rect, polygon)`。`Clip` 有意移除 `Copy` 与 `const` 构造，所有旧按值复制点改为 `.clone()`；`FillRect`/`StrokeRect` 新增 `affine: Affine2D`，旧 `DisplayList::fill_rect`/`stroke_rect` 保持原签名并以 `Affine2D::IDENTITY` 委托，新增 `fill_rect_with_affine`/`stroke_rect_with_affine`。
- `LayoutNode` 保留 `border_box`、`content_box`、`clip_rect` 字段名并更新为精确多边形的保守最终 AABB；新增 `rotate: f32`、`local_border_box: Rect`、`local_content_box: Rect`、`local_to_final: Affine2D`、`border_polygon: ConvexPolygon`、`content_polygon: ConvexPolygon`、`clip_polygon: ConvexPolygon`。全部 `LayoutNode`、`NormalizedStyle`、`NodeVisualMeta`、`TraversalContext`、`AppendNodeContext` 构造点必须同步迁移。
- 最终视觉传播严格为 `parent ∘ own`。`Translate` 不使用 `transform_origin`；`Scale` 与 `Rotate` 围绕解析后的本地 `transform_origin`。最终仿射不得写回正常流、flex、尺寸、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块；固定节点仅在不存在有效 transform 祖先时重置祖先滚动/位移/仿射/裁剪。有效 transform 严格由 `Style.transform.is_some()` 判定，`rotate(0deg)`、`translate(0, 0)`、`scale(0)` 均有效并保持既有包含块、原子层叠与 Fixed 隔离语义。
- CPU 与 GPU 共享最终 `Clip.polygon` 半平面和 `Affine2D::inverse()`；圆角半径与描边宽度属于局部空间，随旋转、缩放和非均匀缩放变形。不可逆/奇异命令在两端跳过。GPU `UNIFORM_SIZE = 112`（7 个 `vec4`），binding 1 为片元可读只读 `array<vec4<f32>>` 半平面 storage buffer，无裁剪时 `clip_meta.x = 0` 并绑定最小占位 buffer；GPU scissor 仅由 `Clip.rect ∩ viewport` 计算。
- 数值安全：`Translate` 非有限分量归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`；`Scale` 非有限分量归 `1.0`、有限值钳制到既有安全上限；`Rotate` 非有限角度归 `0.0`、有限角度用 `f64` 归一到 `(-180, 180]`；`transform_origin` 非有限分量归 `0.0`、有限极端值钳制。零视口、极端嵌套、零缩放、奇异/近奇异矩阵、极大半平面数、非有限输入和重复布局必须有限、确定、无 `NaN`、无穷或 panic。
- 依赖评估选择自研受限 `Affine2D`/`ConvexPolygon`：已比较 `euclid`、`kurbo`、`glam`、`nalgebra`、`cssparser`，均因公开 API 面、语义或运行期解析红线不引入；不得新增任何依赖，不得越过 `unsafe_code = "deny"` 或引入反向/循环依赖。
- 所有验证结论以获批后的真实命令输出为准；`GpuUnavailable` 必须记录为明确跳过及真实原因，不得写作 GPU 测试通过。目标目录不得超过 5,000,000,000 bytes；超限时执行 `cargo clean` 后继续，未验证不得声称完成或测试通过。

## 规格覆盖映射

| Delta spec | 关键契约 | 覆盖任务 | 主要验证 |
|---|---|---|---|
| `compile-time-language` | 宏编译期展开、无运行期解析器、`rotate(<angle>deg)` 正反诊断、样式透明传递 | Task 3、Task 11 | `style_transform_rotate_macro`、`compile_fail`、依赖图与审查 |
| `headless-interaction-runtime` | 运行时消费精确裁剪/逆仿射/局部边框，焦点可见性、重放、无效输入不变 | Task 9、Task 10 | `transform_rotate`、既有运行时回归 |
| `layout-absolute-positioning` | 绝对包含块与布局求解不读取最终仿射，旋转后命中/裁剪精确 | Task 4、Task 5、Task 10 | `layout_transform_rotate_containment`、既有定位测试 |
| `layout-fixed-positioning` | 仅无有效 transform 祖先时固定隔离；有效 transform 祖先参与仿射/裁剪链 | Task 4、Task 5、Task 10 | `layout_transform_rotate_containment`、既有 fixed 测试 |
| `layout-overflow-clip` | `Overflow::Clip` 本地边距扩展、精确凸裁剪、`visible` 正面积 | Task 5、Task 10 | `layout_transform_rotate_clipping` |
| `layout-overflow-clipping` | 继承裁剪凸交集、保守 `clip_rect`/scissor、非 AABB 真值 | Task 5、Task 7、Task 8 | 布局裁剪、CPU 精确裁剪、GPU 半平面测试 |
| `layout-per-axis-overflow` | 逐轴裁剪只加入相应半平面，不错误构造有限矩形，边距按轴处理 | Task 5、Task 10 | `layout_transform_rotate_clipping`、既有逐轴测试 |
| `layout-relative-positioning` | 相对偏移作为未缩放基准参与最终平移，不写回仿射 | Task 4、Task 10 | `layout_transform_rotate_affine`、既有 relative 测试 |
| `layout-scroll-container` | 滚动范围/偏移求解保持未缩放；滚动位移进入最终基准，固定隔离条件保持 | Task 4、Task 9、Task 10 | containment、runtime、既有 scroll 测试 |
| `layout-stacking-contexts` | 有效 transform（含 `rotate(0deg)`）建立原子层叠/包含块；`overflow`/`transform_origin` 不建立；层级顺序不变 | Task 2、Task 4、Task 5、Task 10 | `layout_transform_rotate_containment`、既有 stacking 测试 |
| `layout-sticky-positioning` | 粘性求解输入不读取仿射，粘性位移作为未缩放基准参与最终传播 | Task 4、Task 10 | containment、既有 sticky 测试 |
| `layout-transform-containment` | 有效 transform 的包含块、原子层叠、Fixed 隔离、滚动范围隔离全部保持 | Task 4、Task 5、Task 10 | `layout_transform_rotate_containment`、既有 containment 测试 |
| `layout-transform-rotate-affine` | `Affine2D`、`ConvexPolygon`、`Transform::Rotate`、局部/最终字段、`parent ∘ own`、精确裁剪/命中、数值安全 | Task 1、Task 2、Task 3、Task 4、Task 5、Task 10 | 几何单测、宏、布局、裁剪、命中、数值矩阵 |
| `layout-transform-scale-origin` | 现有 scale/origin 语义迁移到通用仿射，原点缩放、负/零缩放、边距和命中保持 | Task 2、Task 4、Task 5、Task 10 | 既有 scale 测试迁移与回归 |
| `layout-transform-translate` | 现有 translate 语义保持，Translate 不使用原点，布局不写回，显示/命中一致 | Task 2、Task 4、Task 10 | 既有 translate 测试与旋转链组合 |
| `layout-tree-foundation` | 公开节点字段、命中顺序、显示/查询共享最终真值、零尺寸/奇异安全 | Task 2、Task 4、Task 5、Task 6、Task 10 | `layout_transform_rotate_affine`、`layout_transform_rotate_hit`、`layout_transform_rotate_display` |
| `rendering-foundation` | 精确半平面 CPU/GPU 渲染、局部 SDF、112B uniform、storage buffer、不可逆跳过、1.15 迁移、双后端容差 | Task 6、Task 7、Task 8、Task 10、Task 11 | CPU/GPU 测试、`--backend both`、验证记录 |

---

## Task 1：公开 `Affine2D` 与 `ConvexPolygon` 几何基础

**Files:**
- Modify: `rgui-graphics-core/src/geometry.rs`
- Modify: `rgui-graphics-core/src/lib.rs`
- Modify: `rgui-graphics-core/tests/geometry.rs`
- Create: `rgui-graphics-core/tests/affine_convex.rs`

**Interfaces:**
- 产出：`rgui_graphics_core::{Affine2D, ConvexPolygon, Clip, Point, Rect}`。
- `Affine2D` 精确字段与签名：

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

impl Affine2D {
    pub const IDENTITY: Self;
    #[must_use]
    pub fn translation(x: f32, y: f32) -> Self;
    #[must_use]
    pub fn scaling(x: f32, y: f32) -> Self;
    #[must_use]
    pub fn rotation_degrees(degrees: f32) -> Self;
    #[must_use]
    pub fn map_point(self, point: Point) -> Option<Point>;
    #[must_use]
    pub fn after(self, inner: Self) -> Self;
    #[must_use]
    pub fn inverse(self) -> Option<Self>;
}
```

- `ConvexPolygon` 精确签名：

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct ConvexPolygon {
    vertices: Vec<Point>,
}

impl ConvexPolygon {
    #[must_use]
    pub fn new(vertices: Vec<Point>) -> Self;
    #[must_use]
    pub fn from_rect(rect: Rect) -> Self;
    #[must_use]
    pub fn vertices(&self) -> &[Point];
    #[must_use]
    pub fn bounds(&self) -> Rect;
    #[must_use]
    pub fn contains(&self, point: Point) -> bool;
    #[must_use]
    pub fn area(&self) -> f32;
    #[must_use]
    pub fn transformed(&self, affine: Affine2D) -> Self;
    #[must_use]
    pub fn intersection(&self, other: &Self) -> Self;
    #[must_use]
    pub fn half_planes(&self) -> Vec<[f32; 4]>;
}
```

- `half_planes()` 每条为 `[a, b, c, 0.0]`，世界坐标内约定 `a*x + b*y <= c`；空/退化多边形返回空半平面集合。
- Consumes：现有 `Point`、`Rect` 与全部核心几何不变量。

- [x] **Step 1: 成功加载 ECC Rust 技能后先写公开几何失败测试**

首次编辑 Rust 源文件前执行只读加载：

Run: `cat /Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-patterns/SKILL.md`

Run: `cat /Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-testing/SKILL.md`

Expected: 两份技能完整加载，后续实现遵循函数式优先、`f64` 中间计算、无 `unsafe`、确定性裁剪与针对性测试要求。

在 `rgui-graphics-core/tests/affine_convex.rs` 写入真实测试代码：

```rust
use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect};

fn assert_close(actual: Point, expected: Point) {
    assert!((actual.x - expected.x).abs() <= 1e-4, "x: {actual:?} != {expected:?}");
    assert!((actual.y - expected.y).abs() <= 1e-4, "y: {actual:?} != {expected:?}");
}

#[test]
fn affine_after_order_inverse_and_exact_quadrants() {
    let outer = Affine2D::translation(10.0, 0.0);
    let inner = Affine2D::scaling(2.0, 2.0);
    assert_eq!(
        outer.after(inner).map_point(Point::new(1.0, 1.0)),
        Some(Point::new(12.0, 2.0))
    );
    assert_eq!(
        Affine2D::rotation_degrees(90.0).map_point(Point::new(2.0, 0.0)),
        Some(Point::new(0.0, 2.0))
    );
    assert_eq!(
        Affine2D::rotation_degrees(180.0).map_point(Point::new(2.0, -3.0)),
        Some(Point::new(-2.0, 3.0))
    );
    let composed = Affine2D::translation(7.0, -4.0)
        .after(Affine2D::rotation_degrees(90.0))
        .after(Affine2D::scaling(2.0, 0.5));
    let inverse = composed.inverse().expect("non-singular transform");
    assert_close(
        inverse.map_point(composed.map_point(Point::new(3.0, 4.0)).unwrap()).unwrap(),
        Point::new(3.0, 4.0),
    );
}

#[test]
fn affine_rejects_singular_and_non_finite_and_normalizes_negative_zero() {
    assert_eq!(Affine2D::scaling(0.0, 2.0).inverse(), None);
    assert_eq!(Affine2D::scaling(2.0, 0.0).inverse(), None);
    assert_eq!(Affine2D::scaling(1e-30, 1.0).inverse(), None);
    assert_eq!(
        Affine2D::rotation_degrees(f32::NAN),
        Affine2D::IDENTITY
    );
    assert_eq!(
        Affine2D::translation(-0.0, -0.0).map_point(Point::new(0.0, 0.0)),
        Some(Point::new(0.0, 0.0))
    );
    let bits = Affine2D::rotation_degrees(-0.0).map_point(Point::new(0.0, 0.0)).unwrap();
    assert_eq!(bits.x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(bits.y.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn convex_polygon_intersection_is_exact_not_aabb() {
    let subject = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 10.0, 10.0));
    let clip = ConvexPolygon::from_rect(Rect::new(5.0, 5.0, 10.0, 10.0));
    let intersection = subject.intersection(&clip);
    assert_eq!(intersection.bounds(), Rect::new(5.0, 5.0, 5.0, 5.0));
    assert!((intersection.area() - 25.0).abs() <= 1e-4);
    assert!(intersection.contains(Point::new(6.0, 6.0)));
    assert!(!intersection.contains(Point::new(4.0, 4.0)));

    let diamond = ConvexPolygon::from_rect(Rect::new(-5.0, -5.0, 10.0, 10.0))
        .transformed(Affine2D::rotation_degrees(45.0));
    let bounds = diamond.bounds();
    let corner = Point::new(bounds.x + 0.1, bounds.y + 0.1);
    assert!(bounds.contains(corner));
    assert!(!diamond.contains(corner), "AABB corner must not be treated as polygon truth");
}

#[test]
fn convex_polygon_half_planes_match_containment() {
    let polygon = ConvexPolygon::from_rect(Rect::new(2.0, 3.0, 8.0, 4.0));
    let planes = polygon.half_planes();
    assert_eq!(planes.len(), 4);
    for point in [Point::new(2.0, 3.0), Point::new(9.5, 6.5), Point::new(2.01, 3.01)] {
        assert!(planes.iter().all(|p| p[0] * point.x + p[1] * point.y <= p[2] + 1e-4));
    }
    assert!(planes.iter().any(|p| p[0] * -1.0 + p[1] * 3.0 > p[2]));
    assert!(planes.iter().all(|p| p[3] == 0.0));
}
```

- [x] **Step 2: 运行新几何测试确认公开 API 尚未存在导致失败**

Run: `cargo test -p rgui-graphics-core --test affine_convex`

Expected: FAIL，编译诊断指出 `Affine2D` 与 `ConvexPolygon` 未导出、相关方法不存在；不得通过降级测试规避。

- [x] **Step 3: 以 `f64` 中间计算实现规范化和精确凸裁剪**

在 `rgui-graphics-core/src/geometry.rs` 实现并遵循以下边界：

- 定义内部常量 `SINGULAR_REL_EPSILON: f64 = 1e-12`；输入/结果有限检查、负零规范化与 `f64 -> f32` 钳制集中在私有纯函数，禁止 `unwrap`、除零或 `NaN.clamp`。
- `Affine2D::translation`/`scaling` 对非有限分量采用确定性安全默认（平移分量归零、缩放分量归 `1.0`、有限值钳制到安全上限）；`rotation_degrees` 在 `f64` 中用 `rem_euclid(360.0)` 归一到 `(-180.0, 180.0]`，`0`、`90`、`180` 使用精确常量 `0.0`/`1.0`/`-1.0`，非有限角度返回单位矩阵；正角度在屏幕坐标 `+x` 向右、`+y` 向下时按顺时针映射。
- `after` 用 `f64` 完成 2×3 矩阵乘法并验证所有乘积/和有限；`inverse` 计算行列式 `det = a*d - b*c`，相对尺度 `scale = max(|a|,|b|,|c|,|d|)`，当 `scale == 0` 或 `|det| <= 1e-12 * scale * scale.max(1.0)` 时返回 `None`；所有逆系数写回前必须有限。
- `map_point` 先检查输入与矩阵有限；结果溢出或非有限返回 `None`；所有成功 `Point` 的 `-0.0` 归 `+0.0`。
- `ConvexPolygon::new` 拒绝含非有限顶点的输入并返回空多边形；去除连续重复点（含首尾重复），用 `f64` 有向面积规范化绕序；面积低于 `1e-12` 时返回退化/空结果，不允许非有限 bounds。
- `bounds` 遍历有限顶点生成保守 AABB；空多边形返回 `Rect::new(0.0, 0.0, 0.0, 0.0)`；`contains` 对非有限点、空/退化多边形及边界外返回 `false`，边界点允许含在内部；`area` 使用 `f64` 计算后有限规范化。
- `transformed` 对每个顶点调用 `affine.map_point`，任一失败返回空多边形，否则 `new` 重新清理和规范化；`intersection` 对空/退化返回空，按确定边序对 subject 做 Sutherland–Hodgman 裁剪，每轮只保留当前 clip 边内侧 `<= 容差` 的点与相邻边交点，用 `f64` 求交并在全部完成后清理、规范化；不得以 AABB 相交替代。
- `half_planes` 为每条规范边导出 `[dy, -dx, dy*x0 - dx*y0, 0.0]` 使 `a*x + b*y <= c` 与 `contains` 同号；空/退化返回空 `Vec`。
- 在 `rgui-graphics-core/src/lib.rs` 导出 `Affine2D` 与 `ConvexPolygon`；不得增加任何依赖。

- [x] **Step 4: 复跑几何测试与既有契约回归**

Run: `cargo test -p rgui-graphics-core --test affine_convex`

Expected: PASS，顺序、逆、奇异、非有限、负零、精确凸交、AABB 角外与半平面约定全部通过。

Run: `cargo test -p rgui-graphics-core --test geometry`

Expected: PASS，既有 `Point`、`Rect`、`RenderTarget` 行为不回归。

Run: `cargo test -p rgui-graphics-core --test contract`

Expected: PASS，既有后端/帧契约不回归。

---

## Task 2：公开 `Transform::Rotate`、精确 `LayoutNode`/`Clip`/显示命令 API 与调用点迁移

**Files:**
- Modify: `rgui-graphics-core/src/geometry.rs`
- Modify: `rgui-graphics-core/src/display_list.rs`
- Modify: `rgui-graphics-core/src/lib.rs`
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-graphics-cpu/src/raster.rs`
- Modify: `rgui-graphics-gpu/src/lib.rs`
- Modify: `rgui-graphics-core/tests/geometry.rs`
- Modify: `rgui-graphics-core/tests/contract.rs`
- Modify: `rgui-lang/tests/style_model.rs`
- Modify: `rgui-lang/tests/style_transform.rs`
- Modify: `rgui-lang/tests/layout_transform_scale.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_clipping.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_queries.rs`
- Modify: `rgui-lang/tests/layout_transform_translate.rs`
- Modify: `rgui-lang/tests/layout_stacking_contexts.rs`
- Modify: `rgui-lang/tests/layout_fixed_positioning.rs`
- Modify: `rgui-lang/tests/layout_transform_containment.rs`
- Modify: `rgui-graphics-cpu/tests/cpu_renderer.rs`
- Modify: `rgui-graphics-gpu/tests/gpu_backend.rs`
- Create: `rgui-lang/tests/style_rotate_affine_api.rs`
- Create: `rgui-lang/tests/ui/fail/clip_not_copy.rs` 与 `clip_not_copy.stderr`

**Interfaces:**
- `rgui_lang` 根模块重导出 `Affine2D`、`Point`、`Transform`；`Transform` 为：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
}
```

- `Clip` 与 `ConvexPolygon` 构造签名：

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub rect: Rect,
    pub polygon: ConvexPolygon,
}

impl Clip {
    #[must_use]
    pub fn new(rect: Rect) -> Self;
    #[must_use]
    pub fn from_polygon(rect: Rect, polygon: ConvexPolygon) -> Self;
}
```

- `FillRect`/`StrokeRect` 均新增 `pub affine: Affine2D`；`DisplayList` 保留旧方法并新增：

```rust
pub fn fill_rect(&mut self, rect: Rect, color: Color, corner_radius: f32, clip: Option<Clip>);
pub fn fill_rect_with_affine(
    &mut self,
    rect: Rect,
    color: Color,
    corner_radius: f32,
    clip: Option<Clip>,
    affine: Affine2D,
);
pub fn stroke_rect(
    &mut self,
    rect: Rect,
    color: Color,
    stroke_width: f32,
    corner_radius: f32,
    clip: Option<Clip>,
);
pub fn stroke_rect_with_affine(
    &mut self,
    rect: Rect,
    color: Color,
    stroke_width: f32,
    corner_radius: f32,
    clip: Option<Clip>,
    affine: Affine2D,
);
```

- `LayoutNode` 保留现有全部字段并新增：

```rust
pub rotate: f32,
pub local_border_box: Rect,
pub local_content_box: Rect,
pub local_to_final: Affine2D,
pub border_polygon: ConvexPolygon,
pub content_polygon: ConvexPolygon,
pub clip_polygon: ConvexPolygon,
```

- `border_box`、`content_box`、`clip_rect` 分别精确等于对应多边形的 `bounds()`；`local_to_final` 是本地未缩放坐标到最终世界的仿射。
- Consumes Task 1 的 `Affine2D`、`ConvexPolygon` 与规范化/精确多边形实现。

- [x] **Step 1: 写 API、级联、显示命令与 `Clip` 非 `Copy` 失败测试**

在 `rgui-lang/tests/style_rotate_affine_api.rs` 写入：

```rust
use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, Point, Rect, RenderTarget,
};
use rgui_lang::{LayoutNode, Style, Transform};

fn assert_clone<T: Clone>() {}

#[test]
fn public_rotate_and_affine_surface_is_available() {
    assert_clone::<Clip>();
    let transform = Transform::Rotate { degrees: 0.0 };
    assert_eq!(transform, Transform::Rotate { degrees: 0.0 });
    let style = Style {
        transform: Some(transform),
        transform_origin: Some(Point::new(1.0, 2.0)),
        ..Style::default()
    };
    assert_eq!(style.transform, Some(Transform::Rotate { degrees: 0.0 }));
    assert_eq!(style.transform_origin, Some(Point::new(1.0, 2.0)));
    let _: fn(&LayoutNode) -> (f32, Rect, Affine2D, &ConvexPolygon) = |node| {
        (
            node.rotate,
            node.local_border_box,
            node.local_to_final,
            &node.border_polygon,
        )
    };
}

#[test]
fn clip_polygon_and_display_list_affine_methods_preserve_old_defaults() {
    let rect = Rect::new(1.0, 2.0, 30.0, 40.0);
    let clip = Clip::new(rect);
    assert_eq!(clip.polygon, ConvexPolygon::from_rect(rect));
    assert_eq!(clip.rect, clip.polygon.bounds());
    assert_eq!(clip.clone(), clip);

    let target = RenderTarget::new(64, 64);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(rect, Color::rgb(1, 2, 3), 4.0, None);
    let affine = Affine2D::translation(5.0, -2.0);
    list.fill_rect_with_affine(rect, Color::rgb(4, 5, 6), 4.0, None, affine);
    list.stroke_rect(rect, Color::rgb(7, 8, 9), 1.0, 2.0, None);
    list.stroke_rect_with_affine(rect, Color::rgb(10, 11, 12), 1.0, 2.0, None, affine);

    match &list.commands[0] {
        DrawCommand::FillRect(fill) => assert_eq!(fill.affine, Affine2D::IDENTITY),
        DrawCommand::StrokeRect(stroke) => panic!("expected fill, got {stroke:?}"),
    }
    match &list.commands[1] {
        DrawCommand::FillRect(fill) => assert_eq!(fill.affine, affine),
        DrawCommand::StrokeRect(stroke) => panic!("expected fill, got {stroke:?}"),
    }
    match &list.commands[2] {
        DrawCommand::StrokeRect(stroke) => assert_eq!(stroke.affine, Affine2D::IDENTITY),
        DrawCommand::FillRect(fill) => panic!("expected stroke, got {fill:?}"),
    }
    match &list.commands[3] {
        DrawCommand::StrokeRect(stroke) => assert_eq!(stroke.affine, affine),
        DrawCommand::FillRect(fill) => panic!("expected stroke, got {fill:?}"),
    }
}
```

在 `rgui-lang/tests/ui/fail/clip_not_copy.rs` 写入：

```rust
fn consumes(_value: rgui_graphics_core::Clip) {}

fn main() {
    let clip = rgui_graphics_core::Clip::new(rgui_graphics_core::Rect::new(
        0.0, 0.0, 10.0, 10.0,
    ));
    consumes(clip.clone());
    consumes(clip);
}
```

Expected fixture `.stderr`: 只包含 `Clip` 未实现 `Copy` 的 E0382 所有权移动诊断；实现后用编译器真实输出逐字写入并复核，不得手写虚假诊断。

- [x] **Step 2: 运行 API 与编译失败测试确认失败**

Run: `cargo test -p rgui-lang --test style_rotate_affine_api`

Expected: FAIL，`Transform::Rotate`、`Clip.polygon`、`FillRect.affine`、`fill_rect_with_affine` 和新增 `LayoutNode` 字段尚未存在。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL，新增 `clip_not_copy` 夹具缺少 `.stderr` 且当前 `Clip` 仍可复制导致夹具无预期编译错误。

- [x] **Step 3: 扩展公开模型并迁移全部构件与复制点**

按以下要求做最小 API 迁移，不提前实现最终视觉传播：

- `rgui-graphics-core/src/geometry.rs`：把 `Clip` 改为 `Clone` 字段 `rect`/`polygon`，实现 `new` 与 `from_polygon`，`new` 调用 `ConvexPolygon::from_rect(rect)`；移除 `Copy` 与 `const fn`。
- `rgui-graphics-core/src/display_list.rs`：为 `FillRect`/`StrokeRect` 添加 `affine`；旧 `fill_rect`/`stroke_rect` 以 `Affine2D::IDENTITY` 调用新 `with_affine` 方法；保持旧方法参数顺序与返回 `()`。
- `rgui-lang/src/lib.rs`：根重导出 `Affine2D`、`Point`，并导出 `Transform`；`rgui-lang/src/style.rs` 扩展 `Transform::Rotate { degrees }`，`Style::apply_over` 继续用 `other.transform.or(self.transform)` 与 `other.transform_origin.or(self.transform_origin)` 独立级联。
- `rgui-lang/src/layout.rs`：在 `NormalizedStyle` 保存 `rotate: f32`、`transform_origin: Option<Point>`、`has_transform: bool`；`normalize_own_transform` 对 `None` 返回平移 `(0, 0)`、缩放 `(1, 1)`、旋转 `0.0`，对非有限分量按 Global Constraints 归一；新增 `normalize_rotation_degrees` 用 `f64` 归一到 `(-180, 180]` 并将 `-0.0` 归零。
- `LayoutNode` 全部构造点先写入兼容的临时最终值：`local_border_box = Rect::new(0.0, 0.0, border_box.width, border_box.height)`、`local_content_box = local_border_box`（随后由 padding 规则派生）、`local_to_final = Affine2D::translation(border_box.x, border_box.y)`、`border_polygon = ConvexPolygon::from_rect(local_border_box).transformed(local_to_final)`、`content_polygon = border_polygon.clone()`、`clip_polygon = ConvexPolygon::from_rect(clip_rect)`、`rotate` 来自规范化值。Task 4 会用唯一真实最终阶段替换这些兼容初始化，禁止保留两套最终计算。
- 在 `NodeVisualMeta`、`TraversalContext`、`AppendNodeContext` 及 `synthetic_node` 等全部构造器中同步满足 `#[derive(PartialEq)]`，不得遗漏导致隐藏默认值。
- `rgui-lang/tests/style_transform.rs` 中现有 `Transform` 穷尽匹配必须增加 `Transform::Rotate { .. }` 分支；`style_model.rs` 与其他对 `Transform` 做穷尽匹配的实现测试同步增加分支并断言 `Rotate` 默认值与独立级联。
- 把现有所有按值复制 `Clip` 或 `const CLIP` 的位置迁移为 `.clone()` 与普通构造；CPU/GPU 初始阶段可继续读取 `clip.rect` 并通过 `Clip::new` 旧路径，使 Task 2 不提前改变像素语义。
- 在 `layout_transform_scale_queries.rs`、`layout_transform_scale_clipping.rs` 与其他编译受影响的 1.15 断言中只做 `Clip` 所有权和字段编译迁移；1.16 语义迁移保留到 Task 10 并以迁移测试重新确认，不得删除旧基线断言。

- [x] **Step 4: 复跑 API、编译失败与旧样式回归**

Run: `cargo test -p rgui-lang --test style_rotate_affine_api`

Expected: PASS，公开字段、枚举、级联、`Clip` 克隆与默认单位仿射命令通过。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，`clip_not_copy` 输出与真实 `.stderr` 完全匹配，旧编译失败夹具保持。

Run: `cargo test -p rgui-lang --test style_transform`

Expected: PASS，旧 `translate`/`scale` 级联与值保持。

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: PASS，旧 translate 几何不回归。

Run: `cargo test -p rgui-lang --test layout_transform_scale`

Expected: PASS，旧 scale 单元与集成基线保持。

Run: `cargo test -p rgui-graphics-core --test contract`

Expected: PASS，命令构造兼容默认单位仿射。

---

## Task 3：`style!` 编译期 `rotate(<angle>deg)` 语法与拒绝矩阵

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_rotate_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_rotate_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_bare_number.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_rad.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_turn.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_percent.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_calc.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_expression.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_exponent.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_non_finite.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_uppercase.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_multi_function.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_extra_token.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_rotate_malformed.rs` 与 `.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_rotate.rs` 与 `rgui-lang/tests/ui/fail/style_transform_rotate.stderr`

**Interfaces:**
- `style!` 只接受严格小写单函数 `rotate(<angle>deg)`；`<angle>` 为可选正负号加十进制整数/小数，必须带小写 `deg`，不接受裸数字、`rad`/`turn`/`grad`、百分比、`calc`、算术表达式、科学计数法、`NaN`/`infinite`、错误大小写、多函数列表、额外 token 或畸形括号。
- 编译期将 `-0.0` 归为 `0.0`，其余有限值用 `f64` 归一到 `(-180, 180]`，确认转成 `f32` 有限后展开为 `rgui_lang::Transform::Rotate { degrees: <normalized_f32_literal> }`；无运行期字符串解析。
- `parse_transform`、`parse_transform_rotate` 与 `TransformSpec` 的诊断必须包含 `transform` 与 `rotate` 语境及具体拒绝原因。
- Consumes Task 2 的 `Transform::Rotate { degrees }` 与根模块重导出。

- [x] **Step 1: 写合法旋转展开与编译失败夹具**

在 `rgui-lang/tests/style_transform_rotate_macro.rs` 写入：

```rust
use rgui_lang::{style, Point, Transform};

fn assert_positive_zero(value: f32) {
    assert_eq!(value.to_bits(), 0.0_f32.to_bits(), "expected +0.0, got {value:?}");
}

#[test]
fn style_macro_expands_rotate_literals_and_normalizes_angles() {
    let sheet = style! { "
        .zero { transform: rotate(0deg); transform-origin: 4px -3px; }
        .quarter { transform: rotate(+90deg); }
        .back { transform: rotate(-90deg); }
        .half { transform: rotate(-180deg); }
        .wrapped { transform: rotate(450deg); }
        .negzero { transform: rotate(-0.0deg); }
        .fraction { transform: rotate(-0.5deg); }
    " };
    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Rotate { degrees: 0.0 }));
    assert_eq!(sheet.rules()[0].style.transform_origin, Some(Point::new(4.0, -3.0)));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Rotate { degrees: 90.0 }));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Rotate { degrees: -90.0 }));
    assert_eq!(sheet.rules()[3].style.transform, Some(Transform::Rotate { degrees: 180.0 }));
    assert_eq!(sheet.rules()[4].style.transform, Some(Transform::Rotate { degrees: 90.0 }));
    match sheet.rules()[5].style.transform {
        Some(Transform::Rotate { degrees }) => assert_positive_zero(degrees),
        other => panic!("expected zero rotate, got {other:?}"),
    }
    assert_eq!(sheet.rules()[6].style.transform, Some(Transform::Rotate { degrees: -0.5 }));
}

#[test]
fn zero_degree_rotate_remains_explicit_some_transform() {
    let sheet = style! { ".zero { transform: rotate(0deg); }" };
    let transform = sheet.rules()[0].style.transform;
    assert!(matches!(transform, Some(Transform::Rotate { degrees }) if degrees == 0.0));
}
```

在 `rgui-lang/tests/ui/pass/style_transform_rotate_valid.rs` 写入：

```rust
fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: rotate(0deg); }
        .b { transform: rotate(+45deg); transform-origin: 10px 20px; }
        .c { transform: rotate(-90deg); }
        .d { transform: rotate(450.5deg); }
    " };
}
```

每个失败夹具只包含一个独立的非法声明，例如 `style_transform_rotate_bare_number.rs` 为：

```rust
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: rotate(45); }" };
}
```

其余失败夹具分别使用 `rotate(1rad)`、`rotate(0.5turn)`、`rotate(50%)`、`rotate(calc(45deg))`、`rotate(30deg + 15deg)`、`rotate(1e2deg)`、`rotate(NaNdeg)`、`rotate(45DEG)`、`rotate(45deg) rotate(10deg)`、`rotate(45deg) extra` 与 `rotate(45deg`；每个 `.stderr` 必须在实现后用真实 `trybuild` 编译器输出记录，断言含 `transform`、`rotate` 与具体原因。

- [x] **Step 2: 运行宏与编译失败测试确认当前失败**

Run: `cargo test -p rgui-lang --test style_transform_rotate_macro`

Expected: FAIL，`style!` 尚将 `rotate` 识别为不支持函数或生成错误枚举。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL，旧 `style_transform_rotate.rs` 仍期待 `rotate(10deg)` 失败，新 pass/非法夹具集合与当前诊断不匹配。

- [x] **Step 3: 实现严格编译期解析与展开**

在 `rgui-macros/src/css.rs`：

- 为 `TransformSpec` 增加 `Rotate { degrees: f32 }`；`parse_transform` 对函数名做大小写敏感精确匹配，`"rotate"` 调用 `parse_transform_rotate`，其余保留既有 `translate`/`scale` 路径。
- `parse_transform_rotate` 读取括号内全部 token，禁止空参数与嵌套表达式；复用 `parse_plain_decimal` 解析可选 `+`/`-` 的十进制整数/小数，拒绝指数标记、标识符表达式、括号、逗号、额外 token。随后要求紧邻的小写标识符 `deg` 且无其他后缀。
- 先把数值解析到 `f64` 并检查 `is_finite()`，再用 `rem_euclid(360.0)` 归一：结果等于 `360.0` 时归 `0.0`，结果大于 `180.0` 时减 `360.0`；将 `-0.0` 映射为 `0.0`；再转 `f32` 并检查有限，失败使用包含 `style! transform rotate` 上下文的 `syn::Error`。
- 代码生成 `rgui_lang::Transform::Rotate { degrees: <字面量> }`；不生成任何 token 字符串解析、`from_str` 或运行期函数调用。
- 删除已过时的 `ui/fail/style_transform_rotate.rs` 与对应 `.stderr`；新增夹具与精确 `.stderr` 不触碰 `rgui-lang/wip/*.stderr`。

- [x] **Step 4: 复跑旋转宏、编译失败与旧 translate/scale 宏回归**

Run: `cargo test -p rgui-lang --test style_transform_rotate_macro`

Expected: PASS，归一化、精确 90/180、`-0.0` 归零与 `rotate(0deg)` 保持 `Some` 全部通过。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，合法夹具编译，全部非法 rotate 夹具输出精确诊断。

Run: `cargo test -p rgui-lang --test style_transform_macro`

Expected: PASS，旧 `translate` 语法、级联与诊断不回归。

Run: `cargo test -p rgui-lang --test style_transform_scale_macro`

Expected: PASS，旧 `scale` 与 `transform-origin` 语法不回归。

---

## Task 4：未缩放布局基准、解析原点与 `parent ∘ own` 最终仿射传播

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_containment.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_numeric.rs`
- Modify: `rgui-lang/tests/layout_relative_positioning.rs`
- Modify: `rgui-lang/tests/layout_sticky_positioning.rs`
- Modify: `rgui-lang/tests/layout_fixed_positioning.rs`
- Create: `rgui-lang/tests/layout_transform_rotate_affine.rs`
- Create: `rgui-lang/tests/layout_transform_rotate_containment.rs`

**Interfaces:**
- 私有归一化签名固定为：

```rust
fn normalize_rotation_degrees(degrees: f32) -> f32;
fn normalize_own_transform(value: Option<Transform>) -> (Point, Point, f32);
fn resolve_transform_origin(value: Option<Point>, width: f32, height: f32) -> Point;
fn own_visual_affine(
    has_transform: bool,
    translate: Point,
    scale: Point,
    rotate_degrees: f32,
    origin: Point,
) -> Affine2D;
```

- 自身仿射规则：`Translate` 为平移且忽略 `origin`；`Scale` 为 `T(origin) * S * T(-origin)`；`Rotate` 为 `T(origin) * R(degrees) * T(-origin)`；`None` 为单位矩阵。`has_transform` 保留原始 `Style.transform.is_some()`。
- 最终视觉阶段只为每个节点生成唯一 `local_to_final`：先由未缩放基准得到本地框，再按 `parent_affine.after(base_translation).after(own_affine)` 组合；祖先顺序从父到根保持 `parent ∘ own`。
- `local_border_box = Rect::new(0.0, 0.0, width, height)`；`local_content_box` 按 padding 在本地钳制为非负；`border_polygon = ConvexPolygon::from_rect(local_border_box).transformed(local_to_final)`；`content_polygon` 同理；`border_box = border_polygon.bounds()`、`content_box = content_polygon.bounds()`。
- 正常流/flex/尺寸/滚动范围与偏移/粘性求解/绝对与固定包含块保持 Task 2 之前的未缩放数值；固定节点的 `fixed_viewport_isolated` 仍为“无有效 transform 祖先”时才为 `true`，此时重置祖先滚动、位移、仿射、裁剪到视口；存在有效 transform 祖先时沿祖先链继续。
- Consumes Task 1 的 `Affine2D`、Task 2 的公开字段与 `Transform::Rotate`。

- [x] **Step 1: 写原点旋转、祖先链顺序、布局隔离与固定隔离失败测试**

在 `rgui-lang/tests/layout_transform_rotate_affine.rs` 写入：

```rust
use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

#[test]
fn rotate_uses_local_origin_and_parent_after_own_order() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; align-items: flex-start; }
        .rot { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 10px 5px; transform: rotate(90deg); }
        .outer { position: absolute; left: 0px; top: 0px; width: 100px; height: 80px; align-items: flex-start; transform-origin: 0px 0px; transform: rotate(90deg); }
        .child { width: 20px; height: 10px; flex-shrink: 0; transform: translate(5px, 0px); }
        .mirror { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: scale(-2, 1); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="rot" class="rot" />
            <Column id="outer" class="outer"><Panel id="child" class="child" /></Column>
            <Panel id="mirror" class="mirror" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    let rot = node_by_id(&tree, "rot");
    let outer = node_by_id(&tree, "outer");
    let child = node_by_id(&tree, "child");
    let mirror = node_by_id(&tree, "mirror");
    assert_eq!(rot.rotate, 90.0);
    assert_eq!(rot.local_to_final.map_point(Point::new(0.0, 0.0)), Some(Point::new(25.0, 15.0)));
    assert_eq!(child.local_to_final.map_point(Point::new(0.0, 0.0)), Some(Point::new(0.0, 5.0)));
    assert_eq!(
        child.local_to_final,
        outer.local_to_final.after(Affine2D::translation(0.0, 0.0)).after(Affine2D::translation(5.0, 0.0))
    );
    assert_eq!(child.border_polygon, ConvexPolygon::from_rect(child.local_border_box).transformed(child.local_to_final));
    assert_eq!(child.border_box, child.border_polygon.bounds());
    assert_eq!(mirror.local_to_final.map_point(Point::new(10.0, 0.0)), Some(Point::new(-20.0, 0.0)));
    for node in tree.nodes() {
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
        assert!(node.local_border_box.x == 0.0 && node.local_border_box.y == 0.0);
    }
}
```

在 `rgui-lang/tests/layout_transform_rotate_containment.rs` 写入：

```rust
use std::collections::BTreeMap;
use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree, ScrollOffset, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap()
}

#[test]
fn final_affine_does_not_write_back_to_flow_or_scroll_solver() {
    let sheet = style! { "
        .root { width: 240px; height: 120px; align-items: flex-start; }
        .outer { width: 100px; height: 20px; flex-shrink: 0; transform: rotate(90deg); }
        .next { width: 50px; height: 20px; flex-shrink: 0; }
        .scroller { width: 40px; height: 30px; overflow: auto; flex-shrink: 0; }
        .wide { width: 120px; height: 10px; flex-shrink: 0; transform: rotate(90deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="outer" class="outer" />
            <Panel id="next" class="next" />
            <Column id="scroller" class="scroller"><Panel id="wide" class="wide" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    assert_eq!(node_by_id(&tree, "next").local_to_final.map_point(Point::new(0.0, 0.0)), Some(Point::new(100.0, 0.0)));
    let scroller_path = node_by_id(&tree, "scroller").source_path.clone();
    let wide_local = node_by_id(&tree, "wide").local_border_box;
    let mut offsets = BTreeMap::new();
    offsets.insert(scroller_path.clone(), ScrollOffset { x: 25.0, y: 0.0 });
    let scrolled = compute_layout_with_scroll_offsets(&view_node, &sheet, RenderTarget::new(240, 120), &offsets);
    let wide_scrolled = node_by_id(&scrolled, "wide");
    assert_eq!(wide_scrolled.local_border_box.width, wide_local.width);
    assert_eq!(wide_scrolled.local_to_final.map_point(Point::new(0.0, 0.0)), Some(Point::new(75.0, 0.0)));
}

#[test]
fn fixed_is_isolated_only_without_effective_transform_ancestor() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; }
        .plain { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; }
        .transformed { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; transform: rotate(0deg); }
        .fixed { position: fixed; left: 5px; top: 6px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="plain" class="plain"><Panel id="fixed-plain" class="fixed" /></Column>
            <Column id="transformed" class="transformed"><Panel id="fixed-transformed" class="fixed" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-plain").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-transformed").id));
    assert_eq!(node_by_id(&tree, "fixed-plain").local_to_final.map_point(Point::new(0.0, 0.0)), Some(Point::new(5.0, 6.0)));
}
```

- [x] **Step 2: 运行仿射传播与包含块测试确认失败**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_affine`

Expected: FAIL，Task 2 的兼容临时字段尚未由统一最终阶段生成旋转与祖先链结果。

Run: `cargo test -p rgui-lang --test layout_transform_rotate_containment`

Expected: FAIL，旋转基准、滚动后最终位置或固定隔离链尚未满足预期。

- [x] **Step 3: 实现统一最终视觉阶段并保持未缩放输入隔离**

在 `rgui-lang/src/layout.rs`：

- 删除/替换 `AxisAffine`、`TransformChain` 与最终阶段旧轴对齐矩形变换逻辑；保留或迁移必要的未缩放布局辅助，不允许两套最终几何并存。
- `NormalizedStyle::from_style` 记录原始 `has_transform: style.transform.is_some()`，将 `Style.transform` 归一为 `translate`、`scale`、`rotate`。`translate` 使用 `normalize_signed` 并保持 `±MAX_LAYOUT_EXTENT` 钳制；`scale` 使用非有限归 `1.0`、有限钳制到既有 `MAX_TRANSFORM_SCALE = 1_000_000.0`、负零归正零；`rotate` 使用 `normalize_rotation_degrees`（非有限归 `0.0`，有限在 `f64` 中归一到 `(-180, 180]`，负零归正零）。
- `resolve_transform_origin` 缺省使用本地边框宽高中心；显式点分量通过既有 `normalize_origin_component` 归一并钳制，不随 padding、祖先平移或旋转改变。
- 以未缩放 `Rect` 生成 `local_border_box` 与 `local_content_box`；将 `local_to_final` 写入公开节点，组合顺序固定为 `parent_affine.after(base_translation).after(own_visual_affine(...))`。`base_translation` 仅来自未缩放布局、祖先滚动、相对偏移和粘性视觉位移，不得在子节点重复累加。
- 更新视觉遍历上下文以携带父级 `Affine2D`；为每个节点生成 `border_polygon`、`content_polygon`、`border_box = bounds()` 与 `content_box = bounds()`；`rotate` 字段只保存自身 `Rotate.degrees`，否则 `0.0`。
- 保持 `append_node`/`build_node` 的尺寸、flex、定位、滚动范围/偏移、粘性求解、绝对/固定未缩放包含块求解路径不读取 `local_to_final`、`border_polygon` 或最终 `border_box`。`nearest_transform_block` 仍仅按 `has_transform` 判定，包括 `rotate(0deg)`、`translate(0,0)`、`scale(0)`；`transform_origin` 单独存在不建立该候选。
- 在 `apply_visual_geometry` 中统一推导固定隔离：无有效 transform 祖先的固定节点把最终仿射从视口基准开始并忽略祖先滚动/位移/仿射/裁剪；存在有效 transform 祖先时按祖先链继续。所有布尔标志、`stacking_order`、包含块与 `position` 结果不得被最终仿射改写。
- 用统一阶段结果替换 Task 2 的兼容初始化；全部 `LayoutNode` 构造点同步，不留下重复几何计算。

- [x] **Step 4: 复跑旋转传播、包含块与历史布局回归**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_affine`

Expected: PASS，原点、Translate 不用原点、负缩放、祖先 `parent ∘ own` 与精确多边形一致。

Run: `cargo test -p rgui-lang --test layout_transform_rotate_containment`

Expected: PASS，流式兄弟、滚动范围/偏移、粘性与固定隔离保持未缩放输入。

Run: `cargo test -p rgui-lang --test layout_transform_scale_containment`

Expected: PASS，旧 scale 包含块与层叠隔离基线保持。

Run: `cargo test -p rgui-lang --test layout_transform_containment`

Expected: PASS，旧 translate 包含块与原子层叠基线保持。

Run: `cargo test -p rgui-lang --test layout_stacking_contexts`

Expected: PASS，`rotate(0deg)` 有效、`transform-origin`/`overflow` 不建立层叠上下文，既有顺序保持。

Run: `cargo test -p rgui-lang --test layout_sticky_positioning`

Expected: PASS，粘性求解输入保持未缩放。

Run: `cargo test -p rgui-lang --test layout_scroll_container`

Expected: PASS，滚动范围/偏移求解不读取最终仿射。

---

## Task 5：精确继承裁剪、逐轴边距、正面积可见性与逆仿射命中

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_rotate_clipping.rs`
- Create: `rgui-lang/tests/layout_transform_rotate_hit.rs`

**Interfaces:**
- 私有语义辅助固定为：

```rust
fn clip_node_to_local_axis(
    inherited: &ConvexPolygon,
    node: &LayoutNode,
    axis: Axis,
    overflow: Overflow,
    clip_margin: f32,
) -> ConvexPolygon;
fn node_is_visibly_intersecting(node: &LayoutNode) -> bool;
```

- 自身 overflow 裁剪从父级继承的精确 `clip_polygon` 出发，每个非 `Visible` 轴只取该轴两条本地边框半平面；`Overflow::Clip` 先在本地轴向外扩展非负 `overflow-clip-margin` 再经节点 `local_to_final` 变换并与继承凸区域精确求交，`Hidden`/`Scroll`/`Auto` 不扩展边距。
- `LayoutNode.clip_polygon` 不含节点自身 overflow，只含视口与有效祖先裁剪；对无有效 transform 祖先的固定节点从视口矩形多边形开始。`clip_rect` 严格等于 `clip_polygon.bounds()`。
- `visible` 严格为：本地宽高均为正、`local_to_final.inverse()` 存在、`border_polygon.intersection(&clip_polygon).area() > 0.0`、内容盒尺寸非负；不使用 AABB 相交代替。
- `hit_test(point)` 顺序：有限点 → 逆 `stacking_order` 过滤 `visible` 节点 → 点在精确 `clip_polygon` 内（含边界）→ `local_to_final.inverse()` 成功 → 局部点位于 `local_border_box.contains`；不可逆、奇异、零轴、零宽高均跳过。
- Consumes Task 4 的 `local_to_final`、精确边框/内容多边形与固定隔离链。

- [x] **Step 1: 写精确裁剪、边距、AABB 角外与命中失败测试**

在 `rgui-lang/tests/layout_transform_rotate_clipping.rs` 写入：

```rust
use rgui_graphics_core::{RenderTarget, Point};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap()
}

#[test]
fn rotated_ancestor_clip_is_exact_polygon_and_margin_expands_in_local_axis() {
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tight = style! { "
        .root { width: 200px; height: 200px; }
        .parent { position: absolute; left: 40px; top: 40px; width: 100px; height: 100px; overflow: hidden; transform: rotate(45deg); }
        .child { position: absolute; left: 90px; top: 0px; width: 30px; height: 30px; z-index: 10; }
    " };
    let expanded = style! { "
        .root { width: 200px; height: 200px; }
        .parent { position: absolute; left: 40px; top: 40px; width: 100px; height: 100px; overflow: clip; overflow-clip-margin: 12px; transform: rotate(45deg); }
        .child { position: absolute; left: 90px; top: 0px; width: 30px; height: 30px; z-index: 10; }
    " };
    let tight_tree = compute_layout(&view_node, &tight, RenderTarget::new(200, 200));
    let expanded_tree = compute_layout(&view_node, &expanded, RenderTarget::new(200, 200));
    let tight_child = node_by_id(&tight_tree, "child");
    let expanded_child = node_by_id(&expanded_tree, "child");
    assert_eq!(tight_child.clip_rect, tight_child.clip_polygon.bounds());
    assert!(expanded_child.clip_polygon.area() > tight_child.clip_polygon.area());
    assert_ne!(expanded_child.clip_polygon, tight_child.clip_polygon);
    assert!(tight_child.visible);
    let bounds = tight_child.border_polygon.bounds();
    let mut saw_exact_clip_rejection = false;
    for yi in 0..20 {
        for xi in 0..20 {
            let point = Point::new(
                bounds.x + bounds.width * (xi as f32 + 0.5) / 20.0,
                bounds.y + bounds.height * (yi as f32 + 0.5) / 20.0,
            );
            if tight_child.border_polygon.contains(point) && !tight_child.clip_polygon.contains(point) {
                saw_exact_clip_rejection = true;
                assert_ne!(tight_tree.hit_test(point), Some(tight_child.id));
            }
        }
    }
    assert!(saw_exact_clip_rejection, "fixture must include border-inside but clip-outside points");
}
```

在 `rgui-lang/tests/layout_transform_rotate_hit.rs` 写入：

```rust
use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap()
}

#[test]
fn hit_inverse_maps_to_local_box_and_skips_singular_or_zero_size() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; }
        .rot { position: absolute; left: 70px; top: 30px; width: 80px; height: 20px; transform-origin: 40px 10px; transform: rotate(45deg); z-index: 2; }
        .zero { position: absolute; left: 10px; top: 10px; width: 20px; height: 20px; transform: scale(0); z-index: 3; }
        .collapsed { position: absolute; left: 10px; top: 100px; width: 0px; height: 20px; z-index: 4; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="rot" class="rot" />
            <Panel id="zero" class="zero" />
            <Panel id="collapsed" class="collapsed" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    let rot = node_by_id(&tree, "rot");
    let zero = node_by_id(&tree, "zero");
    let collapsed = node_by_id(&tree, "collapsed");
    let local_center = Point::new(40.0, 10.0);
    let final_center = rot.local_to_final.map_point(local_center).unwrap();
    assert_eq!(tree.hit_test(final_center), Some(rot.id));
    let local = rot.local_to_final.inverse().unwrap().map_point(final_center).unwrap();
    assert!(rot.local_border_box.contains(local));
    let corner = Point::new(rot.border_box.x + 0.5, rot.border_box.y + 0.5);
    assert_ne!(tree.hit_test(corner), Some(rot.id));
    assert!(!zero.visible);
    assert_eq!(tree.hit_test(Point::new(20.0, 20.0)), None);
    assert!(!collapsed.visible);
    assert_ne!(tree.hit_test(Point::new(10.0, 110.0)), Some(collapsed.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
}
```

- [x] **Step 2: 运行裁剪与命中测试确认当前 AABB 近似失败**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_clipping`

Expected: FAIL，旋转祖先裁剪仍依赖 AABB、边距未在本地轴扩展或精确 `clip_polygon` 未生成。

Run: `cargo test -p rgui-lang --test layout_transform_rotate_hit`

Expected: FAIL，命中仍按最终 `border_box`/`clip_rect` 矩形判断，旋转角外或零缩放轴产生错误结果。

- [x] **Step 3: 实现精确凸裁剪、正面积可见性与逆仿射命中**

在 `rgui-lang/src/layout.rs`：

- 在最终视觉阶段删除基于 `ClipInterval`/`ClipAxes` AABB 裁剪的最终真值路径，改用 `ConvexPolygon::intersection`。保留逐轴 `Overflow` 语义，但每条轴只从当前继承多边形裁入两侧半平面；禁止把单轴裁剪错误变成完整有限矩形。
- 对视口/无有效 transform 祖先的固定节点以 `ConvexPolygon::from_rect(viewport)` 初始化；普通节点继承父级 `clip_polygon`。节点自身 overflow 只用于生成子节点继承裁剪，不写回节点自身 `clip_polygon`。
- `Overflow::Clip` 的 margin 仅在本地轴向外扩展非负值后再应用 `local_to_final`；`Hidden`/`Scroll`/`Auto` 不扩展。裁剪后写出 `clip_polygon` 与 `clip_rect = clip_polygon.bounds()`；所有结果保持有限、非负宽高与负零归一。
- `visible` 调用 `border_polygon.intersection(&clip_polygon).area() > 0.0`，同时要求 `local_border_box.width > 0.0`、`height > 0.0`、`local_to_final.inverse().is_some()`、`local_content_box` 尺寸非负；不得使用 `border_box.intersects(clip_rect)`。
- `hit_test` 按逆 `stacking_order` 遍历 `visible` 节点；先检查有限点位于 `clip_polygon.contains(point)`，再调用 `local_to_final.inverse()?.map_point(point)?`，最后检查 `local_border_box.contains(local)`。奇异/不可逆直接 `None`，零宽高被 `visible=false` 排除；不得重算 rotate/origin 或新增近似。
- `stacking_order`、`stacking_context`、包含块和 `fixed_viewport_isolated` 不因精确裁剪算法改变；逐轴 overflow 与 `overflow-clip-margin` 对既有 `visible` 测试保持兼容，但以精确多边形结果为准。

- [x] **Step 4: 复跑精确裁剪、命中与历史裁剪回归**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_clipping`

Expected: PASS，旋转祖先精确交集、边距本地扩展、AABB 角外不可见/不命中。

Run: `cargo test -p rgui-lang --test layout_transform_rotate_hit`

Expected: PASS，逆仿射局部命中、奇异/零轴/零宽高/非有限拒绝。

Run: `cargo test -p rgui-lang --test layout_overflow_clipping`

Expected: PASS，旧无旋转精确/保守裁剪基线不回归。

Run: `cargo test -p rgui-lang --test layout_overflow_clip`

Expected: PASS，旧 `overflow: clip` 与边距语义不回归。

Run: `cargo test -p rgui-lang --test layout_per_axis_overflow`

Expected: PASS，逐轴 overflow 与单轴/双轴语义保持。

Run: `cargo test -p rgui-lang --test hit_testing`

Expected: PASS，旧无变换命中顺序、层叠和边界语义保持。

---

## Task 6：显示列表与 CPU 光栅器

**Files:**
- Modify: `rgui-graphics-core/src/display_list.rs`
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-graphics-cpu/src/raster.rs`
- Create: `rgui-graphics-core/tests/render_affine.rs`
- Modify: `rgui-graphics-cpu/tests/cpu_renderer.rs`

**Interfaces:**
- `FillRect`/`StrokeRect` 新增 `pub affine: Affine2D`；旧 `DisplayList::fill_rect`/`stroke_rect` 保持签名并委托恒等仿射；新增：

```rust
impl DisplayList {
    pub fn fill_rect_with_affine(
        &mut self,
        rect: Rect,
        affine: Affine2D,
        color: Color,
        corner_radius: f32,
        clip: Option<Clip>,
    );

    pub fn stroke_rect_with_affine(
        &mut self,
        rect: Rect,
        affine: Affine2D,
        color: Color,
        stroke_width: f32,
        corner_radius: f32,
        clip: Option<Clip>,
    );
}
```

- `LayoutTree::display_list` 为每个可见且仿射可逆的节点写出局部 `local_border_box`、`local_to_final`、局部圆角/描边宽度与 `Clip::from_polygon(node.clip_rect, node.clip_polygon.clone())`。
- CPU 只访问 `Clip.rect` 计算保守扫描范围，使用 `Clip.polygon.half_planes()` 做精确裁剪，再以 `Affine2D::inverse()` 映射像素中心到局部空间计算圆角/描边 SDF；不可逆或奇异仿射命令直接跳过。

- [x] **Step 1: 添加显示列表 affine 契约与 CPU 精确裁剪、局部 SDF 测试**

创建 `rgui-graphics-core/tests/render_affine.rs`：

```rust
use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, Rect, RenderTarget,
};

#[test]
fn affine_helpers_store_local_rect_affine_and_exact_clip() {
    let target = RenderTarget::new(64, 64);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let rect = Rect::new(0.0, 0.0, 20.0, 10.0);
    let affine = Affine2D::rotation_degrees(30.0);
    let polygon = ConvexPolygon::from_rect(Rect::new(4.0, 5.0, 30.0, 25.0));
    let clip = Clip::from_polygon(polygon.bounds(), polygon.clone());
    list.fill_rect_with_affine(
        rect,
        affine,
        Color::rgb(255, 0, 0),
        2.0,
        Some(clip.clone()),
    );
    list.stroke_rect_with_affine(
        rect,
        affine,
        Color::rgb(0, 0, 255),
        3.0,
        1.0,
        Some(clip),
    );
    assert_eq!(list.commands.len(), 2);
    match &list.commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.rect, rect);
            assert_eq!(fill.affine, affine);
            assert_eq!(fill.corner_radius, 2.0);
            assert_eq!(fill.clip.as_ref().map(|value| &value.polygon), Some(&polygon));
        }
        DrawCommand::StrokeRect(_) => panic!("first command must be fill"),
    }
    match &list.commands[1] {
        DrawCommand::StrokeRect(stroke) => {
            assert_eq!(stroke.rect, rect);
            assert_eq!(stroke.affine, affine);
            assert_eq!(stroke.stroke_width, 3.0);
            assert_eq!(stroke.corner_radius, 1.0);
            assert_eq!(stroke.clip.as_ref().map(|value| &value.polygon), Some(&polygon));
        }
        DrawCommand::FillRect(_) => panic!("second command must be stroke"),
    }
}

#[test]
fn legacy_helpers_delegate_with_identity_affine() {
    let mut list = DisplayList::new(RenderTarget::new(16, 16), Color::TRANSPARENT);
    let rect = Rect::new(1.0, 2.0, 4.0, 3.0);
    list.fill_rect(rect, Color::rgb(1, 2, 3), 1.0, None);
    list.stroke_rect(rect, Color::rgb(4, 5, 6), 1.0, 0.0, None);
    for command in &list.commands {
        match command {
            DrawCommand::FillRect(fill) => assert_eq!(fill.affine, Affine2D::IDENTITY),
            DrawCommand::StrokeRect(stroke) => assert_eq!(stroke.affine, Affine2D::IDENTITY),
        }
    }
}
```

在 `rgui-graphics-cpu/tests/cpu_renderer.rs` 追加：

```rust
use rgui_graphics_core::{Affine2D, ConvexPolygon};

#[test]
fn rotated_fill_shades_only_the_transformed_polygon_not_aabb_corners() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let rect = Rect::new(0.0, 0.0, 20.0, 20.0);
    let affine = Affine2D::translation(10.0, 10.0)
        .after(Affine2D::rotation_degrees(45.0))
        .after(Affine2D::translation(-10.0, -10.0));
    list.fill_rect_with_affine(rect, affine, Color::rgb(0, 255, 0), 0.0, None);
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(10, 10), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 0, 0]));
}

#[test]
fn exact_convex_clip_rejects_aabb_corner_inside_scissor_bounds() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let polygon = ConvexPolygon::from_rect(Rect::new(8.0, 8.0, 16.0, 16.0))
        .transformed(Affine2D::rotation_degrees(45.0));
    let clip = Clip::from_polygon(polygon.bounds(), polygon);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 32.0),
        Affine2D::IDENTITY,
        Color::rgb(0, 255, 0),
        0.0,
        Some(clip),
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(16, 16), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]));
}

#[test]
fn non_uniform_and_negative_scales_follow_local_rect_and_inverse_mapping() {
    let mut list = DisplayList::new(RenderTarget::new(40, 40), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Affine2D::scaling(2.0, 3.0),
        Color::rgb(0, 255, 0),
        0.0,
        None,
    );
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Affine2D::translation(36.0, 0.0).after(Affine2D::scaling(-2.0, 2.0)),
        Color::rgb(255, 0, 0),
        0.0,
        None,
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(10, 10), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(10, 29), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(21, 10), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(24, 10), Some([255, 0, 0, 255]));
    assert_eq!(frame.pixel(5, 10), Some([0, 0, 0, 0]));
}

#[test]
fn local_radius_and_stroke_width_deform_with_affine_instead_of_staying_screen_constant() {
    let mut fill_list = DisplayList::new(RenderTarget::new(40, 40), Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Affine2D::scaling(4.0, 4.0),
        Color::rgb(0, 255, 0),
        2.0,
        None,
    );
    let fill_frame = CpuRenderer::new().render(&fill_list).unwrap();
    assert_eq!(fill_frame.pixel(7, 7), Some([0, 255, 0, 255]));
    assert_eq!(fill_frame.pixel(0, 0), Some([0, 0, 0, 0]));

    let mut stroke_list = DisplayList::new(RenderTarget::new(40, 40), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Affine2D::scaling(4.0, 4.0),
        Color::rgb(0, 0, 255),
        1.0,
        0.0,
        None,
    );
    let stroke_frame = CpuRenderer::new().render(&stroke_list).unwrap();
    assert_eq!(stroke_frame.pixel(1, 20), Some([0, 0, 255, 255]));
    assert_eq!(stroke_frame.pixel(6, 20), Some([0, 0, 0, 0]));
    assert_eq!(stroke_frame.pixel(20, 20), Some([0, 0, 0, 0]));
}

#[test]
fn singular_affine_is_skipped_without_panicking_or_drawing() {
    let mut list = DisplayList::new(RenderTarget::new(16, 16), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 16.0, 16.0),
        Affine2D::scaling(0.0, 1.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert!(frame.rgba8.iter().all(|channel| *channel == 0));
}
```

- [x] **Step 2: 运行显示列表与 CPU 新测试确认当前实现失败**

Run: `cargo test -p rgui-graphics-core --test render_affine`

Expected: FAIL，`FillRect`/`StrokeRect` 缺少 `affine` 字段且 `fill_rect_with_affine`、`stroke_rect_with_affine` 尚不存在。

Run: `cargo test -p rgui-graphics-cpu --test cpu_renderer`

Expected: FAIL，CPU 测试引用尚未实现的仿射辅助方法，且现有光栅器只按最终矩形与屏幕空间 SDF 绘制。

- [x] **Step 3: 实现显示列表仿射字段、布局命令生成与 CPU 局部 SDF**

在 `rgui-graphics-core/src/display_list.rs`：

- 为 `FillRect`/`StrokeRect` 增加 `pub affine: Affine2D`；旧 `fill_rect`/`stroke_rect` 保持签名并以 `Affine2D::IDENTITY` 调用新方法；新方法按 `Interfaces` 的精确签名写入局部 `rect`、仿射、颜色、局部半径/描边宽度与 `Option<Clip>`。

在 `rgui-lang/src/layout.rs`：

- `LayoutTree::display_list` 只遍历 `node.visible` 且 `node.local_to_final.inverse().is_some()` 的节点；使用 `node.local_border_box` 作为命令矩形、`node.local_to_final` 作为 `affine`、现有节点局部 `border_radius`/`border_width` 作为半径/描边宽度，并用 `Clip::from_polygon(node.clip_rect, node.clip_polygon.clone())` 生成精确裁剪；不得把最终 `border_box` 再写入命令矩形，不得扩大 `local_border_box` 或把圆角/描边换算为屏幕常量。

在 `rgui-graphics-cpu/src/raster.rs`：

- `clip_pixel_bounds` 改为接收 `Option<&Clip>`，只从 `clip.rect ∩ viewport` 计算保守像素范围；当 `Some(clip)` 且 `clip.polygon.half_planes()` 为空时直接返回不绘制。
- `paint_fill`/`paint_stroke` 先校验局部矩形宽高为正、描边宽度为正，再取 `affine.inverse()`；逆失败立即返回，不产生像素变化。每个命令只提取一次半平面 `Vec<[f32; 4]>`，在保守扫描循环内先用 `a*x + b*y <= c + 1e-4` 检查最终像素中心，再用同一个逆仿射映射到局部空间，最后用局部 `rect`、局部 `corner_radius` 与局部 `stroke_width` 计算现有 `rounded_box_coverage` 并混合。
- `rounded_box_coverage` 继续接收局部坐标与局部矩形；不得乘回屏幕缩放、不得为旋转/非均匀缩放恢复屏幕恒定描边或圆角。保持既有 `premultiply`、`blend_at`、`to_u8` 与零目标校验不变。

- [x] **Step 4: 复跑显示列表、CPU 与无变换基线回归**

Run: `cargo test -p rgui-graphics-core --test render_affine`

Expected: PASS，仿射辅助方法保存局部矩形/仿射/精确裁剪，旧辅助方法使用恒等仿射。

Run: `cargo test -p rgui-graphics-cpu --test cpu_renderer`

Expected: PASS，旋转 AABB 角外透明、精确凸裁剪、非均匀/负缩放、局部圆角/描边变形、奇异跳过与旧基线全部通过。

Run: `cargo test -p rgui-graphics-core --test contract`

Expected: PASS，既有显示列表与后端契约不回归。

---

## Task 7：GPU uniform、半平面 storage buffer 与 WGSL 精确裁剪

**Files:**
- Modify: `rgui-graphics-gpu/src/lib.rs`
- Modify: `rgui-graphics-gpu/src/shader.wgsl`
- Modify: `rgui-graphics-gpu/tests/gpu_backend.rs`

**Interfaces:**
- `UNIFORM_SIZE = 112`，uniform 布局精确为 7 个 16 字节成员：`viewport: vec4<f32>`、`rect: vec4<f32>`、`color: vec4<f32>`、`shape: vec4<f32>`、`inv_x: vec4<f32>`、`inv_y: vec4<f32>`、`clip_meta: vec4<u32>`。
- `inv_x = [inv.a, inv.b, inv.c, inv.d]`，`inv_y = [inv.tx, inv.ty, 0.0, 0.0]`；局部点映射为 `x = inv_x.x * px + inv_x.z * py + inv_y.x`、`y = inv_x.y * px + inv_x.w * py + inv_y.y`。
- `shape = [corner_radius, stroke_width, is_stroke, 0.0]`；`clip_meta.x` 为半平面数量，其余分量为 `0`。每条半平面是 `vec4(a, b, c, 0.0)`，满足 `a*x + b*y <= c`。
- binding 0 为 uniform；binding 1 为片元阶段可读只读 storage buffer `array<vec4<f32>>`；无裁剪时 `clip_meta.x = 0` 并绑定 16 字节占位 buffer。

- [x] **Step 1: 添加 GPU 打包与奇异命令单元测试**

在 `rgui-graphics-gpu/src/lib.rs` 的 `#[cfg(test)] mod tests` 追加：

```rust
#[test]
fn prepare_fill_packs_seven_vec4_words_inverse_and_exact_half_planes() {
    let polygon = ConvexPolygon::from_rect(Rect::new(2.0, 3.0, 8.0, 6.0));
    let clip = Clip::from_polygon(polygon.bounds(), polygon);
    let fill = FillRect {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        color: Color::rgb(255, 0, 0),
        corner_radius: 2.0,
        clip: Some(clip),
        affine: Affine2D::rotation_degrees(45.0),
    };
    let prepared = prepare_fill(&fill, (64, 48)).expect("invertible fill must prepare");
    let inverse = fill.affine.inverse().unwrap();
    assert_eq!(std::mem::size_of::<DrawUniforms>(), 112);
    assert_eq!(prepared.uniform.viewport, [64.0, 48.0, 0.0, 0.0]);
    assert_eq!(prepared.uniform.inv_x, [inverse.a, inverse.b, inverse.c, inverse.d]);
    assert_eq!(prepared.uniform.inv_y, [inverse.tx, inverse.ty, 0.0, 0.0]);
    assert_eq!(prepared.uniform.clip_meta, [4, 0, 0, 0]);
    assert_eq!(prepared.half_planes.len(), 4);
    assert!(prepared.half_planes.iter().all(|plane| plane[3] == 0.0));
}

#[test]
fn prepare_fill_without_clip_uses_zero_planes_and_singular_affine_is_skipped() {
    let fill = FillRect {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        color: Color::rgb(0, 255, 0),
        corner_radius: 0.0,
        clip: None,
        affine: Affine2D::IDENTITY,
    };
    let prepared = prepare_fill(&fill, (16, 16)).expect("identity fill must prepare");
    assert_eq!(prepared.uniform.clip_meta, [0, 0, 0, 0]);
    assert!(prepared.half_planes.is_empty());

    let singular = FillRect {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        color: Color::rgb(255, 0, 0),
        corner_radius: 0.0,
        clip: None,
        affine: Affine2D::scaling(0.0, 1.0),
    };
    assert!(prepare_fill(&singular, (16, 16)).is_none());
}
```

- [x] **Step 2: 运行 GPU 单元测试确认旧 80 字节 uniform 与缺少半平面打包失败**

Run: `cargo test -p rgui-graphics-gpu --lib`

Expected: FAIL，`DrawUniforms` 尚未定义，`PreparedCommand` 没有 `half_planes`/`clip_meta`，现有 `UNIFORM_SIZE` 仍为 `80`。

- [x] **Step 3: 扩展 uniform、storage binding、WGSL 精确裁剪与逆仿射 SDF**

在 `rgui-graphics-gpu/src/lib.rs`：

- 定义 `#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct DrawUniforms`，字段顺序与 `Interfaces` 完全一致，并以静态测试断言大小 `112`；将 `UNIFORM_SIZE` 改为 `112`。
- `PreparedCommand` 保存 `uniform: DrawUniforms`、`half_planes: Vec<[f32; 4]>` 与 `scissor: ScissorRect`。`prepare_fill`/`prepare_stroke` 校验局部矩形正尺寸与描边宽度，先执行 `affine.inverse()?`，再从 `Option<&Clip>` 提取 `clip.rect` 的保守 scissor 与 `clip.polygon.half_planes()`；`Some(clip)` 但半平面为空或 scissor 为空时返回 `None`，无裁剪时使用空半平面与 `clip_meta[0] = 0`。
- `pack_uniform` 写入 7 个 `vec4`，`clip_meta` 为 `[u32; 4]`，逆矩阵按 `inv_x`/`inv_y` 约定打包；scissor 只由 `Clip.rect ∩ viewport` 向上/向下取整得到，不得由旋转后的 `border_box` 或半平面求新边界。
- `render_command` 创建 `UNIFORM_SIZE` uniform buffer 并 `write_buffer`；创建 storage buffer：无半平面时分配 16 字节并写入 `[0.0, 0.0, 0.0, 0.0]`，否则写入 `half_planes` 的连续 16 字节元素；bind group binding 0 为 uniform，binding 1 为只读 storage buffer；`set_scissor_rect` 使用保守 `prepared.scissor`。
- `create_pipeline` 的 bind group layout 增加 binding 1：`ShaderStages::FRAGMENT`、`BufferBindingType::Storage { read_only: true }`、`has_dynamic_offset: false`、`min_binding_size: NonZeroU64::new(16)`、`count: None`。
- 保留 `map_no_adapter`、`validate_adapter_type`、`map_device_error` 与 `GpuUnavailable` 错误语义；不得回退 CPU 或把无硬件 GPU 写成通过。

在 `rgui-graphics-gpu/src/shader.wgsl`：

- `DrawUniforms` 改为 `viewport`、`rect`、`color`、`shape`、`inv_x`、`inv_y`、`clip_meta: vec4<u32>`；声明 `@group(0) @binding(1) var<storage, read> clip_planes: array<vec4<f32>>;`。
- 片元入口先以 `draw.clip_meta.x` 循环逐条检查 `draw.clip_planes[i].x * p.x + draw.clip_planes[i].y * p.y <= draw.clip_planes[i].z + 1e-4`，任意外部像素 `discard`；循环次数为 0 时不做多边形裁剪。
- 使用 `draw.inv_x`/`draw.inv_y` 将最终像素中心映射到局部坐标，再把局部坐标、局部 `draw.rect`、局部 `draw.shape.x` 圆角与 `draw.shape.y` 描边宽度交给 `rounded_box_coverage`/内矩形逻辑；不得用屏幕空间半径或屏幕空间描边宽度。
- 保留预乘输出与现有混合；删除旧 `draw.clip` 屏幕矩形成员，scissor 只由 Rust 侧的保守 `Clip.rect` 设置。

- [x] **Step 4: 复跑 GPU 打包测试与现有后端测试**

Run: `cargo test -p rgui-graphics-gpu --lib`

Expected: PASS，112 字节布局、逆矩阵打包、半平面数量、占位零平面、奇异跳过与 `GpuUnavailable` 映射测试全部通过。

Run: `cargo test -p rgui-graphics-gpu --test gpu_backend`

Expected: PASS；若真实运行返回 `RenderError::GpuUnavailable(reason)`，记录明确跳过与真实原因，不得声称 GPU 渲染通过。

---

## Task 8：显示/CPU/GPU 测试矩阵与 1.15 断言显式迁移

**Files:**
- Modify: `rgui-graphics-cpu/tests/cpu_renderer.rs`
- Modify: `rgui-graphics-gpu/tests/gpu_backend.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_queries.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_clipping.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_numeric.rs`
- Create: `rgui-lang/tests/layout_transform_rotate_display.rs`
- Create: `apps/rgui-vertical-slice/tests/transform_rotate_render.rs`

**Migration contract:**
- 1.15 的 `back_fill.rect == back.border_box` 必须显式替换为 `back_fill.rect == back.local_border_box`、`back_fill.affine == back.local_to_final`，并验证局部四角经仿射映射后的 `ConvexPolygon::bounds()` 与 `back.border_box` 一致。
- 1.15 的 `back_fill.clip == Some(Clip::new(back.clip_rect))` 必须显式替换为 `Clip.rect == back.clip_rect` 与 `Clip.polygon == back.clip_polygon`。
- 1.15 关于“缩放保持屏幕恒定描边宽度/圆角半径”的旧断言必须显式替换为局部空间随仿射变形断言，禁止静默删除旧测试；旧的无变换圆角/矩形/裁剪基线测试全部保留。
- `rgui-lang/tests/layout_transform_scale_queries.rs` 中按 `border_box.intersection(clip_rect)` 计算 `visible_center` 的 AABB 辅助改为对已知可见节点映射局部中心 `local_to_final.map_point(local_center)`，并在断言命中前检查 `clip_polygon.contains(final_center)`；对明确不可见的零缩放节点不得通过该辅助伪称可见。

- [x] **Step 1: 添加旋转显示命令测试、显式迁移断言与双后端一致性测试**

创建 `rgui-lang/tests/layout_transform_rotate_display.rs`：

```rust
use rgui_graphics_core::{Color, ConvexPolygon, DrawCommand, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

#[test]
fn rotated_display_commands_use_local_rect_affine_and_exact_clip() {
    let sheet = style! { "
        .root { width: 220px; height: 180px; }
        .rot { position: absolute; left: 80px; top: 50px; width: 60px; height: 30px; background-color: #ff0000; border-color: #0000ff; border-width: 4px; border-radius: 8px; transform-origin: 30px 15px; transform: rotate(45deg); overflow: clip; z-index: 2; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="rot" class="rot" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(220, 180));
    let rot = node_by_id(&tree, "rot");
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
            _ => None,
        })
        .expect("rotated node must emit local-space fill");
    assert_eq!(fill.rect, rot.local_border_box);
    assert_eq!(fill.affine, rot.local_to_final);
    assert_eq!(fill.corner_radius, 8.0);
    let clip = fill.clip.as_ref().expect("visible node must carry exact clip");
    assert_eq!(clip.rect, rot.clip_rect);
    assert_eq!(clip.polygon, rot.clip_polygon);
    let local = ConvexPolygon::new(vec![
        rgui_graphics_core::Point::new(rot.local_border_box.x, rot.local_border_box.y),
        rgui_graphics_core::Point::new(rot.local_border_box.right(), rot.local_border_box.y),
        rgui_graphics_core::Point::new(rot.local_border_box.right(), rot.local_border_box.bottom()),
        rgui_graphics_core::Point::new(rot.local_border_box.x, rot.local_border_box.bottom()),
    ]);
    assert_eq!(local.transformed(rot.local_to_final).bounds(), rot.border_box);
    let stroke = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == Color::rgb(0, 0, 255) => Some(stroke),
            _ => None,
        })
        .expect("border must emit local-space stroke");
    assert_eq!(stroke.rect, rot.local_border_box);
    assert_eq!(stroke.affine, rot.local_to_final);
    assert_eq!(stroke.stroke_width, 4.0);
    assert_eq!(stroke.corner_radius, 8.0);
    assert_eq!(stroke.clip.as_ref().map(|value| &value.polygon), Some(&rot.clip_polygon));
}
```

在 `rgui-lang/tests/layout_transform_scale_queries.rs` 显式替换 1.15 断言：

```rust
assert_eq!(back_fill.rect, back.local_border_box);
assert_eq!(back_fill.affine, back.local_to_final);
let back_clip = back_fill.clip.as_ref().expect("scaled fill must keep exact clip");
assert_eq!(back_clip.rect, back.clip_rect);
assert_eq!(back_clip.polygon, back.clip_polygon);
let mapped_back = ConvexPolygon::new(vec![
    Point::new(back.local_border_box.x, back.local_border_box.y),
    Point::new(back.local_border_box.right(), back.local_border_box.y),
    Point::new(back.local_border_box.right(), back.local_border_box.bottom()),
    Point::new(back.local_border_box.x, back.local_border_box.bottom()),
]).transformed(back.local_to_final);
assert_eq!(mapped_back.bounds(), back.border_box);
```

在 `rgui-lang/tests/layout_transform_scale_clipping.rs` 将该文件每个按最终矩形查找命令的 `assert_fill_clip` 改为按节点局部几何与仿射匹配：

```rust
fn assert_fill_clip(tree: &LayoutTree, node: &LayoutNode) {
    let fill = tree
        .display_list()
        .commands
        .into_iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill)
                if fill.rect == node.local_border_box
                    && fill.affine == node.local_to_final => Some(fill),
            _ => None,
        })
        .expect("visible node must emit local-space fill");
    let clip = fill.clip.expect("visible node must emit exact clip");
    assert_eq!(clip.rect, node.clip_rect);
    assert_eq!(clip.polygon, node.clip_polygon);
}
```

在 `rgui-lang/tests/layout_transform_scale_numeric.rs` 的 `assert_repeatable_queries` 比较列表中加入 `rotate: f32`、`local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`；`assert_public_geometry_is_safe` 对上述矩形/仿射所有分量与每个多边形顶点检查有限性与负零归正。

创建 `apps/rgui-vertical-slice/tests/transform_rotate_render.rs`：

```rust
use rgui_graphics_core::{Color, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{compute_layout, style, view, ViewNode};

#[test]
fn rotated_affine_clip_and_local_radius_match_between_cpu_and_gpu() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; background-color: #000000; }
        .clip { position: absolute; left: 20px; top: 20px; width: 60px; height: 60px; overflow: clip; transform-origin: 30px 30px; transform: rotate(45deg); }
        .child { position: absolute; left: 0px; top: 0px; width: 60px; height: 60px; background-color: #ff0000; border-radius: 8px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Panel id="child" class="child" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let list = tree.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(50, 50), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(12, 12), Some([0, 0, 0, 255]));
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU rotated render: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("rotated render max channel difference: {max_diff}");
    assert!(max_diff <= 3, "rotated render max channel diff: {max_diff}");
}
```

在 `rgui-graphics-cpu/tests/cpu_renderer.rs` 保留旧无变换基线；将使用 `Clip::new` 的旧测试改为从命令 `clip.as_ref()` 读取并按 `Clip { rect, polygon }` 断言，避免任何按值假设 `Clip: Copy`。在 `rgui-graphics-gpu/tests/gpu_backend.rs` 保留旧 `GpuUnavailable` 分支，并加入同一旋转裁剪命令的显式渲染测试；返回 `GpuUnavailable` 时只打印明确跳过原因，不把这些断言记为已执行。

- [x] **Step 2: 运行迁移后的显示、数值与双后端测试确认旧屏幕空间断言失败**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_display`

Expected: FAIL，迁移前 `display_list` 仍使用最终 `border_box` 与 `Clip::new`，命令缺少局部仿射或局部圆角/描边。

Run: `cargo test -p rgui-lang --test layout_transform_scale_queries`

Expected: FAIL，迁移后的测试读取 `local_border_box`/`local_to_final`/`clip_polygon`，旧实现返回的错误矩形或 AABB 裁剪与精确多边形不一致。

Run: `cargo test -p rgui-vertical-slice --test transform_rotate_render`

Expected: FAIL，旋转裁剪与局部 SDF 尚未同时接入 CPU/GPU，AABB 角外或裁剪交集像素不一致。

- [x] **Step 3: 完成 1.15 断言迁移并补齐显示与双后端一致性矩阵**

- 按 `Migration contract` 逐项修改 `layout_transform_scale_queries.rs`、`layout_transform_scale_clipping.rs`、`layout_transform_scale_numeric.rs` 与 `cpu_renderer.rs`；原有无变换基线测试不删除，屏幕恒定半径/描边断言替换为 Task 6 与 Task 8 的局部仿射变形断言。
- `layout_transform_rotate_display.rs` 覆盖旋转、局部圆角/描边、精确 `Clip`、映射后的保守 `border_box`；若布局显示命令仍读取最终矩形或屏幕空间参数，在 `LayoutTree::display_list` 修正为只消费 `local_*` 与 `local_to_final`。
- `transform_rotate_render.rs` 与 `gpu_backend.rs` 使用同一 `DisplayList` 验证 CPU/GPU 最大通道差不超过既有容差 `3`；任何 `GpuUnavailable` 只允许明确跳过并记录原因，不得写成 GPU 通过。
- 显式迁移记录写入计划执行记录与后续 `docs/verification.md`：旧断言原文、替换后的局部几何断言、迁移原因（圆角半径与描边宽度属于局部空间，随旋转/缩放变形）。

- [x] **Step 4: 复跑迁移矩阵与双后端回归**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_display`

Expected: PASS，命令矩形为局部矩形、仿射为 `local_to_final`、裁剪为精确 `Clip { rect, polygon }`、局部圆角/描边宽度保持局部值。

Run: `cargo test -p rgui-lang --test layout_transform_scale_queries`

Run: `cargo test -p rgui-lang --test layout_transform_scale_clipping`

Run: `cargo test -p rgui-lang --test layout_transform_scale_numeric`

Expected: PASS，1.15 迁移后的局部几何、精确裁剪、重复布局与数值安全断言全部通过，旧无变换基线不回归。

Run: `cargo test -p rgui-vertical-slice --test transform_rotate_render`

Expected: PASS；若返回 `GpuUnavailable(reason)`，输出明确跳过行并保留真实原因，不得声称 GPU 已通过。

Run: `cargo test -p rgui-graphics-cpu --test cpu_renderer`

Run: `cargo test -p rgui-graphics-gpu --test gpu_backend`

Expected: CPU 全部通过；GPU 在有硬件适配器时按既有容差通过，无适配器时仅记录明确 `GpuUnavailable`。

---

## Task 9：无窗口交互运行时精确命中、焦点与重放

**Files:**
- Inspect and modify if required: `rgui-runtime/src/runtime.rs`
- Create: `rgui-runtime/tests/transform_rotate.rs`
- Modify: `rgui-runtime/tests/transform_scale.rs`

**Runtime contract:**
- `InteractionRuntime` 不实现第二套仿射、裁剪或 AABB 近似；所有指针、滚轮、焦点候选与键盘激活只读取 `LayoutTree::hit_test`、`LayoutNode::visible` 与布局公开结果。
- 点击事件冒泡沿用 `layout.parent` 与既有 `click_messages`；焦点只在释放命中同一可见按钮时建立，`sync` 只保留仍然可见的按钮；无效坐标、奇异仿射、零缩放轴、零宽高节点不改变布局、焦点或事件。
- `transform_scale.rs` 的旧 `visible_center` AABB 辅助迁移为局部中心经 `local_to_final` 映射，并在期望命中的用例中先断言 `clip_polygon.contains(final_center)`，不删除原有缩放、负缩放、无效输入与重放断言。

- [x] **Step 1: 添加旋转裁剪命中、歧义 AABB 角、焦点同步与奇异拒绝测试**

创建 `rgui-runtime/tests/transform_rotate.rs`：

```rust
mod support;

use rgui_graphics_core::{Point, Rect};
use rgui_lang::{style, EventBinding, LayoutNode, LayoutTree, Tag, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, TestEvent, VIEWPORT};

fn button(id: &str, class: &str, message: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .id(id)
        .class_str(class)
        .event(EventBinding {
            name: "click",
            message,
        })
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

#[test]
fn rotated_clipped_button_hits_exact_polygon_focuses_bubbles_replays_and_ignores_invalid_inputs() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 80px; height: 80px; overflow: clip; }
        .button { position: absolute; left: 40px; top: 20px; width: 60px; height: 20px; transform-origin: 30px 10px; transform: rotate(45deg); }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Row)
                .id("clip")
                .class_str("clip")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(button("button", "button", TestEvent::Target)),
        );
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let button = node_by_id(runtime.layout(), "button");
    let button_id = button.id;
    let local_center = Point::new(
        button.local_border_box.x + button.local_border_box.width * 0.5,
        button.local_border_box.y + button.local_border_box.height * 0.5,
    );
    let center = button.local_to_final.map_point(local_center).unwrap();
    assert!(button.clip_polygon.contains(center));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));

    let inside_border_outside_clip = button
        .local_to_final
        .map_point(Point::new(58.0, 10.0))
        .unwrap();
    assert!(button.border_polygon.contains(inside_border_outside_clip));
    assert!(!button.clip_polygon.contains(inside_border_outside_clip));
    assert_ne!(
        runtime.layout().hit_test(inside_border_outside_clip),
        Some(button_id)
    );
    let aabb_corner = Point::new(button.border_box.x + 0.5, button.border_box.y + 0.5);
    assert!(!button.border_polygon.contains(aabb_corner));
    assert_ne!(runtime.layout().hit_test(aabb_corner), Some(button_id));

    let before_layout = runtime.layout().clone();
    let before_focus = runtime.focused_node();
    for point in invalid_points() {
        assert!(runtime
            .dispatch(InputEvent::PointerMove { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::PointerPress { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::PointerRelease { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::Wheel {
                position: point,
                delta: Point::new(0.0, 10.0),
            })
            .is_empty());
    }
    assert_eq!(runtime.layout(), &before_layout);
    assert_eq!(runtime.focused_node(), before_focus);

    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(center.x, center.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert!(runtime.dispatch(release(center.x, center.y)).is_empty());

    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));
    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(center.x, center.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
}

#[test]
fn singular_and_zero_scale_buttons_are_not_hit_focusable_or_emitting_events() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .singular { position: absolute; left: 20px; top: 20px; width: 40px; height: 20px; transform: scale(0, 1); }
        .zero { position: absolute; left: 90px; top: 20px; width: 40px; height: 20px; transform: scale(0); }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .extend_child(button("singular", "singular", TestEvent::Target))
        .extend_child(button("zero", "zero", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
    let singular = node_by_id(runtime.layout(), "singular");
    let zero = node_by_id(runtime.layout(), "zero");
    assert!(!singular.visible);
    assert!(!zero.visible);
    assert_ne!(runtime.layout().hit_test(Point::new(40.0, 30.0)), Some(singular.id));
    assert_ne!(runtime.layout().hit_test(Point::new(110.0, 30.0)), Some(zero.id));
    assert!(runtime.dispatch(press(40.0, 30.0)).is_empty());
    let singular_messages = runtime.dispatch(release(40.0, 30.0));
    assert!(!singular_messages.contains(&TestEvent::Target));
    assert_ne!(runtime.focused_node(), Some(singular.id));
    assert!(runtime.dispatch(press(110.0, 30.0)).is_empty());
    let zero_messages = runtime.dispatch(release(110.0, 30.0));
    assert!(!zero_messages.contains(&TestEvent::Other));
    assert_ne!(runtime.focused_node(), Some(zero.id));
}
```

在 `rgui-runtime/tests/transform_scale.rs` 将 `visible_center` 改为：

```rust
fn visible_center(node: &LayoutNode) -> Point {
    assert!(node.visible, "visible_center requires a visible node");
    assert!(node.clip_polygon.contains(node.border_polygon.vertices()[0]));
    let local = Point::new(
        node.local_border_box.x + node.local_border_box.width * 0.5,
        node.local_border_box.y + node.local_border_box.height * 0.5,
    );
    node.local_to_final
        .map_point(local)
        .expect("finite visible affine must map local center")
}
```

保留该文件所有负缩放、零缩放、无效输入、事件冒泡、焦点与同步断言，并把期望命中的点改为同时满足局部中心映射与精确裁剪包含的坐标。

- [x] **Step 2: 运行运行时旋转测试确认旧 AABB 命中与焦点逻辑失败**

Run: `cargo test -p rgui-runtime --test transform_rotate`

Expected: FAIL，旧 `hit_test` 使用最终 `border_box`/`clip_rect`，旋转 AABB 角或边框内裁剪外点会误命中，零缩放按钮可能被旧矩形近似接受。

- [x] **Step 3: 让运行时只消费精确布局真值并更新缩放测试辅助**

在 `rgui-runtime/src/runtime.rs`：

- 审核 `PointerPress`、`PointerRelease`、`Wheel` 全部经 `self.layout.hit_test(position)`；`sync`、`move_focus`、`active_button`、`nearest_visible_button` 全部以 `node.visible && node.tag == Tag::Button` 为准。若发现任何直接读取最终 `border_box`/`clip_rect`、重算 rotate/origin 或建立近似几何的分支，删除该分支并改为读取布局节点公开真值。
- 保持 `revision`、`pressed`、焦点快照按 `source_path`/`source_id` 同步与点击消息冒泡逻辑不变；无效输入继续在任何状态写入前返回空 `Vec`。
- 更新 `rgui-runtime/tests/transform_scale.rs` 的辅助函数与断言，只使用 `local_border_box`、`local_to_final`、`border_polygon`、`clip_polygon` 与 `node.visible`；禁止在测试或运行时新增独立 AABB 命中近似。

- [x] **Step 4: 复跑运行时旋转与既有交互回归**

Run: `cargo test -p rgui-runtime --test transform_rotate`

Expected: PASS，精确裁剪与逆仿射命中、AABB 角拒绝、焦点、冒泡、同步、重放和无效输入不变全部通过。

Run: `cargo test -p rgui-runtime --test transform_scale`

Expected: PASS，1.15 缩放交互迁移后的精确局部中心、负缩放、零缩放与既有事件重放断言全部通过。

Run: `cargo test -p rgui-runtime --test interaction_session`

Expected: PASS，既有焦点顺序、点击与滚动会话不回归。

---

## Task 10：数值边界、确定性与完整测试矩阵

**Files:**
- Modify: `rgui-graphics-core/tests/affine_convex.rs`
- Modify: `rgui-lang/tests/layout_transform_rotate_affine.rs`
- Modify: `rgui-lang/tests/layout_transform_rotate_clipping.rs`
- Modify: `rgui-lang/tests/layout_transform_rotate_hit.rs`
- Create: `rgui-lang/tests/layout_transform_rotate_numeric.rs`
- Modify: `rgui-lang/tests/layout_transform_scale_numeric.rs`
- Modify: `rgui-lang/tests/compile_fail.rs`
- Migrate: `rgui-lang/tests/ui/fail/style_transform_rotate.rs` 与对应 `.stderr`，改为合法 rotate 夹具

**Matrix contract:**
- 覆盖单位/平移/缩放/旋转、`after` 顺序、逆失败、非有限/奇异/负零、90/180 精确值、角度 `(-180, 180]`、原点缩放/旋转、Translate 不使用原点、祖先旋转/非均匀缩放、`parent ∘ own`、旋转祖先裁剪交集、逐轴 overflow、本地 `overflow-clip-margin`、正面积可见性与 AABB 角外回归、奇异/零缩放不可命中、零视口、16 层嵌套、重复布局与显示列表/命中逐项确定性。
- 所有公开几何有限且无负零；所有密集探测与 16 层 fixture 必须程序化构造，不在 `style!` 中写 `NaN`、`Infinity` 或指数表达式。

- [x] **Step 1: 添加角度回绕、逆失败、16 层嵌套与重复布局测试**

在 `rgui-graphics-core/tests/affine_convex.rs` 追加：

```rust
#[test]
fn angle_boundaries_are_exact_and_inverse_rejects_singular_or_non_finite() {
    assert_eq!(
        Affine2D::rotation_degrees(-180.0),
        Affine2D::rotation_degrees(180.0)
    );
    assert_eq!(
        Affine2D::rotation_degrees(90.0).map_point(Point::new(1.0, 0.0)),
        Some(Point::new(0.0, 1.0))
    );
    assert_eq!(
        Affine2D::rotation_degrees(180.0).map_point(Point::new(1.0, 0.0)),
        Some(Point::new(-1.0, 0.0))
    );
    assert_eq!(Affine2D::scaling(0.0, 1.0).inverse(), None);
    assert_eq!(Affine2D::scaling(1e-30, 1.0).inverse(), None);
    assert_eq!(
        Affine2D {
            a: f32::NAN,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
        .inverse(),
        None
    );
    let point = Affine2D::translation(-0.0, -0.0)
        .map_point(Point::new(0.0, 0.0))
        .unwrap();
    assert_eq!(point.x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(point.y.to_bits(), 0.0_f32.to_bits());
}
```

创建 `rgui-lang/tests/layout_transform_rotate_numeric.rs`：

```rust
use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, Tag, Transform, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn root_style() -> Style {
    Style {
        width: Some(Length::Px(200.0)),
        height: Some(Length::Px(160.0)),
        ..Style::default()
    }
}

fn assert_node_safe(node: &LayoutNode) {
    for value in [
        node.rotate,
        node.border_box.x,
        node.border_box.y,
        node.border_box.width,
        node.border_box.height,
        node.content_box.x,
        node.content_box.y,
        node.content_box.width,
        node.content_box.height,
        node.clip_rect.x,
        node.clip_rect.y,
        node.clip_rect.width,
        node.clip_rect.height,
        node.local_border_box.x,
        node.local_border_box.y,
        node.local_border_box.width,
        node.local_border_box.height,
        node.local_content_box.x,
        node.local_content_box.y,
        node.local_content_box.width,
        node.local_content_box.height,
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
    ] {
        assert!(value.is_finite(), "non-finite public geometry in {node:?}");
        if value == 0.0 {
            assert_eq!(value.to_bits(), 0.0_f32.to_bits());
        }
    }
    for polygon in [&node.border_polygon, &node.content_polygon, &node.clip_polygon] {
        for vertex in polygon.vertices() {
            assert!(vertex.x.is_finite() && vertex.y.is_finite());
            if vertex.x == 0.0 {
                assert_eq!(vertex.x.to_bits(), 0.0_f32.to_bits());
            }
            if vertex.y == 0.0 {
                assert_eq!(vertex.y.to_bits(), 0.0_f32.to_bits());
            }
        }
    }
}

fn assert_repeatable(
    view: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probes: &[Point],
) -> LayoutTree {
    let first = compute_layout(view, sheet, target);
    let second = compute_layout(view, sheet, target);
    assert_eq!(first.nodes().len(), second.nodes().len());
    for (left, right) in first.nodes().iter().zip(second.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.rotate, right.rotate);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.local_border_box, right.local_border_box);
        assert_eq!(left.content_box, right.content_box);
        assert_eq!(left.local_content_box, right.local_content_box);
        assert_eq!(left.local_to_final, right.local_to_final);
        assert_eq!(left.border_polygon, right.border_polygon);
        assert_eq!(left.content_polygon, right.content_polygon);
        assert_eq!(left.clip_polygon, right.clip_polygon);
        assert_eq!(left.visible, right.visible);
        assert_node_safe(left);
    }
    assert_eq!(first.display_list(), second.display_list());
    for point in probes {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

#[test]
fn angle_normalization_is_half_open_and_deterministic() {
    let cases = [
        ("nan", f32::NAN, 0.0_f32),
        ("inf", f32::INFINITY, 0.0_f32),
        ("neg-inf", f32::NEG_INFINITY, 0.0_f32),
        ("neg-zero", -0.0_f32, 0.0_f32),
        ("exact-90", 90.0_f32, 90.0_f32),
        ("exact-180", 180.0_f32, 180.0_f32),
        ("minus-180", -180.0_f32, 180.0_f32),
        ("wrap-181", 181.0_f32, -179.0_f32),
        ("wrap-minus-181", -181.0_f32, 179.0_f32),
        ("wrap-720", 720.0_f32, 0.0_f32),
        ("wrap-minus-360", -360.0_f32, 0.0_f32),
    ];
    let mut rules = vec![class_rule("root", root_style())];
    let mut root = ViewNode::new(Tag::Row).id("root").class_str("root");
    for (class, angle, expected) in cases {
        rules.push(class_rule(
            class,
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Rotate { degrees: angle }),
                ..Style::default()
            },
        ));
        root = root.extend_child(
            ViewNode::new(Tag::Panel)
                .id(class)
                .class_str(class)
                .class_dynamic(format!("expected-{expected}")),
        );
    }
    let sheet = StyleSheet::new(rules);
    let tree = assert_repeatable(
        &root,
        &sheet,
        RenderTarget::new(200, 160),
        &[Point::new(0.0, 0.0), Point::new(100.0, 80.0), Point::new(f32::NAN, 1.0)],
    );
    for (class, angle, expected) in cases {
        assert!(angle.is_nan() || angle.is_infinite() || angle.is_finite());
        let node = tree
            .nodes()
            .iter()
            .find(|node| node.source_id.as_deref() == Some(class))
            .unwrap();
        assert_eq!(node.rotate, expected, "unexpected normalized angle for {class}");
    }
}

#[test]
fn zero_viewport_and_sixteen_nested_rotated_layers_are_finite_and_repeatable() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; }
        .layer { width: 100px; height: 80px; transform-origin: 3px 4px; transform: rotate(15deg); overflow: clip; background-color: #00ff00; }
        .leaf { width: 20px; height: 10px; background-color: #ff0000; }
    " };
    let mut child = ViewNode::new(Tag::Panel).id("leaf").class_str("leaf");
    for depth in (0..16).rev() {
        child = ViewNode::new(Tag::Column)
            .id(format!("layer-{depth}"))
            .class_str("layer")
            .extend_child(child);
    }
    let root = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .extend_child(child);
    let target = RenderTarget::new(200, 160);
    let probes = [
        Point::new(0.0, 0.0),
        Point::new(100.0, 80.0),
        Point::new(199.0, 159.0),
        Point::new(f32::INFINITY, 1.0),
    ];
    let tree = assert_repeatable(&root, &sheet, target, &probes);
    assert_eq!(tree.nodes().len(), 18);

    let zero_view = compute_layout(&root, &sheet, RenderTarget::new(0, 0));
    assert!(zero_view.display_list().commands.is_empty());
    assert!(zero_view.nodes().iter().all(|node| !node.visible));
    for node in zero_view.nodes() {
        assert_node_safe(node);
    }
    for point in probes {
        assert_eq!(zero_view.hit_test(point), None);
    }
}
```

在 `layout_transform_rotate_affine.rs`、`layout_transform_rotate_clipping.rs`、`layout_transform_rotate_hit.rs` 保留 Task 4/Task 5 测试并补齐断言：所有 `local_to_final` 满足 `parent ∘ own`、Translate 忽略原点、祖先旋转/非均匀缩放参与传播、布局/滚动/粘性/包含块不写回、精确裁剪交集与正面积可见性、奇异/零缩放不可命中。

- [x] **Step 2: 运行新增数值矩阵与旧宏夹具确认边界发现和过时失败样例**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_numeric`

Expected: FAIL，若任意非有限角度、负零、16 层嵌套或重复布局比较暴露未规范化字段/非确定输出，先以真实断言失败定位再修正。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL，旧 `rgui-lang/tests/ui/fail/style_transform_rotate.rs` 期望 `rotate(10deg)` 失败，但 1.16 已支持该语法，trybuild 诊断不再匹配。

Run: `cargo test -p rgui-lang --test layout_transform_scale_numeric`

Expected: FAIL，迁移后的数值安全测试读取新增 `rotate`、`local_*`、`local_to_final` 与多边形字段，旧比较集合不完整或未检查负零。

- [x] **Step 3: 加固规范化与奇异边界，迁移 compile-fail 夹具**

- 修正 `normalize_own_transform`、`resolve_transform_origin`、`Affine2D` 构造/组合/逆、`ConvexPolygon::new`/`transformed`/`intersection`/`bounds` 中任何未覆盖的非有限归零、有限极端钳制、负零归正、相对奇异阈值或确定性遍历问题；不得通过降低断言或删除探测点消除失败。
- 迁移 `rgui-lang/tests/ui/fail/style_transform_rotate.rs`：删除其旧失败预期及对应 `.stderr`，改为合法 rotate 夹具并加入已存在的 pass glob；保留并核对其余非法 `style!`、`view!`、`script!` 失败夹具。`compile_fail.rs` 保持 trybuild 遍历 `tests/ui/pass/*.rs` 与 `tests/ui/fail/*.rs`；禁止手写虚假 `.stderr`，必须使用真实编译器输出核对。
- 补齐矩阵：角度仅允许 `(-180, 180]`；90/180 映射精确；逆失败覆盖奇异、近奇异与非有限；零视口与 16 层嵌套无 `NaN`/无穷/panic；重复布局的节点、多边形、显示列表与命中逐项相等；逐轴 overflow 与负缩放/旋转命中组合全部通过。

- [x] **Step 4: 复跑数值矩阵与编译期诊断**

Run: `cargo test -p rgui-graphics-core --test affine_convex`

Expected: PASS，角度边界、逆失败、负零、精确凸交与半平面全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_rotate_numeric`

Run: `cargo test -p rgui-lang --test layout_transform_rotate_affine`

Run: `cargo test -p rgui-lang --test layout_transform_rotate_clipping`

Run: `cargo test -p rgui-lang --test layout_transform_rotate_hit`

Run: `cargo test -p rgui-lang --test layout_transform_scale_numeric`

Expected: PASS，全部旋转传播、精确裁剪、逆命中、数值安全、16 层嵌套、零视口与重复布局断言通过。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，合法 rotate 夹具编译通过，其余非法夹具按真实诊断匹配失败。

---

## Task 11：文档、ECC 审查、完整验证与交付门禁

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-transform-rotate-affine-foundation/tasks.md`
- Create: `tools/rgui-workspace-checks/tests/transform_rotate_docs.rs`

**Delivery contract:**
- 版本文档升级到 `1.16`；移除 rotate/通用仿射未实现表述，准确记录已支持范围并保留全部剩余非目标（`absolute`/`fixed`/`sticky` transform、transform 函数列表、3D、matrix、运行期解析、动态布局增量、transforms 建立独立独立层叠之外的未支持能力等现状边界）。
- 首次修改 Rust 源码前已完整加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后执行 ECC Rust 代码审查与 `security-review`，发现需先用失败测试复现、修复并重跑关闭。
- 所有验证结论只记录真实命令输出；`GpuUnavailable` 必须写明跳过和真实原因，不得写作 GPU 通过；目标目录不得超过 `5,000,000,000` bytes。
- 未经用户明确批准，不创建分支、不 `git commit`、不 `git push`；交付审批通过前不移除待审核证据或伪造完成状态。

- [x] **Step 1: 添加版本文档一致性测试**

创建 `tools/rgui-workspace-checks/tests/transform_rotate_docs.rs`：

```rust
const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_16_documents_rotate_affine_exact_clip_and_render_contract() {
    assert!(LANGUAGE.contains("rotate(<angle>deg)"));
    assert!(LANGUAGE.contains("1.16"));
    assert!(GEOMETRY.contains("Affine2D"));
    assert!(GEOMETRY.contains("ConvexPolygon"));
    assert!(GEOMETRY.contains("local_to_final"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(VERIFICATION.contains("## 29. 2026-12-31"));
}
```

- [x] **Step 2: 运行文档一致性测试确认 1.16 文档尚未更新**

Run: `cargo test -p rgui-workspace-checks --test transform_rotate_docs`

Expected: FAIL，当前文档仍停留在 1.15 且缺少 `Affine2D`、`ConvexPolygon`、`local_to_final`、`parent ∘ own` 与 `## 29. 2026-12-31` 章节。

- [x] **Step 3: 更新文档、执行 ECC 审查与安全审查并修复发现**

- 在 `docs/language-subset.md` 记录 `transform: rotate(<angle>deg)`、编译期严格语法与拒绝矩阵、角度 `(-180, 180]`、有效 `rotate(0deg)` 层叠/包含块语义，并移除 rotate 未实现表述。
- 在 `docs/layout-geometry.md` 记录 `Affine2D` 映射与 `after` 顺序、`ConvexPolygon` 精确裁剪/保守 `bounds`、`Clip { rect, polygon }`、`LayoutNode` 局部/最终字段、`parent ∘ own`、`Translate` 不使用原点、`Scale`/`Rotate` 使用解析本地原点、`overflow-clip-margin` 本地先扩展、正面积 `visible`、逆仿射命中顺序、局部圆角/描边 SDF 与奇异跳过，保留全部剩余非目标。
- 在 `docs/architecture.md` 与 `docs/framework-blueprint.md` 第 2.1、6.1、6.4 节及成熟度/版本表同步 `1.16` 的几何、布局、显示列表、CPU/GPU 与运行时真值边界；GPU 记录 112 字节 7 个 `vec4` uniform、binding 1 只读 storage buffer 半平面与保守 scissor。
- 在 `docs/verification.md` 在 `## 28. 2026-12-31：静态 scale 与 transform-origin 基础迭代` 之后新增 `## 29. 2026-12-31：受限二维通用仿射、rotate 与精确凸裁剪基础迭代`；记录真实命令、退出码、测试数量、CPU/GPU 结果、明确 `GpuUnavailable` 跳过（如发生）、1.15 显式迁移说明、ECC/security 审查结论、目标体积真实输出与交付门禁状态。未执行的命令不得写入通过结论。
- 首次 Rust 编辑前完整读取 ECC `rust-patterns` 与 `rust-testing`；实现后加载 ECC Rust 审查与 `security-review`。审查发现必须记录失败复现、最小修复、复跑结果，再关闭发现。

- [x] **Step 4: 执行完整格式、静态分析、测试、垂直切片、OpenSpec 与差异检查**

Run: `cargo fmt --all -- --check`

Expected: PASS，工作区格式一致。

Run: `cargo clippy --workspace --all-targets --all-features -- -D warnings`

Expected: PASS，零 workspace Clippy 警告；第三方 `block v0.1.6` future-incompatibility 提示与源码告警分开记录。

Run: `cargo test --workspace --all-features`

Expected: PASS，所有既有与新增单元/集成/trybuild/CPU/GPU 测试通过；真实硬件 GPU 不可用时记录 `GpuUnavailable` 原因，不得声称 GPU 通过。

Run: `cargo test -p rgui-workspace-checks`

Expected: PASS，依赖策略、运行期依赖禁令、文档一致性与依赖闭包审计通过。

Run: `cargo run -p rgui-vertical-slice -- --backend both`

Expected: PASS，CPU 与硬件 GPU 均渲染并写出产物；若 GPU 返回 `GpuUnavailable`，记录明确原因和真实退出结果，不得改写为 GPU 通过。

Run: `cargo metadata --no-deps --format-version 1`

Expected: PASS，workspace manifest 与依赖图可解析且无新增未批准依赖。

Run: `openspec validate layout-transform-rotate-affine-foundation --strict --no-interactive`

Expected: PASS，变更规格与 tasks 严格有效。

Run: `git diff --check`

Expected: PASS，无空白错误与冲突标记。

- [x] **Step 5: 记录目标体积、更新 tasks 与交付门禁证据**

Run: `scripts/check-target-size.sh`

Expected: PASS，`target/` 不超过 `5,000,000,000` bytes，并保存真实输出；若超限，执行 `cargo clean` 后按需重建验证并重新运行脚本，直到真实通过，记录清理与复跑结果。

- 仅在本任务 Step 3 与 Step 4 的真实证据完成后，逐项更新 `openspec/changes/layout-transform-rotate-affine-foundation/tasks.md` 复选框并写入测试数量、命令结果、迁移说明、ECC 与安全审查结论、目标体积实际值和 GPU 可用性；无证据不得勾选。
- 完成一致性复核后，按全局 OpenSpec 流程执行规格同步与归档；在归档前保留证据路径与真实输出，避免归档后证据路径失效。同步与归档的真实结果写入验证报告。
- 使用 `delivery-conductor` 记录真实交付证据并运行门禁；申请 `delivery_approved` 后立即停止，等待用户明确审批。未经批准不得自行提交、推送或创建分支。

---

## 最终自检矩阵

### `tasks.md` 条目覆盖

| `tasks.md` | 覆盖 Task | 主证据 |
|---|---|---|
| `1.1` | Task 1、Task 10 | `rgui-graphics-core/tests/affine_convex.rs`、`rgui-lang` 根重导出 |
| `1.2` | Task 2、Task 4、Task 10 | `Transform::Rotate`、`LayoutNode` 局部/最终字段、传播测试 |
| `1.3` | Task 2、Task 6、Task 8 | `Clip { rect, polygon }`、`FillRect`/`StrokeRect.affine`、迁移断言 |
| `1.4` | Task 3、Task 10 | `style!` rotate 编译期夹具与拒绝矩阵 |
| `1.5` | Task 3、Task 10 | `style_transform_rotate_macro`、`compile_fail`、非有限角度测试 |
| `2.1` | Task 4、Task 10 | `local_to_final`、`parent ∘ own`、解析本地原点测试 |
| `2.2` | Task 4、Task 10 | 布局/滚动/粘性/包含块不写回与 fixed 隔离测试 |
| `2.3` | Task 5、Task 10 | 精确 `clip_polygon`、边距本扩展、正面积 `visible` 测试 |
| `2.4` | Task 5、Task 10 | `hit_test` 精确裁剪、逆仿射、奇异/零缩放拒绝测试 |
| `2.5` | Task 4、Task 5、Task 10 | 有效 transform 层叠/包含块/Fixed 隔离与 `stacking_order` 回归 |
| `3.1` | Task 6、Task 8 | `layout_transform_rotate_display`、显示列表 affine 辅助测试 |
| `3.2` | Task 6、Task 8 | `cpu_renderer` 精确半平面、局部 SDF、奇异跳过与基线测试 |
| `3.3` | Task 7、Task 8 | GPU 112B uniform、storage binding、WGSL 半平面与双后端测试 |
| `3.4` | Task 9、Task 10 | `rgui-runtime/tests/transform_rotate.rs`、`transform_scale.rs` 迁移 |
| `4.1` | Task 1、Task 10 | `affine_convex.rs`、`layout_transform_rotate_numeric.rs` |
| `4.2` | Task 4、Task 10 | `layout_transform_rotate_affine.rs`、包含块/滚动/粘性回归 |
| `4.3` | Task 5、Task 10 | `layout_transform_rotate_clipping.rs`、`layout_transform_rotate_hit.rs` |
| `4.4` | Task 6、Task 7、Task 8、Task 10 | CPU/GPU 像素、半平面、局部圆角/描边与双后端容差测试 |
| `4.5` | Task 8、Task 11 | 1.15 显式迁移断言与 `docs/verification.md` 迁移记录 |
| `5.1` | Task 11 | 五份文档至 `1.16` 与剩余非目标列表 |
| `5.2` | Task 11 | 首次 Rust 编辑前 ECC `rust-patterns`/`rust-testing`、实现后 ECC 与 `security-review` 记录 |
| `5.3` | Task 11 | 格式、Clippy、全量测试、workspace checks、垂直切片、metadata、OpenSpec、diff 检查 |
| `5.4` | Task 11 | `scripts/check-target-size.sh` 真实输出与超限处理记录 |
| `5.5` | Task 11 | `tasks.md` 真实勾选、一致性复核、规格同步/归档与交付门禁证据 |

### 17 份 delta specs 覆盖

| Delta spec | 覆盖 Task |
|---|---|
| `compile-time-language` | Task 3、Task 10、Task 11 |
| `headless-interaction-runtime` | Task 9、Task 10、Task 11 |
| `layout-absolute-positioning` | Task 4、Task 5、Task 10 |
| `layout-fixed-positioning` | Task 4、Task 5、Task 10 |
| `layout-overflow-clip` | Task 5、Task 10 |
| `layout-overflow-clipping` | Task 5、Task 7、Task 8、Task 10 |
| `layout-per-axis-overflow` | Task 5、Task 10 |
| `layout-relative-positioning` | Task 4、Task 10 |
| `layout-scroll-container` | Task 4、Task 9、Task 10 |
| `layout-stacking-contexts` | Task 2、Task 4、Task 5、Task 10 |
| `layout-sticky-positioning` | Task 4、Task 10 |
| `layout-transform-containment` | Task 4、Task 5、Task 10 |
| `layout-transform-rotate-affine` | Task 1、Task 2、Task 3、Task 4、Task 5、Task 6、Task 10 |
| `layout-transform-scale-origin` | Task 2、Task 4、Task 5、Task 8、Task 10 |
| `layout-transform-translate` | Task 2、Task 4、Task 10 |
| `layout-tree-foundation` | Task 2、Task 4、Task 5、Task 6、Task 10 |
| `rendering-foundation` | Task 6、Task 7、Task 8、Task 10、Task 11 |

### 执行前硬性自检

- 全计划所有任务步骤复选框均为未勾选 `- [ ]`，不存在 `[x]`。
- 全计划不包含 `TBD`、`TODO`、代码三点省略号占位或模糊“补测试/处理边界”描述；每个任务都有真实 Rust 测试代码、明确失败命令与预期、最小实现边界、通过命令与未勾选复选框。
- 1.15 旧断言已明确迁移为局部几何/仿射与精确 `Clip` 断言，屏幕恒定圆角/描边断言替换为局部空间随仿射变形断言；旧无变换基线保留，不存在静默删除。
- `plan_approved` 通过前不修改 Rust 源码、测试、宏、实现文档或 `.codex/`，不运行实现与测试命令；获批后先完整加载 ECC `rust-patterns` 与 `rust-testing`，再按本计划 TDD 执行。
- GPU 测试遇到 `RenderError::GpuUnavailable(reason)` 必须记录明确跳过与真实原因，任何验证报告与最终回复均不得写作 GPU 通过。
