# 静态 2D transform scale 与 transform-origin 基础实现计划

> **For agentic workers:** 必须按本计划逐任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不得模拟批准、不得改写已批准规格，也不得跳过任何人工门禁。

> **执行状态：已完成实现、验证与一致性复核。**

**Goal:** 在现有样式、编译期 `style!` 宏、正常流、相对/绝对/固定/粘性定位、滚动、裁剪、层叠、显示列表、命中测试、无窗口交互与 CPU/GPU 离屏渲染基础上，交付受限静态 2D `scale(...)` 与 `transform-origin` 基础闭环：公开 `Point`、`Transform::Scale`、`Style.transform_origin` 与 `LayoutNode.translate/scale/transform_origin`，实现编译期语法与诊断、围绕本地原点的轴对齐缩放、祖先逆序变换链、未缩放布局不变量、缩放后裁剪/边距、固定条件隔离、数值安全、双后端一致性及版本 `1.15` 文档证据。

**Architecture:** `rgui-lang/src/style.rs` 定义公开 `Transform::{Translate, Scale}`、`Style.transform_origin: Option<Point>` 与独立级联，由 `rgui-lang/src/lib.rs` 根模块重导出 `Point` 和 `Transform`。`rgui-macros/src/css.rs` 只在编译期识别精确小写 `scale(s)`、`scale(sx, sy)` 与 `transform-origin: <x> <y>`，直接展开为公开枚举和 `Point` 字面量，不增加运行期解析器。`rgui-lang/src/layout.rs` 在样式归一化时把自身贡献写入公开 `LayoutNode` 字段，所有正常流、flex、包含块、滚动范围和粘性求解继续只读未缩放几何；唯一最终视觉阶段用受限轴对齐仿射链计算 `P_i = B_i + S_i + R_i + Q_i`、`M_i = L_root ∘ ... ∘ L_parent ∘ L_i`、最终 `border_box`/`content_box`、缩放后 `clip_rect`、`visible` 与 `stacking_order`。`overflow-clip-margin` 先在本地未缩放边框按 `Clip` 轴扩展，再经节点和祖先链缩放；固定节点仅在不存在有效 `transform` 祖先时重置滚动/相对/粘性/祖先链/裁剪到视口。`display_list`、`hit_test` 与 `InteractionRuntime` 只消费最终 `LayoutNode` 字段，不重新解释变换，不增加通用 `Affine` 命令或后端分支。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-runtime`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-workspace-checks`、`rgui-vertical-slice`；使用单元测试、集成测试、`trybuild` 编译失败测试与 CPU/GPU 离屏渲染。不新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT、动态解释器或 tracing GC。

**Spec:** `openspec/changes/layout-transform-scale-origin-foundation/proposal.md`、`design.md`、`tasks.md`、`specs/layout-transform-scale-origin/spec.md` 及该变更下全部 15 份 delta specs；对应 OpenSpec 能力变更 `layout-transform-scale-origin-foundation`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、测试、宏、`Cargo.toml`、实现文档或 `.codex/`。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若与已批准规格冲突，立即停止并走规格重新确认，不得用代码静默覆盖契约。
- 首次编辑任一 Rust 源文件前，必须先加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载 ECC `security-review` 并完成代码审查，检查数值归一化、固定隔离、包含块未缩放、无 `unsafe`、无运行期解析器、无新增依赖、无反向依赖边、无通用仿射绘制命令。
- 公开 API 精确为：`rgui_lang::Point` 根重导出；`#[derive(Debug, Clone, Copy, PartialEq)] pub enum Transform { Translate { x: f32, y: f32 }, Scale { x: f32, y: f32 } }`；`Style.transform_origin: Option<Point>` 缺省 `None`；`LayoutNode.translate: Point`、`scale: Point`、`transform_origin: Point`。`Style::apply_over` 对 `transform` 与 `transform_origin` 分别独立执行 `other.or(self)`，互不覆盖。
- 有效 `transform` 严格由原始 `Style.transform.is_some()` 判定：`translate(0, 0)`、`scale(0)`、负缩放、`scale(1, 1)` 均有效；仅声明 `Style.transform_origin` 不产生有效 transform、不建立层叠上下文、不成为绝对/固定包含块候选。
- `LayoutNode.translate` 只保存自身 `Translate`，否则 `(0, 0)`；`LayoutNode.scale` 只保存自身 `Scale`，否则 `(1, 1)`；`LayoutNode.transform_origin` 是本地未缩放边框盒坐标中的已解析原点，缺省为 `(width / 2, height / 2)`，显式值有限归一化且不随 padding、祖先平移或祖先缩放改变。
- 所有 `LayoutNode {` 构造点（包括 `LayoutBuilder::append_node` 与测试构造器 `synthetic_node`，以及实现时检索到的任何其他构造点）必须同时写入 `translate`、`scale`、`transform_origin`；不得在 `NodeVisualMeta` 重复保存 `translate`。
- `style!` 大小写敏感地接受 `transform: scale(s)`、`transform: scale(sx, sy)` 与 `transform-origin: <x> <y>`。`scale` 参数只允许可选 `+`/`-`、ASCII 数字、至多一个小数点和有限 `f32`，不带单位；单参数等价于 `(s, s)`；`transform-origin` 恰好两个 ASCII 空白分隔的坐标，每个坐标是可选符号加裸数字或小写 `px`；拒绝百分比、关键字、`calc()`、表达式、科学计数法、`NaN`、`infinite`、超范围、空参数、额外逗号/token、畸形括号与错误大小写；重复声明取最后一次；`-0.0` 归一化为 `0.0`；所有诊断含 `transform` 或 `transform-origin` 属性语境。
- 本变更不新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT、动态解释器、tracing GC、通用 `Affine` 绘制命令或后端分支；不修改任何 `Cargo.toml`。
- 最终视觉顺序固定为：未缩放基准 `P_i = B_i + S_i + R_i + Q_i`（固定无有效 transform 祖先时 `S_i/R_i/Q_i` 重置）→ 自身 `L_i`（`Translate` 不读取原点；`Scale` 围绕 `P_i.top_left + local_origin` 逐轴缩放）→ 从直接父到根逆序祖先链 `M_i = L_root ∘ ... ∘ L_parent ∘ L_i`。缩放不得写回正常流、flex、margin、padding、源树、`source_path`、布局入口签名、滚动范围/偏移、粘性求解输入或未缩放包含块。
- 轴对齐端点逐轴取 min/max 归一化，公开宽高非负；零缩放轴宽高为零，节点不可见且不可命中；负缩放按轴反射并以归一化覆盖区参与显示和命中。
- `clip_rect` 由视口与所有缩放后祖先最终边框在对应 `overflow` 轴逐层求交得到，保持单个 `Rect`；`overflow-clip-margin` 只对 `Clip` 轴在本地未缩放边框先扩展，再随节点和祖先链缩放；固定节点无有效 transform 祖先时重置视口裁剪，有有效 transform 祖先时消费最近祖先未缩放 `content_box` 求解并继续消费缩放链与缩放后裁剪。
- `display_list`、`hit_test` 与无窗口交互运行时只消费最终 `LayoutNode` 几何和 `stacking_order`；不新增通用 `Affine` 绘制命令，CPU/GPU 继续消费同一 `DisplayList`，不缩放边框宽度、圆角半径、文本字形或描边宽度。
- 数值规则：程序化 `Translate` 非有限分量归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`；`Scale` 非有限分量归 `1.0`、有限极值钳制到安全上限 `MAX_TRANSFORM_SCALE = 1_000_000.0`；`transform_origin` 非有限分量归 `0.0`、有限极值钳制到 `±MAX_LAYOUT_EXTENT`；变换组合、原点、裁剪使用 `f64` 中间精度并做有限检查/钳制；公开值有限、负零归零、宽高非负；零视口、极端嵌套、重复布局无 panic 且确定。

## 规格覆盖映射

| 已批准能力规格 | 主要任务 | 核心证据 |
|---|---|---|
| `compile-time-language` | Task 2 | `style_transform_scale_macro`、`compile_fail`、合法/非法夹具 |
| `headless-interaction-runtime` | Task 6、Task 7 | `rgui-runtime/tests/transform_scale.rs`、数值输入重放 |
| `layout-absolute-positioning` | Task 4 | 缩放祖先未缩放 `content_box` 包含块最终传播 |
| `layout-fixed-positioning` | Task 4 | 无/有有效 transform 祖先的固定隔离与裁剪 |
| `layout-overflow-clip` | Task 5 | `overflow: clip` 与本地先扩展再缩放的边距 |
| `layout-overflow-clipping` | Task 5 | 缩放祖先最终边框逐层求交 |
| `layout-per-axis-overflow` | Task 5 | 逐轴 `Clip` 边距与 `Visible` 不裁剪 |
| `layout-relative-positioning` | Task 4 | 相对偏移进入未缩放基准后受自身/祖先缩放 |
| `layout-scroll-container` | Task 4、Task 6 | 滚动范围/偏移保持未缩放，最终视觉消费缩放 |
| `layout-stacking-contexts` | Task 4 | `Scale`/零平移建立原子层叠上下文，原点不建立 |
| `layout-sticky-positioning` | Task 4、Task 6 | 粘性求解输入未缩放，视觉位移受祖先缩放 |
| `layout-transform-containment` | Task 4 | `Scale` 参与包含块候选，包含块不缩放 |
| `layout-transform-scale-origin` | Task 1 至 Task 8 | 全矩阵与 1.15 文档/验证证据 |
| `layout-transform-translate` | Task 1、Task 3、Task 4、Task 7 | 既有平移语义、原点无关、数值和回归 |
| `layout-tree-foundation` | Task 1、Task 6 | 新公开字段、最终几何、显示/命中统一消费 |

---

## Task 1：公开模型、根重导出与节点字段挂接

**Files:**
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/style_scale_origin.rs`

**Interfaces:**
- Consumes: 既有 `rgui_graphics_core::Point` 与 `Rect`、`rgui_lang::Style`、`LayoutNode`、`StyleSheet::resolve`、`compute_layout`。
- Produces: `rgui_lang::Point` 根重导出；`Transform::Scale { x: f32, y: f32 }`；`Style.transform_origin: Option<Point>` 独立级联；公开 `LayoutNode.translate`（保留既有字段）、`LayoutNode.scale`、`LayoutNode.transform_origin`；缺省值 `translate = (0, 0)`、`scale = (1, 1)`、`transform_origin = (border_width / 2, border_height / 2)`。

- [x] **Step 0: 加载 Rust 语言专项技能**

首次编辑 Rust 源文件前加载 ECC `rust-patterns` 与 `rust-testing`，并记录已加载；后续所有 Rust 修改遵循其模式、错误处理、迭代器/组合子优先和无 `unsafe` 约束。

- [x] **Step 1: 先写公开 API、级联和 `LayoutNode` 字段失败测试**

创建 `rgui-lang/tests/style_scale_origin.rs`：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Point, Selector, SelectorPart, Style,
    StyleQuery, StyleRule, StyleSheet, Tag, Transform, ViewNode,
};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

#[test]
fn point_and_scale_are_public_and_cascade_independently() {
    assert_transform_traits::<Transform>();
    assert_eq!(Style::default().transform_origin, None);
    let sheet = StyleSheet::new(vec![
        class_rule(
            "base",
            Style {
                transform_origin: Some(Point::new(10.0, 20.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "scale",
            Style {
                transform: Some(Transform::Scale { x: 2.0, y: 0.5 }),
                ..Style::default()
            },
        ),
        class_rule("empty", Style::default()),
        class_rule(
            "later_origin",
            Style {
                transform_origin: Some(Point::new(30.0, 40.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "origin_only",
            Style {
                transform_origin: Some(Point::new(7.0, 9.0)),
                ..Style::default()
            },
        ),
    ]);
    let retained = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "scale", "empty"],
        ancestors: &[],
    });
    assert_eq!(
        retained.transform,
        Some(Transform::Scale { x: 2.0, y: 0.5 })
    );
    assert_eq!(retained.transform_origin, Some(Point::new(10.0, 20.0)));

    let overridden = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "scale", "later_origin"],
        ancestors: &[],
    });
    assert_eq!(overridden.transform, Some(Transform::Scale { x: 2.0, y: 0.5 }));
    assert_eq!(overridden.transform_origin, Some(Point::new(30.0, 40.0)));

    let origin_only = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["empty", "origin_only"],
        ancestors: &[],
    });
    assert_eq!(origin_only.transform, None);
    assert_eq!(origin_only.transform_origin, Some(Point::new(7.0, 9.0)));
}

#[test]
fn layout_node_exposes_own_scale_target_origin_and_zero_translate() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .target { width: 100px; height: 60px; flex-shrink: 0; transform: scale(2); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="target" class="target" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let target = node_by_id(&tree, "target");
    assert_eq!(target.scale, Point::new(2.0, 2.0));
    assert_eq!(target.translate, Point::new(0.0, 0.0));
    assert_eq!(target.transform_origin, Point::new(50.0, 30.0));
}
```

- [x] **Step 2: 运行测试确认按预期编译失败**

Run: `cargo test -p rgui-lang --test style_scale_origin`

Expected: FAIL，编译器报告 `rgui_lang::Point` 未重导出、`Transform::Scale` 不存在、`Style` 缺少 `transform_origin`、`LayoutNode` 缺少 `scale`/`transform_origin`。

- [x] **Step 3: 做最小公开 API 实现**

在 `rgui-lang/src/lib.rs` 增加根重导出：

```rust
pub use rgui_graphics_core::Point;
```

在 `rgui-lang/src/style.rs` 引入 `Point`，扩展 `Transform` 与 `Style`：

```rust
use rgui_graphics_core::{Color, Point};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    pub transform: Option<Transform>,
    pub transform_origin: Option<Point>,
    pub background_color: Option<Color>,
    // 其余既有字段保持不变
}
```

在 `Style::apply_over` 中独立级联：

```rust
self.transform = other.transform.or(self.transform);
self.transform_origin = other.transform_origin.or(self.transform_origin);
```

在 `rgui-lang/src/layout.rs` 增加有限归一化与字段挂接：

```rust
const MAX_TRANSFORM_SCALE: f32 = 1_000_000.0;

fn normalize_scale_component(value: f32) -> f32 {
    if value.is_finite() {
        let clamped = value.clamp(-MAX_TRANSFORM_SCALE, MAX_TRANSFORM_SCALE);
        if clamped == 0.0 { 0.0 } else { clamped }
    } else {
        1.0
    }
}

fn normalize_origin_component(value: f32) -> f32 {
    normalize_signed(value)
}

fn normalize_own_transform(value: Option<Transform>) -> (Point, Point) {
    match value {
        Some(Transform::Translate { x, y }) => (
            Point::new(normalize_signed(x), normalize_signed(y)),
            Point::new(1.0, 1.0),
        ),
        Some(Transform::Scale { x, y }) => (
            Point::new(0.0, 0.0),
            Point::new(normalize_scale_component(x), normalize_scale_component(y)),
        ),
        None => (Point::new(0.0, 0.0), Point::new(1.0, 1.0)),
    }
}

fn resolve_transform_origin(value: Option<Point>, width: f32, height: f32) -> Point {
    match value {
        Some(point) => Point::new(
            normalize_origin_component(point.x),
            normalize_origin_component(point.y),
        ),
        None => Point::new(
            normalize_length(width) / 2.0,
            normalize_length(height) / 2.0,
        ),
    }
}
```

在 `LayoutNode` 中保留既有 `pub translate: Point`，并新增其余两个公开字段：

```rust
pub translate: Point,
pub scale: Point,
pub transform_origin: Point,
```

在 `NormalizedStyle` 中保存 `translate: Point`、`scale: Point`、`transform_origin: Option<Point>`、`has_transform: bool`；在 `NormalizedStyle::from_style` 中必须调用 `normalize_own_transform(style.transform)`、读取 `style.transform_origin` 并设置 `has_transform: style.transform.is_some()`：

```rust
let (translate, scale) = normalize_own_transform(style.transform);
NormalizedStyle {
    translate,
    scale,
    transform_origin: style.transform_origin,
    has_transform: style.transform.is_some(),
    // 其余既有归一化字段保持不变
}
```

在 `LayoutBuilder::append_node` 中解析并写入公开节点字段与元数据（`NodeVisualMeta` 不再保存 `translate`）：

```rust
let (translate, scale) = (norm.translate, norm.scale);
let transform_origin = resolve_transform_origin(
    norm.transform_origin,
    border_box.width,
    border_box.height,
);
let layout_node = LayoutNode {
    // ...既有字段保持不变...
    translate,
    scale,
    transform_origin,
};
let visual_meta = NodeVisualMeta {
    // ...既有 padding、overflow、定位、nearest_transform_block 等字段...
    // 不写入 translate；最终视觉阶段直接读取 LayoutNode.translate
};
```

并同步 `rgui-lang/src/layout.rs` 内 `synthetic_node` 测试构造器（以及实现时检索到的所有 `LayoutNode {` 构造点）：

```rust
translate: Point::new(0.0, 0.0),
scale: Point::new(1.0, 1.0),
transform_origin: Point::new(border_box.width / 2.0, border_box.height / 2.0),
```

- [x] **Step 4: 复跑公开契约与既有样式/平移测试**

Run: `cargo test -p rgui-lang --test style_scale_origin`

Expected: PASS，根导入、枚举 traits、独立级联、节点字段与缺省原点通过。

Run: `cargo test -p rgui-lang --test style_transform`

Expected: PASS，既有 `Transform::Translate`、默认值、覆盖和保留语义不回归。

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: PASS，既有平移字段与布局行为不回归。

---

## Task 2：扩展 `style!` 编译期 `scale(...)` 与 `transform-origin` 语法和诊断

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_scale_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_scale_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_unit.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_exponent.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_expression.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_non_finite.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_overflow.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_empty_argument.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_extra_token.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_single_value.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_three_values.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_unit.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_exponent.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_expression.rs` 与 `.stderr`
- Modify: `rgui-lang/tests/ui/fail/style_transform_origin_property.stderr`
- Delete: 现有“`scale(2)` 为非法”的编译失败夹具及对应 `.stderr`（`scale(2)` 已合法）

**Interfaces:**
- Consumes: Task 1 的 `rgui_lang::Point`、`Transform::Scale`、`Style.transform_origin`；既有 `CssParser`、`StyleSpec::transform` 与 `expand_style`。
- Produces: 编译期 `TransformSpec::{Translate, Scale}`、`TransformOriginSpec { x, y }`；`style!` 展开 `Some(rgui_lang::Transform::Scale { x, y })` 与 `Some(rgui_lang::Point::new(x, y))`；全部非法声明在编译期失败且诊断包含对应属性语境。

- [x] **Step 1: 先写合法展开测试与非法编译夹具**

创建 `rgui-lang/tests/style_transform_scale_macro.rs`：

```rust
use rgui_lang::{style, Point, Transform};

#[test]
fn style_macro_expands_scale_and_transform_origin_literals() {
    let sheet = style! { "
        .one { transform: scale(1.5); transform-origin: 12px -4.5; }
        .two { transform: scale(+2, -0.25); transform-origin: 10 20; }
        .zeros { transform: scale(-0.0, 0); transform-origin: -0.0px +0; }
        .repeat { transform: scale(3); transform-origin: 1px 2px; transform-origin: 3px 4px; }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Scale { x: 1.5, y: 1.5 })
    );
    assert_eq!(sheet.rules()[0].style.transform_origin, Some(Point::new(12.0, -4.5)));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Scale { x: 2.0, y: -0.25 }));
    assert_eq!(sheet.rules()[1].style.transform_origin, Some(Point::new(10.0, 20.0)));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Scale { x: 0.0, y: 0.0 }));
    assert_eq!(sheet.rules()[2].style.transform_origin, Some(Point::new(0.0, 0.0)));
    assert_eq!(sheet.rules()[3].style.transform_origin, Some(Point::new(3.0, 4.0)));
}
```

创建 `rgui-lang/tests/ui/pass/style_transform_scale_valid.rs`：

```rust
use rgui_lang::{style, Point, Transform};

fn main() {
    let sheet = style! { ".target { transform: scale(2, -0.5); transform-origin: 10px 20; }" };
    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Scale { x: 2.0, y: -0.5 }));
    assert_eq!(sheet.rules()[0].style.transform_origin, Some(Point::new(10.0, 20.0)));
}
```

每个失败夹具只包含一个非法声明，例如：

```rust
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(50%); }" };
}
```

其余新增夹具分别使用：`scale(1px)`、`scale(1e2)`、`scale(calc(1 + 1))`、`scale(NaN)`、`scale(999999999999999999999999999999999999999.0)`、`scale()`、`scale(1, 2, 3)`；`transform-origin: 10px`、`transform-origin: 1px 2px 3px`、`transform-origin: 10% 20px`、`transform-origin: 1rem 2px`、`transform-origin: 1e2 2`、`transform-origin: calc(1px) 2px`。现有 `style_transform_origin_property.rs` 的 `transform-origin: center` 继续保留为失败夹具，不重复创建同名场景。

- [x] **Step 2: 运行宏测试与 `trybuild` 确认按预期失败**

Run: `cargo test -p rgui-lang --test style_transform_scale_macro`

Expected: FAIL，宏报告不支持的 `scale(...)` 和 `transform-origin`。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL，现有 `scale(2)` 失败夹具因合法而不再产生预期错误；新增合法 pass 夹具通过，新增非法夹具产生含属性语境的诊断。

- [x] **Step 3: 做最小编译期解析与展开实现**

在 `rgui-macros/src/css.rs` 将 `TransformSpec` 扩展为变体并增加原点规格：

```rust
#[derive(Clone, Copy)]
enum TransformSpec {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
}

#[derive(Clone, Copy)]
struct TransformOriginSpec {
    x: f32,
    y: f32,
}
```

在 `StyleSpec` 新增 `transform_origin: Option<TransformOriginSpec>`；在 `apply_declaration` 中新增属性分支并复用严格十进制解析：

```rust
"transform" => style.transform = Some(self.parse_transform(value)?),
"transform-origin" => {
    style.transform_origin = Some(self.parse_transform_origin(value)?);
}
```

在 `parse_transform` 中先分派 `translate(` 与 `scale(`，函数名后不得有空白；`scale` 解析一或两参并逐参调用 `parse_plain_decimal`：

```rust
fn parse_transform(&self, value: &str) -> syn::Result<TransformSpec> {
    let trimmed = value.trim_matches(|character: char| character.is_ascii_whitespace());
    if let Some(rest) = trimmed.strip_prefix("scale(") {
        let Some(body) = rest.strip_suffix(')') else {
            return Err(self.error(format!("非法 transform 语法 '{value}'")));
        };
        if body.contains('(') || body.contains(')') {
            return Err(self.error(format!("非法 transform 语法 '{value}'")));
        }
        let arguments: Vec<&str> = body.split(',').collect();
        if arguments.is_empty() || arguments.len() > 2 {
            return Err(self.error(format!("非法 transform 参数数量 '{value}'")));
        }
        let x = self.parse_plain_decimal(arguments[0], "transform")?;
        let y = match arguments.get(1) {
            Some(argument) => self.parse_plain_decimal(argument, "transform")?,
            None => x,
        };
        return Ok(TransformSpec::Scale { x, y });
    }
    let Some(rest) = trimmed.strip_prefix("translate(") else {
        return Err(self.error(format!("不支持的 transform 值 '{value}'")));
    };
    let Some(body) = rest.strip_suffix(')') else {
        return Err(self.error(format!("非法 transform 语法 '{value}'")));
    };
    if body.contains('(') || body.contains(')') {
        return Err(self.error(format!("非法 transform 语法 '{value}'")));
    }
    let arguments: Vec<&str> = body.split(',').collect();
    if arguments.is_empty() || arguments.len() > 2 {
        return Err(self.error(format!("非法 transform 参数数量 '{value}'")));
    }
    let x = self.parse_translate_coordinate(arguments[0], value)?;
    let y = match arguments.get(1) {
        Some(argument) => self.parse_translate_coordinate(argument, value)?,
        None => 0.0,
    };
    Ok(TransformSpec::Translate { x, y })
}
```

新增 `parse_transform_origin`、`parse_origin_coordinate` 与 `parse_plain_decimal`：

```rust
fn parse_transform_origin(&self, value: &str) -> syn::Result<TransformOriginSpec> {
    let arguments: Vec<&str> = value.split_ascii_whitespace().collect();
    if arguments.len() != 2 {
        return Err(self.error(format!("非法 transform-origin 参数 '{value}'")));
    }
    Ok(TransformOriginSpec {
        x: self.parse_origin_coordinate(arguments[0], value)?,
        y: self.parse_origin_coordinate(arguments[1], value)?,
    })
}

fn parse_origin_coordinate(&self, raw: &str, full_value: &str) -> syn::Result<f32> {
    let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
    let numeric = trimmed.strip_suffix("px").unwrap_or(trimmed);
    self.parse_plain_decimal(numeric, "transform-origin").map_err(|_| {
        self.error(format!("非法 transform-origin 坐标 '{full_value}'"))
    })
}

fn parse_plain_decimal(&self, raw: &str, property: &str) -> syn::Result<f32> {
    let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
    let unsigned = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    let valid = !unsigned.is_empty()
        && unsigned
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.')
        && unsigned.chars().filter(|character| *character == '.').count() <= 1
        && unsigned.chars().any(|character| character.is_ascii_digit());
    if !valid {
        return Err(self.error(format!("非法 {property} 数值 '{trimmed}'")));
    }
    let parsed = trimmed
        .parse::<f32>()
        .map_err(|_| self.error(format!("非法 {property} 数值 '{trimmed}'")))?;
    if !parsed.is_finite() {
        return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
    }
    Ok(if parsed == 0.0 { 0.0 } else { parsed })
}
```

在 `expand_style` 中按变体展开并展开原点字段，最后写入 `Style` 字面量：

```rust
let transform = expand_optional(style.transform.map(|transform| match transform {
    TransformSpec::Translate { x, y } => {
        let x = expand_float(x);
        let y = expand_float(y);
        quote! { rgui_lang::Transform::Translate { x: #x, y: #y } }
    }
    TransformSpec::Scale { x, y } => {
        let x = expand_float(x);
        let y = expand_float(y);
        quote! { rgui_lang::Transform::Scale { x: #x, y: #y } }
    }
}));
let transform_origin = expand_optional(style.transform_origin.map(|origin| {
    let x = expand_float(origin.x);
    let y = expand_float(origin.y);
    quote! { rgui_lang::Point::new(#x, #y) }
}));
```

```rust
transform: #transform,
transform_origin: #transform_origin,
```

- [x] **Step 4: 复跑宏与全部 `trybuild` 夹具**

Run: `cargo test -p rgui-lang --test style_transform_scale_macro`

Expected: PASS，单/双参、符号、小数、空白、`-0.0`、重复声明全部展开正确。

Run: `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail`

仅用该命令更新本次新增/变更夹具的 `.stderr`，随后逐条检查所有新增和修改后的错误消息都包含 `transform` 或 `transform-origin`、没有运行期解析代码、失败条数与夹具一致；删除已不合法的旧失败夹具输出。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，所有合法夹具通过，所有非法夹具按预期编译失败。

Run: `cargo test -p rgui-lang --test style_transform_macro`

Expected: PASS，既有 `translate` 语法和诊断不回归。

---

## Task 3：不可变轴对齐变换链、原点与数值几何辅助

**Files:**
- Modify: `rgui-lang/src/layout.rs`

**Interfaces:**
- Consumes: Task 1 的 `LayoutNode.translate/scale/transform_origin` 与归一化值。
- Produces: 私有 `AxisAffine { scale: f64, offset: f64 }`、`TransformChain { x, y }`、`AxisAffine::after`（计算 `self ∘ inner`）、`TransformChain::after`、`own_transform_chain`、`transform_axis_extent`、`transform_rect`；后续最终视觉阶段只通过这些纯函数组合几何。

- [x] **Step 1: 先写纯几何单元测试**

在 `rgui-lang/src/layout.rs` 既有 `#[cfg(test)] mod tests` 中新增：

```rust
#[test]
fn axis_affine_composes_inner_then_outer_and_normalizes_endpoints() {
    let inner = AxisAffine::scale_about(2.0, 10.0);
    let outer = AxisAffine::scale_about(0.5, 4.0);
    let composed = outer.after(inner);
    assert!((composed.map(0.0) - (-3.0)).abs() <= 1e-6);

    let reflected = AxisAffine::scale_about(-2.0, 20.0);
    let (start, extent) = transform_axis_extent(10.0, 30.0, reflected);
    assert_eq!(start, -20.0);
    assert_eq!(extent, 60.0);

    let collapsed = AxisAffine::scale_about(0.0, 20.0);
    let (zero_start, zero_extent) = transform_axis_extent(10.0, 30.0, collapsed);
    assert_eq!(zero_start, 20.0);
    assert_eq!(zero_extent, 0.0);
}

#[test]
fn transform_chain_maps_scale_then_ancestor_translate_without_origin_for_translate() {
    let scale = AxisAffine::scale_about(2.0, 50.0);
    let translate = AxisAffine::translate(7.0);
    let chain = TransformChain { x: translate.after(scale), y: AxisAffine::IDENTITY };
    assert!((chain.x.map(50.0) - 57.0).abs() <= 1e-6);
    assert!((chain.x.map(0.0) - (-43.0)).abs() <= 1e-6);
}
```

- [x] **Step 2: 运行单元测试确认按预期编译失败**

Run: `cargo test -p rgui-lang --lib layout::tests::axis_affine_composes_inner_then_outer_and_normalizes_endpoints`

Expected: FAIL，`AxisAffine`、`TransformChain` 和 `transform_axis_extent` 尚不存在。

- [x] **Step 3: 实现纯函数变换链**

在 `rgui-lang/src/layout.rs` 增加受限仿射与组合，组合结果每次做有界有限归一化，避免极端嵌套溢出：

```rust
const MAX_CHAIN_SCALE: f64 = 1_000_000_000_000.0;
const MAX_CHAIN_OFFSET: f64 = f64::from(MAX_LAYOUT_EXTENT) * 16.0;

fn bounded_f64(value: f64, limit: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else if value.is_finite() {
        let clamped = value.clamp(-limit, limit);
        if clamped == 0.0 { 0.0 } else { clamped }
    } else if value.is_sign_positive() {
        limit
    } else {
        -limit
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct AxisAffine {
    scale: f64,
    offset: f64,
}

impl AxisAffine {
    const IDENTITY: Self = Self { scale: 1.0, offset: 0.0 };

    fn new(scale: f64, offset: f64) -> Self {
        Self {
            scale: bounded_f64(scale, MAX_CHAIN_SCALE),
            offset: bounded_f64(offset, MAX_CHAIN_OFFSET),
        }
    }

    fn translate(offset: f64) -> Self {
        Self::new(1.0, offset)
    }

    fn scale_about(scale: f64, origin: f64) -> Self {
        Self::new(scale, origin * (1.0 - scale))
    }

    fn after(self, inner: Self) -> Self {
        Self::new(
            self.scale * inner.scale,
            self.scale * inner.offset + self.offset,
        )
    }

    fn map(self, value: f64) -> f64 {
        self.scale * value + self.offset
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TransformChain {
    x: AxisAffine,
    y: AxisAffine,
}

impl TransformChain {
    const IDENTITY: Self = Self {
        x: AxisAffine::IDENTITY,
        y: AxisAffine::IDENTITY,
    };

    fn after(self, inner: Self) -> Self {
        Self {
            x: self.x.after(inner.x),
            y: self.y.after(inner.y),
        }
    }

    fn translated(translate: Point) -> Self {
        Self {
            x: AxisAffine::translate(f64::from(translate.x)),
            y: AxisAffine::translate(f64::from(translate.y)),
        }
    }

    fn scaled_about(origin: Point, scale: Point) -> Self {
        Self {
            x: AxisAffine::scale_about(f64::from(scale.x), f64::from(origin.x)),
            y: AxisAffine::scale_about(f64::from(scale.y), f64::from(origin.y)),
        }
    }
}

fn transform_axis_extent(start: f64, extent: f64, affine: AxisAffine) -> (f32, f32) {
    let first = clamped_coordinate(affine.map(start));
    let second = clamped_coordinate(affine.map(start + extent));
    let minimum = first.min(second);
    let maximum = first.max(second);
    let normalized_minimum = if minimum == 0.0 { 0.0 } else { minimum };
    let normalized_maximum = if maximum == 0.0 { 0.0 } else { maximum };
    (
        normalized_minimum,
        clamped_extent(f64::from(normalized_maximum) - f64::from(normalized_minimum)),
    )
}

fn transform_rect(rect: Rect, chain: TransformChain) -> Rect {
    let (x, width) = transform_axis_extent(f64::from(rect.x), f64::from(rect.width), chain.x);
    let (y, height) = transform_axis_extent(f64::from(rect.y), f64::from(rect.height), chain.y);
    Rect::new(x, y, width, height)
}

fn own_transform_chain(node: &LayoutNode, baseline: Rect) -> TransformChain {
    if node.scale.x != 1.0 || node.scale.y != 1.0 {
        let global_origin = Point::new(
            clamped_coordinate(f64::from(baseline.x) + f64::from(node.transform_origin.x)),
            clamped_coordinate(f64::from(baseline.y) + f64::from(node.transform_origin.y)),
        );
        TransformChain::scaled_about(global_origin, node.scale)
    } else {
        TransformChain::translated(node.translate)
    }
}
```

- [x] **Step 4: 复跑纯几何单元测试**

Run: `cargo test -p rgui-lang --lib layout::tests::axis_affine_composes_inner_then_outer_and_normalizes_endpoints`

Expected: PASS。

Run: `cargo test -p rgui-lang --lib layout::tests::transform_chain_maps_scale_then_ancestor_translate_without_origin_for_translate`

Expected: PASS。

---

## Task 4：最终视觉阶段、原点缩放、祖先逆序传播与定位/层叠不变量

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_scale.rs`
- Create: `rgui-lang/tests/layout_transform_scale_containment.rs`

**Interfaces:**
- Consumes: Task 3 的 `AxisAffine`/`TransformChain`/`own_transform_chain`/`transform_rect`、既有 `scrolled_base`、`sticky_displacements`、`relative_offset`、`nearest_transform_block`、`clamped_content_box`。
- Produces: `apply_visual_geometry` 以 `(node, parent_chain, inherited_clip)` 迭代。`scrolled_base[i]` 始终是未缩放基础盒 `B_i`；非固定隔离节点令 `displacement = relative_offset + sticky`、`D_i = Translate(displacement)`、`P_i = D_i(B_i)`（尺寸不变）；`P_i` 是自身变换和局部裁剪的基准，绝不包含自身 `translate` 或 `scale`。固定隔离条件严格为 `node.position == Position::Fixed && meta.nearest_transform_block.is_none()`，此时令 `parent_chain = TransformChain::IDENTITY`、`displacement = (0, 0)`、`inherited_clip = viewport_clip`。自身链 `own_chain` 以 `P_i` 为基准：缩放原点为 `P_i.top_left + node.transform_origin`，`Scale` 绕该绝对原点缩放，`Translate` 使用 `node.translate`；最终链为 `full_chain = parent_chain.after(own_chain)`，最终边框为 `transform_rect(P_i, full_chain)`。传给子节点的链必须额外包含当前节点相对/粘性位移：`child_chain = full_chain.after(TransformChain::translated(displacement))`；子节点自身再以 `P_child = B_child + child_displacement` 为基准，保证当前节点位移不丢失也不重复施加。局部裁剪必须基于同一坐标系：使用 `P_i + full_chain`，或等价使用 `B_i + child_chain`。有效 `transform` 判定继续由 `style.transform.is_some()` 驱动包含块与层叠上下文。

- [x] **Step 1: 先写核心缩放、组合与定位失败测试**

创建 `rgui-lang/tests/layout_transform_scale.rs`，至少包含以下测试：

```rust
use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, Point, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn centered_explicit_translate_negative_and_zero_scales_are_normalized() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .centered { width: 100px; height: 60px; flex-shrink: 0; transform: scale(2); }
        .explicit { width: 100px; height: 60px; flex-shrink: 0; transform-origin: 10px 20px; transform: scale(2); }
        .translated { width: 40px; height: 20px; flex-shrink: 0; transform-origin: 10px 20px; transform: translate(5px, -3px); }
        .negative { width: 40px; height: 20px; flex-shrink: 0; transform: scale(-1, 0.5); }
        .zero { width: 100px; height: 60px; flex-shrink: 0; transform: scale(0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="centered" class="centered" />
            <Panel id="explicit" class="explicit" />
            <Panel id="translated" class="translated" />
            <Panel id="negative" class="negative" />
            <Panel id="zero" class="zero" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let centered = node_by_id(&tree, "centered");
    assert_eq!(centered.transform_origin, Point::new(50.0, 30.0));
    assert_rect(centered.border_box, Rect::new(-50.0, -30.0, 200.0, 120.0));
    let explicit = node_by_id(&tree, "explicit");
    assert_rect(explicit.border_box, Rect::new(90.0, -20.0, 200.0, 120.0));
    let translated = node_by_id(&tree, "translated");
    assert_eq!(translated.transform_origin, Point::new(10.0, 20.0));
    assert_rect(translated.border_box, Rect::new(205.0, -3.0, 40.0, 20.0));
    let negative = node_by_id(&tree, "negative");
    assert_rect(negative.border_box, Rect::new(240.0, 5.0, 40.0, 10.0));
    let zero = node_by_id(&tree, "zero");
    assert_eq!((zero.border_box.width, zero.border_box.height), (0.0, 0.0));
    assert!(!zero.visible);
}

#[test]
fn child_own_translate_runs_before_parent_scale_chain() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .parent { width: 100px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: scale(2); }
        .child { width: 50px; height: 30px; flex-shrink: 0; transform: translate(10px, 0px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_rect(node_by_id(&tree, "parent").border_box, Rect::new(-50.0, -30.0, 200.0, 120.0));
    assert_rect(node_by_id(&tree, "child").border_box, Rect::new(-30.0, -30.0, 100.0, 60.0));
}

#[test]
fn parent_relative_displacement_is_applied_once_before_parent_scale_chain() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .parent { position: relative; left: 10px; top: 5px; width: 100px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: scale(2); }
        .child { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_rect(node_by_id(&tree, "parent").border_box, Rect::new(-40.0, -25.0, 200.0, 120.0));
    assert_rect(node_by_id(&tree, "child").border_box, Rect::new(-40.0, -25.0, 80.0, 40.0));
}
```

在 `rgui-lang/tests/layout_transform_scale.rs` 补全多祖先缩放相乘、`scale(1)`/`scale(0)`/`translate(0, 0)` 都记录有效自身变换字段的断言，并增加与之对称的 sticky 位移测试：滚动容器中的 sticky 节点同时具有缩放祖先时，sticky 位移只进入 `P_i` 与 `child_chain` 各一次，最终边框等于手工计算的逆序链结果。

创建 `rgui-lang/tests/layout_transform_scale_containment.rs`，覆盖以下场景：

```rust
#[test]
fn transformed_scale_contracts_do_not_enter_layout_scroll_or_sticky_inputs() {
    let baseline = style! { "
        .root { width: 200px; height: 140px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 80px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .tall { width: 60px; height: 160px; flex-shrink: 0; }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; }
    " };
    let scaled = style! { "
        .root { width: 200px; height: 140px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 80px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .tall { width: 60px; height: 160px; flex-shrink: 0; transform: scale(2); }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; transform: scale(0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="scroll" class="scroll"><Panel id="tall" class="tall" /></Column><Panel id="sticky" class="sticky" /></Column>
    };
    let base_tree = compute_layout(&view_node, &baseline, RenderTarget::new(200, 140));
    let scale_tree = compute_layout(&view_node, &scaled, RenderTarget::new(200, 140));
    let path = node_by_id(&base_tree, "scroll").source_path.clone();
    let offsets = std::collections::BTreeMap::from([(
        path.clone(),
        rgui_lang::ScrollOffset { x: 0.0, y: 500.0 },
    )]);
    let base_scrolled = rgui_lang::compute_layout_with_scroll_offsets(
        &view_node,
        &baseline,
        RenderTarget::new(200, 140),
        &offsets,
    );
    let scale_scrolled = rgui_lang::compute_layout_with_scroll_offsets(
        &view_node,
        &scaled,
        RenderTarget::new(200, 140),
        &offsets,
    );
    assert_eq!(
        base_scrolled.applied_scroll_offset(&path),
        scale_scrolled.applied_scroll_offset(&path)
    );
    assert_eq!(scale_tree.applied_scroll_offset(&path), base_tree.applied_scroll_offset(&path));
}
```

并补充断言：

- 缩放祖先的绝对子节点按未缩放 `content_box` 求解，最终位置/尺寸再经过祖先缩放链。
- `scale(1)`、`scale(0)`、`translate(0, 0)` 建立 `stacking_context` 并成为绝对/固定包含块候选；仅 `transform-origin` 不建立。
- 固定节点无有效 transform 祖先时忽略祖先相对/滚动/裁剪且以视口为裁剪；存在有效 transform 祖先时继续应用祖先链与缩放后裁剪。
- 变换不改变兄弟节点正常流位置、节点关系、`source_path`、滚动范围/请求上限与粘性求解输入。

- [x] **Step 2: 运行失败测试确认缩放尚未进入最终视觉阶段**

Run: `cargo test -p rgui-lang --test layout_transform_scale`

Expected: FAIL，`scale(2)` 节点最终几何仍等于未缩放基础盒，负缩放/零缩放断言失败。

Run: `cargo test -p rgui-lang --test layout_transform_scale_containment`

Expected: FAIL，涉及缩放后最终几何和固定变换祖先的断言失败。

- [x] **Step 3: 最小修改最终视觉阶段并保持所有求解输入未缩放**

在 `rgui-lang/src/layout.rs` 中让 `NodeVisualMeta` 不再重复保存 `translate`（直接读取公开 `LayoutNode.translate/scale/transform_origin`），保持 `padding`、溢出、定位、insets、`nearest_transform_block`；`stacking_context` 与包含块继续使用 `norm.has_transform = style.transform.is_some()`，其中 `content_box` 仍取未缩放 `content`。

将 `apply_visual_geometry` 的待处理项改为 `(index, parent_chain, inherited_clip)`，并严格区分未缩放基础盒 `B_i`、定位基准 `P_i`、完整链 `full_chain` 与传给子节点的链 `child_chain`：

```rust
let viewport_clip = ClipAxes::from_rect(viewport);
let mut pending = vec![(root_index, TransformChain::IDENTITY, viewport_clip)];
while let Some((index, parent_chain, inherited_clip)) = pending.pop() {
    if index >= node_count {
        continue;
    }
    let Some(meta) = visual_meta.get(index) else {
        continue;
    };
    let node = &tree.nodes[index];
    let scrolled = scrolled_base.get(index).copied().unwrap_or(node.border_box);
    let viewport_isolated =
        node.position == Position::Fixed && meta.nearest_transform_block.is_none();
    let sticky = sticky_displacements.get(index).copied().unwrap_or_default();
    let displacement = if viewport_isolated {
        Point::new(0.0, 0.0)
    } else {
        Point::new(
            clamped_coordinate(f64::from(node.relative_offset.x) + f64::from(sticky.x)),
            clamped_coordinate(f64::from(node.relative_offset.y) + f64::from(sticky.y)),
        )
    };
    let baseline = Rect::new(
        clamped_coordinate(f64::from(scrolled.x) + f64::from(displacement.x)),
        clamped_coordinate(f64::from(scrolled.y) + f64::from(displacement.y)),
        scrolled.width,
        scrolled.height,
    );
    let parent_chain = if viewport_isolated {
        TransformChain::IDENTITY
    } else {
        parent_chain
    };
    let effective_clip = if viewport_isolated {
        viewport_clip
    } else {
        inherited_clip
    };
    let own_chain = own_transform_chain(node, baseline);
    let full_chain = parent_chain.after(own_chain);
    let final_border = transform_rect(baseline, full_chain);
    let final_content = clamped_content_box(final_border, meta.padding);
    let clip_rect = effective_clip.to_rect();
    let visible = final_border.width > 0.0
        && final_border.height > 0.0
        && effective_clip.is_positive()
        && final_border.intersects(clip_rect)
        && final_content.width >= 0.0
        && final_content.height >= 0.0;

    let node = &mut tree.nodes[index];
    node.border_box = final_border;
    node.content_box = final_content;
    node.clip_rect = clip_rect;
    node.visible = visible;
    let child_clip = effective_clip.clipped_by(
        final_border,
        meta.overflow_x,
        meta.overflow_y,
        meta.overflow_clip_margin,
    );
    let child_chain = full_chain.after(TransformChain::translated(displacement));
    for child in node.children.iter().rev() {
        pending.push((child.index(), child_chain, child_clip));
    }
}
```

该步骤先保留现有 `ClipAxes::clipped_by`，因此普通缩放裁剪可工作，但 `overflow-clip-margin` 尚未实现“本地先扩展再缩放”，由 Task 5 的失败测试驱动补齐。不得把 `scale` 或最终变换几何写回 `LayoutBuilder::build_node`、`compute_scroll_metrics`、`compute_scrolled_base_borders`、`precompute_sticky_displacements` 或任何包含块参数。

- [x] **Step 4: 复跑缩放、既有平移、定位与层叠回归测试**

Run: `cargo test -p rgui-lang --test layout_transform_scale`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_transform_scale_containment`

Expected: PASS，缩放不写回布局/滚动/粘性/包含块，固定条件与有效 transform 判定通过。

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_relative_positioning`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_absolute_positioning`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_fixed_positioning`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_scroll_container`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_sticky_positioning`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_stacking_contexts`

Expected: PASS。

---

## Task 5：缩放后裁剪、逐轴溢出与 `overflow-clip-margin` 本地先扩展

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_scale_clipping.rs`

**Interfaces:**
- Consumes: Task 4 的未缩放视觉基准盒 `P_i`（代码中的 `baseline`）、完整链 `full_chain`、`effective_clip` 与 `meta.overflow_*`。
- Produces: `ClipInterval::from_transformed_local_axis` 与 `ClipAxes::clipped_by_transformed_local`；输入本地裁剪几何与 `full_chain`（或等价输入未缩放 `B_i` 与 `child_chain`）；只有 `Overflow::Clip` 轴先在本地未缩放边框上扩展非负 `overflow-clip-margin`，再应用节点及祖先完整变换链；`Hidden`/`Scroll`/`Auto` 直接变换本地未缩放边框；`Visible` 轴保持继承裁剪；与继承裁剪逐轴求交后仍产出单个 `Rect`，不得把未缩放边距直接加到最终缩放边框上。

- [x] **Step 1: 先写缩放裁剪与本地边距失败测试**

创建 `rgui-lang/tests/layout_transform_scale_clipping.rs`，包含：

```rust
use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn overflow_clip_margin_expands_locally_then_scales_with_node_and_ancestor() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { width: 300px; height: 180px; flex-shrink: 0; align-items: flex-start; transform: scale(0.5); }
        .clip { position: relative; left: 100px; top: 90px; width: 50px; height: 30px; overflow: clip; overflow-clip-margin: 10px; flex-shrink: 0; transform: scale(4); }
        .child { position: absolute; left: 52px; top: 5px; width: 8px; height: 10px; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let outer = node_by_id(&tree, "outer");
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");
    assert_rect(outer.border_box, Rect::new(75.0, 45.0, 150.0, 90.0));
    assert_rect(clip.border_box, Rect::new(87.5, 67.5, 100.0, 60.0));
    assert_rect(child.clip_rect, Rect::new(67.5, 47.5, 140.0, 100.0));
    assert!(child.visible);
    assert!(child.clip_rect.right() >= child.border_box.right() - 1e-3);
    let visible = child.border_box.intersection(child.clip_rect).unwrap();
    let hit = Point::new(
        visible.x + visible.width * 0.5,
        visible.y + visible.height * 0.5,
    );
    assert_eq!(tree.hit_test(hit), Some(child.id));
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.rect == child.border_box => Some(fill),
            _ => None,
        })
        .expect("visible child must emit fill at final border box");
    assert_eq!(fill.clip, Some(Clip::new(child.clip_rect)));
}
```

再补充以下测试用例：

- `scaled_ancestors_clip_with_final_borders_and_preserve_descendant_geometry`：两层缩放祖先分别设置 `overflow: hidden`/逐轴 `overflow`，后代部分越界；断言后代的完整最终 `border_box`/`content_box` 保持链计算结果不变，`clip_rect` 等于缩放后祖先最终边框与视口的逐轴交集，只有命中/可见区域被裁剪。
- `per_axis_clip_margin_expands_only_clip_axes_locally`：`overflow-x: clip` + `overflow-y: visible` + `overflow-clip-margin: 10px`；断言 `x` 轴先在本地未缩放边框两侧各扩展 10px 再随链缩放，`y` 轴 `clip_rect` 保持继承裁剪，不受 margin 或 overflow-x 影响。
- `negative_and_zero_scaled_axes_normalize_or_collapse_clip_coverage`：负缩放祖先与反射子节点按端点归一化后的覆盖区裁剪和命中；任一轴零缩放时对应裁剪区间宽度为零、后代 `visible == false` 且不可命中。
- `fixed_clip_resets_without_transform_ancestor_and_inherits_with_transform_ancestor`：无有效 transform 祖先的固定节点重置为视口裁剪并忽略祖先滚动/裁剪；存在有效 transform 祖先时，固定节点按其滚动后基准与缩放后祖先最终边框链裁剪。
- `clip_margin_expansion_tracks_node_and_ancestor_scale_product`：对照节点 `scale(2)` 单独设置 10px margin（最终每侧扩展 20px）与祖先 `scale(0.5)` 设置 10px margin（最终每侧扩展 5px），断言均按链乘积变化，排除把未缩放 10px 直接加到最终边框的错误实现。

- [x] **Step 2: 运行裁剪测试确认本地先扩展规则缺失**

Run: `cargo test -p rgui-lang --test layout_transform_scale_clipping`

Expected: FAIL，`overflow-clip-margin` 按最终边框加未缩放边距，导致 `clip_rect` 小于按本地边距乘链后的范围，边缘命中失败。

- [x] **Step 3: 实现本地裁剪区间变换与逐轴交集**

在 `ClipInterval` 增加由本地轴区间变换的构造函数，在 `ClipAxes` 增加最终阶段方法：

```rust
fn clamped_clip_coordinate(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else if value.is_finite() {
        let clamped = value.clamp(
            -f64::from(MAX_LAYOUT_EXTENT),
            f64::from(MAX_LAYOUT_EXTENT),
        );
        if clamped == 0.0 { 0.0 } else { clamped }
    } else if value.is_sign_positive() {
        f64::from(MAX_LAYOUT_EXTENT)
    } else {
        -f64::from(MAX_LAYOUT_EXTENT)
    }
}

impl ClipInterval {
    fn from_transformed_local_axis(
        local_start: f64,
        local_extent: f64,
        margin: f64,
        overflow: Overflow,
        affine: AxisAffine,
    ) -> Option<Self> {
        if matches!(overflow, Overflow::Visible) {
            return None;
        }
        let expansion = if matches!(overflow, Overflow::Clip) {
            margin.max(0.0).min(f64::from(MAX_LAYOUT_EXTENT))
        } else {
            0.0
        };
        let extent = local_extent.max(0.0);
        let local_left = local_start - expansion;
        let local_right = local_start + extent + expansion;
        let first = clamped_clip_coordinate(affine.map(local_left));
        let second = clamped_clip_coordinate(affine.map(local_right));
        let start = first.min(second);
        let end = first.max(second);
        Some(Self { start, end })
    }
}

impl ClipAxes {
    fn clipped_by_transformed_local(
        self,
        local_border_box: Rect,
        overflow_x: Overflow,
        overflow_y: Overflow,
        overflow_clip_margin: f32,
        chain: TransformChain,
    ) -> Self {
        let margin = f64::from(normalize_length(overflow_clip_margin));
        let x = ClipInterval::from_transformed_local_axis(
            f64::from(local_border_box.x),
            f64::from(local_border_box.width),
            margin,
            overflow_x,
            chain.x,
        )
        .map_or(self.x, |clip| self.x.intersect(clip));
        let y = ClipInterval::from_transformed_local_axis(
            f64::from(local_border_box.y),
            f64::from(local_border_box.height),
            margin,
            overflow_y,
            chain.y,
        )
        .map_or(self.y, |clip| self.y.intersect(clip));
        Self { x, y }
    }
}
```

在 `apply_visual_geometry` 中将局部裁剪调用替换为：

```rust
let child_clip = effective_clip.clipped_by_transformed_local(
    baseline,
    meta.overflow_x,
    meta.overflow_y,
    meta.overflow_clip_margin,
    full_chain,
);
```

其中 `baseline` 是未缩放视觉基准盒 `P_i`，`full_chain` 是从 `P_i` 到最终画面的节点自身与祖先完整链；等价实现也可输入未缩放 `B_i` 与 `child_chain`，但必须保证 margin 扩展、自身变换和祖先变换只施加一次且顺序一致。保留 `ClipAxes::clipped_by` 供构建期预计算未缩放 `clip_rect` 使用，不删除未缩放祖先裁剪预计算；最终阶段只写唯一最终 `clip_rect`。

- [x] **Step 4: 复跑缩放裁剪与既有裁剪/溢出测试**

Run: `cargo test -p rgui-lang --test layout_transform_scale_clipping`

Expected: PASS，边距先本地扩展再乘节点与祖先缩放，逐轴求交与固定条件正确。

Run: `cargo test -p rgui-lang --test layout_transform_clipping`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_overflow_clip`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_overflow_clipping`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_per_axis_overflow`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_per_axis_clipping`

Expected: PASS。

---

## Task 6：显示列表、命中、布局树查询、交互运行时与双后端消费

**Files:**
- Create: `rgui-lang/tests/layout_transform_scale_queries.rs`
- Create: `rgui-runtime/tests/transform_scale.rs`
- Create: `apps/rgui-vertical-slice/tests/transform_scale.rs`
- Read-only consumer verification: `rgui-lang/src/layout.rs` 中 `LayoutTree::display_list`、`LayoutTree::hit_test`；`rgui-runtime/src` 中命中、焦点与重放实现；`rgui-graphics-cpu`/`rgui-graphics-gpu` 的 `DisplayList` 消费。

**Interfaces:**
- Consumes: Task 4/5 写出的唯一最终 `LayoutNode.border_box`/`content_box`/`clip_rect`/`visible`/`stacking_order` 与最终 `DisplayList`。
- Produces: 回归锁定测试证明显示、命中、焦点、事件冒泡、重放、CPU/GPU 渲染全部只读最终几何；不修改生产消费层去重新解释 `scale` 或 `transform_origin`，不增加 `Affine` 绘制命令。

- [x] **Step 1: 先写跨层查询、运行时与双后端锁定测试**

创建 `rgui-lang/tests/layout_transform_scale_queries.rs`，覆盖：

```rust
use rgui_graphics_core::{Clip, Color, DrawCommand, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn visible_center(node: &LayoutNode) -> Point {
    let visible = node
        .border_box
        .intersection(node.clip_rect)
        .unwrap_or(node.border_box);
    Point::new(
        visible.x + visible.width * 0.5,
        visible.y + visible.height * 0.5,
    )
}

fn assert_public_geometry_is_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.translate.x,
            node.translate.y,
            node.scale.x,
            node.scale.y,
            node.transform_origin.x,
            node.transform_origin.y,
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
        ] {
            assert!(value.is_finite(), "non-finite geometry in {node:?}");
            assert!(
                !(value == 0.0 && value.is_sign_negative()),
                "negative zero in {node:?}"
            );
        }
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
            assert!(rect.x + rect.width >= rect.x);
            assert!(rect.y + rect.height >= rect.y);
            assert!((rect.x + rect.width).is_finite());
            assert!((rect.y + rect.height).is_finite());
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

#[test]
fn scaled_display_commands_and_hits_consume_final_geometry_and_stacking_order() {
    let sheet = style! { "
        .root { width: 240px; height: 140px; align-items: flex-start; background-color: #000000; }
        .back { width: 60px; height: 40px; flex-shrink: 0; z-index: 1; background-color: #ff0000; transform: scale(2); }
        .front { position: relative; left: -60px; top: 10px; width: 60px; height: 40px; flex-shrink: 0; z-index: 2; background-color: #0000ff; transform: scale(2); }
        .zero { width: 60px; height: 40px; flex-shrink: 0; background-color: #00ff00; transform: scale(0); }
        .mirror { position: absolute; left: 120px; top: 20px; width: 40px; height: 20px; z-index: 3; background-color: #ffff00; transform-origin: 0px 0px; transform: scale(-1); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="back" class="back" />
            <Panel id="front" class="front" />
            <Panel id="zero" class="zero" />
            <Panel id="mirror" class="mirror" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 140));
    let back = node_by_id(&tree, "back");
    let front = node_by_id(&tree, "front");
    let zero = node_by_id(&tree, "zero");
    let mirror = node_by_id(&tree, "mirror");
    let root_id = tree.root();

    assert_eq!(tree.node(back.id), Some(back));
    assert_eq!(tree.parent(back.id), Some(root_id));
    assert!(tree.children(root_id).unwrap().contains(&back.id));
    assert_eq!(back.parent, Some(root_id));
    assert_eq!(back.source_path, tree.node(back.id).unwrap().source_path);

    let list = tree.display_list();
    let back_fill = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
        _ => None,
    }).expect("scaled node must emit fill at final border box");
    assert_eq!(back_fill.rect, back.border_box);
    assert_eq!(back_fill.clip, Some(Clip::new(back.clip_rect)));
    let back_index = list.commands.iter().position(|command| matches!(command, DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0))).unwrap();
    let front_index = list.commands.iter().position(|command| matches!(command, DrawCommand::FillRect(fill) if fill.color == Color::rgb(0, 0, 255))).unwrap();
    assert!(back.stacking_order < front.stacking_order);
    assert!(back_index < front_index);
    let overlap = visible_center(front);
    assert!(back.border_box.contains(overlap));
    assert_eq!(tree.hit_test(overlap), Some(front.id));

    assert_eq!(mirror.border_box.x, 80.0);
    assert_eq!(tree.hit_test(visible_center(mirror)), Some(mirror.id));
    assert_ne!(tree.hit_test(Point::new(130.0, 30.0)), Some(mirror.id));

    assert!(!zero.visible);
    assert!(list.commands.iter().all(|command| match command {
        DrawCommand::FillRect(fill) => fill.rect != zero.border_box,
        DrawCommand::StrokeRect(stroke) => stroke.rect != zero.border_box,
        _ => true,
    }));
    assert_ne!(tree.hit_test(visible_center(zero)), Some(zero.id));
    assert_public_geometry_is_safe(&tree);
}
```

再补充以下测试函数：

- 负缩放后最终覆盖区显示与命中一致，原未缩放坐标命中不到反射后节点；零缩放节点无显示命令且不可命中。
- 空裁剪与 `RenderTarget::new(0, 0)` 下 `display_list().commands` 为空且所有 `hit_test` 返回 `None`。
- 重叠缩放兄弟按 `stacking_order` 从后到前显示、从顶到底命中；祖先 `scale(0)` 下整个后代 `visible == false` 且无绘制命令。
- 用同一视图构造无变换基线树，比较 `LayoutTree::nodes`、`node`、`parent`、`children`、`source_path`、`node.id` 在缩放前后保持同一结构关系；所有公开几何满足有限、宽高非负、无负零、端点不溢出、内容盒位于边框盒内。
- 不新增任何测试辅助 trait、扩展 `impl LayoutNode` 或假层叠方法；层叠顺序直接读取 `LayoutNode.stacking_order` 和 `DisplayList.commands` 顺序。

创建 `rgui-runtime/tests/transform_scale.rs`，完整复用现有 `support`、`Button` 事件绑定与 `InteractionRuntime` 真实接口：

```rust
mod support;

use rgui_graphics_core::{Point, Rect, RenderTarget};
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

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn visible_center(node: &LayoutNode) -> Point {
    let visible = node
        .border_box
        .intersection(node.clip_rect)
        .unwrap_or(node.border_box);
    Point::new(
        visible.x + visible.width * 0.5,
        visible.y + visible.height * 0.5,
    )
}

#[test]
fn scaled_clipped_button_hits_final_box_focuses_bubbles_and_replays() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .clip { width: 60px; height: 40px; overflow: clip; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: scale(2); }
        .button { position: relative; top: 10px; width: 20px; height: 10px; flex-shrink: 0; z-index: 3; transform: translate(50px, 0px); }
    " };
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("clip")
                .class_str("clip")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(button("button", "button", TestEvent::Target)),
        );
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let clip = node_by_id(runtime.layout(), "clip");
    let button = node_by_id(runtime.layout(), "button");
    let button_id = button.id;
    assert_rect(clip.border_box, Rect::new(-30.0, -20.0, 120.0, 80.0));
    assert_rect(button.border_box, Rect::new(70.0, 0.0, 40.0, 20.0));
    assert_rect(button.clip_rect, Rect::new(0.0, 0.0, 90.0, 60.0));
    assert!(button.visible);
    let hit = visible_center(button);
    assert_eq!(hit, Point::new(80.0, 10.0));
    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));

    let stale = Point::new(10.0, 5.0);
    assert_ne!(runtime.layout().hit_test(stale), Some(button_id));
    assert!(runtime.dispatch(press(stale.x, stale.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(stale.x, stale.y)),
        vec![TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), None);

    assert!(runtime.dispatch(press(hit.x, hit.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(hit.x, hit.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert!(runtime.dispatch(release(hit.x, hit.y)).is_empty());

    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));
    assert!(runtime.dispatch(press(hit.x, hit.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(hit.x, hit.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
}

#[test]
fn negative_and_zero_scales_use_final_hit_geometry_and_ignore_invalid_inputs() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .mirror { position: absolute; left: 120px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: scale(-1); }
        .collapsed { position: absolute; left: 20px; top: 70px; width: 30px; height: 20px; transform: scale(0); }
    " };
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(button("mirror", "mirror", TestEvent::Target))
        .extend_child(button("collapsed", "collapsed", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
    let mirror = node_by_id(runtime.layout(), "mirror");
    let mirror_id = mirror.id;
    let collapsed = node_by_id(runtime.layout(), "collapsed");
    let collapsed_id = collapsed.id;
    assert_rect(mirror.border_box, Rect::new(80.0, 20.0, 40.0, 20.0));
    assert_rect(collapsed.border_box, Rect::new(35.0, 80.0, 0.0, 0.0));
    assert!(!collapsed.visible);

    let reflected_center = visible_center(mirror);
    assert_eq!(reflected_center, Point::new(100.0, 30.0));
    assert_eq!(runtime.layout().hit_test(reflected_center), Some(mirror_id));
    assert_ne!(runtime.layout().hit_test(Point::new(140.0, 30.0)), Some(mirror_id));
    assert_ne!(runtime.layout().hit_test(Point::new(35.0, 80.0)), Some(collapsed_id));

    let before = runtime.layout().clone();
    let focused_before = runtime.focused_node();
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
        assert!(runtime
            .dispatch(InputEvent::Wheel {
                position: reflected_center,
                delta: point,
            })
            .is_empty());
    }
    assert_eq!(runtime.layout(), &before);
    assert_eq!(runtime.focused_node(), focused_before);

    assert!(runtime
        .dispatch(press(reflected_center.x, reflected_center.y))
        .is_empty());
    for point in invalid_points() {
        assert!(runtime
            .dispatch(InputEvent::PointerPress { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::PointerRelease { position: point })
            .is_empty());
    }
    assert_eq!(
        runtime.dispatch(release(reflected_center.x, reflected_center.y)),
        vec![TestEvent::Target, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(mirror_id));

    assert!(runtime.dispatch(press(140.0, 30.0)).is_empty());
    let stale_messages = runtime.dispatch(release(140.0, 30.0));
    assert!(!stale_messages.contains(&TestEvent::Target));
    assert_ne!(runtime.focused_node(), Some(collapsed_id));
    assert!(runtime.dispatch(press(35.0, 80.0)).is_empty());
    let collapsed_messages = runtime.dispatch(release(35.0, 80.0));
    assert!(!collapsed_messages.contains(&TestEvent::Other));
    assert_ne!(runtime.focused_node(), Some(collapsed_id));
}
```

创建 `apps/rgui-vertical-slice/tests/transform_scale.rs`，用真实 `compute_layout_with_scroll_offsets`、`CpuRenderer`/`GpuRenderer::render` 与 `Frame` 字段覆盖居中缩放、显式原点、负/零缩放、相对定位、滚动、粘性、固定隔离和缩放裁剪：

```rust
use std::collections::BTreeMap;

use rgui_graphics_core::{Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

const TARGET: RenderTarget = RenderTarget::new(240, 160);

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn scaled_scene_tree() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .anchor { position: relative; left: 20px; top: 10px; width: 120px; height: 90px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; background-color: #202020; transform: scale(1.25); }
        .relative { position: relative; left: 40px; top: 30px; width: 30px; height: 20px; flex-shrink: 0; background-color: #0000ff; transform-origin: 0px 0px; transform: scale(-1); }
        .child { width: 60px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .zero { width: 30px; height: 20px; flex-shrink: 0; background-color: #ffff00; transform: scale(0); }
        .scroller { width: 60px; height: 30px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #101010; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; background-color: #00ffff; }
        .sticky { position: sticky; top: 5px; width: 30px; height: 10px; flex-shrink: 0; background-color: #ff00ff; }
        .fixed_inside { position: fixed; left: 170px; top: 110px; width: 40px; height: 24px; background-color: #00ff00; }
        .fixed_root { position: fixed; left: 200px; top: 130px; width: 24px; height: 18px; background-color: #00ff00; transform: scale(0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative" class="relative" />
                <Panel id="child" class="child" />
                <Panel id="zero" class="zero" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
                <Panel id="fixed_inside" class="fixed_inside" />
            </Column>
            <Panel id="fixed_root" class="fixed_root" />
        </Column>
    };
    let base = compute_layout(&view_node, &sheet, TARGET);
    let scroller_path = node_by_id(&base, "scroller").source_path.clone();
    let offsets = BTreeMap::from([(scroller_path, ScrollOffset { x: 0.0, y: 60.0 })]);
    compute_layout_with_scroll_offsets(&view_node, &sheet, TARGET, &offsets)
}

#[test]
fn cpu_and_gpu_consume_the_same_scaled_scene_display_list() {
    let tree = scaled_scene_tree();
    assert_rect(
        node_by_id(&tree, "anchor").border_box,
        Rect::new(5.0, -1.25, 150.0, 112.5),
    );
    assert_eq!(
        node_by_id(&tree, "anchor").clip_rect,
        Rect::new(0.0, 0.0, 240.0, 160.0)
    );
    assert_rect(
        node_by_id(&tree, "relative").border_box,
        Rect::new(17.5, 11.25, 37.5, 25.0),
    );
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(5.0, 23.75, 75.0, 25.0),
    );
    assert!(!node_by_id(&tree, "zero").visible);
    assert_rect(
        node_by_id(&tree, "scroller").border_box,
        Rect::new(5.0, 73.75, 75.0, 37.5),
    );
    assert_eq!(
        node_by_id(&tree, "scroller").clip_rect,
        Rect::new(5.0, 0.0, 150.0, 111.25)
    );
    assert_rect(
        node_by_id(&tree, "tall").border_box,
        Rect::new(5.0, -1.25, 50.0, 125.0),
    );
    assert_eq!(
        node_by_id(&tree, "tall").clip_rect,
        Rect::new(5.0, 73.75, 150.0, 37.5)
    );
    assert_rect(
        node_by_id(&tree, "sticky").border_box,
        Rect::new(5.0, 98.75, 37.5, 12.5),
    );
    assert!(node_by_id(&tree, "sticky").visible);
    assert_eq!(
        node_by_id(&tree, "sticky").clip_rect,
        Rect::new(5.0, 73.75, 150.0, 37.5)
    );
    let scroller_path = node_by_id(&tree, "scroller").source_path.clone();
    assert_eq!(
        tree.applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 60.0 })
    );
    assert_rect(
        node_by_id(&tree, "fixed_inside").border_box,
        Rect::new(217.5, 136.25, 50.0, 30.0),
    );
    assert!(!node_by_id(&tree, "fixed_inside").visible);
    assert_rect(
        node_by_id(&tree, "fixed_root").border_box,
        Rect::new(206.0, 134.5, 12.0, 9.0),
    );
    assert_eq!(
        node_by_id(&tree, "fixed_root").clip_rect,
        Rect::new(0.0, 0.0, 240.0, 160.0)
    );
    assert!(node_by_id(&tree, "fixed_root").visible);

    let list = tree.display_list();
    let frame_bytes = TARGET.size.pixel_count() * 4;
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, TARGET);
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    assert_eq!(cpu.pixel(20, 30), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(20, 20), Some([0, 0, 255, 255]));
    assert_eq!(cpu.pixel(20, 104), Some([255, 0, 255, 255]));
    assert_eq!(cpu.pixel(210, 138), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(220, 140), Some([0, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU scale scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, TARGET);
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.pixel(20, 30), Some([255, 0, 0, 255]));
    assert_eq!(gpu_frame.pixel(20, 20), Some([0, 0, 255, 255]));
    assert_eq!(gpu_frame.pixel(20, 104), Some([255, 0, 255, 255]));
    assert_eq!(gpu_frame.pixel(210, 138), Some([0, 255, 0, 255]));
    assert_eq!(gpu_frame.pixel(220, 140), Some([0, 0, 0, 255]));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("scale scene max channel diff: {max_diff}");
    assert!(
        max_diff <= 3,
        "scale scene max channel diff: {max_diff}"
    );
}
```

- [x] **Step 2: 先运行锁定测试并记录真实基线**

Run: `cargo test -p rgui-lang --test layout_transform_scale_queries`

Expected: 若 Task 4/5 的最终几何完整，测试通过并锁定消费边界；若失败，只能修复最终几何或消费层对最终字段的错误读取，不得在 `display_list`/`hit_test` 中重新解释 `scale`。

Run: `cargo test -p rgui-runtime --test transform_scale`

Expected: 指针命中、焦点与重放基于最终缩放/裁剪/层叠结果；失败时修复运行时对最终树的读取，不绕过 `LayoutTree`。

Run: `cargo test -p rgui-vertical-slice --test transform_scale`

Expected: CPU 与 GPU 在既有容差内一致；若返回 `RenderError::GpuUnavailable(reason)`，必须保留明确 `SKIP` 日志与非空原因，不得虚构 GPU 通过结果。

- [x] **Step 3: 运行既有显示、命中、运行时与 GPU 回归**

Run: `cargo test -p rgui-lang --test hit_testing`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_tree`

Expected: PASS。

Run: `cargo test -p rgui-runtime --test transform_translate`

Expected: PASS。

Run: `cargo test -p rgui-graphics-gpu --test gpu_backend`

Expected: PASS，或按显式 `GpuUnavailable` 记录跳过原因。

---

## Task 7：程序化非有限/极值、负零、零视口与极端嵌套确定性

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_scale_numeric.rs`

**Interfaces:**
- Consumes: Task 1 的 `normalize_own_transform`/`resolve_transform_origin`、Task 3 的 `AxisAffine`/`TransformChain`、Task 4/5 的最终视觉与裁剪。
- Produces: `Scale` 非有限分量归 `1.0`、有限极值钳制到 `MAX_TRANSFORM_SCALE`；`transform_origin` 非有限分量归 `0.0`、有限极值钳制到 `±MAX_LAYOUT_EXTENT`；所有公开缩放/原点/坐标/尺寸/裁剪有限、负零归零、宽高非负；极端嵌套无 panic 且重复布局逐项一致。

- [x] **Step 1: 先写数值安全与确定性失败测试**

创建 `rgui-lang/tests/layout_transform_scale_numeric.rs`：

```rust
use rgui_graphics_core::{Color, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, LayoutNode, LayoutTree, Length, Point, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Tag, Transform, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_public_geometry_is_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.translate.x,
            node.translate.y,
            node.scale.x,
            node.scale.y,
            node.transform_origin.x,
            node.transform_origin.y,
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
        ] {
            assert!(value.is_finite(), "non-finite public geometry in {node:?}");
            if value == 0.0 {
                assert_eq!(
                    value.to_bits(),
                    0.0_f32.to_bits(),
                    "negative zero in {node:?}"
                );
            }
        }
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
            assert!(rect.x + rect.width >= rect.x);
            assert!(rect.y + rect.height >= rect.y);
            assert!((rect.x + rect.width).is_finite());
            assert!((rect.y + rect.height).is_finite());
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

fn assert_repeatable_queries(
    view_node: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probe_points: &[Point],
) -> LayoutTree {
    let first = compute_layout(view_node, sheet, target);
    let second = compute_layout(view_node, sheet, target);
    assert_eq!(first.target(), second.target());
    assert_eq!(first.root(), second.root());
    assert_eq!(first.nodes().len(), second.nodes().len());
    for (left, right) in first.nodes().iter().zip(second.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.translate, right.translate);
        assert_eq!(left.scale, right.scale);
        assert_eq!(left.transform_origin, right.transform_origin);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.content_box, right.content_box);
        assert_eq!(left.clip_rect, right.clip_rect);
        assert_eq!(left.visible, right.visible);
        assert_eq!(left.stacking_order, right.stacking_order);
    }
    let first_display = first.display_list();
    let second_display = second.display_list();
    assert_eq!(first_display.target, second_display.target);
    assert_eq!(first_display.clear, second_display.clear);
    assert_eq!(first_display.commands.len(), second_display.commands.len());
    for (left, right) in first_display.commands.iter().zip(&second_display.commands) {
        assert_eq!(left, right);
    }
    for point in probe_points {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

#[test]
fn non_finite_and_extreme_scale_and_origin_are_normalized_and_repeatable() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "target",
            Style {
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Scale { x: f32::NAN, y: f32::INFINITY }),
                transform_origin: Some(Point::new(f32::NEG_INFINITY, f32::MAX)),
                ..Style::default()
            },
        ),
    ]);
    let view_node = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str("target"));
    let first = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(120, 80),
        &[
            Point::new(0.0, 0.0),
            Point::new(60.0, 40.0),
            Point::new(120.0, 80.0),
            Point::new(f32::NAN, 0.0),
        ],
    );
    assert_public_geometry_is_safe(&first);
    let target = node_by_id(&first, "target");
    assert_eq!(target.scale, Point::new(1.0, 1.0));
    assert_eq!(target.transform_origin.x, 0.0);
    assert_eq!(target.transform_origin.y, f32::MAX / 4.0);
}

#[test]
fn negative_zero_and_extreme_components_match_exact_bits_and_bounds() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme-scale",
            Style {
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Scale { x: f32::MAX, y: -f32::MAX }),
                transform_origin: Some(Point::new(f32::MAX, -f32::MAX)),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme-translate",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Translate {
                    x: f32::MAX,
                    y: f32::NEG_INFINITY,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "negative-zero-scale",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Scale { x: -0.0, y: -0.0 }),
                transform_origin: Some(Point::new(-0.0, -0.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "negative-zero-translate",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Translate { x: -0.0, y: -0.0 }),
                ..Style::default()
            },
        ),
    ]);
    let view_node = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("extreme-scale")
                .class_str("extreme-scale"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("extreme-translate")
                .class_str("extreme-translate"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("negative-zero-scale")
                .class_str("negative-zero-scale"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("negative-zero-translate")
                .class_str("negative-zero-translate"),
        );
    let tree = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(120, 80),
        &[Point::new(0.0, 0.0), Point::new(60.0, 40.0)],
    );
    assert_public_geometry_is_safe(&tree);

    let extreme_scale = node_by_id(&tree, "extreme-scale");
    assert_eq!(extreme_scale.scale, Point::new(1_000_000.0, -1_000_000.0));
    assert_eq!(
        extreme_scale.transform_origin,
        Point::new(f32::MAX / 4.0, -(f32::MAX / 4.0))
    );

    let extreme_translate = node_by_id(&tree, "extreme-translate");
    assert_eq!(
        extreme_translate.translate,
        Point::new(f32::MAX / 4.0, 0.0)
    );

    let negative_zero_scale = node_by_id(&tree, "negative-zero-scale");
    for value in [
        negative_zero_scale.scale.x,
        negative_zero_scale.scale.y,
        negative_zero_scale.transform_origin.x,
        negative_zero_scale.transform_origin.y,
    ] {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }

    let negative_zero_translate = node_by_id(&tree, "negative-zero-translate");
    for value in [
        negative_zero_translate.translate.x,
        negative_zero_translate.translate.y,
    ] {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

#[test]
fn zero_viewport_preserves_explicit_sizes_but_clips_all_geometry_repeatably() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(160.0)),
                height: Some(Length::Px(100.0)),
                background_color: Some(Color::rgb(10, 20, 30)),
                ..Style::default()
            },
        ),
        class_rule(
            "target",
            Style {
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Scale { x: 2.0, y: 0.5 }),
                transform_origin: Some(Point::new(10.0, 10.0)),
                background_color: Some(Color::rgb(200, 30, 40)),
                ..Style::default()
            },
        ),
    ]);
    let view_node = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str("target"));
    let tree = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(0, 0),
        &[
            Point::new(0.0, 0.0),
            Point::new(1.0, 1.0),
            Point::new(f32::INFINITY, 0.0),
        ],
    );
    assert_public_geometry_is_safe(&tree);
    assert_eq!(tree.target(), RenderTarget::new(0, 0));
    assert!(tree.nodes().iter().all(|node| !node.visible));
    let root = tree.node(tree.root()).expect("root node");
    assert_eq!(root.border_box.width, 160.0);
    assert_eq!(root.border_box.height, 100.0);
    let target = node_by_id(&tree, "target");
    assert_eq!(target.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(target.border_box.width > 0.0);
    assert!(target.border_box.height > 0.0);
}

#[test]
fn sixteen_level_mixed_scale_translate_origin_chain_is_deterministic() {
    let static_scale_sheet = style! { "
        .scale2 { transform: scale(2); }
        .scaleneg2 { transform: scale(-2); }
        .scale0 { transform: scale(0); }
        .scalehalf { transform: scale(0.5); }
    " };
    let static_classes = ["scale2", "scaleneg2", "scale0", "scalehalf"];
    let mut rules = static_scale_sheet.rules().to_vec();
    const LEVEL_COUNT: usize = 16;
    for depth in 0..LEVEL_COUNT {
        let width = 160.0 - depth as f32 * 6.0;
        let height = 100.0 - depth as f32 * 4.0;
        let transform = match depth {
            5 => Some(Transform::Translate {
                x: f32::MAX,
                y: f32::NEG_INFINITY,
            }),
            10 => Some(Transform::Scale {
                x: f32::MAX,
                y: -f32::MAX,
            }),
            14 => Some(Transform::Scale {
                x: f32::NAN,
                y: f32::INFINITY,
            }),
            _ => None,
        };
        let transform_origin = match depth % 4 {
            0 => Some(Point::new(f32::MAX, -f32::MAX)),
            1 => Some(Point::new(f32::NEG_INFINITY, -0.0)),
            2 => Some(Point::new(f32::INFINITY, f32::MAX)),
            _ => Some(Point::new(-0.0, -0.0)),
        };
        rules.push(class_rule(
            &format!("level{depth}"),
            Style {
                width: Some(Length::Px(width.max(8.0))),
                height: Some(Length::Px(height.max(8.0))),
                transform,
                transform_origin,
                background_color: Some(Color::rgba(40 + depth as u8 * 10, 80, 120, 255)),
                ..Style::default()
            },
        ));
    }
    let sheet = StyleSheet::new(rules);
    let mut nested = ViewNode::new(Tag::Panel)
        .id("level15")
        .class_str("level15 scalehalf");
    for depth in (0..15).rev() {
        nested = ViewNode::new(Tag::Row)
            .id(format!("level{depth}"))
            .class_str(&format!(
                "level{depth} {}",
                static_classes[depth % static_classes.len()]
            ))
            .extend_child(nested);
    }
    let tree = assert_repeatable_queries(
        &nested,
        &sheet,
        RenderTarget::new(240, 160),
        &[
            Point::new(0.0, 0.0),
            Point::new(120.0, 80.0),
            Point::new(239.0, 159.0),
            Point::new(f32::INFINITY, 0.0),
            Point::new(0.0, f32::NAN),
        ],
    );
    assert_public_geometry_is_safe(&tree);
    assert_eq!(tree.nodes().len(), LEVEL_COUNT);
    assert_eq!(
        node_by_id(&tree, "level5").translate,
        Point::new(f32::MAX / 4.0, 0.0)
    );
    assert_eq!(
        node_by_id(&tree, "level10").scale,
        Point::new(1_000_000.0, -1_000_000.0)
    );
}
```

说明：

- `style!` 夹具只包含合法静态 `scale(2)`、`scale(-2)`、`scale(0)` 与 `scale(0.5)`；不得在宏夹具中写入科学计数法、`NaN` 或 `Infinity`。极端 `Transform::Translate`、`Transform::Scale` 与 `Point` 全部通过程序化 `Style`/`StyleSheet` 构造。
- 零视口场景保留根节点与子节点的显式尺寸，不错误假设显式尺寸会自动归零；视口裁剪区必须为空、节点不可见，且重复布局逐项一致。
- 十六层嵌套场景依次混用正/负/零/小数缩放、非有限与极端 `Translate`/`Scale`/`transform_origin`，连续执行两次 `compute_layout`、`display_list` 与 `hit_test`，逐项核对节点、几何、裁剪、可见性、层叠顺序、显示命令和命中结果。
- 裁剪边界也满足有限、非负、无负零；祖先极端缩放时子节点完整几何仍有界且 `clip_rect` 可安全转换。

- [x] **Step 2: 运行数值测试确认极端值/链溢出失败**

Run: `cargo test -p rgui-lang --test layout_transform_scale_numeric`

Expected: FAIL，Task 3 的最小归一化尚未覆盖有限极值/负零链组合，或在十六层嵌套与零视口下出现非预期值。

- [x] **Step 3: 完成统一安全归一化**

不要在 Task 7 重复定义公开值归一化函数或 `normalize_scale_component`。在 `rgui-lang/src/layout.rs` 中明确复用并补齐既有/前序辅助函数：

- `normalize_signed`：`Translate` 与 `transform_origin` 的非有限分量归 `0.0`，有限极值钳制到 `±MAX_LAYOUT_EXTENT`，`-0.0` 归 `+0.0`。
- `normalize_length`：尺寸/长度非有限或负数归 `0.0`，上限 `MAX_LAYOUT_EXTENT`，`-0.0` 归 `+0.0`。
- Task 1 定义的 `MAX_TRANSFORM_SCALE = 1_000_000.0` 与 `normalize_scale_component`：`Scale` 非有限分量归 `1.0`，有限极值钳制到 `±MAX_TRANSFORM_SCALE`，`-0.0` 归 `+0.0`。
- `normalize_origin_component`、`normalize_own_transform` 与 `resolve_transform_origin` 直接复用上述函数；`clamped_coordinate`、`clamped_extent`、`transform_axis_extent`、`ClipInterval::from_transformed_local_axis`、`ClipInterval::to_rect` 和 `normalize_clip_rect` 在最终写出公开值前统一做有限/极值钳制，再保证 `-0.0` 归 `+0.0`。
- `AxisAffine::new`/`after` 继续做链级有界化；禁止任何 `unwrap`、除零或对非有限值直接转换。确保 `border_box`、`content_box`、`clip_rect` 的端点不得因 `x + width` 溢出而破坏 `Rect` 不变量。

所有公开 `-0.0` 输出均须以 `to_bits()` 断言等于 `0.0_f32.to_bits()`；上述测试中的精确位模式断言用于锁定该契约。

- [x] **Step 4: 复跑数值安全、既有数值与完整缩放测试**

Run: `cargo test -p rgui-lang --test layout_transform_scale_numeric`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_transform_numeric`

Expected: PASS，既有 translate 数值规则不回归。

Run: `cargo test -p rgui-lang --test layout_transform_scale`

Expected: PASS。

Run: `cargo test -p rgui-lang --test layout_transform_scale_clipping`

Expected: PASS。

Run: `cargo test -p rgui-runtime --test transform_scale`

Expected: PASS，无效指针/重放输入不改变布局、焦点或事件结果。

---

## Task 8：文档、ECC 审查、完整验证与交付门禁

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`（第 6.1/6.4 节与成熟度/版本表）
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-transform-scale-origin-foundation/tasks.md`（仅按真实验证结果勾选）

**Interfaces:**
- Consumes: Task 1 至 Task 7 的真实代码、测试、运行结果与既有 1.14 文档结构。
- Produces: 版本 `1.15` 一致的实现文档、任务状态、ECC 审查记录与真实验证证据；交付门禁前不做规格同步或归档。

- [x] **Step 1: 更新全部实现文档至版本 `1.15`**

逐份更新并保持一致：

- `docs/language-subset.md`：记录 `Transform::{Translate, Scale}`、`Style.transform_origin`、`scale(s)`/`scale(sx, sy)` 与 `transform-origin: <x> <y>` 语法、严格数值限制、属性语境诊断、重复声明取最后和 `-0.0` 归一化；移除将 `scale`/`transform-origin` 笼统列为完全未实现的旧表述，保留 `rotate`、`skew`、多函数列表、百分比/`calc`、三维等非目标。
- `docs/layout-geometry.md`：记录缺省中心原点、显式本地原点、`P_i` 与 `M_i` 顺序、平移不读原点、缩放不写回正常流/滚动/粘性/包含块、轴对齐归一化、负缩放/零缩放、裁剪边距先本地扩展再缩放、固定隔离条件、数值上限与公开字段不变量。
- `docs/architecture.md`：记录 `build_node` 未缩放求解、最终视觉唯一轴对齐链、`display_list`/`hit_test`/运行时只消费最终树、无通用 `Affine` 命令、双后端同 `DisplayList`。
- `docs/framework-blueprint.md`：更新第 6.1/6.4 节与成熟度/版本表至 `1.15`，明确 `scale`/`transform-origin` 已交付范围和未交付的任意仿射/非轴对齐能力。
- `docs/verification.md`：记录本轮实际执行的宏、样式、布局、裁剪、定位、滚动、粘性、层叠、查询、交互、数值、CPU/GPU 命令与真实结果；GPU 返回 `RenderError::GpuUnavailable` 时写明确跳过原因，不写成通过。

- [x] **Step 2: 加载 ECC 安全审查并完成代码审查**

加载 ECC `security-review`，审查 `git diff` 与全部受影响代码，重点核对：无 `unsafe`、无新增依赖/反向依赖边、无运行期 CSS 解析、无通用 `Affine` 命令、无除以零/`unwrap` 引入、无 NaN/Inf 泄漏、固定隔离条件不被绕过、包含块与滚动/粘性输入保持未缩放、裁剪边距严格本地先扩展、公开宽高非负且负零归零。发现问题时用对应失败测试复现并修复，再重跑该任务及受影响回归测试。

- [x] **Step 3: 执行完整质量门禁**

依次执行并记录真实输出：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test -p rgui-lang --test style_scale_origin
cargo test -p rgui-lang --test style_transform_scale_macro
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-lang --test layout_transform_scale
cargo test -p rgui-lang --test layout_transform_scale_containment
cargo test -p rgui-lang --test layout_transform_scale_clipping
cargo test -p rgui-lang --test layout_transform_scale_queries
cargo test -p rgui-lang --test layout_transform_scale_numeric
cargo test -p rgui-runtime --test transform_scale
cargo test -p rgui-vertical-slice --test transform_scale
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-transform-scale-origin-foundation --strict --no-interactive
git diff --check
```

任何门禁失败都先修复并复跑对应最小测试，再重跑完整命令；不得把未执行的命令记为通过，不得忽略 `GpuUnavailable` 的明确跳过语义。

- [x] **Step 4: 更新任务状态、证据与交付审批**

只按真实完成的验证更新 `openspec/changes/layout-transform-scale-origin-foundation/tasks.md` 勾选和 `docs/verification.md` 结果；执行规格与文档一致性复核，确认 15 份 delta specs 的所有场景均有对应测试或实际验证证据。通过 Delivery Conductor 记录真实计划/测试/验证证据并请求 `delivery_approved`，由用户本人发送精确批准 token；在用户批准前不得同步或归档 OpenSpec、不得提交、不得推送。

- [x] **Step 5: 获得交付批准后的收尾**

确认 `delivery_approved` 已由可信审批流程记录后，再按 OpenSpec 流程同步规格并归档 `layout-transform-scale-origin-foundation`；归档后复核工作树与门禁状态。未经用户明确要求，不执行 git commit、git push 或新建分支。
