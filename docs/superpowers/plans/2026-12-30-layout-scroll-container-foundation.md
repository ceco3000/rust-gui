# 滚动容器与确定性滚动偏移基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 按本计划逐任务执行 TDD：先写失败测试，再实现最小改动，复跑并记录真实结果。未经 `plan_approved` 不得修改实现文件；获批后也不得自行同步规格、归档、提交、创建分支、推送或部署。

**Goal / 目标：** 在现有 `Overflow::{Visible, Hidden}`、`compute_layout`、相对/绝对/固定/粘性定位、隐藏裁剪、层叠、显示列表、命中测试与无窗口交互运行时基础上，交付确定性滚动容器基础：公开四变体 `Overflow`、`ScrollOffset`、显式 `compute_layout_with_scroll_offsets` 入口，按稳定 `source_path` 对 `Scroll`/`Auto` 容器施加有限可钳制滚动偏移，让滚动后的最终几何统一驱动粘性求解、固定隔离、裁剪、可见性、显示与命中，并在交互运行时增加滚轮状态与同步清理。缺省、`Visible`、`Hidden`、零偏移、既有定位与 `320 x 200` 垂直切片基线保持兼容。

**Architecture / 架构：** `rgui-lang/src/style.rs` 扩展公开 `Overflow` 为四变体；`rgui-macros/src/css.rs` 在编译期白名单解析 `overflow: visible|hidden|scroll|auto` 并展开枚举字面量。`rgui-lang/src/layout.rs`（可拆分为 `layout_scroll_numeric.rs`、`layout_scroll_container.rs`、`layout_scroll_sticky.rs`、`layout_scroll_clipping.rs` 私有模块）保持正常流布局不变，在最终视觉阶段之前基于未滚动正常流基础 `border_box` 计算各滚动容器范围与归一化偏移，再计算滚动后基础几何、滚动容器内粘性位移，最后统一累计祖先滚动、相对偏移与粘性位移并产出最终 `border_box`/`content_box`/`clip_rect`/`visible`。`LayoutTree::display_list` 与 `hit_test` 只消费最终布局真值。`rgui-runtime` 持有 `sheet` 与有序滚动偏移表，滚轮命中后沿父链查找最近 `Scroll`/`Auto` 容器，累计归一化并重算布局。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-runtime`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；沿用 `trybuild`、集成测试与 CPU/GPU 离屏渲染验证。不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-scroll-container-foundation/proposal.md`
- `openspec/changes/layout-scroll-container-foundation/design.md`
- `openspec/changes/layout-scroll-container-foundation/tasks.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-scroll-container/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-overflow-clipping/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-sticky-positioning/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-fixed-positioning/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/layout-absolute-positioning/spec.md`
- `openspec/changes/layout-scroll-container-foundation/specs/headless-interaction-runtime/spec.md`

## Global Constraints

- 仅实施已批准的 `layout-scroll-container-foundation` 范围。`plan_approved` 通过前只允许写入 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、宏、测试、`Cargo.toml` 或实现文档。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`。发现规格与实现冲突时必须停止并重新走规格审批，不能用代码静默覆盖规格。
- 不模拟用户批准，不手写审批证据，不执行 `openspec-sync-specs`、归档、提交、创建分支、推送或部署；到达人工门禁立即停止。
- `Overflow` 保持 `Debug + Clone + Copy + PartialEq + Eq` 并由根模块重导出；`Style.overflow` 保持 `Option<Overflow>`、缺省 `None` 与 `other.overflow.or(self.overflow)` 级联；`ScrollOffset { pub x: f32, pub y: f32 }` 保持 `Debug + Clone + Copy + PartialEq + Default` 并由根模块重导出。
- `style!` 大小写敏感地接受 `overflow: visible|hidden|scroll|auto`，仅精确小写关键字展开为对应 `rgui_lang::Overflow::...` 字面量；同规则重复声明取最后一次。空值、`clip`、错误大小写、额外 token、`overflow-x`/`overflow-y` 与未知关键字继续编译失败。
- `compute_layout` 原签名与零偏移语义不变；显式入口为 `compute_layout_with_scroll_offsets<M>(root: &ViewNode<M>, sheet: &StyleSheet, target: RenderTarget, scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>) -> LayoutTree`。键为稳定 `source_path`，不依赖 `LayoutNodeId` 或无序迭代。
- 滚动范围只基于未滚动正常流基础 `border_box`：包含 `Relative`/`Sticky` 基础几何，排除视觉偏移、`Absolute`/`Fixed` 脱离正常流子树与固定子树；每轴 `max_scroll = max(0, descendant_far_edge - container_far_edge)`。
- 归一化严格按顺序执行：非有限归零 → 负值归零 → 钳制到 `MAX_LAYOUT_EXTENT` → 钳制到 `[0, max_scroll]`；范围、累计与求解使用 `f64` 中间精度，输出保持有限 `f32`。
- 固定最终几何顺序：未滚动基础几何 → 祖先滚动累计 → 相对偏移 → 粘性位移 → 最终 `border_box`/`content_box` → 裁剪与可见性。正滚动偏移使后代向负轴移动；容器自身不因自身偏移移动；嵌套滚动逐层累计。
- `Visible` 不裁剪不滚动；`Hidden` 只裁剪不滚动；`Scroll` 与 `Auto` 可滚动并裁剪非固定后代且语义相同。容器自身不被自身裁剪；`Fixed` 清空祖先滚动累计并重置裁剪基准到目标视口，固定子树逃逸祖先滚动与裁剪，但其内部自有 `Scroll`/`Auto` 容器独立生效。
- 滚动与粘性位移不改变正常流输入、正常流尺寸、兄弟位置、`children`、父子关系、`source_path`、节点身份、`z_index`、`stacking_context` 或 `stacking_order`。
- 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；非平凡实现完成后执行 ECC 代码审查与 `security-review`，将真实发现与修复记录到审查文档。
- 禁止新增依赖、反向边或循环依赖；保持无 `unsafe`、无运行期解析器/JIT/GC；所有测试数字、命令与 CPU/GPU 结果必须来自实际运行。

## Task 1：公开类型、样式模型与宏

**Files:**

- 修改 `rgui-lang/src/style.rs`
- 修改 `rgui-lang/src/lib.rs`
- 修改 `rgui-macros/src/css.rs`
- 修改 `rgui-lang/tests/style_model.rs`
- 修改 `rgui-lang/tests/style_macro.rs`
- 修改 `rgui-lang/tests/ui/pass/style_valid.rs`
- 删除 `rgui-lang/tests/ui/fail/style_invalid_overflow_scroll.rs`
- 删除 `rgui-lang/tests/ui/fail/style_invalid_overflow_scroll.stderr`
- 删除 `rgui-lang/tests/ui/fail/style_invalid_overflow_auto.rs`
- 删除 `rgui-lang/tests/ui/fail/style_invalid_overflow_auto.stderr`
- 保留并复核 `rgui-lang/tests/ui/fail/style_invalid_overflow_clip.rs`、`style_invalid_overflow_empty.rs`、`style_invalid_overflow_extra_token.rs`、`style_invalid_overflow_uppercase.rs`、`style_invalid_overflow_x.rs`、`style_invalid_overflow_y.rs` 及对应 `.stderr`

**Interfaces:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollOffset {
    pub x: f32,
    pub y: f32,
}
```

- `rgui-macros/src/css.rs`：`enum OverflowSpec { Visible, Hidden, Scroll, Auto }`；`parse_overflow` 大小写敏感匹配 `visible|hidden|scroll|auto`，其余返回含 `overflow` 语境的声明错误；展开函数直接输出 `Some(rgui_lang::Overflow::Scroll)` 或 `Some(rgui_lang::Overflow::Auto)`。
- `rgui-lang/src/lib.rs`：`pub use layout::{... compute_layout, compute_layout_with_scroll_offsets, ScrollOffset ...}`；`pub use style::{... Overflow ...}`。
- `Style.overflow`、`Style::default()`、`Style::apply_over` 与其余样式字段保持不变。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/style_model.rs` 添加四变体与 `ScrollOffset` 契约测试：

```rust
use rgui_lang::{Overflow, ScrollOffset, Style, StyleQuery, StyleRule, StyleSheet, Tag};

fn assert_overflow_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}
fn assert_scroll_offset_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Default>() {}

#[test]
fn overflow_and_scroll_offset_are_public_typed_values() {
    assert_overflow_traits::<Overflow>();
    assert_scroll_offset_traits::<ScrollOffset>();
    assert_eq!(ScrollOffset::default(), ScrollOffset { x: 0.0, y: 0.0 });
    let offset = ScrollOffset { x: 12.5, y: 40.0 };
    assert_eq!(offset, ScrollOffset { x: 12.5, y: 40.0 });
    assert_eq!(Style::default().overflow, None);
    for variant in [
        Overflow::Visible,
        Overflow::Hidden,
        Overflow::Scroll,
        Overflow::Auto,
    ] {
        let base = StyleSheet::new(vec![StyleRule {
            selector: rgui_lang::Selector {
                segments: vec![vec![rgui_lang::SelectorPart::Class("base".into())]],
            },
            style: Style { overflow: Some(Overflow::Hidden), ..Style::default() },
        }]);
        let over = StyleSheet::new(vec![StyleRule {
            selector: rgui_lang::Selector {
                segments: vec![vec![rgui_lang::SelectorPart::Class("base".into())]],
            },
            style: Style { overflow: Some(variant), ..Style::default() },
        }]);
        let merged = StyleSheet::merge([base, over])
            .resolve(&StyleQuery { tag: Tag::Panel, id: None, classes: &["base"], ancestors: &[] });
        assert_eq!(merged.overflow, Some(variant));
    }
}
```

- [x] 在 `rgui-lang/tests/style_macro.rs` 添加宏展开与重复覆盖测试：

```rust
#[test]
fn style_macro_expands_scroll_and_auto_overflows() {
    let sheet = style! { "
        .scroll { overflow: scroll; }
        .auto { overflow: auto; }
        .override { overflow: visible; overflow: hidden; overflow: scroll; overflow: auto; }
    " };
    assert_eq!(sheet.rules()[0].style.overflow, Some(Overflow::Scroll));
    assert_eq!(sheet.rules()[1].style.overflow, Some(Overflow::Auto));
    assert_eq!(sheet.rules()[2].style.overflow, Some(Overflow::Auto));
}
```

- [x] 在 `rgui-lang/tests/ui/pass/style_valid.rs` 添加通过样例，覆盖 `overflow: scroll`、`overflow: auto` 及重复覆盖；保留失败夹具覆盖空值、`clip`、错误大小写、额外 token、`overflow-x`、`overflow-y`，并删除已不再非法的 `style_invalid_overflow_scroll.rs/.stderr` 与 `style_invalid_overflow_auto.rs/.stderr` 及其在清单中的引用。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**预期：** 编译失败，提示 `Overflow::Scroll`、`Overflow::Auto`、`ScrollOffset` 不存在或宏不接受 `scroll`/`auto`；证明测试先于实现失败。

### Step 3：最小实现

- [x] 在 `rgui-lang/src/style.rs` 扩展 `Overflow` 为四变体并新增 `ScrollOffset`；确认 `Style` 其余字段、`Default` 与 `apply_over` 不受影响；在 `rgui-lang/src/lib.rs` 根模块重导出 `ScrollOffset`。
- [x] 在 `rgui-macros/src/css.rs` 扩展 `OverflowSpec`、`parse_overflow` 与样式展开逻辑；仅在精确小写 `scroll`/`auto` 时成功，错误信息保持 `overflow` 语境且不引入运行期解析。
- [x] 删除旧失败夹具；保留的失败夹具 `.stderr` 在实现后用真实编译器输出重新核对，必要时用 `TRYBUILD=overwrite` 生成后人工检查差异。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo test -p rgui-lang --test style_model --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**检查点：** 四变体 trait 与默认值通过；`style!` 成功与失败夹具全部符合预期，`.stderr` 来自真实编译输出并经人工确认；未改动其他样式字段与定位契约。

## Task 2：滚动范围、归一化与显式布局入口

**Files:**

- 修改 `rgui-lang/src/layout.rs`
- 修改 `rgui-lang/src/lib.rs`
- 新增 `rgui-lang/tests/layout_scroll_container.rs`

**Interfaces:**

```rust
pub fn compute_layout_with_scroll_offsets<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
    scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> LayoutTree

pub struct LayoutNode {
    pub overflow: Overflow,
    // 既有公开字段保持不变
}

impl LayoutTree {
    #[must_use]
    pub fn applied_scroll_offset(&self, source_path: &[usize]) -> Option<ScrollOffset>;
}
```

- `compute_layout` 以空 `BTreeMap::new()` 调用 `compute_layout_with_scroll_offsets`，保持签名与零偏移结果不变。
- `LayoutTree` 增加私有 `applied_scroll_offsets: BTreeMap<Vec<usize>, ScrollOffset>`；仅对存在且 `overflow` 为 `Scroll`/`Auto` 的节点返回 `Some`（无有效滚动时为零），未知路径或非滚动节点返回 `None`。
- 私有数值助手：

```rust
#[derive(Debug, Clone, Copy, Default)]
struct ScrollMetrics { x: f64, y: f64 }

fn normalize_scroll_axis(value: f32, max_scroll: f64) -> f32 {
    if !value.is_finite() || value <= 0.0 {
        return 0.0;
    }
    let extent = f64::from(MAX_LAYOUT_EXTENT);
    let limit = max_scroll.clamp(0.0, extent);
    let safe = f64::from(value).min(extent).min(limit);
    if safe.is_finite() { safe as f32 } else { 0.0 }
}

fn normalize_scroll_offset(raw: ScrollOffset, metrics: ScrollMetrics) -> ScrollOffset {
    ScrollOffset {
        x: normalize_scroll_axis(raw.x, metrics.x),
        y: normalize_scroll_axis(raw.y, metrics.y),
    }
}
```

- 滚动范围计算遍历未滚动正常流基础几何：对每个 `Scroll`/`Auto` 节点收集其正常流后代（跳过 `Absolute`/`Fixed` 子树及其后代）的基础 `border_box`；按轴取 `max(0, descendant_far_edge - container_far_edge)` 并钳制到 `MAX_LAYOUT_EXTENT`。`Hidden`/`Visible` 不参与滚动且偏移忽略。

### Step 1：先写失败测试

- [x] 创建 `rgui-lang/tests/layout_scroll_container.rs`，先写范围、钳制、未知键与非滚动忽略测试：

```rust
use std::collections::BTreeMap;

use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn viewport() -> RenderTarget {
    RenderTarget::new(100, 80)
}

#[test]
fn explicit_scroll_offsets_are_clamped_to_normal_flow_range() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 50px; height: 40px; overflow: scroll; }
        .tall { width: 80px; height: 100px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="scroll" class="scroll"><Panel id="tall" class="tall" /></Row></Row>
    };
    let base = compute_layout(&view_node, &sheet, viewport());
    let scroll = node_by_id(&base, "scroll");
    assert_eq!(scroll.overflow, rgui_lang::Overflow::Scroll);
    let path = scroll.source_path.clone();

    let mut offsets = BTreeMap::new();
    offsets.insert(path.clone(), ScrollOffset { x: 999.0, y: -20.0 });
    offsets.insert(vec![9, 9], ScrollOffset { x: 4.0, y: 4.0 });
    let scrolled = compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets);
    assert_eq!(
        scrolled.applied_scroll_offset(&path),
        Some(ScrollOffset { x: 30.0, y: 0.0 })
    );
    assert_eq!(scrolled.applied_scroll_offset(&[9, 9]), None);

    let hidden_sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 50px; height: 40px; overflow: hidden; }
        .tall { width: 80px; height: 100px; flex-shrink: 0; }
    " };
    let mut hidden_offsets = BTreeMap::new();
    hidden_offsets.insert(path, ScrollOffset { x: 10.0, y: 10.0 });
    let hidden = compute_layout_with_scroll_offsets(&view_node, &hidden_sheet, viewport(), &hidden_offsets);
    assert_eq!(hidden.applied_scroll_offset(&path), None);
    assert_eq!(
        node_by_id(&hidden, "tall").border_box,
        node_by_id(&base, "tall").border_box
    );
}
```

- [x] 在同一文件补充 `compute_layout` 与空偏移显式入口逐项相等、非有限/无穷/`f32::MAX`/零范围归一化、以及滚动后 `children`/`source_path`/节点 ID/`stacking_order`/容器自身坐标与兄弟坐标不变测试。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_scroll_container
```

**预期：** 编译失败，提示 `compute_layout_with_scroll_offsets`、`ScrollOffset`、`applied_scroll_offset` 尚不存在。

### Step 3：最小实现

- [x] 在 `rgui-lang/src/layout.rs` 为 `LayoutNode` 增加 `pub overflow: Overflow` 并在 `build_node`/`AppendNodeContext` 写入归一化样式中的 `overflow`；两处 `Overflow` 匹配先加入 `Scroll | Auto` 分支（滚动与裁剪在 Task 3 接入，先用零偏移与裁剪语义占位，不得留下不可达分支）。
- [x] 实现 `ScrollMetrics`、滚动范围扫描与 `normalize_scroll_axis`/`normalize_scroll_offset`，严格按非有限→负值→`MAX_LAYOUT_EXTENT`→`[0, max_scroll]` 顺序，累计使用 `f64`。
- [x] 将现有布局主体抽出为 `compute_layout_with_scroll_offsets`，`compute_layout` 以空映射调用；在 `LayoutTree` 保存 `applied_scroll_offsets` 并实现 `applied_scroll_offset`，非滚动节点与未知路径返回 `None`。滚动偏移此时只影响容器生效映射，不改正常流几何。
- [x] 在 `rgui-lang/src/lib.rs` 重导出 `compute_layout_with_scroll_offsets`、`ScrollOffset`；更新 `synthetic_tree` 等测试构造因新增 `overflow` 字段所需的 `Overflow::Visible`。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo test -p rgui-lang --test layout_scroll_container --test layout_tree --test layout_pipeline
```

**检查点：** 空偏移与 `compute_layout` 逐项一致；范围、钳制、未知键、非滚动忽略与 `f64` 安全归一化通过；正常流与节点身份字段未改变。

## Task 3：滚动后的最终几何、粘性、固定与裁剪

**Files:**

- 修改 `rgui-lang/src/layout.rs`
- 可新增私有模块 `rgui-lang/src/layout_scroll_numeric.rs`、`layout_scroll_container.rs`、`layout_scroll_sticky.rs`、`layout_scroll_clipping.rs`
- 修改 `rgui-lang/tests/layout_scroll_container.rs`
- 修改 `rgui-lang/tests/layout_sticky_positioning.rs`
- 修改 `rgui-lang/tests/layout_fixed_positioning.rs`
- 修改 `rgui-lang/tests/layout_relative_positioning.rs`
- 修改 `rgui-lang/tests/layout_absolute_positioning.rs`
- 修改 `rgui-lang/tests/layout_overflow_clipping.rs`
- 修改 `rgui-lang/tests/hit_testing.rs`

**Interfaces:**

- 固定最终几何顺序实现为单一视觉遍历：基础 `border_box` → 祖先滚动累计 → 相对偏移 → 粘性位移 → 最终 `border_box`/`content_box` → `clip_rect`/`visible`。关键私有数据与函数：

```rust
#[derive(Debug, Clone, Copy, Default)]
struct ScrollAccumulation { x: f64, y: f64 }

fn compute_scrolled_base_borders(
    tree: &LayoutTree,
    visual_meta: &[NodeVisualMeta],
    scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> Vec<Rect>;

fn precompute_sticky_displacements(
    tree: &LayoutTree,
    visual_meta: &[NodeVisualMeta],
    viewport: Rect,
    scrolled_base: &[Rect],
    scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> Vec<VisualDisplacement>;
```

- 阶段顺序固定：`build` 基础几何 → 计算滚动范围与归一化偏移 → `compute_scrolled_base_borders` → `precompute_sticky_displacements` → `apply_visual_geometry` → `apply_stacking_order`。
- 滚动后基础几何：按先序传递祖先滚动累计；`Position::Fixed` 节点清空累计并重置裁剪基准为目标视口；普通节点基础盒平移祖先累计，节点自身的 `Scroll`/`Auto` 偏移只加到其子节点的累计上，因此容器自身不因自身偏移移动。固定子树内部自有 `Scroll`/`Auto` 偏移从零累计独立生效。
- 粘性求解：对粘性节点，沿父链寻找最近 `Scroll`/`Auto` 祖先并在遇到 `Fixed` 边界时停止；存在时以该滚动容器滚动后基础 `border_box` 近似视口、节点滚动后基础 `border_box` 与父滚动后基础 `content_box` 作为约束；不存在时回退目标视口与未滚动正常流几何。复用 `sticky_active_inset`、`solve_sticky_axis` 的同轴优先级、百分比、空区间零位移与安全钳制。
- 最终视觉：`Hidden`、`Scroll`、`Auto` 均以节点最终视觉 `border_box` 裁剪非固定后代；`Visible` 不裁剪；节点自身不被自身裁剪；`Fixed` 的 `clip_rect` 来自重置后的目标视口基准；`content_box` 始终从最终 `border_box` 按 padding 内缩并钳制。`display_list` 与 `hit_test` 保持只消费最终字段。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/layout_scroll_container.rs` 添加嵌套滚动与固定隔离测试：

```rust
#[test]
fn nested_scroll_offsets_accumulate_and_fixed_subtrees_escape() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .outer { width: 50px; height: 50px; overflow: scroll; }
        .inner { width: 50px; height: 50px; overflow: auto; }
        .tall { width: 200px; height: 200px; flex-shrink: 0; }
        .fixed { position: fixed; left: 0px; top: 0px; width: 20px; height: 10px; }
        .fixed-scroll { position: fixed; left: 60px; top: 0px; width: 30px; height: 30px; overflow: auto; }
        .fixed-tall { width: 20px; height: 90px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="tall" class="tall" /></Column>
                <Panel id="fixed" class="fixed" />
            </Column>
            <Column id="fixed_scroll" class="fixed-scroll"><Panel id="fixed_tall" class="fixed-tall" /></Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let outer_path = node_by_id(&base, "outer").source_path.clone();
    let inner_path = node_by_id(&base, "inner").source_path.clone();
    let fixed_scroll_path = node_by_id(&base, "fixed_scroll").source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(outer_path, ScrollOffset { x: 0.0, y: 10.0 });
    offsets.insert(inner_path, ScrollOffset { x: 0.0, y: 20.0 });
    offsets.insert(fixed_scroll_path, ScrollOffset { x: 0.0, y: 15.0 });
    let tree = compute_layout_with_scroll_offsets(&view_node, &sheet, RenderTarget::new(100, 100), &offsets);
    assert!((node_by_id(&tree, "outer").border_box.y - 0.0).abs() <= 1e-3);
    assert!((node_by_id(&tree, "inner").border_box.y - (-10.0)).abs() <= 1e-3);
    assert!((node_by_id(&tree, "tall").border_box.y - (-30.0)).abs() <= 1e-3);
    assert!((node_by_id(&tree, "fixed").border_box.y - 0.0).abs() <= 1e-3);
    assert!((node_by_id(&tree, "fixed_tall").border_box.y - (-15.0)).abs() <= 1e-3);
}
```

- [x] 在 `rgui-lang/tests/layout_sticky_positioning.rs` 添加滚动粘性测试：滚动容器高 `50`、内容为 spacer `20` + sticky `10`（`top: 0px`）+ tail `100`，容器偏移 `y = 30` 后断言粘性 `border_box.y == 0.0`、仍被容器 `clip_rect` 约束；另加粘性位于 `Fixed` 子树且外部滚动容器不得影响其视口的断言。
- [x] 在 `rgui-lang/tests/layout_fixed_positioning.rs`、`layout_relative_positioning.rs`、`layout_absolute_positioning.rs`、`layout_overflow_clipping.rs`、`hit_testing.rs` 补充滚动与各定位组合、`Hidden`/`Scroll`/`Auto` 裁剪差异、容器自身不裁剪、越界节点 `visible = false`、显示命令 `Clip` 与 `clip_rect` 一致、裁剪区外不可命中的测试。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_scroll_container --test layout_sticky_positioning --test layout_fixed_positioning --test layout_relative_positioning --test layout_absolute_positioning --test layout_overflow_clipping --test hit_testing
```

**预期：** 新增测试失败：滚动偏移尚未进入最终几何，嵌套平移、滚动粘性、固定隔离与滚动裁剪断言不成立。

### Step 3：最小实现

- [x] 在 `layout.rs` 实现 `compute_scrolled_base_borders` 与固定边界重置，按 `source_path` 查偏移并在 `Fixed` 节点清空累计；`build_node` 与 `apply_visual_geometry` 的 `Overflow` 匹配加入 `Scroll | Auto` 裁剪分支。
- [x] 重构 `precompute_sticky_displacements` 接收滚动后基础几何与偏移表，沿父链定位最近有效滚动容器并在 `Fixed` 边界停止；按已批准顺序先算滚动后基础几何再算粘性再执行最终视觉累计。
- [x] 重写 `apply_visual_geometry` 传递祖先滚动累计（只进入后代）与相对/粘性视觉累计两个独立分量；`Fixed` 清空两者并重置裁剪基准；最终 `border_box` 使用「基础几何 + 祖先滚动 + 相对 + 粘性」一次成盒，`content_box`/`clip_rect`/`visible` 从最终盒派生；保持 `apply_stacking_order` 不变。
- [x] 确认 `display_list`/`hit_test` 未新增任何滚动或样式求解；`children`、`source_path`、节点 ID、`stacking_order` 与滚动前一致；更新 `synthetic_tree` 测试数据。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo test -p rgui-lang --test layout_scroll_container --test layout_sticky_positioning --test layout_fixed_positioning --test layout_relative_positioning --test layout_absolute_positioning --test layout_overflow_clipping --test hit_testing --test layout_stacking_contexts --test layout_pipeline
```

**检查点：** 嵌套累计、相对/绝对/粘性/固定组合、固定子树内部滚动、滚动粘性与裁剪/显示/命中一致；零偏移与既有 `Visible`/`Hidden` 基线无回归；所有最终几何有限且 `content_box` 不越出 `border_box`。

## Task 4：无窗口运行时滚轮与同步

**Files:**

- 修改 `rgui-runtime/src/input.rs`
- 修改 `rgui-runtime/src/runtime.rs`
- 修改 `rgui-runtime/tests/support/mod.rs`
- 新增 `rgui-runtime/tests/wheel_scroll.rs`

**Interfaces:**

```rust
pub enum InputEvent {
    PointerMove { position: Point },
    PointerPress { position: Point },
    PointerRelease { position: Point },
    KeyDown { key: Key, modifiers: Modifiers },
    KeyUp { key: Key, modifiers: Modifiers },
    Wheel { position: Point, delta: Point },
}
```

- `InteractionRuntime<M>` 新增私有字段 `sheet: StyleSheet`、`scroll_offsets: BTreeMap<Vec<usize>, ScrollOffset>`；`new` 与 `sync` 保存样式表并用 `compute_layout_with_scroll_offsets(&view, &sheet, target, &self.scroll_offsets)` 计算布局。
- 私有助手 `fn scroll_container_at(&self, start: LayoutNodeId) -> Option<LayoutNodeId>`：从命中节点自身开始沿 `parent` 查找归一化 `overflow` 为 `Scroll`/`Auto` 的节点。
- 滚轮处理算法：任一坐标非有限立即返回空且不改状态；`hit_test(position)` 取目标；沿父链找最近可滚动容器；无命中或无容器直接返回空且不改状态；以 `f64` 将有限 `delta` 累加到该 `source_path` 当前偏移，按安全上限归一化后调用显式滚动布局入口重算 `layout`，再把 `layout.applied_scroll_offset(path)` 写回 `scroll_offsets`；始终返回空消息，不改 `focus` 与 `pressed`。
- `sync` 清理规则：仅保留新布局中仍存在且 `overflow` 为 `Scroll`/`Auto` 的 `source_path` 键；移除消失或不再可滚动的键；保留键在新正常流范围内重新归一化并写入更新后的布局与映射。

### Step 1：先写失败测试

- [x] 在 `rgui-runtime/tests/support/mod.rs` 添加 `wheel(x, y, dx, dy)` 辅助函数并在 `rgui-runtime/tests/wheel_scroll.rs` 编写滚动、钳制、无效输入与状态测试：

```rust
mod support;

use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{style, view, ScrollOffset, ViewNode};
use rgui_runtime::InteractionRuntime;
use support::{invalid_points, TestEvent};

fn scroll_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; }
        .scroll { width: 60px; height: 40px; overflow: scroll; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; }
        .button { width: 30px; height: 20px; flex-shrink: 0; }
        .hidden { width: 30px; height: 30px; overflow: hidden; }
    " }
}

fn scroll_view() -> ViewNode<TestEvent> {
    view! {
        <Row class="root">
            <Column id="scroll" class="scroll"><Panel id="tall" class="tall" /></Column>
            <Column class="hidden"><Panel class="button" /></Column>
        </Row>
    }
}

fn wheel(x: f32, y: f32, dx: f32, dy: f32) -> rgui_runtime::InputEvent {
    rgui_runtime::InputEvent::Wheel { position: Point::new(x, y), delta: Point::new(dx, dy) }
}

#[test]
fn wheel_scrolls_nearest_container_and_clamps_within_range() {
    let sheet = scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(scroll_view(), &sheet, RenderTarget::new(120, 100));
    let path = runtime.layout().nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("scroll"))
        .unwrap()
        .source_path
        .clone();
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 15.0)).is_empty());
    assert_eq!(runtime.layout().applied_scroll_offset(&path), Some(ScrollOffset { x: 0.0, y: 15.0 }));
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 500.0)).is_empty());
    assert_eq!(runtime.layout().applied_scroll_offset(&path), Some(ScrollOffset { x: 0.0, y: 60.0 }));
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, -999.0)).is_empty());
    assert_eq!(runtime.layout().applied_scroll_offset(&path), Some(ScrollOffset { x: 0.0, y: 0.0 }));
}

#[test]
fn nonfinite_wheel_and_non_scroll_targets_leave_state_unchanged() {
    let sheet = scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(scroll_view(), &sheet, RenderTarget::new(120, 100));
    let before = runtime.layout().clone();
    for position in invalid_points() {
        assert!(runtime.dispatch(rgui_runtime::InputEvent::Wheel {
            position,
            delta: Point::new(0.0, 10.0),
        }).is_empty());
    }
    assert!(runtime.dispatch(wheel(10.0, 10.0, f32::NAN, 10.0)).is_empty());
    assert!(runtime.dispatch(wheel(90.0, 10.0, 0.0, 10.0)).is_empty());
    assert_eq!(runtime.layout(), &before);
}
```

- [x] 在同一文件添加：命中容器自身与后代都滚动最近容器、无命中不改变状态、`Wheel` 不触发点击且保留按下次态（按钮在滚动容器外）、焦点不变、`sync` 保留仍可滚动路径并清除消失或改为 `Hidden` 的路径、相同脚本在两个独立运行时实例重放结果一致。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-runtime --test wheel_scroll
```

**预期：** 编译失败，提示 `InputEvent::Wheel` 尚无该变体或运行时缺少滚动状态与布局入口调用。

### Step 3：最小实现

- [x] 在 `rgui-runtime/src/input.rs` 添加 `Wheel { position: Point, delta: Point }`，保持 `Debug + Clone + Copy + PartialEq` 与既有事件不变；在 `rgui-runtime/tests/support/mod.rs` 保留 `wheel` 辅助函数。
- [x] 在 `rgui-runtime/src/runtime.rs` 为 `InteractionRuntime` 增加 `sheet` 与 `scroll_offsets`，`new`/`sync` 改用 `compute_layout_with_scroll_offsets`；`sync` 按新布局 `source_path` 与 `overflow` 过滤旧键并在重算后写回归一化结果；保留焦点匹配规则与 `revision`/`pressed` 清理逻辑。
- [x] 在 `dispatch` 实现 `InputEvent::Wheel`：先校验 `position`/`delta` 全部有限，再命中目标、沿父链找最近 `Scroll`/`Auto` 容器，使用 `f64` 累加并钳制后重算布局，保持返回空消息且不改 `focus`/`pressed`。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo test -p rgui-runtime
```

**检查点：** 滚轮有效/无效路径、钳制、状态隔离、同步保留/清理与确定性重放通过；既有指针、键盘、焦点与垂直切片运行时测试无回归。

## Task 5：完整测试矩阵与双后端一致性

**Files:**

- 修改 `rgui-lang/tests/layout_scroll_container.rs`
- 修改 `rgui-lang/tests/style_model.rs`、`style_macro.rs`
- 修改 `rgui-lang/tests/layout_sticky_positioning.rs`、`layout_fixed_positioning.rs`、`layout_relative_positioning.rs`、`layout_absolute_positioning.rs`
- 修改 `rgui-lang/tests/layout_overflow_clipping.rs`、`hit_testing.rs`、`layout_stacking_contexts.rs`
- 修改 `rgui-runtime/tests/wheel_scroll.rs`
- 修改 `apps/rgui-vertical-slice/tests/vertical_slice.rs`

**Interfaces:**

- 新增测试统一使用公开 API：`Overflow`、`ScrollOffset`、`compute_layout_with_scroll_offsets`、`LayoutTree::applied_scroll_offset`、`LayoutNode::overflow`、`InputEvent::Wheel`、`InteractionRuntime::{new, sync, dispatch, layout}`；不引入测试专用生产旁路。
- GPU 测试仅接受显式 `Err(RenderError::GpuUnavailable(reason))` 作为跳过条件，打印含 `SKIP` 的原因并返回；其他 GPU 错误必须 panic；CPU/GPU 比较断言 `max_diff <= 3` 且目标尺寸一致。
- 双后端滚动场景构造单一 `DisplayList`，覆盖正常流滚动、嵌套滚动、滚动中粘性、固定逃逸、裁剪与 `z-index` 组合，分别由 `CpuRenderer` 与 `GpuRenderer` 消费。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/layout_scroll_container.rs` 完成矩阵：零偏移兼容、未知键忽略、`Hidden`/`Visible` 忽略、负值/非有限/极端/零范围钳制、正常流尺寸与兄弟/父子/`source_path`/ID/`stacking_order` 不变量、嵌套累计、容器自身不移动、相对/绝对/粘性后代平移与固定子树隔离、固定子树内部滚动、完全/部分越界、空交集、全部最终几何有限且 `content_box` 不越出 `border_box`、重复布局逐项一致。
- [x] 在 `layout_sticky_positioning.rs`、`layout_fixed_positioning.rs`、`layout_relative_positioning.rs`、`layout_absolute_positioning.rs`、`layout_overflow_clipping.rs`、`hit_testing.rs`、`layout_stacking_contexts.rs` 完成组合矩阵：滚动粘性视口与父内容盒约束、粘性裁剪、固定逃逸且内部滚动、绝对包含块不因滚动改变、滚动与相对/粘性共同累计且回写不改变正常流、`Visible`/`Hidden`/`Scroll`/`Auto` 裁剪差异、命令 `Clip` 与 `clip_rect` 一致、裁剪外不可命中、`z-index`/层叠元数据不因滚动改变。
- [x] 在 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 添加滚动场景 CPU/GPU 一致性测试，可直接使用以下可编译模式：

```rust
#[test]
fn scrolled_overflow_scene_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::{RenderError, RenderTarget};
    use rgui_graphics_cpu::CpuRenderer;
    use rgui_graphics_gpu::GpuRenderer;
    use rgui_lang::{compute_layout_with_scroll_offsets, style, view, ScrollOffset, ViewNode};
    use std::collections::BTreeMap;

    let styles = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; background-color: #000000; }
        .scroll { width: 60px; height: 50px; overflow: scroll; background-color: #ff0000; }
        .tall { width: 60px; height: 120px; flex-shrink: 0; background-color: #00ff00; }
        .fixed { position: fixed; left: 70px; top: 10px; width: 20px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column class="scroll"><Panel class="tall" /></Column><Panel class="fixed" /></Row>
    };
    let base = rgui_lang::compute_layout(&view_node, &styles, RenderTarget::new(100, 100));
    let path = base.nodes().iter().find(|node| node.overflow == rgui_lang::Overflow::Scroll).unwrap().source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(path, ScrollOffset { x: 0.0, y: 30.0 });
    let tree = compute_layout_with_scroll_offsets(&view_node, &styles, RenderTarget::new(100, 100), &offsets);
    let list = tree.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(10, 10), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(80, 20), Some([0, 0, 255, 255]));
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU scrolled overflow scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu.rgba8.iter().zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right)).max().unwrap_or(0);
    assert!(max_diff <= 3, "scrolled overflow max channel diff: {max_diff}");
}
```

- [x] 在 `rgui-runtime/tests/wheel_scroll.rs` 补全运行时矩阵：命中容器自身/后代/祖先、无命中/无滚动祖先、非有限位置与增量、滚轮不点击不改焦点且不清按下次态、`sync` 保留/清理/重新钳制、同脚本双实例逐项一致。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_scroll_container --test layout_sticky_positioning --test layout_fixed_positioning --test layout_relative_positioning --test layout_absolute_positioning --test layout_overflow_clipping --test hit_testing --test layout_stacking_contexts
cargo test -p rgui-runtime --test wheel_scroll
cargo test -p rgui-vertical-slice --test vertical_slice
```

**预期：** 任何未覆盖或实现不完整的场景在此失败；修复实现后复跑，不允许删弱断言。

### Step 3：最小实现

- [x] 对照失败矩阵补齐 `layout.rs`（或拆分后的滚动模块）与运行时逻辑；仅修复已批准规格覆盖的行为，不引入未批准功能。
- [x] 确认 CPU/GPU 场景使用同一 `DisplayList`、容差 `max_diff <= 3`、GPU 跳过必须来自 `RenderError::GpuUnavailable` 并打印 `SKIP`；避免在测试中静默吞掉其他错误。
- [x] 检查所有极端数值与重复布局测试均使用 `f64` 中间精度与安全上限，无 panic、无 `NaN`/无穷、无负宽高与越界 `content_box`。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test -p rgui-lang
cargo test -p rgui-runtime
cargo test -p rgui-vertical-slice
```

**检查点：** 完整测试矩阵全部通过；GPU 可用时双后端一致性实测通过，不可用时仅显式 `GpuUnavailable` 跳过并打印原因；无回归。

## Task 6：文档、审查与质量门禁

**Files:**

- 修改 `docs/language-subset.md`
- 修改 `docs/layout-geometry.md`
- 修改 `docs/architecture.md`
- 修改 `docs/framework-blueprint.md`（第 6.1/6.4 节、成熟度表与版本表，推进到 `1.10`，日期 `2026-12-30`）
- 修改 `docs/verification.md`
- 新增 `docs/superpowers/reviews/2026-12-30-layout-scroll-container-foundation-review.md`
- 新增 `docs/superpowers/reviews/2026-12-30-layout-scroll-container-foundation-consistency.md`

**Interfaces:**

- 文档必须准确记录：四变体 `Overflow`、`overflow: visible|hidden|scroll|auto` 编译期语法、`ScrollOffset` 与 `compute_layout_with_scroll_offsets`、按稳定 `source_path` 的滚动范围与归一化顺序、最终几何固定顺序、嵌套累计、容器自身不移动、`Hidden` 只裁剪、`Scroll`/`Auto` 裁剪与滚动、滚动后粘性视口/父内容盒、固定逃逸与固定子树内部滚动、`Wheel` 事件与 `sync` 清理规则、CPU/GPU 验证证据与版本 `1.10`。
- 文档必须明确仍未实现：滚动条绘制/占位、惯性/平滑动画/吸附、滚动事件绑定或消息、滚轮加速/平台映射/滚动链、分轴 `overflow-x`/`overflow-y`、完整 CSS 滚动包含块条件、`clip-path`、`transform`/`translate`、grid、增量布局、跨修订稳定节点身份、原生窗口/IME/pointer capture/异步调度/完整无障碍。
- 审查记录只写真实发现、修复与复跑结果；一致性复核逐条映射已批准规格到实现、测试与文档证据，不预填通过结论。

### Step 1：先写文档验收检查与失败断言

- [x] 在 `rgui-lang/tests/layout_scroll_container.rs` 末尾加入最终公开契约冒烟测试，确保文档阶段仍以可执行测试守住公开 API：

```rust
#[test]
fn scroll_foundation_public_contract_smoke_test() {
    let sheet = style! { ".root { width: 80px; height: 60px; } .scroll { overflow: auto; }" };
    let view_node: ViewNode<()> = view! { <Column class="root"><Column id="s" class="scroll" /></Column> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(80, 60));
    let node = node_by_id(&tree, "s");
    assert_eq!(node.overflow, rgui_lang::Overflow::Auto);
    assert_eq!(tree.applied_scroll_offset(&node.source_path), Some(ScrollOffset::default()));
}
```

- [x] 运行文档缺口检查并记录当前仍缺少的内容：

```bash
rg -n "Overflow|overflow|ScrollOffset|compute_layout_with_scroll_offsets|滚动容器|1\.9|1\.10|未实现" docs/language-subset.md docs/layout-geometry.md docs/architecture.md docs/framework-blueprint.md docs/verification.md
```

**预期：** 文档仍把滚动容器/滚动偏移列为未实现或版本仍为 `1.9`；新增冒烟测试此时应已通过 Task 1–4 的实现（若失败，先修复再继续文档）。

### Step 2：运行基线测试与审查准备

```bash
cargo test -p rgui-lang --test layout_scroll_container --test style_model --test style_macro
cargo test -p rgui-runtime --test wheel_scroll
openspec validate layout-scroll-container-foundation --strict --no-interactive
```

**预期：** 任务实现测试与规格结构检查通过；记录真实测试数量与命令输出用于审查和 `docs/verification.md`。

### Step 3：更新文档与完成审查

- [x] 更新 `docs/language-subset.md`：记录 `Overflow` 四变体、`style!` 小写语法与失败规则、`ScrollOffset` 公开类型及派生、根模块重导出、样式级联保持。
- [x] 更新 `docs/layout-geometry.md`：写明滚动范围正常流快照、排除规则、逐轴公式、归一化顺序、最终几何六步顺序、嵌套累计、容器自身不移动、滚动粘性约束、固定隔离、裁剪/显示/命中与 `f64` 安全钳制，标注边框盒近似与所有非目标。
- [x] 更新 `docs/architecture.md`：说明样式/宏层、基础布局、滚动范围与偏移归一化、滚动后基础几何与粘性预计算、最终视觉累计、显示/命中共享真值，以及运行时 `Wheel`/`sync` 状态流。
- [x] 更新 `docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度表与版本表：把滚动容器基础标记为已实现，版本推进到 `1.10`、日期 `2026-12-30`，并列出未实现边界。
- [x] 更新 `docs/verification.md`：仅写入实际执行的命令、真实通过/跳过结果、CPU/GPU 状态、测试数量与证据路径，不编造未运行结果。
- [x] 执行 ECC 代码审查与 `security-review`：核对数值边界/钳制/`f64`、快照只读性、固定隔离、裁剪与命中一致性、`Wheel` 状态隔离、`sync` 清理、无 `unsafe`/新依赖/反向边；将发现、修复与复跑结果写入 `docs/superpowers/reviews/2026-12-30-layout-scroll-container-foundation-review.md`。
- [x] 对照全部 11 个规格文件逐条复核实现、测试、文档与蓝图，把证据与结论写入 `docs/superpowers/reviews/2026-12-30-layout-scroll-container-foundation-consistency.md`；只在任务真实完成后更新 `tasks.md` 复选框与验证证据。到达交付门禁后停止，等待人工批准；`openspec-sync-specs` 与归档仅在后续明确批准后执行。

### Step 4：运行最终质量门禁并记录

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-scroll-container-foundation --strict --no-interactive
git diff --check
```

**检查点：** 全部命令真实通过并记录；ECC 审查与 `security-review` 无未解决发现；一致性复核逐条覆盖 11 个规格；文档与版本 `1.10` 只描述已实现能力并准确列出剩余边界；未自行同步规格、归档、提交、创建分支或推送。
