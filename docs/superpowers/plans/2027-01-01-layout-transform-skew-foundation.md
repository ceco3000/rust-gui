# 受限静态二维 skew 变换基础实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. 必须按任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实验证结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不模拟批准、不改写已批准规格、不跳过人工门禁。

> **执行状态：实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。**

**Goal:** 在版本 `1.16` 的受限仿射、精确凸裁剪与双后端渲染基础上，交付版本 `1.17` 的静态二维 `skew` 闭环：公开 `Affine2D::skew_degrees`、`Transform::Skew` 与 `LayoutNode.skew_x_degrees`/`skew_y_degrees`，严格支持编译期 `skew(<angle>deg[, <angle>deg])`，围绕本地原点生成自身仿射并沿用 `parent ∘ own`、精确凸几何、逆仿射命中与局部 SDF 渲染。

**Architecture:** `rgui-graphics-core/src/geometry.rs` 的 `Affine2D::skew_degrees` 使用 `f64` 计算以 `180deg` 为周期的切变并钳制为有限 `f32`。`rgui-macros/src/css.rs` 只做严格编译期 `skew` 解析并展开为 `rgui_lang::Transform::Skew`。`rgui-lang/src/layout.rs` 在未缩放布局完成后，把具名的 `NormalizedTransform::Skew` 组合为 `T(origin) ∘ Skew(x, y) ∘ T(-origin)`，继续通过现有共享管线生成 `local_to_final`、精确多边形、裁剪、显示列表和命中；奇异/极端不可映射节点统一不可见、不可命中且不生成命令。CPU、GPU 与无窗口运行时消费同一显示列表与最终几何，不新增后端专用 skew 分支或缓冲区布局。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-graphics-core`、`rgui-lang`、`rgui-macros`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-workspace-checks`；单元/集成测试、`trybuild` 编译期正反夹具、CPU 像素测试、带明确 `GpuUnavailable` 语义的 GPU 测试。零新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT 或 tracing GC。

**Spec:** `openspec/changes/layout-transform-skew-foundation/proposal.md`、`design.md`、`tasks.md`，以及 7 份 delta specs：`layout-transform-skew-foundation`、`compile-time-language`、`layout-transform-translate`、`layout-transform-scale-origin`、`layout-transform-containment`、`layout-transform-rotate-affine`、`layout-tree-foundation`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；所有计划复选框保持 `- [ ]`。在 `delivery_approved` 前不得 `git commit`、`git push`、归档或宣称最终交付完成；计划步骤不包含提交命令。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若发现规格冲突，停止并向用户说明，不得静默改契约。
- 首次修改 Rust 源码前完整加载 ECC `rust-patterns` 与 `rust-testing`；实现后加载 `security-review` 并执行 ECC Rust 代码审查。发现问题先用失败测试复现，再修复并重跑。
- 公开 API 精确为 `Transform::Skew { x_degrees: f32, y_degrees: f32 }`、`LayoutNode { skew_x_degrees: f32, skew_y_degrees: f32, .. }` 与 `Affine2D::skew_degrees(x_degrees: f32, y_degrees: f32) -> Affine2D`；`Transform` 保持 `Debug + Clone + Copy + PartialEq`。
- 矩阵固定为 `a = 1.0`、`b = tan(y_degrees)`、`c = tan(x_degrees)`、`d = 1.0`、`tx = 0.0`、`ty = 0.0`；`f64` 中间精度、相对 `180.0` 的 `rem_euclid`、`MAX_AFFINE_COMPONENT` 有限钳制、负零归 `+0.0`；非有限输入轴按 `0.0deg`。45/0、135/0 精确产生 `1.0`/`-1.0`，90/0 使用正向 `MAX_AFFINE_COMPONENT`。
- 节角度存储不取模 `180`；`LayoutNode` 字段只保存节点自身归一角度，不累计祖先。非有限程序化分量归 `0.0`，有限极端值钳制到 `±(f32::MAX / 4.0)`；缺省为 `0.0`。
- 自身矩阵固定为 `T(origin) ∘ Affine2D::skew_degrees(x, y) ∘ T(-origin)`；缺省 origin 是本地未缩放边框盒中心；祖先传播严格为 `parent ∘ own`，最终为 `parent ∘ base_translation ∘ own`。
- 有效 transform 只由原始 `Style.transform.is_some()` 判定：显式 `skew(0deg)`/`skew(0deg, 0deg)` 建立层叠上下文与包含块候选，仅 `transform-origin` 不建立。固定节点只在没有有效 transform 祖先时视口隔离。
- `style!` 只接受大小写敏感的 `skew(<angle>deg)` 与 `skew(<angle>deg, <angle>deg)`；禁止运行期 CSS 解析，诊断必须含 `transform` 与 `skew` 语境。`skew(0deg)`/`skew(0deg, 0deg)` 保持 `Some(Transform::Skew { .. })`。
- 奇异或不可映射 skew 必须有限、不 panic、`visible = false`、`display_list` 无对应命令、`hit_test` 不可命中；非奇异 skew 必须复用精确 `ConvexPolygon`、保守 AABB、局部 SDF、逆仿射命中与精确凸裁剪。
- skew 不写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解输入、相对偏移、绝对/固定未缩放包含块、节点 ID/父子关系与 `source_path`。
- 不新增后端专用 skew 逻辑、GPU uniform/storage 布局变化、新 crate/依赖。CPU/GPU 测试遇到 `RenderError::GpuUnavailable(reason)` 时只记录显式 SKIP 并断言 `reason` 非空，不得写成 GPU 通过。
- 所有实现与测试遵守项目函数式优先风格；核心几何与状态计算保持纯函数。大型构建后运行 `scripts/check-target-size.sh`，非零则执行 `cargo clean` 再继续。

## File Structure

| 文件 | 责任 |
|---|---|
| `rgui-graphics-core/src/geometry.rs` | `Affine2D::skew_degrees` 与共享有限数值规则 |
| `rgui-graphics-core/tests/affine_skew.rs` | 切变矩阵、周期、精确角、奇异与溢出单测 |
| `rgui-lang/src/style.rs` | 公开 `Transform::Skew` |
| `rgui-lang/src/layout.rs` | 具名归一表示、节点 skew 字段、原心仿射、奇异可见性与共享几何管线 |
| `rgui-lang/tests/style_skew_api.rs` | 类型派生、级联与公开字段契约 |
| `rgui-lang/tests/layout_skew_fields.rs` | 自身角度存储、非有限/极端程序化归一、默认值与祖先不累计 |
| `rgui-macros/src/css.rs` | `TransformSpec::Skew`、严格编译期解析与展开 |
| `rgui-lang/tests/style_transform_skew_macro.rs` | 合法单/双参数、空白、负零与显式存在性宏测试 |
| `rgui-lang/tests/ui/pass/style_transform_skew_valid.rs` | `trybuild` 合法夹具 |
| `rgui-lang/tests/ui/fail/style_transform_skew_*.rs` 与 `.stderr` | 完整非法矩阵 |
| `rgui-lang/tests/layout_transform_skew_affine.rs` | 缺省/显式 origin、单/双轴、祖先组合与程序化输入仿射 |
| `rgui-lang/tests/layout_transform_skew_containment.rs` | 布局/滚动/包含块/层叠/fixed 隔离不变量 |
| `rgui-lang/tests/layout_transform_skew_clipping.rs` | 精确多边形、保守 AABB、margin 与凸裁剪交集 |
| `rgui-lang/tests/layout_transform_skew_hit.rs` | 精确 clip、逆仿射、边界、AABB 角外与奇异不可命中 |
| `rgui-lang/tests/layout_transform_skew_display.rs` | 本地矩形/圆角/描边/精确裁剪/奇异跳过命令契约 |
| `rgui-lang/tests/layout_transform_skew_numeric.rs` | 布局矩阵精确规则、确定性、重复布局与零 skew 回归 |
| `rgui-graphics-cpu/tests/cpu_renderer.rs` | CPU 平行四边形、局部圆角/描边、裁剪与奇异绘制 |
| `rgui-graphics-gpu/tests/gpu_backend.rs` | GPU 同一显示列表、精确裁剪与显式 `GpuUnavailable` 分支 |
| `rgui-runtime/tests/transform_skew.rs` | 命中、焦点、冒泡、重放、非法指针与奇异事件不变量 |
| `tools/rgui-workspace-checks/tests/transform_skew_docs.rs` | 1.17 文档契约检查 |
| `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` | 1.17 实现与真实验证记录 |

## Coverage Matrix

| 已批准需求 | 计划任务 |
|---|---|
| tasks 1.1、4.1 | Task 1、Task 7 |
| tasks 1.2、2.2 | Task 2、Task 4 |
| tasks 1.3、1.4 | Task 3 |
| tasks 2.1、2.3、2.4、4.2、4.3 | Task 4 |
| tasks 3.1、3.3、4.4 | Task 5 |
| tasks 3.2、3.4 | Task 6 |
| tasks 4.5 | Task 7 |
| tasks 5.1–5.5 | Task 7、Task 8 |
| `layout-transform-skew-foundation` | Task 1–8 |
| `compile-time-language` | Task 3、Task 7 |
| `layout-transform-translate` | Task 4、Task 7 |
| `layout-transform-scale-origin` | Task 2、Task 4 |
| `layout-transform-containment` | Task 4 |
| `layout-transform-rotate-affine` | Task 1、Task 5、Task 6、Task 7 |
| `layout-tree-foundation` | Task 2、Task 4、Task 5、Task 6 |

---

### Task 1：公开并数值安全实现 `Affine2D::skew_degrees`

**Files:**
- Load: `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-patterns/SKILL.md`
- Load: `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-testing/SKILL.md`
- Modify: `rgui-graphics-core/src/geometry.rs`
- Create: `rgui-graphics-core/tests/affine_skew.rs`

**Interfaces:**
- Consumes: 现有 `Affine2D { a, b, c, d, tx, ty: f32 }`、`IDENTITY`、`after`、`inverse`、`map_point`、`MAX_AFFINE_COMPONENT`、`clamp_f64` 与负零归一规则。
- Produces: `#[must_use] pub fn Affine2D::skew_degrees(x_degrees: f32, y_degrees: f32) -> Affine2D`；`a = 1.0`、`b = tan(y)`、`c = tan(x)`、`d = 1.0`、`tx = ty = 0.0`。

- [x] **Step 1: 加载 ECC Rust 技能并写切变矩阵失败测试**

先完整读取两个 ECC 技能文件。随后创建 `rgui-graphics-core/tests/affine_skew.rs`：

```rust
use rgui_graphics_core::{Affine2D, Point};

fn assert_close(actual: Point, expected: Point) {
    assert!((actual.x - expected.x).abs() <= 1e-4, "{actual:?} != {expected:?}");
    assert!((actual.y - expected.y).abs() <= 1e-4, "{actual:?} != {expected:?}");
}

#[test]
fn skew_matrix_uses_css_component_order_and_after_semantics() {
    assert_eq!(Affine2D::skew_degrees(0.0, 0.0), Affine2D::IDENTITY);
    assert_eq!(
        Affine2D::skew_degrees(45.0, 0.0).map_point(Point::new(2.0, 3.0)),
        Some(Point::new(5.0, 3.0))
    );
    assert_eq!(
        Affine2D::skew_degrees(0.0, 45.0).map_point(Point::new(2.0, 3.0)),
        Some(Point::new(2.0, 5.0))
    );
    let composed = Affine2D::translation(10.0, -2.0)
        .after(Affine2D::skew_degrees(45.0, 0.0))
        .after(Affine2D::scaling(2.0, 1.0));
    assert_eq!(composed.map_point(Point::new(1.0, 2.0)), Some(Point::new(14.0, 0.0)));
    let inverse = Affine2D::skew_degrees(30.0, -10.0)
        .inverse()
        .expect("non-singular skew");
    let point = Point::new(3.5, -4.25);
    let mapped = Affine2D::skew_degrees(30.0, -10.0).map_point(point).unwrap();
    assert_close(inverse.map_point(mapped).unwrap(), point);
}

#[test]
fn skew_angles_are_periodic_exact_and_negative_zero_normalized() {
    assert_eq!(Affine2D::skew_degrees(45.0, 0.0).c, 1.0);
    assert_eq!(Affine2D::skew_degrees(135.0, 0.0).c, -1.0);
    assert_eq!(Affine2D::skew_degrees(225.0, 0.0).c, 1.0);
    assert_eq!(Affine2D::skew_degrees(-45.0, 0.0).c, -1.0);
    assert_eq!(Affine2D::skew_degrees(45.0, 45.0).b, 1.0);
    assert_eq!(Affine2D::skew_degrees(45.0, 135.0).b, -1.0);
    let negative_zero = Affine2D::skew_degrees(-0.0, -0.0);
    assert_eq!(negative_zero.c.to_bits(), 0.0_f32.to_bits());
    assert_eq!(negative_zero.b.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn skew_handles_non_finite_extreme_and_singular_inputs_without_panicking() {
    let nan_x = Affine2D::skew_degrees(f32::NAN, 45.0);
    assert_eq!(nan_x.c, 0.0);
    assert_eq!(nan_x.b, 1.0);
    let infinite_y = Affine2D::skew_degrees(45.0, f32::INFINITY);
    assert_eq!(infinite_y.c, 1.0);
    assert_eq!(infinite_y.b, 0.0);
    let ninety = Affine2D::skew_degrees(90.0, 0.0);
    assert!(ninety.a.is_finite() && ninety.b.is_finite());
    assert!(ninety.c.is_finite() && ninety.d.is_finite());
    assert_eq!(ninety.c, f32::MAX / 4.0);
    assert_eq!(ninety.inverse(), None);
    assert_eq!(ninety.map_point(Point::new(0.0, f32::MAX)), None);
    assert_eq!(Affine2D::skew_degrees(45.0, 45.0).inverse(), None);
    assert_eq!(Affine2D::skew_degrees(30.0, 60.0).inverse(), None);
    assert_eq!(Affine2D::skew_degrees(f32::MAX, f32::MIN), Affine2D::skew_degrees(f32::MAX, f32::MIN));
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).a.is_finite());
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).b.is_finite());
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).c.is_finite());
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).d.is_finite());
}
```

- [x] **Step 2: 运行测试确认 `skew_degrees` 尚不存在**

Run: `cargo test -p rgui-graphics-core --test affine_skew`

Expected: FAIL，编译诊断指出 `Affine2D` 没有 `skew_degrees`；不得删除或弱化测试。

- [x] **Step 3: 用纯函数实现切变系数与 `skew_degrees`**

在 `rgui-graphics-core/src/geometry.rs` 中添加私有函数与公开构造器；精确分支先于通用 `to_radians().tan()`：

```rust
fn skew_component(degrees: f32) -> f32 {
    if !degrees.is_finite() {
        return 0.0;
    }
    let remaining = f64::from(degrees).rem_euclid(180.0);
    let tangent = match remaining {
        value if value == 0.0 => 0.0,
        45.0 => 1.0,
        90.0 => MAX_AFFINE_COMPONENT,
        135.0 => -1.0,
        value => value.to_radians().tan(),
    };
    clamp_f64(tangent, MAX_AFFINE_COMPONENT).unwrap_or(0.0)
}

impl Affine2D {
    #[must_use]
    pub fn skew_degrees(x_degrees: f32, y_degrees: f32) -> Self {
        Self {
            a: 1.0,
            b: skew_component(y_degrees),
            c: skew_component(x_degrees),
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    }
}
```

`clamp_f64` 已保证输出有限、钳制与负零归一；不得对切变角执行 `(-180, 180]` 旋转归一化，也不得新增依赖。

- [x] **Step 4: 复跑 skew、既有仿射/凸几何与契约回归**

Run: `cargo test -p rgui-graphics-core --test affine_skew`

Expected: PASS，全部切变顺序、周期角、非有限、极端与奇异断言通过。

Run: `cargo test -p rgui-graphics-core --test affine_convex`

Expected: PASS，既有 1.16 仿射、逆、精确交集与半平面不回归。

---

### Task 2：公开 `Transform::Skew`、`LayoutNode` 代理字段与自身角度归一

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/style_transform.rs`
- Create: `rgui-lang/tests/style_skew_api.rs`
- Create: `rgui-lang/tests/layout_skew_fields.rs`

**Interfaces:**
- Consumes: `Affine2D::skew_degrees`（Task 1）；现有 `Style.transform: Option<Transform>`、`LayoutNode`、`NormalizedStyle`、`normalize_own_transform`。
- Produces: `Transform::Skew { x_degrees: f32, y_degrees: f32 }`；`LayoutNode::skew_x_degrees: f32`、`LayoutNode::skew_y_degrees: f32`；内部 `NormalizedTransform::{None, Translate { x, y }, Scale { x, y }, Rotate { degrees }, Skew { x_degrees, y_degrees }}` 与 `normalize_skew_degrees(f32) -> f32`。

- [x] **Step 1: 写公开类型、级联与角度存储失败测试**

更新 `rgui-lang/tests/style_transform.rs` 的穷尽匹配，使 `Transform::Skew { .. }` 与其他非 Translate 变体一同进入“expected translate transform”分支。创建 `rgui-lang/tests/style_skew_api.rs`：

```rust
use rgui_lang::{LayoutNode, Point, Style, StyleQuery, StyleRule, StyleSheet, Tag, Transform};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: rgui_lang::Selector {
            segments: vec![vec![rgui_lang::SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn transform_skew_surface_keeps_traits_and_explicit_zero_identity() {
    assert_transform_traits::<Transform>();
    let zero = Transform::Skew { x_degrees: 0.0, y_degrees: 0.0 };
    let copied = zero;
    assert_eq!(zero, copied);
    assert_ne!(Some(zero), None::<Transform>);
    match zero {
        Transform::Skew { x_degrees, y_degrees } => {
            assert_eq!(x_degrees, 0.0);
            assert_eq!(y_degrees, 0.0);
        }
        Transform::Translate { .. } | Transform::Scale { .. } | Transform::Rotate { .. } => {
            panic!("expected skew transform")
        }
    }
    let _: fn(&LayoutNode) -> (f32, f32) = |node| (node.skew_x_degrees, node.skew_y_degrees);
}

#[test]
fn skew_cascades_independently_from_transform_origin() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "skew", "origin", "empty"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        class_rule("base", Style {
            transform: Some(Transform::Skew { x_degrees: 10.0, y_degrees: -5.0 }),
            transform_origin: Some(Point::new(2.0, 3.0)),
            ..Style::default()
        }),
        class_rule("skew", Style {
            transform: Some(Transform::Skew { x_degrees: -25.0, y_degrees: 15.0 }),
            ..Style::default()
        }),
        class_rule("origin", Style {
            transform_origin: Some(Point::new(7.0, 9.0)),
            ..Style::default()
        }),
        class_rule("empty", Style::default()),
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.transform, Some(Transform::Skew { x_degrees: -25.0, y_degrees: 15.0 }));
    assert_eq!(resolved.transform_origin, Some(Point::new(7.0, 9.0)));
}
```

创建 `rgui-lang/tests/layout_skew_fields.rs`，覆盖程序化输入：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, view, LayoutNode, LayoutTree, Length, Point, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("node")
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn layout_records_only_own_skew_angles_without_periodic_rewrite_or_ancestor_accumulation() {
    let sheet = StyleSheet::new(vec![
        class_rule("root", Style {
            width: Some(Length::Px(200.0)),
            height: Some(Length::Px(120.0)),
            ..Style::default()
        }),
        class_rule("outer", Style {
            width: Some(Length::Px(100.0)),
            height: Some(Length::Px(80.0)),
            transform: Some(Transform::Skew { x_degrees: 225.0, y_degrees: -45.0 }),
            ..Style::default()
        }),
        class_rule("inner", Style {
            width: Some(Length::Px(20.0)),
            height: Some(Length::Px(10.0)),
            transform: Some(Transform::Skew { x_degrees: -0.0, y_degrees: 12.5 }),
            ..Style::default()
        }),
        class_rule("none", Style {
            width: Some(Length::Px(10.0)),
            height: Some(Length::Px(10.0)),
            transform_origin: Some(Point::new(3.0, 4.0)),
            ..Style::default()
        }),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer"><Panel id="inner" class="inner" /></Column>
            <Panel id="none" class="none" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let none = node_by_id(&tree, "none");
    assert_eq!((outer.skew_x_degrees, outer.skew_y_degrees), (225.0, -45.0));
    assert_eq!((inner.skew_x_degrees.to_bits(), inner.skew_y_degrees), (0.0_f32.to_bits(), 12.5));
    assert_eq!((none.skew_x_degrees, none.skew_y_degrees), (0.0, 0.0));
}

#[test]
fn programmatic_skew_normalizes_non_finite_and_extreme_components() {
    let programmatic = StyleSheet::new(vec![
        class_rule("root", Style {
            width: Some(Length::Px(80.0)),
            height: Some(Length::Px(60.0)),
            ..Style::default()
        }),
        class_rule("bad", Style {
            width: Some(Length::Px(80.0)),
            height: Some(Length::Px(60.0)),
            transform: Some(Transform::Skew { x_degrees: f32::NAN, y_degrees: f32::MAX }),
            ..Style::default()
        }),
    ]);
    let view_node: ViewNode<()> = view! { <Row class="root"><Panel id="bad" class="bad" /></Row> };
    let tree = compute_layout(&view_node, &programmatic, RenderTarget::new(80, 60));
    let bad = node_by_id(&tree, "bad");
    assert_eq!(bad.skew_x_degrees.to_bits(), 0.0_f32.to_bits());
    assert_eq!(bad.skew_y_degrees, f32::MAX / 4.0);
    assert_eq!(bad.transform_origin, Point::new(40.0, 30.0));
}
```

- [x] **Step 2: 运行测试确认公开变体与节点字段尚不存在**

Run: `cargo test -p rgui-lang --test style_skew_api --test layout_skew_fields`

Expected: FAIL，诊断指出缺少 `Transform::Skew`、`skew_x_degrees`、`skew_y_degrees` 或非穷尽匹配。

- [x] **Step 3: 扩展公开类型、内部归一表示与节点构造**

在 `rgui-lang/src/style.rs` 添加 `Skew { x_degrees: f32, y_degrees: f32 }` 并保持派生不变。在 `rgui-lang/src/layout.rs`：

```rust
#[derive(Debug, Clone, Copy)]
enum NormalizedTransform {
    None,
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
}

fn normalize_skew_degrees(degrees: f32) -> f32 {
    normalize_signed(degrees)
}

fn normalize_own_transform(value: Option<Transform>) -> NormalizedTransform {
    match value {
        Some(Transform::Translate { x, y }) => NormalizedTransform::Translate {
            x: normalize_signed(x),
            y: normalize_signed(y),
        },
        Some(Transform::Scale { x, y }) => NormalizedTransform::Scale {
            x: normalize_scale_component(x),
            y: normalize_scale_component(y),
        },
        Some(Transform::Rotate { degrees }) => NormalizedTransform::Rotate {
            degrees: normalize_rotation_degrees(degrees),
        },
        Some(Transform::Skew { x_degrees, y_degrees }) => NormalizedTransform::Skew {
            x_degrees: normalize_skew_degrees(x_degrees),
            y_degrees: normalize_skew_degrees(y_degrees),
        },
        None => NormalizedTransform::None,
    }
}
```

在 `NormalizedStyle` 中用 `transform: NormalizedTransform` 替换 `translate`/`scale`/`rotate` 三字段，保留 `has_transform: style.transform.is_some()`；同步从 `norm.transform` 读取公开 `translate`/`scale`/`rotate` 或增加只读访问函数，避免第二套真值。在 `LayoutNode` 新增公开字段并在 `LayoutBuilder::append_node` 填入：

```rust
let (skew_x_degrees, skew_y_degrees) = match norm.transform {
    NormalizedTransform::Skew { x_degrees, y_degrees } => (x_degrees, y_degrees),
    _ => (0.0, 0.0),
};
```

暂时让 `own_visual_affine` 对 `NormalizedTransform::Skew` 保持现有非 skew 分支的恒等自身行为；Task 4 再接入真正切变矩阵，避免本任务跨越可独立验证的边界。搜索并更新 workspace 内全部 `Transform::` 穷尽匹配，不改变 translate/scale/rotate 行为。

- [x] **Step 4: 复跑类型/字段测试及既有样式模型回归**

Run: `cargo test -p rgui-lang --test style_skew_api`

Expected: PASS，公开派生、级联与字段类型通过。

Run: `cargo test -p rgui-lang --test layout_skew_fields`

Expected: PASS，自身角度不累计、不按 180 改写、负零/非有限/极端值归一正确。

Run: `cargo test -p rgui-lang --test style_transform --test style_model`

Expected: PASS，既有翻译/缩放/旋转级联不回归。

---

### Task 3：实现严格编译期 `skew` 语法与完整拒绝矩阵

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_skew_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_skew_valid.rs`
- Delete: `rgui-lang/tests/ui/fail/style_transform_skew.rs`
- Delete: `rgui-lang/tests/ui/fail/style_transform_skew.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_skew_*.rs` 与对应 `.stderr`

**Interfaces:**
- Consumes: `Style.transform` 的 `Option<Transform>`、`parse_plain_decimal`、`expand_float` 与 Task 2 的 `Transform::Skew`。
- Produces: `TransformSpec::Skew { x_degrees: f32, y_degrees: f32 }`、严格 `parse_transform_skew`/参数解析器；展开为 `rgui_lang::Transform::Skew { x_degrees: <f32>, y_degrees: <f32> }`，无运行期字符串解析。

- [x] **Step 1: 写合法宏测试、pass 夹具与完整非法夹具矩阵**

创建 `rgui-lang/tests/style_transform_skew_macro.rs`：

```rust
use rgui_lang::{style, Transform};

fn assert_positive_zero(value: f32) {
    assert_eq!(value.to_bits(), 0.0_f32.to_bits(), "expected +0.0, got {value:?}");
}

#[test]
fn style_macro_expands_single_and_double_skew_without_periodic_rewrite() {
    let sheet = style! { "
        .x { transform: skew(45deg); }
        .xy { transform: skew(-30.5deg, +15deg); }
        .zero { transform: skew(0deg); }
        .bothzero { transform: skew(-0.0deg, +0.0deg); }
        .spaced { transform: skew( 12deg , -7.5deg ); }
        .wrapped { transform: skew(225deg, 405deg); }
    " };
    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Skew { x_degrees: 45.0, y_degrees: 0.0 }));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Skew { x_degrees: -30.5, y_degrees: 15.0 }));
    assert!(matches!(sheet.rules()[2].style.transform, Some(Transform::Skew { x_degrees, y_degrees }) if x_degrees == 0.0 && y_degrees == 0.0));
    match sheet.rules()[3].style.transform {
        Some(Transform::Skew { x_degrees, y_degrees }) => {
            assert_positive_zero(x_degrees);
            assert_positive_zero(y_degrees);
        }
        other => panic!("expected explicit zero skew, got {other:?}"),
    }
    assert_eq!(sheet.rules()[4].style.transform, Some(Transform::Skew { x_degrees: 12.0, y_degrees: -7.5 }));
    assert_eq!(sheet.rules()[5].style.transform, Some(Transform::Skew { x_degrees: 225.0, y_degrees: 405.0 }));
}
```

创建 `rgui-lang/tests/ui/pass/style_transform_skew_valid.rs`：

```rust
fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: skew(0deg); }
        .b { transform: skew(+45deg, -30.25deg); transform-origin: 10px 20px; }
        .c { transform: skew( -0.0deg , 225deg ); }
    " };
}
```

删除旧 `style_transform_skew.rs/.stderr`，并按下表创建每个只含一个非法声明的最小夹具；`<expr>` 原样位于 `.bad { transform: <expr>; }`：

| 夹具文件名（无 `.rs`） | 精确 `<expr>` | 必须包含的诊断语境 |
|---|---|---|
| `style_transform_skew_bare_number` | `skew(10)` | `transform`、`skew`、`deg` |
| `style_transform_skew_rad` | `skew(1rad)` | `transform`、`skew`、单位 |
| `style_transform_skew_turn` | `skew(0.5turn)` | `transform`、`skew`、单位 |
| `style_transform_skew_grad` | `skew(50grad)` | `transform`、`skew`、单位 |
| `style_transform_skew_percent` | `skew(50%)` | `transform`、`skew`、单位 |
| `style_transform_skew_calc` | `skew(calc(45deg))` | `transform`、`skew`、表达式/括号 |
| `style_transform_skew_expression` | `skew(30deg + 15deg)` | `transform`、`skew`、表达式 |
| `style_transform_skew_scientific` | `skew(1e2deg)` | `transform`、`skew`、数值/表达式或科学计数法 |
| `style_transform_skew_non_finite_nan` | `skew(NaNdeg)` | `transform`、`skew`、非有限值 |
| `style_transform_skew_non_finite_inf` | `skew(infdeg)` | `transform`、`skew`、非有限值 |
| `style_transform_skew_overflow` | `skew(999999999999999999999999999999999999999999deg)` | `transform`、`skew`、非有限值 |
| `style_transform_skew_uppercase_function` | `SKEW(10deg)` | `transform`、`skew`、大小写/函数 |
| `style_transform_skew_uppercase_unit` | `skew(10DEG)` | `transform`、`skew`、单位 |
| `style_transform_skew_function_space` | `skew (10deg)` | `transform`、`skew`、函数语法 |
| `style_transform_skew_unit_space` | `skew(10 deg)` | `transform`、`skew`、紧邻/空白 |
| `style_transform_skew_empty_argument` | `skew()` | `transform`、`skew`、空/参数 |
| `style_transform_skew_missing_comma` | `skew(10deg 20deg)` | `transform`、`skew`、参数/数值 |
| `style_transform_skew_trailing_comma` | `skew(10deg,)` | `transform`、`skew`、参数/空 |
| `style_transform_skew_double_comma` | `skew(10deg,,20deg)` | `transform`、`skew`、参数/空 |
| `style_transform_skew_too_many` | `skew(10deg, 20deg, 30deg)` | `transform`、`skew`、参数数量 |
| `style_transform_skew_x_alias` | `skewX(10deg)` | `transform`、`skew`、`skewX` |
| `style_transform_skew_y_alias` | `skewY(10deg)` | `transform`、`skew`、`skewY` |
| `style_transform_skew_multi_function` | `skew(10deg) rotate(10deg)` | `transform`、`skew`、额外 token/语法 |
| `style_transform_skew_extra_token` | `skew(10deg) extra` | `transform`、`skew`、额外 token |
| `style_transform_skew_malformed` | `skew((10deg))` | `transform`、`skew`、括号/表达式 |
| `style_transform_skew_unclosed` | `skew(10deg` | `transform`、`skew`、括号/语法 |

- [x] **Step 2: 运行宏与 `trybuild` 测试确认旧拒绝行为与新需求冲突**

Run: `cargo test -p rgui-lang --test style_transform_skew_macro`

Expected: FAIL，`skew(...)` 尚未识别或展开为 `Transform::Skew`。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL，旧夹具期待合法 `skew(10deg)` 失败；新 pass 夹具与非法夹具缺少匹配 `.stderr`。

- [x] **Step 3: 实现严格 `TransformSpec::Skew` 解析、诊断和宏展开**

在 `rgui-macros/src/css.rs` 扩展 `TransformSpec`，在 `parse_transform` 中于 `scale`/`translate` 前按大小写精确识别 `skew(`；对大小写不敏感的 `skew` 前缀、`skewX`/`skewY` 和函数名后空白给出含 `transform skew` 的明确错误。解析器必须：

- 要求完整 `rest` 以 `)` 结束且括号内无额外 `(`/`)`；否则报 `非法 transform skew 语法 ... 缺少右括号、括号或额外 token`。
- 按 `,` 拆分且只允许 1 或 2 个参数；空参数、尾随/双逗号、零或超过两个参数分别报含 `transform skew` 的参数错误。单参数固定 `y_degrees = 0.0`。
- 每个参数先裁剪 ASCII 空白；检测空值、超出 `f32` 的非有限十进制、`NaN`/`inf`/`infinity`（允许可选符号）。`deg` 必须大小写精确且与数值紧邻；错误大小写、`rad`/`turn`/`grad`/`%`、缺单位分别报具体单位错误。
- 数值部分只允许可选单个 `+`/`-`、ASCII 数字与至多一个小数点且至少一个数字；复用 `parse_plain_decimal(raw, "transform skew")`，不按 180 取模，`-0.0` 归为 `+0.0`。

核心展开只增加：

```rust
TransformSpec::Skew { x_degrees, y_degrees } => {
    let x_degrees = expand_float(x_degrees);
    let y_degrees = expand_float(y_degrees);
    quote! {
        rgui_lang::Transform::Skew {
            x_degrees: #x_degrees,
            y_degrees: #y_degrees,
        }
    }
}
```

不生成任何运行期字符串或 `from_str`。运行 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 后逐个检查 26 份 `.stderr` 均含 `transform` 与 `skew` 且原因与上表一致；不修改无关既有 `.stderr`。

- [x] **Step 4: 复跑合法宏、全部编译期夹具与 translate/scale/rotate 回归**

Run: `cargo test -p rgui-lang --test style_transform_skew_macro`

Expected: PASS，单/双参数、空白、负零与 225/405 不取模存储全部通过。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，合法夹具编译，26 个非法 skew 夹具及所有既有非法矩阵给出精确编译错误。

Run: `cargo test -p rgui-lang --test style_transform_macro --test style_transform_scale_macro --test style_transform_rotate_macro`

Expected: PASS，既有编译期 translate/scale/rotate 不回归。

---

### Task 4：实现原心 skew 自身仿射、`parent ∘ own` 传播与布局隔离

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_skew_affine.rs`
- Create: `rgui-lang/tests/layout_transform_skew_containment.rs`

**Interfaces:**
- Consumes: Task 1 `Affine2D::skew_degrees`、Task 2 `NormalizedTransform::Skew` 与 `LayoutNode.skew_*_degrees`、现有 `resolve_transform_origin`、`apply_visual_geometry`、`NodeVisualMeta`。
- Produces: 纯函数 `own_visual_affine(transform: NormalizedTransform, origin: Point) -> Affine2D`；`NormalizedTransform::Skew` 返回 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`；`local_to_final = parent ∘ base_translation ∘ own`；内部 `nearest_transform_block` 与 `stacking_context` 继续使用原始 `Style.transform.is_some()`。

- [x] **Step 1: 写原点、祖先传播、程序化归一与包含块失败测试**

创建 `rgui-lang/tests/layout_transform_skew_affine.rs`：

```rust
use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn skew_uses_default_center_or_explicit_local_origin_and_parent_after_own() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .center { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform: skew(45deg, 0deg); }
        .explicit { position: absolute; left: 100px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(-20deg, 10deg); }
        .outer { position: absolute; left: 20px; top: 90px; width: 100px; height: 60px; transform-origin: 10px 5px; transform: skew(30deg, -10deg); }
        .middle { position: absolute; left: 15px; top: 10px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: rotate(90deg); }
        .leaf { position: absolute; left: 5px; top: 2px; width: 8px; height: 6px; transform-origin: 2px 1px; transform: scale(2, -0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="center" class="center" />
            <Panel id="explicit" class="explicit" />
            <Column id="outer" class="outer"><Column id="middle" class="middle"><Panel id="leaf" class="leaf" /></Column></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let center = node_by_id(&tree, "center");
    let explicit = node_by_id(&tree, "explicit");
    let outer = node_by_id(&tree, "outer");
    let middle = node_by_id(&tree, "middle");
    let leaf = node_by_id(&tree, "leaf");
    let expected_center = Affine2D::translation(10.0, 20.0)
        .after(Affine2D::translation(20.0, 10.0))
        .after(Affine2D::skew_degrees(45.0, 0.0))
        .after(Affine2D::translation(-20.0, -10.0));
    assert_eq!(center.local_to_final, expected_center);
    assert_eq!(center.border_polygon, ConvexPolygon::from_rect(center.local_border_box).transformed(center.local_to_final));
    assert_eq!(center.border_box, center.border_polygon.bounds());
    assert_eq!((center.skew_x_degrees, center.skew_y_degrees), (45.0, 0.0));
    let expected_explicit = Affine2D::translation(100.0, 20.0)
        .after(Affine2D::translation(4.0, 3.0))
        .after(Affine2D::skew_degrees(-20.0, 10.0))
        .after(Affine2D::translation(-4.0, -3.0));
    assert_eq!(explicit.local_to_final, expected_explicit);
    let expected_middle = outer.local_to_final
        .after(Affine2D::translation(15.0, 10.0))
        .after(Affine2D::rotation_degrees(90.0));
    assert_eq!(middle.local_to_final, expected_middle);
    let expected_leaf_own = Affine2D::translation(2.0, 1.0)
        .after(Affine2D::scaling(2.0, -0.5))
        .after(Affine2D::translation(-2.0, -1.0));
    assert_eq!(leaf.local_to_final, middle.local_to_final.after(Affine2D::translation(5.0, 2.0)).after(expected_leaf_own));
    for node in tree.nodes() {
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
    }
}

#[test]
fn zero_skew_and_origin_only_control_transform_identity_not_visual_geometry() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; }
        .zero { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform: skew(0deg); }
        .both { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform: skew(0deg, 0deg); }
        .origin { position: absolute; left: 130px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="zero" class="zero" /><Panel id="both" class="both" /><Panel id="origin" class="origin" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let zero = node_by_id(&tree, "zero");
    let both = node_by_id(&tree, "both");
    let origin = node_by_id(&tree, "origin");
    assert_eq!(zero.local_to_final, Affine2D::translation(10.0, 20.0));
    assert_eq!(both.local_to_final, Affine2D::translation(70.0, 20.0));
    assert_eq!(origin.local_to_final, Affine2D::translation(130.0, 20.0));
    assert!(zero.stacking_context && both.stacking_context);
    assert!(!origin.stacking_context);
}
```

创建 `rgui-lang/tests/layout_transform_skew_containment.rs`，用相同 view 对比无 skew 与有 skew 的布局输入，并验证 zero skew 包含块与 fixed 隔离：

```rust
use std::collections::BTreeMap;
use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

fn assert_same_layout_inputs(left: &LayoutTree, right: &LayoutTree) {
    assert_eq!(left.nodes().len(), right.nodes().len());
    for (a, b) in left.nodes().iter().zip(right.nodes()) {
        assert_eq!((a.id, a.parent, &a.children, a.source_path.as_slice()), (b.id, b.parent, &b.children, b.source_path.as_slice()));
        assert_eq!(a.local_border_box, b.local_border_box);
        assert_eq!(a.local_content_box, b.local_content_box);
        assert_eq!(a.relative_offset, b.relative_offset);
        assert_eq!((a.overflow_x, a.overflow_y, a.overflow_clip_margin), (b.overflow_x, b.overflow_y, b.overflow_clip_margin));
    }
}

#[test]
fn skew_does_not_write_back_to_flow_scroll_or_relative_solver() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="outer" class="outer" /><Panel id="sibling" class="sibling" />
            <Column id="scroller" class="scroller"><Panel id="wide" class="wide" /></Column>
        </Row>
    };
    let plain = style! { "
        .root { width: 260px; height: 120px; align-items: flex-start; }
        .outer { width: 100px; height: 20px; flex-shrink: 0; }
        .sibling { width: 50px; height: 20px; flex-shrink: 0; }
        .scroller { width: 60px; height: 40px; overflow: auto; flex-shrink: 0; }
        .wide { width: 140px; height: 20px; flex-shrink: 0; position: relative; left: 8px; }
    " };
    let skewed = style! { "
        .root { width: 260px; height: 120px; align-items: flex-start; }
        .outer { width: 100px; height: 20px; flex-shrink: 0; transform-origin: 3px 4px; transform: skew(45deg, -10deg); }
        .sibling { width: 50px; height: 20px; flex-shrink: 0; }
        .scroller { width: 60px; height: 40px; overflow: auto; flex-shrink: 0; }
        .wide { width: 140px; height: 20px; flex-shrink: 0; position: relative; left: 8px; transform: skew(25deg, 0deg); }
    " };
    let plain_tree = compute_layout(&view_node, &plain, RenderTarget::new(260, 120));
    let skew_tree = compute_layout(&view_node, &skewed, RenderTarget::new(260, 120));
    assert_same_layout_inputs(&plain_tree, &skew_tree);
    assert_eq!(node_by_id(&plain_tree, "outer").transform_origin, Point::new(50.0, 10.0));
    assert_eq!(node_by_id(&skew_tree, "outer").transform_origin, Point::new(3.0, 4.0));
    assert_eq!(node_by_id(&skew_tree, "sibling").local_to_final.map_point(Point::new(0.0, 0.0)), Some(Point::new(100.0, 0.0)));
    let scroller_path = node_by_id(&skew_tree, "scroller").source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(scroller_path, ScrollOffset { x: 30.0, y: 0.0 });
    let scrolled_plain = compute_layout_with_scroll_offsets(&view_node, &plain, RenderTarget::new(260, 120), &offsets);
    let scrolled_skew = compute_layout_with_scroll_offsets(&view_node, &skewed, RenderTarget::new(260, 120), &offsets);
    assert_same_layout_inputs(&scrolled_plain, &scrolled_skew);
    assert_eq!(node_by_id(&scrolled_skew, "wide").relative_offset, Point::new(8.0, 0.0));
}

#[test]
fn zero_skew_establishes_transform_block_and_blocks_fixed_viewport_isolation() {
    let sheet = style! { "
        .root { width: 220px; height: 160px; }
        .plain { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; }
        .zero { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; transform: skew(0deg, 0deg); }
        .origin { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; transform-origin: 10px 10px; }
        .fixed { position: fixed; left: 5px; top: 6px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="plain" class="plain"><Panel id="fixed-plain" class="fixed" /></Column>
            <Column id="zero" class="zero"><Panel id="fixed-zero" class="fixed" /></Column>
            <Column id="origin" class="origin"><Panel id="fixed-origin" class="fixed" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(220, 160));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-plain").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-zero").id));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-origin").id));
}
```

- [x] **Step 2: 运行测试确认 skew 尚未参与最终仿射**

Run: `cargo test -p rgui-lang --test layout_transform_skew_affine --test layout_transform_skew_containment`

Expected: FAIL，skew 节点的 `local_to_final` 仍是纯平移，精确多边形/祖先组合断言失败；包含块测试用于固定后续不变量，可在 Task 2 后先通过。

- [x] **Step 3: 将 `NormalizedTransform` 接入唯一的自身仿射纯函数**

在 `rgui-lang/src/layout.rs` 将 `own_visual_affine` 改为接收 `transform: NormalizedTransform` 与 `origin: Point`；删除 `NormalizedStyle` 到调用点的并列三元组传参。核心写法：

```rust
fn own_visual_affine(transform: NormalizedTransform, origin: Point) -> Affine2D {
    match transform {
        NormalizedTransform::None => Affine2D::IDENTITY,
        NormalizedTransform::Translate { x, y } => Affine2D::translation(x, y),
        NormalizedTransform::Scale { x, y } if x == 1.0 && y == 1.0 => Affine2D::IDENTITY,
        NormalizedTransform::Scale { x, y } => Affine2D::translation(origin.x, origin.y)
            .after(Affine2D::scaling(x, y))
            .after(Affine2D::translation(-origin.x, -origin.y)),
        NormalizedTransform::Rotate { degrees } if degrees == 0.0 => Affine2D::IDENTITY,
        NormalizedTransform::Rotate { degrees } => Affine2D::translation(origin.x, origin.y)
            .after(Affine2D::rotation_degrees(degrees))
            .after(Affine2D::translation(-origin.x, -origin.y)),
        NormalizedTransform::Skew { x_degrees, y_degrees }
            if x_degrees == 0.0 && y_degrees == 0.0 => Affine2D::IDENTITY,
        NormalizedTransform::Skew { x_degrees, y_degrees } => {
            Affine2D::translation(origin.x, origin.y)
                .after(Affine2D::skew_degrees(x_degrees, y_degrees))
                .after(Affine2D::translation(-origin.x, -origin.y))
        }
    }
}
```

`apply_visual_geometry` 改为 `own_visual_affine(meta.transform, node.transform_origin)`，继续执行 `parent_affine.after(base_translation).after(own_affine)`。`has_transform`/`nearest_transform_block`/`stacking_context` 保持原始 `Style.transform.is_some()`；不得把 `skew(0deg)` 折叠为 `None`，也不得在 `LayoutBuilder` 的可变累计器中计算最终矩阵。

- [x] **Step 4: 复跑 skew 仿射/包含块及 translate/scale/rotate/containment 回归**

Run: `cargo test -p rgui-lang --test layout_transform_skew_affine --test layout_transform_skew_containment`

Expected: PASS，缺省/显式原点、祖先组合、零 skew 层叠与 fixed 隔离、无写回全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_scale_origin --test layout_transform_rotate_affine --test layout_transform_containment`

Expected: PASS，1.16 原心与包含块语义不回归。

---

### Task 5：验证精确几何、凸裁剪、逆仿射命中与奇异不变量

**Files:**
- Modify: `rgui-lang/src/layout.rs`（仅当共享不变量测试暴露缺口）
- Create: `rgui-lang/tests/layout_transform_skew_clipping.rs`
- Create: `rgui-lang/tests/layout_transform_skew_hit.rs`

**Interfaces:**
- Consumes: Task 4 的最终 `local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、`clip_rect`、`visible`；现有 `LayoutTree::{hit_test, display_list}`、`ConvexPolygon::{intersection, transformed, bounds, contains}`。
- Produces: 对非奇异 skew 的精确凸多边形与保守 AABB 证据；对奇异/不可映射 skew 的 `visible = false`、空或有限多边形、不可命中与无 panic 证据。不新增近似 AABB 判定分支。

- [x] **Step 1: 写精确裁剪、AABB 保守性与命中/奇异失败测试**

创建 `rgui-lang/tests/layout_transform_skew_clipping.rs`：

```rust
use rgui_graphics_core::{ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!((actual - expected).abs() <= 1e-5 * scale, "expected {expected}, got {actual}");
}

#[test]
fn skew_polygon_is_exact_and_bounds_only_conservative_aabb() {
    let sheet = style! { "
        .root { width: 240px; height: 180px; }
        .skew { position: absolute; left: 20px; top: 30px; width: 80px; height: 30px; transform-origin: 0px 0px; transform: skew(45deg, 0deg); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root"><Panel id="skew" class="skew" /></Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 180));
    let skew = node_by_id(&tree, "skew");
    let expected = ConvexPolygon::from_rect(skew.local_border_box).transformed(skew.local_to_final);
    assert_eq!(skew.border_polygon, expected);
    assert_close(skew.border_polygon.area(), 80.0 * 30.0);
    assert_eq!(skew.border_box, skew.border_polygon.bounds());
    assert!(skew.border_box.width > 80.0);
    let aabb_corner = Point::new(skew.border_box.right() - 0.5, skew.border_box.y + 0.5);
    assert!(skew.border_box.contains(aabb_corner));
    assert!(!skew.border_polygon.contains(aabb_corner));
    let inside = skew.local_to_final.map_point(Point::new(40.0, 15.0)).unwrap();
    assert!(skew.border_polygon.contains(inside));
}

#[test]
fn clip_margin_expands_local_axes_before_skew_and_nested_clips_intersect_exactly() {
    let sheet = style! { "
        .root { width: 280px; height: 220px; }
        .outer { position: absolute; left: 30px; top: 30px; width: 120px; height: 100px; overflow: hidden; transform: skew(25deg, -8deg); }
        .inner { position: absolute; left: 50px; top: 20px; width: 80px; height: 70px; overflow: clip; overflow-clip-margin: 12px; transform: skew(-15deg, 5deg); }
        .leaf { position: absolute; left: -20px; top: -10px; width: 180px; height: 140px; z-index: 10; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column></Column></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(280, 220));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");
    let outer_polygon = ConvexPolygon::from_rect(outer.local_border_box).transformed(outer.local_to_final);
    let inner_expanded = ConvexPolygon::from_rect(Rect::new(-12.0, -12.0, 104.0, 94.0)).transformed(inner.local_to_final);
    let expected = outer_polygon
        .intersection(&inner_expanded)
        .intersection(&ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 280.0, 220.0)));
    assert_close(leaf.clip_polygon.area(), expected.area());
    assert_eq!(leaf.clip_rect, leaf.clip_polygon.bounds());
    assert_ne!(leaf.clip_polygon, ConvexPolygon::from_rect(leaf.clip_rect));
    assert!(leaf.visible);
}

#[test]
fn singular_and_extreme_skew_are_finite_invisible_and_never_panic() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .pair { position: absolute; left: 20px; top: 20px; width: 40px; height: 20px; transform: skew(45deg, 45deg); background-color: #ff0000; border-color: #0000ff; border-width: 2px; }
        .relative { position: absolute; left: 80px; top: 20px; width: 40px; height: 20px; transform: skew(30deg, 60deg); background-color: #ff0000; }
        .extreme { position: absolute; left: 140px; top: 20px; width: 40px; height: 20px; transform: skew(90deg, 0deg); background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="pair" class="pair" /><Panel id="relative" class="relative" /><Panel id="extreme" class="extreme" /></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    assert_eq!(first, second);
    for id in ["pair", "relative", "extreme"] {
        let node = node_by_id(&first, id);
        assert!(node.local_to_final.a.is_finite() && node.local_to_final.c.is_finite());
        assert!(node.local_to_final.tx.is_finite() && node.local_to_final.ty.is_finite());
        assert_eq!(node.local_to_final.inverse(), None);
        assert!(!node.visible);
        let local_center = Point::new(node.local_border_box.width / 2.0, node.local_border_box.height / 2.0);
        if let Some(point) = node.local_to_final.map_point(local_center) {
            assert_ne!(first.hit_test(point), Some(node.id));
        }
    }
    assert!(first.display_list().commands.is_empty());
}
```

创建 `rgui-lang/tests/layout_transform_skew_hit.rs`：

```rust
use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn hit_test_uses_exact_clip_then_inverse_affine_then_local_border_box() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 70px; height: 70px; overflow: clip; }
        .skew { position: absolute; left: 30px; top: 20px; width: 70px; height: 24px; transform-origin: 10px 5px; transform: skew(-30deg, 12deg); z-index: 5; }
        .singular { position: absolute; left: 120px; top: 80px; width: 50px; height: 24px; transform: skew(45deg, 45deg); z-index: 8; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="clip" class="clip"><Panel id="skew" class="skew" /></Column><Panel id="singular" class="singular" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let skew = node_by_id(&tree, "skew");
    let singular = node_by_id(&tree, "singular");
    let inside = skew.local_to_final.map_point(Point::new(35.0, 12.0)).unwrap();
    assert!(skew.border_polygon.contains(inside) && skew.clip_polygon.contains(inside));
    assert_eq!(tree.hit_test(inside), Some(skew.id));
    let local_outside = skew.local_to_final.map_point(Point::new(-1.0, 12.0)).unwrap();
    assert_ne!(tree.hit_test(local_outside), Some(skew.id));
    let aabb_corner = Point::new(skew.border_box.x + 0.5, skew.border_box.y + 0.5);
    assert!(!skew.border_polygon.contains(aabb_corner));
    assert_ne!(tree.hit_test(aabb_corner), Some(skew.id));
    let center = singular.local_to_final.map_point(Point::new(25.0, 12.0)).expect("singular skew origin maps to a finite point");
    assert!(!singular.visible);
    assert_ne!(tree.hit_test(center), Some(singular.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
}
```

- [x] **Step 2: 运行几何/命中测试验证共享管线是否已满足契约**

Run: `cargo test -p rgui-lang --test layout_transform_skew_clipping --test layout_transform_skew_hit`

Expected: 在 Task 4 完成后，非奇异精确多边形、裁剪与命中应直接通过；若奇异/极端断言失败，保留失败测试并仅在 `node_is_visibly_intersecting`/`apply_visual_geometry` 修复共享不变量：确保 `local_to_final.inverse().is_some()` 是可见性前置条件、多边形映射失败时安全为空、不添加 AABB 回退。

- [x] **Step 3: 仅在失败时做最小共享修正并复核无后端专用逻辑**

若 Step 2 全绿，不添加生产代码；该测试任务证明 1.16 通用管线直接承载 skew。若有失败，不得修改测试期望规避规格，不得在 `display_list`/`hit_test` 加入 Skew 专用分支；只修正 `node_is_visibly_intersecting`、`apply_visual_geometry` 或 `ConvexPolygon` 对不可逆/不可映射仿射的通用处理。

- [x] **Step 4: 复跑 skew 几何/命中与既有 rotate 精确裁剪/命中回归**

Run: `cargo test -p rgui-lang --test layout_transform_skew_clipping --test layout_transform_skew_hit`

Expected: PASS，精确凸交集、AABB 角外、局部 margin、边界命中、奇异不可见与不可命中全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_rotate_clipping --test layout_transform_rotate_hit`

Expected: PASS，1.16 旋转精确几何与命中不回归。

---

### Task 6：验证显示列表、CPU/GPU 与无窗口运行时一致性

**Files:**
- Create: `rgui-lang/tests/layout_transform_skew_display.rs`
- Modify: `rgui-graphics-cpu/tests/cpu_renderer.rs`
- Modify: `rgui-graphics-gpu/tests/gpu_backend.rs`
- Create: `rgui-runtime/tests/transform_skew.rs`

**Interfaces:**
- Consumes: Task 4–5 的 `LayoutTree::display_list`、`local_border_box`、`local_to_final`、`clip_polygon`、`visible`；现有 `DisplayList::{fill_rect_with_affine, stroke_rect_with_affine}`、CPU/GPU 逆仿射与半平面裁剪、`InteractionRuntime`。
- Produces: 非奇异 skew 在布局显示、CPU、GPU、运行时事件中消费同一局部矩形/圆角/描边/精确裁剪/仿射；奇异无命令且不产生命中、焦点或事件。不修改 GPU uniform/storage/着色器，不新增后端 skew 分支。

- [x] **Step 1: 写布局显示、CPU/GPU 与运行时失败测试**

创建 `rgui-lang/tests/layout_transform_skew_display.rs`：

```rust
use rgui_graphics_core::{Color, DrawCommand, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn skew_display_commands_keep_local_rect_radius_stroke_and_exact_clip() {
    let sheet = style! { "
        .root { width: 220px; height: 180px; }
        .skew { position: absolute; left: 70px; top: 50px; width: 60px; height: 30px; background-color: #ff0000; border-color: #0000ff; border-width: 4px; border-radius: 8px; transform-origin: 12px 6px; transform: skew(30deg, -12deg); overflow: clip; z-index: 2; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root"><Panel id="skew" class="skew" /></Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(220, 180));
    let skew = node_by_id(&tree, "skew");
    let list = tree.display_list();
    let fill = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
        _ => None,
    }).expect("skew must emit local fill");
    assert_eq!(fill.rect, skew.local_border_box);
    assert_eq!(fill.affine, skew.local_to_final);
    assert_eq!(fill.corner_radius, 8.0);
    assert_eq!(fill.clip.as_ref().map(|clip| &clip.polygon), Some(&skew.clip_polygon));
    let stroke = list.commands.iter().find_map(|command| match command {
        DrawCommand::StrokeRect(stroke) if stroke.color == Color::rgb(0, 0, 255) => Some(stroke),
        _ => None,
    }).expect("skew must emit local stroke");
    assert_eq!(stroke.rect, skew.local_border_box);
    assert_eq!(stroke.affine, skew.local_to_final);
    assert_eq!(stroke.corner_radius, 8.0);
    assert_eq!(stroke.stroke_width, 4.0);
    assert_eq!(stroke.clip.as_ref().map(|clip| &clip.polygon), Some(&skew.clip_polygon));
}
```

在 `rgui-graphics-cpu/tests/cpu_renderer.rs` 末尾添加三个独立测试：

```rust
#[test]
fn cpu_skew_draws_parallelogram_and_skips_conservative_aabb_corner() {
    let mut list = DisplayList::new(RenderTarget::new(48, 40), Color::TRANSPARENT);
    let affine = Affine2D::translation(4.0, 4.0).after(Affine2D::skew_degrees(45.0, 0.0));
    list.fill_rect_with_affine(Rect::new(0.0, 0.0, 20.0, 20.0), Color::rgb(0, 255, 0), 0.0, None, affine);
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(24, 14), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(5, 6), Some([0, 0, 0, 0]));
}

#[test]
fn cpu_skew_deforms_local_radius_and_stroke_with_affine() {
    let mut fill_list = DisplayList::new(RenderTarget::new(48, 40), Color::TRANSPARENT);
    let affine = Affine2D::translation(4.0, 4.0).after(Affine2D::skew_degrees(45.0, 0.0));
    fill_list.fill_rect_with_affine(Rect::new(0.0, 0.0, 20.0, 20.0), Color::rgb(0, 255, 0), 6.0, None, affine);
    let fill_frame = CpuRenderer::new().render(&fill_list).unwrap();
    assert_eq!(fill_frame.pixel(24, 20), Some([0, 255, 0, 255]));
    assert_eq!(fill_frame.pixel(5, 4), Some([0, 0, 0, 0]));
    let mut stroke_list = DisplayList::new(RenderTarget::new(48, 40), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(Rect::new(0.0, 0.0, 20.0, 20.0), Color::rgb(0, 0, 255), 4.0, 0.0, None, affine);
    let stroke_frame = CpuRenderer::new().render(&stroke_list).unwrap();
    assert_eq!(stroke_frame.pixel(16, 14), Some([0, 0, 255, 255]));
    assert_eq!(stroke_frame.pixel(24, 14), Some([0, 0, 0, 0]));
}

#[test]
fn cpu_singular_skew_is_skipped_without_panicking_or_drawing() {
    let mut list = DisplayList::new(RenderTarget::new(24, 24), Color::TRANSPARENT);
    list.fill_rect_with_affine(Rect::new(0.0, 0.0, 24.0, 24.0), Color::rgb(255, 0, 0), 0.0, None, Affine2D::skew_degrees(45.0, 45.0));
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert!(frame.rgba8.iter().all(|channel| *channel == 0));
}
```

在 `rgui-graphics-gpu/tests/gpu_backend.rs` 末尾添加同构测试 `gpu_renders_skew_parallelogram_exact_clip_and_skips_singular`：构造 32×32 目标，用 `Affine2D::translation(4.0, 4.0).after(Affine2D::skew_degrees(30.0, -10.0))` 绘制 20×16 填充并带精确凸裁剪，命中中心像素为绿色、AABB 角像素透明；同一测试再放入 `Affine2D::skew_degrees(45.0, 45.0)` 的红色命令，确认不绘制且不 panic。所有渲染分支严格使用：

```rust
match GpuRenderer::new() {
    Ok(mut renderer) => {
        let frame = renderer.render(&list).unwrap();
        assert_eq!(frame.pixel(12, 10), Some([0, 255, 0, 255]));
        assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]));
    }
    Err(RenderError::GpuUnavailable(reason)) => {
        assert!(!reason.trim().is_empty());
        eprintln!("SKIP GPU skew render: explicit GpuUnavailable: {reason}");
    }
    Err(other) => panic!("unexpected GPU initialization error: {other}"),
}
```

创建 `rgui-runtime/tests/transform_skew.rs`，复用 `mod support;` 与 `button` helper 模式：

```rust
mod support;
use rgui_graphics_core::Point;
use rgui_lang::{style, EventBinding, LayoutNode, LayoutTree, Tag, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, TestEvent, VIEWPORT};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing layout node")
}

fn button(id: &str, class: &str, message: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button).id(id).class_str(class).event(EventBinding { name: "click", message })
}

#[test]
fn skewed_clipped_button_hits_exact_geometry_focuses_bubbles_replays_and_ignores_invalid_inputs() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 80px; height: 80px; overflow: clip; }
        .button { position: absolute; left: 40px; top: 20px; width: 60px; height: 20px; transform-origin: 30px 10px; transform: skew(30deg, 0deg); }
    " };
    let view_node = ViewNode::new(Tag::Row).id("root").class_str("root").event(EventBinding { name: "click", message: TestEvent::Root })
        .extend_child(ViewNode::new(Tag::Row).id("clip").class_str("clip").event(EventBinding { name: "click", message: TestEvent::Parent })
            .extend_child(button("button", "button", TestEvent::Target)));
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let button = node_by_id(runtime.layout(), "button");
    let button_id = button.id;
    let center = button.local_to_final.map_point(Point::new(30.0, 10.0)).unwrap();
    assert!(button.clip_polygon.contains(center));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));
    let outside_clip = button.local_to_final.map_point(Point::new(58.0, 10.0)).unwrap();
    assert!(button.border_polygon.contains(outside_clip) && !button.clip_polygon.contains(outside_clip));
    assert_ne!(runtime.layout().hit_test(outside_clip), Some(button_id));
    let aabb_corner = (0..4).map(|index| match index {
        0 => Point::new(button.border_box.x + 0.5, button.border_box.y + 0.5),
        1 => Point::new(button.border_box.right() - 0.5, button.border_box.y + 0.5),
        2 => Point::new(button.border_box.x + 0.5, button.border_box.bottom() - 0.5),
        _ => Point::new(button.border_box.right() - 0.5, button.border_box.bottom() - 0.5),
    }).find(|point| !button.border_polygon.contains(*point)).expect("AABB has a non-polygon corner");
    assert_ne!(runtime.layout().hit_test(aabb_corner), Some(button_id));
    let before = runtime.layout().clone();
    for point in invalid_points() {
        assert!(runtime.dispatch(InputEvent::PointerMove { position: point }).is_empty());
        assert!(runtime.dispatch(InputEvent::PointerPress { position: point }).is_empty());
        assert!(runtime.dispatch(InputEvent::PointerRelease { position: point }).is_empty());
        assert!(runtime.dispatch(InputEvent::Wheel { position: point, delta: Point::new(0.0, 10.0) }).is_empty());
    }
    assert_eq!(runtime.layout(), &before);
    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(runtime.dispatch(release(center.x, center.y)), vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]);
    assert_eq!(runtime.focused_node(), Some(button_id));
    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));
}
```

并在同一文件添加 `singular_and_extreme_skew_buttons_are_never_hit_focused_or_emitted`：两个按钮分别使用 `skew(45deg, 45deg)` 与 `skew(90deg, 0deg)`，断言 `!visible`、其局部中心映射存在时 `hit_test` 不等于其 ID、press/release 不含对应消息且焦点不变。

- [x] **Step 2: 运行显示、CPU/GPU 与运行时测试确认编译或断言失败**

Run: `cargo test -p rgui-lang --test layout_transform_skew_display`

Expected: Task 4 后共享显示管线应通过；若失败，仅修正共享显示命令生成，不添加 Skew 专用分支。

Run: `cargo test -p rgui-graphics-cpu --test cpu_renderer`

Run: `cargo test -p rgui-graphics-gpu --test gpu_backend`

Run: `cargo test -p rgui-runtime --test transform_skew`

Expected: CPU/runtime 的 skew 用例必须 PASS；GPU 为 PASS 或显式记录非空 `GpuUnavailable` SKIP。若像素/事件失败，回到共享逆仿射、半平面或最终几何修正，不用更大容差掩盖几何错误。

- [x] **Step 3: 确认共享渲染器无需后端专用改动**

检查 `rgui-graphics-cpu/src/raster.rs`、`rgui-graphics-gpu/src/lib.rs` 的现有逆仿射、局部圆角/描边与半平面路径；不得新增 `if skew`、GPU buffer 字段或 shader 分支。若像素采样位置暴露真实共享几何问题，先以失败测试保留，再修正共享矩阵/裁剪/采样路径。

- [x] **Step 4: 复跑显示/双后端/无窗口运行时及 1.16 rotate 运行时回归**

Run: `cargo test -p rgui-lang --test layout_transform_skew_display`

Run: `cargo test -p rgui-graphics-cpu --test cpu_renderer`

Run: `cargo test -p rgui-graphics-gpu --test gpu_backend`

Run: `cargo test -p rgui-runtime --test transform_skew --test transform_rotate`

Expected: 所有可运行断言 PASS；GPU 若不可用，仅报告显式 `GpuUnavailable` SKIP 与原因，不声称 GPU 已通过。

---

### Task 7：补齐数值矩阵、1.16 回归与 1.17 文档契约

**Files:**
- Create: `rgui-lang/tests/layout_transform_skew_numeric.rs`
- Create: `tools/rgui-workspace-checks/tests/transform_skew_docs.rs`
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`

**Interfaces:**
- Consumes: Task 1–6 全部实现/测试结果、现有 1.16 文档契约测试 `tools/rgui-workspace-checks/tests/transform_rotate_docs.rs`、项目验证命令。
- Produces: 确定性数值/零变换回归矩阵与 `1.17` 文档一致契约；保留历史 `1.16` 陈述和真正剩余非目标，不保留“skew 未实现”的当前表述。

- [x] **Step 1: 写数值/零 skew 回归与 1.17 文档失败测试**

创建 `rgui-lang/tests/layout_transform_skew_numeric.rs`：

```rust
use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn layout_skew_matrix_matches_exact_45_90_135_rules_and_repeats_deterministically() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .a { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: skew(45deg, 0deg); }
        .b { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: skew(0deg, 135deg); }
        .c { position: absolute; left: 130px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: skew(225deg, 0deg); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root"><Panel id="a" class="a" /><Panel id="b" class="b" /><Panel id="c" class="c" /></Row> };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_eq!(first, second);
    let a = node_by_id(&first, "a");
    let b = node_by_id(&first, "b");
    let c = node_by_id(&first, "c");
    assert_eq!(Affine2D::translation(10.0, 20.0).after(Affine2D::skew_degrees(45.0, 0.0)), a.local_to_final);
    assert_eq!(Affine2D::translation(70.0, 20.0).after(Affine2D::skew_degrees(0.0, 135.0)), b.local_to_final);
    assert_eq!(Affine2D::translation(130.0, 20.0).after(Affine2D::skew_degrees(225.0, 0.0)), c.local_to_final);
    assert_eq!(a.border_polygon, ConvexPolygon::from_rect(a.local_border_box).transformed(a.local_to_final));
    assert_eq!(a.local_to_final.map_point(Point::new(2.0, 3.0)), Some(Point::new(15.0, 23.0)));
}

#[test]
fn none_and_zero_skew_share_unit_visual_geometry_but_differ_in_transform_identity() {
    let sheet = style! { "
        .root { width: 160px; height: 100px; }
        .none { position: absolute; left: 10px; top: 10px; width: 30px; height: 20px; }
        .zero { position: absolute; left: 70px; top: 10px; width: 30px; height: 20px; transform: skew(0deg, 0deg); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root"><Panel id="none" class="none" /><Panel id="zero" class="zero" /></Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(160, 100));
    let none = node_by_id(&tree, "none");
    let zero = node_by_id(&tree, "zero");
    assert_eq!(zero.local_border_box, none.local_border_box);
    assert_eq!(zero.border_polygon.vertices().len(), none.border_polygon.vertices().len());
    assert_eq!(zero.border_box.size(), none.border_box.size());
    assert_eq!(zero.visible, none.visible);
    assert!(zero.stacking_context && !none.stacking_context);
}
```

创建 `tools/rgui-workspace-checks/tests/transform_skew_docs.rs`：

```rust
const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_17_documents_skew_api_syntax_affine_and_verification() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("1.17"));
    }
    assert!(LANGUAGE.contains("skew(<angle>deg)"));
    assert!(LANGUAGE.contains("skew(<angle>deg, <angle>deg)"));
    assert!(LANGUAGE.contains("skewX") && LANGUAGE.contains("skewY"));
    assert!(LANGUAGE.contains("clip-path"));
    assert!(GEOMETRY.contains("skew_degrees"));
    assert!(GEOMETRY.contains("skew_x_degrees"));
    assert!(GEOMETRY.contains("T(origin) ∘ Skew"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(ARCHITECTURE.contains("Transform::Skew"));
    assert!(BLUEPRINT.contains("Transform::Skew"));
    assert!(VERIFICATION.contains("## 30. 2027-01-01"));
    assert!(!LANGUAGE.contains("skew 尚未实现"));
}
```

- [x] **Step 2: 运行数值与文档检查确认矩阵/文档尚未完成**

Run: `cargo test -p rgui-lang --test layout_transform_skew_numeric`

Expected: 数值测试在 Task 6 已实现矩阵后应 PASS；若 FAIL，仅按 Task 1 的精确规则修复生产代码，不放宽断言。

Run: `cargo test -p rgui-workspace-checks --test transform_skew_docs`

Expected: FAIL，五份文档尚未包含 `1.17`、skew API/语法或第 30 节验证记录。

- [x] **Step 3: 保留已写入的精确数值断言并更新五份 1.17 文档**

保留并核对已写入的精确数值断言：精确 45/90/135、225 周期映射、负零、非有限轴归零、奇异 `border_polygon` 空/有限字段、重复布局完全相等、`None` 与显式零 skew 的层叠/包含块差异。随后更新：

- `docs/language-subset.md`：当前版本 `1.17`；加入单/双参数严格语法、空格/单位/拒绝矩阵、负零与显式存在性；删除当前“skew 不支持/未实现”，保留 `skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path` 非目标。
- `docs/layout-geometry.md`：记录 `Affine2D::skew_degrees` 公式与精确规则、原心 `T(origin) ∘ Skew ∘ T(-origin)`、`parent ∘ own`、代理字段归一、奇异/90 度退化和精确几何/局部 SDF 不变。
- `docs/architecture.md`：说明 `NormalizedTransform` 将四类自身变换集中到唯一纯仿射构造，布局/裁剪/显示/命中消费同一真值，后端无 skew 专用路径。
- `docs/framework-blueprint.md`：更新第 6.1/6.4 节、成熟度/版本表到 `1.17`，加入 skew 能力与剩余非目标。
- `docs/verification.md`：保留历史 `## 29. 2026-12-31` 与 `1.16` 记录；新增 `## 30. 2027-01-01：受限静态二维 skew 变换基础迭代`，只写后续真实执行的命令与结果，GPU 可用性按实际输出记录或明确 SKIP 原因。

- [x] **Step 4: 复跑数值、文档与 1.16 精确/旋转回归**

Run: `cargo test -p rgui-lang --test layout_transform_skew_numeric --test layout_transform_rotate_affine --test layout_transform_rotate_numeric`

Expected: PASS，skew 数值规则、确定性与 1.16 基线不回归。

Run: `cargo test -p rgui-workspace-checks --test transform_skew_docs --test transform_rotate_docs`

Expected: PASS，新 1.17 契约与历史 1.16 契约同时成立。

---

### Task 8：ECC 审查、全量验证、一致性审计与交付门禁

**Files:**
- Read: `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/security-review/SKILL.md`
- Create after real results: `docs/superpowers/reviews/2027-01-01-layout-transform-skew-foundation-review.md`
- Update after verification: `openspec/changes/layout-transform-skew-foundation/tasks.md`
- Read/record via Delivery Conductor scripts: `.codex/delivery-state.json` 与证据

**Interfaces:**
- Consumes: Task 1–7 所有变更、测试、文档和真实命令输出；Delivery Conductor `record.py`、`gate.py`、`approve.py`、`verify_evidence.py`、`host_trust.py`。
- Produces: ECC 语言/安全审查闭环、全量验证证据、完成计划/任务复选框、零发现一致性审计；到达 `delivery_approved` 时停止等待用户批准，不提前提交、推送或归档。

- [x] **Step 1: 执行 ECC Rust 代码审查与安全审查**

完整读取 ECC `security-review` 技能。重点审查：`skew_component` 的非有限/大角度/90 度有限性、`clamp_f64` 与负零、`NormalizedTransform` 穷尽匹配、宏解析器对逗号/括号/单位/大小写/溢出的拒绝、无运行期解析、无 `unwrap` 新增、奇异逆矩阵与不可映射多边形路径、无 AABB 回退、无布局写回、无后端专用逻辑。把每条发现先转成失败测试再修复；审查报告记录命令、发现、修复与复跑结果。若零发现也要记录审查范围与证据。

- [x] **Step 2: 运行完整格式、静态分析与 workspace 测试**

依次运行并保存真实结果：

```bash
openspec validate layout-transform-skew-foundation --strict --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
```

Expected: OpenSpec valid；fmt/clippy 零告警；全部 workspace 测试 PASS；workspace checks PASS；vertical slice 双后端实际运行并通过（若输出显式 `GpuUnavailable`，记录真实状态与原因，不伪造 GPU 通过）；metadata 与 diff check 返回 0。

- [x] **Step 3: 检查 target 大小并遵循 5 GB 硬限制**

Run: `scripts/check-target-size.sh`

Expected: 返回 0。若返回非零，立即执行 `cargo clean`，重新确认目标目录大小，再按门禁要求完成构建/验证（构建后仍须满足大小限制或按脚本指引清理）；不得忽略失败或宣称通过。

- [x] **Step 4: 更新真实任务状态、一致性审计并记录验证证据**

仅在所有命令真实通过后，将本计划已完成步骤从 `- [ ]` 改为 `- [x]`、把顶部状态改为“已完成并等待交付审批”，并更新 `openspec/changes/layout-transform-skew-foundation/tasks.md` 对应勾选与证据编号。按 Delivery Conductor 记录 review 报告、各验证命令的真实结果、`tasks_updated`、`consistency` 证据并运行一致性审计。不得填写未执行的命令、不得提前归档或提交。

- [x] **Step 5: 申请 `delivery_approved` 并停止**

运行 `verify_evidence.py --state .codex/delivery-state.json` 与 `host_trust.py`，确认 `consistency_verified` 通过且 hooks 受信。用 `approve.py --gate delivery_approved --request` 生成交互审批请求，向用户展示变更文件、验证结果、最终阶段与剩余风险，并给出精确审批行。收到用户明确批准前立即停止：不 `git commit`、不 `git push`、不归档、不宣称最终交付完成。

---

## Self-Review Checklist

- Spec coverage：Task 1–8 覆盖 tasks `1.1–5.5` 与 7 份 delta specs；奇异/极端、宏拒绝矩阵、原点、包含块、精确裁剪、双后端、运行时与文档均有可执行测试。
- Placeholder scan：计划不保留占位断言、待替换测试骨架或未指定实现；所有测试代码块都应直接按其完整断言落地执行。
- Type consistency：统一使用 `Affine2D::skew_degrees`、`Transform::Skew { x_degrees, y_degrees }`、`LayoutNode::{skew_x_degrees, skew_y_degrees}`、`NormalizedTransform::Skew`；没有第二套字段或运行期解析路径。
