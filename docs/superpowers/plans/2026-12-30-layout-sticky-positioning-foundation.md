# 粘性定位与最终视觉位移基础实现计划

> **执行状态：实现已完成、审查与验证完成，等待最终交付审批。**

> **For agentic workers:** 按本计划逐任务执行 TDD：先写失败测试，再实现最小改动，复跑并记录真实结果。未经 `plan_approved` 不得修改实现文件；获批后也不得自行同步规格、归档、提交、创建分支、推送或部署。

**Goal / 目标：** 在现有 `Position::{Static, Relative, Absolute, Fixed}`、五字段定位样式级联、正常流 flex、绝对/固定包含块、最终视觉几何、隐藏裁剪、显示列表、命中测试与静态 `z-index` 基础上，交付静态粘性定位基础：公开 `Position::Sticky`、编译期 `style!` 的 `position: sticky` 语法、完整正常流参与、基于目标视口与父正常流 `content_box` 的确定性逐轴位移、最终视觉累计与固定子树隔离、未移位粘性祖先包含块、裁剪/可见性/层叠/显示/命中一致性、数值安全以及 CPU/GPU 双后端一致。缺省、既有定位与 `320 x 200` 垂直切片基线保持兼容。

**Architecture / 架构：** `rgui-lang/src/style.rs` 扩展公开 `Position` 枚举；`rgui-macros/src/css.rs` 在编译期白名单解析小写 `sticky` 并展开为 `rgui_lang::Position::Sticky`。`rgui-lang/src/layout.rs` 让粘性节点与 `Static` 等价参与正常流、flex 分配与固有尺寸计算，并把粘性节点纳入最近定位祖先集合。最终视觉阶段在修改任何几何之前，先基于未移位的正常流 `border_box` 与父正常流 `content_box` 预计算所有节点的本地粘性位移；随后把相对偏移与粘性位移分别累计到最终 `border_box`，遇到 `Fixed` 时清空其上方累计并重置裁剪基准。最终 `content_box`、`clip_rect` 与 `visible` 均从最终 `border_box` 和有效裁剪生成；`apply_stacking_order`、`LayoutTree::display_list` 与 `LayoutTree::hit_test` 保持消费同一份最终视觉真值。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；沿用 `trybuild`、集成测试与 CPU/GPU 离屏渲染验证。不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-sticky-positioning-foundation/proposal.md`
- `openspec/changes/layout-sticky-positioning-foundation/design.md`
- `openspec/changes/layout-sticky-positioning-foundation/tasks.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-sticky-positioning/spec.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-absolute-positioning/spec.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-fixed-positioning/spec.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-overflow-clipping/spec.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-stacking-contexts/spec.md`
- `openspec/changes/layout-sticky-positioning-foundation/specs/layout-tree-foundation/spec.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节、成熟度表与版本表

## Global Constraints

- 仅实施已批准的 `layout-sticky-positioning-foundation` 范围。`plan_approved` 通过前只允许写入 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、宏、测试、`Cargo.toml` 或实现文档。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`。发现规格与实现冲突时必须停止并重新走规格审批，不能用代码静默覆盖规格。
- 不模拟用户批准，不手写审批证据，不执行 `openspec-sync-specs`、归档、提交、创建分支、推送或部署；到达人工门禁立即停止。
- `Position` 保持 `Debug + Clone + Copy + PartialEq + Eq` 并由根模块重导出；`Style` 保持 `position` 与 `top`/`right`/`bottom`/`left` 五字段、缺省 `None`、`Default + Clone + PartialEq` 与逐字段 `other.field.or(self.field)` 级联；`Inset`、`Length` 非负契约与其他样式字段不变。
- `style!` 大小写敏感地接受 `static|relative|absolute|fixed|sticky`；仅精确 `sticky` 展开为 `rgui_lang::Position::Sticky`，同规则重复声明取最后一次。`STICKY`、`Sticky`、`sticky extra`、`stickyx`、`STICKY-CUSTOM`、空值与未知关键字继续编译失败并包含 `position` 语境；不引入运行期解析。
- 粘性节点完整参与正常流构建、flex 行/列分组、主轴游标、`order`、`grow`/`shrink`、交叉轴拉伸、`gap`、父尺寸与固有尺寸；不脱离正常流，不改变兄弟位置、父尺寸、节点 ID、直接父子关系、`children` 顺序、`source_path`、源先序或重复布局确定性。
- 粘性位移只在最终视觉阶段求解，不写回正常流 `border_box`/`content_box`、兄弟位置、父尺寸、固有尺寸或绝对包含块。粘性节点的公开 `relative_offset` 恒为 `(0, 0)`，不得重复计入。
- 以下逐轴求解规则为已批准规格，实现必须原样遵循：
  - `V_start..V_end`：目标视口该轴区间，先归一化为有限、非负尺寸。
  - `P_start..P_end`：父节点正常流 `content_box` 该轴区间；根节点或无父节点时使用 `V_start..V_end`。
  - `N_start..N_end`：粘性节点未移位正常流 `border_box` 该轴区间；`N_size = N_end - N_start`。
  - 活动 inset：横轴优先 `left`，否则 `right`；纵轴优先 `top`，否则 `bottom`。`Inset::Auto` 与缺省均视为未指定；`Px`/`Percent` 表示已指定。同轴 start 优先于 end。
  - 百分比 inset 参照目标视口对应轴尺寸；零视口贡献为零。非有限 `Px`/`Percent` 归一化为数值零，但保留“已指定”语义。
  - 无活动 inset 时该轴位移为零。
  - start 侧（`left`/`top`）合法视觉起点区间：`[max(P_start, V_start + inset), P_end - N_size]`。
  - end 侧（`right`/`bottom`）合法视觉起点区间：`[P_start, min(P_end - N_size, V_end - inset - N_size)]`。
  - 若 `lower > upper`：位移为零。
  - 否则执行 `clamped_start = N_start.clamp(lower, upper)`，`displacement = clamped_start - N_start`。
- 位移只能在最终视觉阶段计算，不得写回正常流几何或作为下一次布局输入。求解必须在修改任何视觉几何之前完成：实现采用“预计算全部节点本地粘性位移”方案；不得读取已被改写或累计平移后的父节点几何作为粘性求解输入。
- 先计算最终 `border_box`，再据此派生 `content_box`、`clip_rect` 与 `visible`。`Position::Relative` 只贡献自身 `relative_offset`；`Position::Sticky` 贡献本地粘性位移；正常流后代累计祖先相对偏移与粘性位移；`Position::Fixed` 及其固定子树不累计固定节点之上的祖先相对偏移或粘性位移，但固定子树内部正常流、相对、绝对与粘性后代继续累计内部视觉位移。
- 粘性节点是其后代绝对定位的最近定位祖先，包含块使用粘性节点未移位的正常流 `content_box`，最终视觉阶段再继承适用祖先粘性位移。`Position::Sticky` 不自动创建层叠上下文，不重置裁剪基准，不改变显式整数 `z-index` 规则；带 `Overflow::Hidden` 的粘性容器使用最终视觉 `border_box` 裁剪后代。
- 视口、父内容盒、区间、钳制、累计、padding 内缩与裁剪交集统一使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`；最终几何、偏移、坐标与边界必须有限，宽高非负，`content_box` 不越出 `border_box`。
- 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后执行 ECC 代码审查与 `security-review` 并解决全部发现。不得把本能力描述为滚动或完整 CSS sticky。

## Task 1：公开类型、样式模型与宏语法

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_model.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Create: `rgui-lang/tests/ui/pass/style_position_sticky.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_position_sticky.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_position_sticky.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_case.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_case.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_title_case.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_title_case.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_extra_token.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_extra_token.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_stickyx.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_stickyx.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_unknown.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_unknown.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_empty.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_empty.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_custom.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_sticky_custom.stderr`

**Interfaces:**

- Consumes: 现有 `rgui_lang::Position`、`Inset`、`Style::apply_over`、根模块重导出与 `rgui-macros` 编译期定位解析。
- Produces: `Position::Sticky`；根模块可导入的五变体 `Position`；`style!` 对精确小写 `sticky` 的 `Some(rgui_lang::Position::Sticky)` 展开；合法通过夹具与覆盖错误大小写、额外 token、前缀变体、未知关键字的编译失败夹具。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/style_model.rs` 增加公开构造、复制/比较、全五变体穷举匹配、根模块导入与逐字段级联断言：

```rust
use rgui_lang::{Inset, Length, Position, Style};

#[test]
fn position_sticky_is_public_copyable_and_matchable() {
    let variants = [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Fixed,
        Position::Sticky,
    ];
    for (index, value) in variants.iter().copied().enumerate() {
        let copied = value;
        assert_eq!(value, copied);
        assert_eq!(variants[index], value);
        let matched = match value {
            Position::Static => "static",
            Position::Relative => "relative",
            Position::Absolute => "absolute",
            Position::Fixed => "fixed",
            Position::Sticky => "sticky",
        };
        assert!(!matched.is_empty());
    }
    assert_eq!(Inset::Auto, Inset::Auto);
    assert_eq!(Inset::Px(-4.5), Inset::Px(-4.5));
    assert_eq!(Inset::Percent(25.0), Inset::Percent(25.0));
    assert_eq!(Style::default().position, None);
    assert_eq!(Style::default().top, None);
    assert_eq!(Style::default().right, None);
    assert_eq!(Style::default().bottom, None);
    assert_eq!(Style::default().left, None);
    assert_eq!(Length::Px(-1.0), Length::Px(-1.0));
}

#[test]
fn sticky_overrides_position_without_disturbing_other_insets() {
    let base = Style {
        position: Some(Position::Relative),
        top: Some(Inset::Px(1.0)),
        right: Some(Inset::Percent(25.0)),
        bottom: Some(Inset::Px(3.0)),
        left: Some(Inset::Auto),
        ..Style::default()
    };
    let over = Style {
        position: Some(Position::Sticky),
        top: None,
        right: Some(Inset::Px(7.0)),
        bottom: None,
        left: Some(Inset::Px(9.0)),
        ..Style::default()
    };
    let merged = base.apply_over(&over);
    assert_eq!(merged.position, Some(Position::Sticky));
    assert_eq!(merged.top, Some(Inset::Px(1.0)));
    assert_eq!(merged.right, Some(Inset::Px(7.0)));
    assert_eq!(merged.bottom, Some(Inset::Px(3.0)));
    assert_eq!(merged.left, Some(Inset::Px(9.0)));
}
```

- [x] 在 `rgui-lang/tests/style_macro.rs` 增加 `sticky` 展开、重复声明取最后一次、四边 inset 保持、错误拼写编译失败断言：

```rust
use rgui_lang::{style, Inset, Position};

#[test]
fn style_macro_expands_sticky_and_last_position_wins() {
    let sheet = style! { "
        .sticky {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: sticky;
        }
        .final_fixed {
            position: relative;
            position: sticky;
            position: fixed;
        }
    " };
    let sticky = &sheet.rules()[0].style;
    assert_eq!(sticky.position, Some(Position::Sticky));
    assert_eq!(sticky.top, Some(Inset::Px(8.0)));
    assert_eq!(sticky.right, Some(Inset::Auto));
    assert_eq!(sticky.bottom, Some(Inset::Percent(-25.0)));
    assert_eq!(sticky.left, Some(Inset::Px(10.0)));
    assert_eq!(sheet.rules()[1].style.position, Some(Position::Fixed));
}
```

- [x] 新建合法通过夹具 `rgui-lang/tests/ui/pass/style_position_sticky.rs`，并在 `style_valid.rs` 增加一条 `position: sticky` 声明：

```rust
fn main() {
    let _ = rgui_lang::style! { "
        .sticky {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: sticky;
        }
    " };
}
```

- [x] 删除原先把合法 `sticky` 视为错误的 `style_invalid_position_sticky.rs` 与 `.stderr`。新增以下失败夹具，并由真实编译输出得到对应 `.stderr`，人工核对包含 `position` 语境与非法值后写入；不得盲目使用 `TRYBUILD=overwrite` 覆盖现有诊断：

```rust
// style_invalid_position_sticky_case.rs
fn main() { let _ = rgui_lang::style! { ".x { position: STICKY; }" }; }

// style_invalid_position_sticky_title_case.rs
fn main() { let _ = rgui_lang::style! { ".x { position: Sticky; }" }; }

// style_invalid_position_sticky_extra_token.rs
fn main() { let _ = rgui_lang::style! { ".x { position: sticky extra; }" }; }

// style_invalid_position_stickyx.rs
fn main() { let _ = rgui_lang::style! { ".x { position: stickyx; }" }; }

// style_invalid_position_unknown.rs
fn main() { let _ = rgui_lang::style! { ".x { position: initial; }" }; }

// style_invalid_position_empty.rs
fn main() { let _ = rgui_lang::style! { ".x { position: ; }" }; }

// style_invalid_position_sticky_custom.rs
fn main() { let _ = rgui_lang::style! { ".x { position: STICKY-CUSTOM; }" }; }
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**预期：** `style_model` 与 `style_macro` 因缺少 `Position::Sticky` 无法编译；合法 UI 夹具被旧解析器拒绝；错误大小写、额外 token、`stickyx`、`STICKY-CUSTOM`、空值与未知关键字的新增失败夹具尚无可核对的 `.stderr`，`compile_fail` 报告不匹配。

### Step 3：最小实现

- [x] 在 `rgui-lang/src/style.rs` 为 `Position` 增加 `Sticky`，保持 `Debug + Clone + Copy + PartialEq + Eq`、全部 `Style` 字段与 `apply_over` 不变。
- [x] 搜索工作区中所有穷举 `Position` 的匹配并加入 `Sticky`。Task 1 中先在布局语义上把 `Sticky` 暂按 `Static` 分支处理，保证基础代码可编译；真实粘性语义由 Task 2 与 Task 3 的测试驱动实现。
- [x] 在 `rgui-macros/src/css.rs` 为 `PositionSpec` 增加 `Sticky`；`parse_position` 仅在精确匹配 `"sticky"` 时返回该变体；展开为 `rgui_lang::Position::Sticky`。保留现有声明错误路径，不保存源字符串。
- [x] 更新 `style_model.rs`、`style_macro.rs`、UI 目录与既有宏单元测试；确认 `rgui-lang/tests/ui/fail/` 中不再存在把合法 `position: sticky` 判为错误的夹具。
- [x] 编译失败夹具并以真实输出人工核对、用 `apply_patch` 写入对应 `.stderr`；诊断必须包含 `position` 语境且准确指向对应非法值。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo fmt --all -- --check
```

**检查点：** `Position::Sticky` 可从根模块构造、复制、比较与穷举匹配；显式 `Sticky` 覆盖旧值且 `None` 保留字段；`position: sticky` 编译期展开成功并取最后声明；空值、错误大小写、额外 token、`stickyx`、`STICKY-CUSTOM` 与未知关键字全部失败且诊断包含 `position` 语境。

## Task 2：正常流参与与确定性粘性位移求解

**Files:**

- Modify: `rgui-lang/src/layout.rs`（`NormalizedStyle::relative_offset`、`LayoutBuilder::build_node`、`intrinsic_size`、`compute_layout` 根路径、`descendant_absolute_containing_block`、`NodeVisualMeta` 与粘性求解辅助函数）
- Create: `rgui-lang/tests/layout_sticky_positioning.rs`

**Interfaces:**

- Consumes: Task 1 的 `Position::Sticky`；现有 `NormalizedStyle`、`normalize_inset`、`inset_is_specified`、`resolve_inset_distance`、`normalize_length`、`clamped_extent`、`clamped_coordinate`、`MAX_LAYOUT_EXTENT`、`LayoutBuilder::build_node` 与 `intrinsic_size`。
- Produces: 粘性节点与 `Static` 等价的正常流布局、`relative_offset == (0, 0)`、未移位粘性祖先作为绝对包含块、`NodeVisualMeta` 保留归一化 insets 供最终视觉阶段求解，以及只读未移位几何的纯函数求解层：

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct VisualDisplacement {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StickySide {
    Start,
    End,
}

fn sticky_active_inset(
    start: Option<Inset>,
    end: Option<Inset>,
    viewport_extent: f64,
) -> Option<(StickySide, f64)>

fn solve_sticky_axis(
    viewport_start: f64,
    viewport_size: f64,
    parent_start: f64,
    parent_size: f64,
    normal_start: f64,
    normal_size: f64,
    active_inset: Option<(StickySide, f64)>,
) -> f64

fn precompute_sticky_displacements(
    tree: &LayoutTree,
    visual_meta: &[NodeVisualMeta],
    viewport: Rect,
) -> Vec<VisualDisplacement>
```

- Consumes 未移位正常流 `LayoutTree::nodes` 中的 `border_box` 与 `content_box`；输出与节点索引一一对应的本地粘性位移。`precompute_sticky_displacements` 不得修改 `tree`，且必须在 `apply_visual_geometry` 修改任何字段之前调用。
- `NodeVisualMeta` 增加求解所需的归一化 `position` 与 `top`/`right`/`bottom`/`left`（或等价私有结构），不改变公开 `LayoutNode` 字段。

### Step 1：先写失败测试

- [x] 新建 `rgui-lang/tests/layout_sticky_positioning.rs`，先加入共享辅助函数与正常流、逐轴求解测试：

```rust
use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Inset, LayoutNode, LayoutTree, Length, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, ViewNode,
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
        .unwrap()
}

fn assert_point(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3 && (actual.y - expected.y).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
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

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.relative_offset.x,
            node.relative_offset.y,
            node.border_box.x,
            node.border_box.y,
            node.border_box.width,
            node.border_box.height,
            node.border_box.right(),
            node.border_box.bottom(),
            node.content_box.x,
            node.content_box.y,
            node.content_box.width,
            node.content_box.height,
            node.content_box.right(),
            node.content_box.bottom(),
            node.clip_rect.x,
            node.clip_rect.y,
            node.clip_rect.width,
            node.clip_rect.height,
            node.clip_rect.right(),
            node.clip_rect.bottom(),
        ] {
            assert!(value.is_finite(), "non-finite geometry value {value:?}");
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
        assert!(node.content_box.x >= node.border_box.x - 1e-3);
        assert!(node.content_box.y >= node.border_box.y - 1e-3);
        assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
        assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
    }
}

#[test]
fn sticky_matches_static_normal_flow_for_flex_sizing_order_and_gap() {
    let sheet = style! { "
        .root { width: 220px; height: 90px; gap: 10px; align-items: flex-start; }
        .first { order: 2; width: 30px; height: 20px; flex-grow: 1; flex-shrink: 1; }
        .middle { order: 1; width: 40px; height: 20px; flex-grow: 0; flex-shrink: 0; }
        .last { order: 0; width: 50px; height: 20px; flex-grow: 2; flex-shrink: 2; }
        .sticky { position: sticky; left: 12px; top: 8px; }
    " };
    let static_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle" />
            <Panel id="last" class="last" />
        </Row>
    };
    let sticky_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle sticky" />
            <Panel id="last" class="last" />
        </Row>
    };
    let baseline = compute_layout(&static_view, &sheet, RenderTarget::new(220, 90));
    let actual = compute_layout(&sticky_view, &sheet, RenderTarget::new(220, 90));
    let base_middle = node_by_id(&baseline, "middle");
    let sticky_middle = node_by_id(&actual, "middle");
    assert_eq!(sticky_middle.position, Position::Sticky);
    assert_point(sticky_middle.relative_offset, Point::new(0.0, 0.0));
    let baseline_geometry = base_middle.border_box;
    let expected_shift = Point::new(0.0, 8.0);
    assert_rect(
        sticky_middle.border_box,
        Rect::new(
            baseline_geometry.x + expected_shift.x,
            baseline_geometry.y + expected_shift.y,
            baseline_geometry.width,
            baseline_geometry.height,
        ),
    );
    for id in ["first", "last"] {
        assert_rect(node_by_id(&actual, id).border_box, node_by_id(&baseline, id).border_box);
    }
    assert_eq!(actual.nodes().len(), baseline.nodes().len());
    assert_eq!(node_by_id(&actual, "first").source_id.as_deref(), Some("first"));
    assert_eq!(node_by_id(&actual, "middle").parent, base_middle.parent);
    assert_geometry_safe(&actual);
}

#[test]
fn sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .parent { width: 200px; height: 120px; align-items: flex-start; }
        .a { position: sticky; left: 10%; right: 50px; top: 20%; bottom: 10px; width: 20px; height: 20px; flex-shrink: 0; }
        .b { position: sticky; right: 25%; bottom: 15%; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="parent"><Panel id="a" class="a" /><Panel id="b" class="b" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let a = node_by_id(&tree, "a");
    assert_eq!(a.position, Position::Sticky);
    assert_point(a.relative_offset, Point::new(0.0, 0.0));
    assert_rect(a.border_box, Rect::new(32.0, 40.0, 20.0, 20.0));
    assert_geometry_safe(&tree);

    let zero_sheet = style! { "
        .root { width: 0px; height: 0px; }
        .s { position: sticky; left: 50%; top: 50%; width: 20px; height: 20px; }
    " };
    let zero_view: ViewNode<()> = view! { <Row class="root"><Panel id="s" class="s" /></Row> };
    let zero_tree = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(0, 0));
    assert_point(node_by_id(&zero_tree, "s").relative_offset, Point::new(0.0, 0.0));
    assert_geometry_safe(&zero_tree);

    let non_finite = StyleSheet::new(vec![
        class_rule("root", Style { width: Some(Length::Px(200.0)), height: Some(Length::Px(120.0)), ..Style::default() }),
        class_rule("s", Style { position: Some(Position::Sticky), left: Some(Inset::Px(f32::NAN)), top: Some(Inset::Px(f32::INFINITY)), width: Some(Length::Px(20.0)), height: Some(Length::Px(20.0)), ..Style::default() }),
    ]);
    let non_finite_view: ViewNode<()> = view! { <Row class="root"><Panel id="s" class="s" /></Row> };
    let non_finite_tree = compute_layout(&non_finite_view, &non_finite, RenderTarget::new(200, 120));
    assert_point(node_by_id(&non_finite_tree, "s").relative_offset, Point::new(0.0, 0.0));
    assert_geometry_safe(&non_finite_tree);
}
```

- [x] 在 `rgui-lang/tests/layout_sticky_positioning.rs` 加入以下测试函数或等价断言，覆盖求解所有分支：
  - `sticky_parent_content_box_and_root_viewport_constrain_displacement`：父内容盒小于视口时按父盒约束，根节点使用视口；`lower > upper` 时位移为零。
  - `sticky_negative_insets_auto_and_same_axis_fallback_are_deterministic`：负像素/百分比反向位移、`Auto` 回退另一侧、两侧未指定零位移。
  - `sticky_column_gap_grow_shrink_stretch_and_intrinsic_sizes_match_static`：列方向、gap、`order`、拉伸与自动父尺寸/固有尺寸等价。
  - `sticky_retains_node_ids_source_paths_direct_children_and_source_order`：节点身份、`source_path`、直接父子与源先序不变。
  - `nested_sticky_thresholds_use_unshifted_normal_flow_geometry`：嵌套粘性各自按未移位正常流求解，重复布局结果一致。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_sticky_positioning
```

**预期：** 测试可编译但失败：`Sticky` 尚未应用逐轴视觉位移，或仍缺少父内容盒/根视口约束结果；运行输出应证明是断言失败，而不是测试代码语法错误。

### Step 3：最小实现

- [x] 在 `NormalizedStyle::relative_offset` 中仅保留 `Position::Relative` 返回非零；`Sticky` 与其他非相对定位恒为 `(0, 0)`。
- [x] 在 `LayoutBuilder::build_node` 的 `normal_indices` 中把 `Sticky` 与 `Static|Relative` 一起纳入正常流；`Absolute` 与 `Fixed` 继续排除。不得把 `Sticky` 加入定位排序、跳过游标或从 flex items 剔除。
- [x] 在 `intrinsic_size` 中只排除 `Absolute|Fixed`；粘性节点正常贡献父级固有尺寸。
- [x] 在 `compute_layout` 根盒求解路径中只让 `Absolute|Fixed` 进入根绝对轴求解；根 `Sticky` 走正常流根路径。
- [x] 在 `descendant_absolute_containing_block` 中把 `Sticky` 纳入最近定位祖先集合；仍传入未移位的正常流 `content_box`。
- [x] 扩展 `NodeVisualMeta` 保存归一化 `position` 与四边 `Option<Inset>`。在 `append_node` 或 `build_node` 中从 `norm` 写入，不改变公开 `LayoutNode`。
- [x] 实现 `sticky_active_inset`：横轴 `left` 优先 `right`，纵轴 `top` 优先 `bottom`；`Auto`/缺省未指定；`Px`/`Percent` 已指定；百分比以归一化视口尺寸通过 `f64` 计算，零视口为零；非有限值经 `normalize_inset` 成为数值零且保留变体。
- [x] 实现 `solve_sticky_axis`：严格使用 Global Constraints 中的已批准区间、空区间零位移与 `clamp` 公式；所有端点、加法和钳制使用 `f64`，最终位移通过安全范围钳制，返回值不得为 `NaN` 或无穷。
- [x] 实现 `precompute_sticky_displacements`：遍历未修改的 `LayoutTree`，对 `Position::Sticky` 节点读取自身未移位正常流 `border_box` 与父节点正常流 `content_box`；根或无父节点使用归一化后的 `V_start..V_end`。非粘性节点位移为零。所有节点预计算完成前不得写入 `border_box`、`content_box`、`clip_rect` 或 `visible`。
- [x] 将预计算接入最终视觉阶段，但保持相对偏移累计、固定重置、裁剪与层叠既有逻辑，直到 Task 3 的集成测试驱动完整传播与边界修复。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_sticky_positioning
cargo test -p rgui-lang --test layout
cargo test -p rgui-lang --test layout_flex_wrap
cargo test -p rgui-lang --test layout_box_model
cargo fmt --all -- --check
```

**检查点：** 粘性节点正常流空间占用、尺寸、flex 分配、源顺序与静态基线一致；`relative_offset` 恒为零；逐轴位移符合批准公式；百分比参照视口；零视口、负值、`Auto`、非有限 inset、父盒不足与空区间均确定有限。

## Task 3：最终视觉传播、裁剪、层叠、命中与数值安全

**Files:**

- Modify: `rgui-lang/src/layout.rs`（`apply_visual_geometry`、`clamped_content_box`/裁剪/累计辅助调用、`apply_stacking_order` 相关穷举分支与最终几何）
- Modify: `rgui-lang/tests/layout_sticky_positioning.rs`

**Interfaces:**

- Consumes: Task 2 在修改任何视觉几何之前生成的 `Vec<VisualDisplacement>`、未移位正常流节点几何、`NodeVisualMeta` 与现有 `apply_visual_geometry`、`apply_stacking_order`、`LayoutTree::display_list`、`LayoutTree::hit_test`。
- Produces: 最终视觉 `border_box` 先由正常流基础盒加允许的相对/粘性累计得出；`content_box`、`clip_rect`、`visible` 再依次由最终 `border_box` 与有效裁剪生成；固定子树隔离固定节点之上的累计偏移；粘性不改变层叠、裁剪基准或源先序；显示与命中只消费最终布局树字段。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/layout_sticky_positioning.rs` 追加以下完整传播、包含块、固定隔离与裁剪测试（沿用文件顶部已导入的 `Point`、`Rect`、`RenderTarget` 与 `rgui_lang` 类型）：

```rust
#[test]
fn sticky_displacement_propagates_to_flow_relative_and_absolute_descendants() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .sticky { position: sticky; left: 10px; top: 12px; width: 180px; height: 100px; padding: 5px; align-items: flex-start; }
        .flow { width: 30px; height: 20px; flex-shrink: 0; }
        .relative { position: relative; left: 4px; top: 3px; width: 30px; height: 20px; flex-shrink: 0; }
        .absolute { position: absolute; left: 20px; top: 25px; width: 25px; height: 15px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="sticky" class="sticky">
                <Panel id="flow" class="flow" />
                <Panel id="relative" class="relative" />
                <Panel id="absolute" class="absolute" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky = node_by_id(&tree, "sticky");
    let flow = node_by_id(&tree, "flow");
    let relative = node_by_id(&tree, "relative");
    let absolute = node_by_id(&tree, "absolute");
    assert_eq!(sticky.position, Position::Sticky);
    assert_point(sticky.relative_offset, Point::new(0.0, 0.0));
    assert_rect(sticky.border_box, Rect::new(10.0, 12.0, 180.0, 100.0));
    assert_rect(sticky.content_box, Rect::new(15.0, 17.0, 170.0, 90.0));
    assert_rect(flow.border_box, Rect::new(15.0, 17.0, 30.0, 20.0));
    assert_point(relative.relative_offset, Point::new(4.0, 3.0));
    assert_rect(relative.border_box, Rect::new(49.0, 20.0, 30.0, 20.0));
    assert_eq!(absolute.parent, Some(sticky.id));
    assert_rect(absolute.border_box, Rect::new(35.0, 42.0, 25.0, 15.0));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_ancestor_absolute_containing_block_uses_unshifted_content_box() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .sticky { position: sticky; left: 16px; top: 20px; width: 100px; height: 80px; padding: 10px; align-items: flex-start; }
        .absolute { position: absolute; left: 5px; top: 7px; width: 20px; height: 15px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="sticky" class="sticky"><Panel id="absolute" class="absolute" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky = node_by_id(&tree, "sticky");
    let absolute = node_by_id(&tree, "absolute");
    assert_eq!(absolute.parent, Some(sticky.id));
    assert_rect(sticky.border_box, Rect::new(16.0, 20.0, 100.0, 80.0));
    assert_rect(sticky.content_box, Rect::new(26.0, 30.0, 80.0, 60.0));
    assert_rect(absolute.border_box, Rect::new(31.0, 37.0, 20.0, 15.0));
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .outer { position: sticky; left: 15px; top: 20px; width: 200px; height: 130px; align-items: flex-start; }
        .fixed { position: fixed; left: 40px; top: 30px; width: 120px; height: 90px; align-items: flex-start; }
        .inner_sticky { position: sticky; left: 50px; top: 50px; width: 20px; height: 20px; flex-shrink: 0; }
        .nested_fixed { position: fixed; left: 100px; top: 55px; width: 30px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="outer"><Row id="fixed" class="fixed"><Panel id="inner_sticky" class="inner_sticky" /><Panel id="nested_fixed" class="nested_fixed" /></Row></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let outer = node_by_id(&tree, "outer");
    let fixed = node_by_id(&tree, "fixed");
    let inner_sticky = node_by_id(&tree, "inner_sticky");
    let nested_fixed = node_by_id(&tree, "nested_fixed");
    assert_rect(outer.border_box, Rect::new(15.0, 20.0, 200.0, 130.0));
    assert_eq!(fixed.position, Position::Fixed);
    assert_rect(fixed.border_box, Rect::new(40.0, 30.0, 120.0, 90.0));
    assert_eq!(inner_sticky.position, Position::Sticky);
    assert_point(inner_sticky.relative_offset, Point::new(0.0, 0.0));
    assert_rect(inner_sticky.border_box, Rect::new(50.0, 50.0, 20.0, 20.0));
    assert_eq!(nested_fixed.position, Position::Fixed);
    assert_rect(nested_fixed.border_box, Rect::new(100.0, 55.0, 30.0, 20.0));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_clipping_and_stacking_preserve_final_geometry_contract() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; overflow: hidden; align-items: flex-start; }
        .sticky_clip { position: sticky; left: 18px; top: 22px; width: 70px; height: 50px; overflow: hidden; align-items: flex-start; }
        .child { width: 120px; height: 20px; flex-shrink: 0; }
        .z_low { position: sticky; z-index: -1; left: 20px; top: 20px; width: 40px; height: 40px; }
        .z_high { position: sticky; z-index: 1; left: 24px; top: 24px; width: 40px; height: 40px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="sticky_clip"><Panel id="child" class="child" /></Row><Panel id="z_low" class="z_low" /><Panel id="z_high" class="z_high" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky_clip = node_by_id(&tree, "sticky_clip");
    let child = node_by_id(&tree, "child");
    let z_low = node_by_id(&tree, "z_low");
    let z_high = node_by_id(&tree, "z_high");
    assert_eq!(sticky_clip.position, Position::Sticky);
    assert!(!sticky_clip.stacking_context);
    assert_rect(sticky_clip.border_box, Rect::new(18.0, 22.0, 70.0, 50.0));
    assert_rect(child.border_box, Rect::new(18.0, 22.0, 120.0, 20.0));
    assert_rect(child.clip_rect, Rect::new(18.0, 22.0, 70.0, 50.0));
    assert_rect(z_low.border_box, Rect::new(70.0, 20.0, 40.0, 40.0));
    assert_rect(z_high.border_box, Rect::new(110.0, 24.0, 40.0, 40.0));
    assert!(z_high.stacking_order > z_low.stacking_order);
    assert_geometry_safe(&tree);
}
```

> 以上断言使用当前仓库真实可编译的 `Rect::new`、`Rect::right`、`Rect::bottom`、`Rect::intersection`、`Rect::intersects`、`LayoutTree::hit_test` 与 `LayoutTree::display_list` API；所有坐标直接由已批准求解公式与未移位正常流几何推导。其余交互测试同样必须写出最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order`、显示命令与命中的精确断言。

- [x] 在同一测试文件加入以下数值与交互测试，并为每项写出完整场景与精确断言：
  - `sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport`：祖先 `Overflow::Hidden` 继续裁剪粘性节点及后代；粘性节点不重置裁剪基准；进入/离开视口时 `visible`、显示命令与命中同步变化。
  - `sticky_overflow_hidden_uses_final_border_box_and_fixed_child_escapes`：粘性容器自身隐藏裁剪使用最终视觉边框盒，后续固定后代仍以目标视口重置裁剪基准。
  - `sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit`：缺省/Auto 不创建上下文且保持源先序；正负整数 `z-index` 与同值先序控制显示与重叠点命中，绘制矩形和裁剪使用最终几何。
  - `extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic`：极端像素/百分比 inset、极大 padding/min/max、多个祖先位移累计、嵌套粘性、零视口与连续两次布局逐项一致，并调用 `assert_geometry_safe`。
  - `hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry`：`Point::new(NaN, 0.0)` 与无穷点返回 `None`，有限点只命中最终 `border_box ∩ clip_rect` 内最高 `stacking_order` 可见节点。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_sticky_positioning
```

**预期：** 传播、未移位绝对包含块、固定子树隔离、最终边框盒隐藏裁剪、可见性、层叠与命中测试因当前 `apply_visual_geometry` 尚未把预计算粘性位移等价地传播到所有适用后代，或仍读取被改写几何而失败。

### Step 3：最小实现

- [x] 在 `compute_layout` 调用 `apply_visual_geometry` 之前执行 `precompute_sticky_displacements(&tree, &visual_meta, viewport)`；确认预计算函数只读 `tree.nodes`，不读取后续会被修改的字段。
- [x] 重构 `apply_visual_geometry`：通过快照或预计算位移表累计视觉平移，禁止在遍历中读取已改写父节点的 `border_box`/`content_box` 作为粘性求解输入。对每个节点先计算：
  - `Position::Fixed`：清空固定节点之上的祖先累计（相对与粘性均为零），保持其正常流/视口求解基础坐标；
  - 其他节点：在父级累计基础上加本地 `relative_offset` 与预计算的本地粘性位移；两者分开保存，不把粘性位移写入 `relative_offset`。
- [x] 让正常流、相对、绝对和粘性后代继承父级允许的累计视觉平移；固定节点及其固定子树只从固定节点自身开始累计内部相对/粘性位移；嵌套固定节点继续重置为视口坐标并清空外部累计。
- [x] 先以 `clamped_coordinate` 与 `normalize_length` 生成最终 `border_box`，再由最终 `border_box` 调用 `clamped_content_box` 生成 `content_box`；随后计算 `clip_rect` 与 `visible`。不得从旧正常流 `content_box` 复制视觉 `content_box`。
- [x] 保持固定节点裁剪基准重置到 `viewport_rect`；粘性节点不重置父级 `clip_base` 与 `inherited_clip`。粘性容器 `Overflow::Hidden` 的子级裁剪使用其最终视觉 `border_box`；普通/相对/绝对/粘性后代继承该裁剪，后续固定节点仍逃逸并重置。
- [x] 保持 `apply_stacking_order` 的根与显式整数 `z-index` 逻辑不变；仅为新增 `Position` 变体补齐穷举分支，确保粘性不自动设置 `stacking_context`，不改变 `z_index`、负/正常/正分组或同值源先序。
- [x] 保持 `LayoutTree::display_list` 与 `hit_test` 只读取 `visible`、最终 `border_box`、最终 `clip_rect` 与 `stacking_order`，不增加二次定位/裁剪求解；非有限 `hit_test` 点继续返回 `None`。
- [x] 审核所有累计、区间、padding 与裁剪运算：使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`，避免 `NaN`/无穷、负尺寸及 `content_box` 越出 `border_box`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_sticky_positioning
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test hit_testing
cargo fmt --all -- --check
```

**检查点：** 粘性位移按最终视觉阶段传播且不写回正常流；相对与粘性分离累计；固定子树正确隔离外部累计；绝对包含块保持未移位；裁剪、可见性、层叠、显示和命中一致；极端输入和重复布局全部有限确定。

## Task 4：完整测试矩阵与 CPU/GPU 垂直切片

**Files:**

- Modify: `rgui-lang/tests/layout_sticky_positioning.rs`
- Modify: `apps/rgui-vertical-slice/src/lib.rs`
- Create: `apps/rgui-vertical-slice/tests/sticky_vertical_slice.rs`
- Modify: `tools/rgui-workspace-checks/tests/render_consistency.rs`（仅在需要复用新的粘性场景断言时）

**Interfaces:**

- Consumes: Task 1–3 的公开 `Position::Sticky`、宏语法、`compute_layout`、`LayoutTree::display_list` 与 CPU/GPU 渲染器。
- Produces: 覆盖 `tasks.md` 第 4 节全部条目的测试矩阵；在 `rgui-vertical-slice` 中新增公开粘性场景构建入口，默认 `VerticalSlice` 与 `VIEWPORT` 基线保持不变：

```rust
#[must_use]
pub fn sticky_positioning_layout(target: RenderTarget) -> LayoutTree

#[must_use]
pub fn sticky_positioning_display_list(target: RenderTarget) -> DisplayList
```

### Step 1：先写失败测试

- [x] 在 `apps/rgui-vertical-slice/tests/sticky_vertical_slice.rs` 写 CPU/GPU 一致性测试，沿用现有 `RenderError::GpuUnavailable(reason)` 显式跳过与 `max_diff <= 3` 约定；场景必须包含顶部/左侧粘性位移、父内容盒约束、粘性位移传播、隐藏裁剪与正负 `z-index` 重叠：

```rust
use rgui_graphics_core::{Rect, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::{GpuRenderer, RenderError};
use rgui_lang::LayoutTree;
use rgui_vertical_slice::{
    sticky_positioning_display_list, sticky_positioning_layout, VIEWPORT,
};

fn node_border_box(layout: &LayoutTree, id: &str) -> Rect {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
        .border_box
}

fn node_clip_rect(layout: &LayoutTree, id: &str) -> Rect {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
        .clip_rect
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

fn assert_sticky_scene_cpu_and_gpu(samples: &[(u32, u32, [u8; 4])]) {
    let list = sticky_positioning_display_list(VIEWPORT);
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, list.target);
    for &(x, y, expected) in samples {
        assert_eq!(cpu.pixel(x, y), Some(expected), "CPU pixel mismatch at ({x}, {y})");
    }
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU sticky scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    for &(x, y, expected) in samples {
        assert_eq!(gpu_frame.pixel(x, y), Some(expected), "GPU sample mismatch at ({x}, {y})");
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("sticky scene max channel difference: {max_diff}");
    assert!(max_diff <= 3, "sticky scene max channel diff: {max_diff}");
}

#[test]
fn sticky_scene_displays_expected_final_geometry_and_is_cpu_gpu_consistent() {
    let layout = sticky_positioning_layout(VIEWPORT);
    assert_rect(
        node_border_box(&layout, "sticky_top_left"),
        Rect::new(12.0, 16.0, 60.0, 60.0),
    );
    assert_rect(
        node_border_box(&layout, "bounded_parent"),
        Rect::new(60.0, 0.0, 150.0, 110.0),
    );
    assert_rect(
        node_border_box(&layout, "sticky_bounded"),
        Rect::new(60.0, 30.0, 80.0, 80.0),
    );
    assert_rect(
        node_border_box(&layout, "clipped_child"),
        Rect::new(60.0, 30.0, 120.0, 20.0),
    );
    assert_rect(
        node_clip_rect(&layout, "clipped_child"),
        Rect::new(60.0, 30.0, 80.0, 80.0),
    );
    assert_rect(
        node_border_box(&layout, "z_positive"),
        Rect::new(220.0, 80.0, 80.0, 80.0),
    );
    assert_rect(
        node_border_box(&layout, "z_negative"),
        Rect::new(240.0, 100.0, 80.0, 80.0),
    );
    assert_sticky_scene_cpu_and_gpu(&[
        (2, 2, [0, 0, 0, 255]),
        (5, 20, [0, 0, 0, 255]),
        (20, 10, [0, 0, 0, 255]),
        (20, 68, [255, 0, 0, 255]),
        (70, 40, [0, 255, 0, 255]),
        (150, 40, [0, 51, 102, 255]),
        (70, 100, [0, 0, 255, 255]),
        (230, 90, [255, 0, 255, 255]),
        (260, 120, [255, 0, 255, 255]),
        (310, 150, [255, 255, 0, 255]),
        (300, 10, [0, 0, 0, 255]),
    ]);
}
```

> 上述采样点全部由固定场景的最终几何推导：`(5, 20)` 与 `(20, 10)` 验证顶部/左侧 inset 排除原位置区域，`(20, 68)` 验证粘性位移后的新可见区域；`(70, 40)`、`(150, 40)` 与 `(70, 100)` 验证最终边框盒隐藏裁剪与边界；`(230, 90)`、`(260, 120)` 与 `(310, 150)` 验证正负 `z-index` 分组和重叠优先级；`(2, 2)` 与 `(300, 10)` 验证未覆盖背景。CPU 与 GPU 都必须逐点核对这些预期 RGBA 像素，并核对整帧最大通道差不超过 `3`。

- [x] 在 `rgui-lang/tests/layout_sticky_positioning.rs` 按下表补齐完整矩阵，并确保每个场景在关键断言后调用 `assert_geometry_safe`：

| 规格项 | 测试函数或覆盖位置 | 必须断言 |
|---|---|---|
| 公开 API、重导出、级联 | `style_model.rs` | 五变体构造/复制/比较/全匹配、根导入、`None` 保留、显式 `Sticky` 覆盖、五字段互不串扰、`Length` 与 `Inset` 契约 |
| 宏合法与非法语法 | `style_macro.rs`、`compile_fail`、`tests/ui/**` | `sticky` 展开、重复取最后、四边 inset 保持；`STICKY`、`Sticky`、`sticky extra`、`stickyx`、未知关键字与空值均失败且诊断含 `position` |
| 正常流等价 | `layout_sticky_positioning.rs` | 行/列 flex、`order`、`grow`/`shrink`、拉伸、gap、父尺寸、固有尺寸与静态基线一致；兄弟位置、节点数量、ID、直接父子、`source_path` 与源先序不变 |
| 逐轴求解与优先级 | `layout_sticky_positioning.rs` | `left/top` 与 `right/bottom`、同轴 start 优先、百分比参照视口、零视口、负值、`Auto`、非有限已指定零、无 inset 零位移 |
| 父盒与空区间 | `layout_sticky_positioning.rs` | 非根使用父正常流 `content_box`，根使用视口；父盒小于节点、视口无法容纳 inset 与节点时位移为零且不 panic |
| 嵌套与最终传播 | `layout_sticky_positioning.rs` | 嵌套粘性阈值用未移位正常流；祖先位移传播到正常流、相对与绝对后代；粘性 `relative_offset` 恒为 `(0, 0)` |
| 绝对包含块 | `layout_sticky_positioning.rs` | 粘性祖先被选为最近定位祖先，绝对求解基于未移位正常流 `content_box`，最终视觉继承适用祖先位移 |
| 固定隔离 | `layout_sticky_positioning.rs` | 固定节点与固定子树不继承外部相对/粘性位移；内部正常流、相对、绝对、粘性后代累计内部偏移；嵌套固定重新锚定视口 |
| 裁剪与可见性 | `layout_sticky_positioning.rs` | 粘性受祖先隐藏裁剪且不重置基准；自身隐藏裁剪用最终 `border_box`；固定后代逃逸；视口边界变化改变 `visible`、显示与命中 |
| 层叠与命中 | `layout_sticky_positioning.rs`、`hit_testing.rs` | 粘性不创建上下文、保持源先序；显式正负/同值 `z-index` 显示与命中一致；透明节点命中规则不变；非有限点返回 `None` |
| 数值安全与确定性 | `layout_sticky_positioning.rs` | 极端像素/百分比、padding、min/max、嵌套累计、零视口、非有限 inset 后全部有限、宽高非负、内容盒不越界；连续两次布局逐项一致 |
| 既有回归 | 现有 `layout*.rs`、`style*.rs`、`hit_testing.rs` | `320 x 200`、相对、绝对、固定、盒模型、多行 flex、裁剪、层叠与命中基线不变 |
| CPU/GPU 一致 | `apps/rgui-vertical-slice/tests/sticky_vertical_slice.rs` | 单一 `DisplayList` 驱动 CPU 与 GPU，关键采样点一致，整帧最大通道差 `<= 3`；默认 `VerticalSlice` 基线不变 |

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-vertical-slice --test sticky_vertical_slice
cargo test -p rgui-lang --test layout_sticky_positioning
```

**预期：** 垂直切片测试因 `sticky_positioning_layout` 与 `sticky_positioning_display_list` 尚未提供而无法编译；补入测试矩阵中的缺失场景后，未实现或边界错误的断言应首先失败。

### Step 3：最小实现

- [x] 在 `apps/rgui-vertical-slice/src/lib.rs` 导入 `rgui_lang::{compute_layout, style, view, ViewNode}`，并在保留现有 `LayoutNodeId` 与 `LayoutTree` 导入的基础上实现以下公开场景；不改变 `VIEWPORT`、默认 `VerticalSlice` 视图、样式、绘制顺序或像素输出：

```rust
use rgui_lang::{compute_layout, style, view, LayoutNodeId, LayoutTree, ViewNode};

#[must_use]
pub fn sticky_positioning_layout(target: RenderTarget) -> LayoutTree {
    let styles = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .sticky_top_left { position: sticky; left: 12px; top: 16px; width: 60px; height: 60px; flex-shrink: 0; background-color: #ff0000; }
        .bounded_parent { width: 150px; height: 110px; flex-direction: column; align-items: flex-start; overflow: hidden; flex-shrink: 0; background-color: #003366; }
        .spacer { width: 10px; height: 40px; flex-shrink: 0; }
        .sticky_bounded { position: sticky; left: 40px; top: 10px; width: 80px; height: 80px; overflow: hidden; align-items: flex-start; flex-shrink: 0; background-color: #0000ff; }
        .clipped_child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .z_positive { position: sticky; z-index: 1; left: 220px; top: 80px; width: 80px; height: 80px; flex-shrink: 0; background-color: #ff00ff; }
        .z_negative { position: sticky; z-index: -1; left: 240px; top: 100px; width: 80px; height: 80px; flex-shrink: 0; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="sticky_top_left" class="sticky_top_left" />
            <Row id="bounded_parent" class="bounded_parent">
                <Panel id="spacer" class="spacer" />
                <Row id="sticky_bounded" class="sticky_bounded">
                    <Panel id="clipped_child" class="clipped_child" />
                </Row>
            </Row>
            <Panel id="z_positive" class="z_positive" />
            <Panel id="z_negative" class="z_negative" />
        </Row>
    };
    compute_layout(&view_node, &styles, target)
}

#[must_use]
pub fn sticky_positioning_display_list(target: RenderTarget) -> DisplayList {
    sticky_positioning_layout(target).display_list()
}
```

- [x] 核对固定场景的最终几何：`sticky_top_left` 为 `(12, 16, 60, 60)`，`bounded_parent` 为 `(60, 0, 150, 110)`，`sticky_bounded` 为 `(60, 30, 80, 80)`，`clipped_child` 的边框为 `(60, 30, 120, 20)` 且裁剪为 `(60, 30, 80, 80)`，`z_positive` 为 `(220, 80, 80, 80)`，`z_negative` 为 `(240, 100, 80, 80)`；场景只验证静态最终视觉基础，不引入滚动偏移。
- [x] CPU/GPU 测试直接使用上述固定场景和 11 个采样点，覆盖顶部/左侧位移前后区域、有界父内容盒、最终边框盒隐藏裁剪、正负 `z-index` 重叠与未覆盖背景；仅在显式 `RenderError::GpuUnavailable` 时跳过 GPU 并记录原因，其余错误必须失败。
- [x] 在 `rgui-lang/tests/layout_sticky_positioning.rs` 加入矩阵中其余测试与精确断言；只增加与已批准规格相关的断言，不添加无关能力。
- [x] 运行全部既有布局、样式、裁剪、层叠、命中与渲染回归，确认不含粘性的场景几何与像素基线未变化。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_sticky_positioning
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-vertical-slice --test sticky_vertical_slice
cargo test -p rgui-vertical-slice --test vertical_slice
cargo fmt --all -- --check
```

**检查点：** 任务清单第 4 节全部测试类别都有对应的通过用例；CPU/GPU 双后端消费同一显示列表且结果一致；默认与既有定位基线无回归。

## Task 5：文档、ECC 审查与最终质量门禁

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`（第 6.1/6.4 节、成熟度表、版本表推进到 `1.9`，日期 `2026-12-30`）
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-sticky-positioning-foundation/tasks.md`（仅在对应任务真实完成后勾选）
- Create: `docs/superpowers/reviews/2026-12-30-layout-sticky-positioning-foundation-review.md`
- Create: `docs/superpowers/reviews/2026-12-30-layout-sticky-positioning-foundation-consistency.md`

**Interfaces:**

- Consumes: Task 1–4 的实际代码、测试结果、CPU/GPU 输出、依赖检查与规格验收条款。
- Produces: 与真实实现一致的文档、版本 `1.9` 记录、ECC 代码与安全审查记录、一致性复核记录以及真实验证证据；不执行规格同步或归档，后续门禁另行请求批准。

### Step 1：先写失败测试

- [x] 建立文档与交付验收检查：核对以下命令当前结果，确认文档仍缺少五变体 `Position`、`sticky` 语法、静态粘性求解/传播/裁剪边界或版本仍低于 `1.9`：

```bash
rg -n "Position|position: sticky|sticky|1\.8|1\.9|滚动|transform" docs/language-subset.md docs/layout-geometry.md docs/architecture.md docs/framework-blueprint.md docs/verification.md
```

- [x] 在审查记录中先列出待核对项：公开类型与宏、正常流不变量、批准求解公式、未移位快照、最终几何派生顺序、固定隔离、绝对包含块、裁剪/层叠/命中、`f64` 钳制、依赖与安全红线、真实测试证据、非目标清单。不得预先写入“通过”结论。

### Step 2：运行测试确认失败

```bash
rg -n "未实现.*sticky|sticky.*未实现|版本.*1\\.8|Version.*1\\.8|1\\.8" docs/language-subset.md docs/layout-geometry.md docs/architecture.md docs/framework-blueprint.md docs/verification.md
openspec validate layout-sticky-positioning-foundation --strict --no-interactive
```

**预期：** 文档检查发现旧版本或把粘性定位列为未实现/后续项目的陈述；规格结构检查可运行，但实现完成后仍需以最终代码与测试证据核对每条验收。

### Step 3：最小实现

- [x] 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，并按项目与技能约束实现；本计划前四个任务的所有 Rust 修改均在该次加载之后进行。
- [x] 更新 `docs/language-subset.md`：列出 `position: static|relative|absolute|fixed|sticky`、`style!` 语法错误规则、公开五变体与样式级联，明确粘性保持正常流只在最终视觉阶段位移。
- [x] 更新 `docs/layout-geometry.md`：完整记录已批准的逐轴求解公式、父内容盒与视口约束、空区间零位移、非有限已指定零、嵌套未移位求解、最终传播、固定隔离、绝对包含块、裁剪/层叠/命中与 `f64` 安全钳制；明确当前不是滚动或完整 CSS sticky。
- [x] 更新 `docs/architecture.md`：说明样式/宏层、正常流布局阶段、预计算位移与最终视觉阶段的数据流，以及显示列表与命中共享最终布局树真值。
- [x] 更新 `docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度表与版本表：记录五变体 `Position`、静态粘性能力已实现、版本 `1.9`、日期 `2026-12-30`，并明确滚动偏移、滚动容器、完整 CSS sticky、`transform`/`translate`、grid、增量布局等仍未实现。
- [x] 更新 `docs/verification.md`：只写入实际执行的命令、真实通过/跳过结果、CPU/GPU 结果、测试数量与证据路径；不得编造或预填未运行结果。
- [x] 在全部实现与回归完成后运行 ECC 代码审查和 `security-review`：检查边界条件、`f64` 溢出/钳制、快照只读性、固定隔离、裁剪/层叠/命中一致性、无 `unsafe`/新依赖/反向边；将问题、修复与复跑结果记录到 `docs/superpowers/reviews/2026-12-30-layout-sticky-positioning-foundation-review.md`。
- [x] 运行最终质量命令并记录真实输出；失败项必须修复后复跑，未运行项标明原因：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-sticky-positioning-foundation --strict --no-interactive
git diff --check
```

- [x] 对照全部已批准规格逐条复核实现、测试、文档与蓝图，将每项证据与结论写入 `docs/superpowers/reviews/2026-12-30-layout-sticky-positioning-foundation-consistency.md`；只在任务真实完成后更新 `tasks.md` 复选框与验证证据。
- [x] 确认没有修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`；没有新增依赖、反向边或 `unsafe`；默认 `320 x 200` 与既有定位场景无回归。到达交付门禁后停止，等待人工批准；`openspec-sync-specs` 与归档仅在后续明确批准后执行。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-sticky-positioning-foundation --strict --no-interactive
git diff --check
```

**检查点：** 所有质量门禁命令真实通过并记录；ECC 审查与 `security-review` 无未解决发现；一致性复核逐条覆盖批准规格；文档与版本 `1.9` 只描述已实现能力并准确列出剩余边界；未自行同步规格、归档、提交、创建分支或推送。
