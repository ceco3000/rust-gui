# Overflow::Clip 与静态裁剪边距基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 必须按本计划逐任务执行 TDD：先加入失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不得模拟批准、不得改写已批准规格，也不得跳过任何人工门禁。

**Goal / 目标：** 在保持既有 `Overflow` 四变体行为、`Style.overflow`、`ScrollOffset`、`compute_layout`、`compute_layout_with_scroll_offsets`、单个 `Rect` 型 `clip_rect`、显示列表、命中测试与 CPU/GPU 像素基线兼容的前提下，交付第五变体 `Overflow::Clip` 与基础 `overflow-clip-margin`：公开并独立级联样式字段，在 `style!` 编译期解析受限砖石语法，实现不滚动的静态裁剪身份，只对有效 `Clip` 轴扩展最终裁剪区间，并将扩展区间纳入嵌套交集、视口、相对/绝对/粘性/固定定位、显示、命中、运行时滚轮隔离与双后端一致性验证，最后把文档推进到版本 `1.12`。

**Architecture / 架构：** `rgui-lang/src/style.rs` 扩展公开五变体与 `Style.overflow_clip_margin`，在 `Style::apply_over` 中把裁剪边距作为独立长属性级联。`rgui-macros/src/css.rs` 在编译期接受小写 `clip` 与无符号有限像素边距，展开公开字段，不引入运行期解析。`rgui-lang/src/layout.rs` 将 `overflow_clip_margin` 归一化后暴露为 `LayoutNode` 权威字段，把兼容投影优先级更新为 `Visible < Clip < Hidden < Auto < Scroll`；`ClipAxes::clipped_by` 仅在轴模式为 `Clip` 时用 `f64` 向两端扩展最终视觉边框盒区间，并与继承裁剪、视口及其他祖先逐轴求交。`Clip` 继续依靠 `is_scrollable_overflow` 的显式 `Scroll | Auto` 判定，自动排除在滚动范围、滚动键、滚轮祖先与粘性同轴参考之外。`apply_visual_geometry` 写出的 `clip_rect` 仍是显示与命中的唯一裁剪几何。`rgui-runtime/src/runtime.rs` 保持公开状态形状，通过测试锁定 `Clip` 路径不产生滚轮更新且 `sync` 正确移除或按轴钳制滚动键。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-runtime`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；使用 `trybuild`、集成测试和离屏 CPU/GPU 渲染。不新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT、动态解释器或 tracing GC。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

**Spec / 规格：**

- `openspec/changes/layout-overflow-clip-foundation/proposal.md`
- `openspec/changes/layout-overflow-clip-foundation/design.md`
- `openspec/changes/layout-overflow-clip-foundation/tasks.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-overflow-clip/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-overflow-clipping/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-scroll-container/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-per-axis-overflow/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-absolute-positioning/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-fixed-positioning/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/layout-sticky-positioning/spec.md`
- `openspec/changes/layout-overflow-clip-foundation/specs/headless-interaction-runtime/spec.md`

## Global Constraints

- 在 `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、宏、测试、`Cargo.toml` 或实现文档。
- 不修改已批准的 proposal、design、规格或验收标准。实现与规格发生冲突时停止并请求重新确认规格，不得用代码静默改变契约。
- 首次编辑任一 Rust 源文件前，必须先加载 ECC `rust-patterns` 与 `rust-testing`；完成实现后加载 ECC `security-review` 并审查数值边界、状态隔离、依赖方向、无 `unsafe` 与无运行期解析器。
- `Overflow` 必须公开并重导出 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto`，保持 `Debug + Clone + Copy + PartialEq + Eq`；既有变体名称与行为不变。
- `Style` 新增 `pub overflow_clip_margin: Option<f32>`，默认 `None`；`apply_over` 必须执行 `other.overflow_clip_margin.or(self.overflow_clip_margin)`，任何 `overflow`、`overflow-x`、`overflow-y` 声明均不得重置它。
- `LayoutNode` 新增 `pub overflow_clip_margin: f32`，默认 `0.0`；布局只从归一化的逐轴 `overflow_x`/`overflow_y` 权威字段读取模式，`LayoutNode.overflow` 只作兼容投影。
- `style!` 大小写敏感接受五个溢出关键字；`overflow-clip-margin` 只接受至少一个 ASCII 数字、至多一个小数点、可选小写 `px` 后缀的有限非负值，裸数字按像素解释。所有非法边距错误必须包含 `overflow-clip-margin` 属性语境。
- 只对轴模式为 `Clip` 的边界应用标量边距，向两端各扩展一次；`Visible` 不裁剪，`Hidden`/`Scroll`/`Auto` 不扩展。扩展、交集与空交集归一化必须在 `f64` 中安全执行且不改变布局几何。
- `Clip` 在所有滚动相关入口只作为静态裁剪处理：最大滚动范围为零，不进入滚动偏移累计、滚动键、滚轮祖先、`source_path` 保留条件或粘性同轴滚动参考。
- `clip_rect` 是唯一公开裁剪几何；`display_list` 与 `hit_test` 不得重新解释 `Clip`、重新扩展边距或重新执行定位求解。
- 保留既有公开入口签名、单 `Rect` 裁剪结构、`ScrollOffset` 形状、旧四变体、默认样式、零偏移与 CPU/GPU 基线；不实现 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`/scroll coupling、`transform`/`translate`、grid、文本测量、增量布局、原生窗口、IME、pointer capture 或完整无障碍。
- 本计划中的每一步都必须从 `- [ ]` 开始；只有实际执行并验证通过后才可在执行阶段更新对应状态，禁止预先勾选。

## Task 1：公开五变体、裁剪边距字段与独立级联

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/style_model.rs`

**Interfaces:**
- Consumes: 现有 `Overflow`、`Style`、`Style::apply_over`、`StyleSheet::merge/resolve` 与 `aggregate_overflow`。
- Produces: `Overflow::Clip`、`Style.overflow_clip_margin: Option<f32>`、独立边距级联，以及新增枚举后保持库可编译的五变体强度匹配。

- [x] 在 `rgui-lang/tests/style_model.rs` 先扩展公开契约测试，并新增以下级联测试：

```rust
#[test]
fn overflow_clip_margin_defaults_and_cascades_independently() {
    assert_overflow_traits::<Overflow>();
    assert_eq!(Style::default().overflow_clip_margin, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base"],
        ancestors: &[],
    };
    let base = StyleSheet::new(vec![StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow: Some(Overflow::Hidden),
            overflow_clip_margin: Some(12.0),
            ..Style::default()
        },
    }]);
    let overflow_override = StyleSheet::new(vec![StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow: Some(Overflow::Visible),
            overflow_x: Some(Overflow::Clip),
            ..Style::default()
        },
    }]);
    let merged_overflow = StyleSheet::merge([base.clone(), overflow_override]).resolve(&query);
    assert_eq!(merged_overflow.overflow, Some(Overflow::Visible));
    assert_eq!(merged_overflow.overflow_x, Some(Overflow::Clip));
    assert_eq!(merged_overflow.overflow_y, None);
    assert_eq!(merged_overflow.overflow_clip_margin, Some(12.0));

    let margin_override = StyleSheet::new(vec![StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow_clip_margin: Some(4.0),
            ..Style::default()
        },
    }]);
    let merged_margin = StyleSheet::merge([base, margin_override]).resolve(&query);
    assert_eq!(merged_margin.overflow, Some(Overflow::Hidden));
    assert_eq!(merged_margin.overflow_clip_margin, Some(4.0));
}
```

- [x] 将既有 `overflow_is_public_reexported_and_defaults_to_none` 与 `overflow_and_scroll_offset_are_public_typed_values` 的枚举数组扩展到五个变体，并断言 `Style::default().overflow_clip_margin == None`。
- [x] 运行 `cargo test -p rgui-lang --test style_model`，确认按预期编译失败，错误指出缺少 `Overflow::Clip` 与 `Style.overflow_clip_margin`。
- [x] 在 `rgui-lang/src/style.rs` 将 `Overflow` 按 `Visible, Clip, Hidden, Scroll, Auto` 扩展，保持既有 derive 不变；在 `Style.overflow_y` 后新增 `pub overflow_clip_margin: Option<f32>`。
- [x] 在 `Style::apply_over` 的溢出合并分支外加入独立级联：

```rust
self.overflow_clip_margin = other.overflow_clip_margin.or(self.overflow_clip_margin);
```

- [x] 为保持新增变体后库可编译，将 `rgui-lang/src/layout.rs` 中 `aggregate_overflow::strength` 更新为五变体：`Visible => 0`、`Clip => 1`、`Hidden => 2`、`Auto => 3`、`Scroll => 4`；不得加入兜底通配符掩盖后续穷尽匹配。
- [x] 重新运行 `cargo test -p rgui-lang --test style_model` 与 `cargo check -p rgui-lang --lib`，预期全部通过且既有样式字段级联不回归。

## Task 2：扩展 `style!` 的 Clip 与裁剪边距编译期语法

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_overflow_x.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_overflow_x.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_case.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_x_clip_case.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_y_clip_token.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_empty.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_negative.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_plus.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_percent.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_exponent.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_nan.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_infinite.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_uppercase_unit.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_content_box.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_padding_box.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_inner_space.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_multiple_dots.rs` 与对应 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip_margin_extra_token.rs` 与对应 `.stderr`

**Interfaces:**
- Consumes: `StyleSpec`、`apply_declaration`、`parse_overflow`、`parse_pixel_length`、`expand_style` 与 `expand_overflow`。
- Produces: 精确小写 `clip` 的编译期解析；受限 `overflow-clip-margin` 像素语法；带属性语境诊断；无运行期解析。

- [x] 先在 `rgui-lang/tests/style_macro.rs` 追加以下合法折叠测试：

```rust
#[test]
fn style_macro_expands_clip_and_clip_margin_in_source_order() {
    let sheet = style! { "
        .shorthand { overflow: clip; overflow-clip-margin: 12.5px; }
        .axes { overflow-x: clip; overflow-y: clip; overflow-clip-margin: 4; }
        .zero { overflow-clip-margin: 0; }
        .fold { overflow: auto; overflow-y: clip; overflow: visible; overflow-x: clip; }
        .repeated { overflow-clip-margin: 3; overflow-clip-margin: 7.5px; }
    " };

    assert_eq!(sheet.rules()[0].style.overflow, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[0].style.overflow_clip_margin, Some(12.5));
    assert_eq!(sheet.rules()[1].style.overflow_x, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[1].style.overflow_y, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[1].style.overflow_clip_margin, Some(4.0));
    assert_eq!(sheet.rules()[2].style.overflow_clip_margin, Some(0.0));
    assert_eq!(sheet.rules()[3].style.overflow, Some(Overflow::Visible));
    assert_eq!(sheet.rules()[3].style.overflow_x, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[3].style.overflow_y, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[4].style.overflow_clip_margin, Some(7.5));
}
```

- [x] 在 `rgui-lang/tests/ui/pass/style_valid.rs` 加入 `overflow: clip`、`overflow-x: clip`、`overflow-y: clip`、`overflow-clip-margin: 0`、`4`、`12.5px` 与重复声明；用 `apply_patch` 删除两个已非法的旧失败夹具及对应 `.stderr`。
- [x] 运行 `cargo test -p rgui-lang --test style_macro`，确认按预期编译失败，原因是不支持 `clip` 与 `overflow-clip-margin`。
- [x] 在 `rgui-macros/src/css.rs` 为 `StyleSpec` 增加 `overflow_clip_margin: Option<f32>`，为 `OverflowSpec` 增加 `Clip`；`parse_overflow` 增加 `"clip" => Ok(OverflowSpec::Clip)`；`apply_declaration` 增加 `"overflow-clip-margin"` 声明且不得触碰任何 overflow 字段。
- [x] 新增 `parse_clip_margin(&self, value: &str) -> syn::Result<f32>`：先用 `strip_suffix("px").unwrap_or(value)` 得到数字部分，校验非空、仅 ASCII 数字与至多一个 `.`、至少一个 ASCII 数字；随后 `parse::<f32>()` 并拒绝非有限或负值；所有错误统一为 `非法 overflow-clip-margin 值 '{value}'`，零值归一化为 `0.0`。不得先解析再放宽字符格式。
- [x] 在 `expand_style` 中生成 `overflow_clip_margin` 字段并在 `expand_overflow` 中把 `Clip` 展开为 `rgui_lang::Overflow::Clip`。
- [x] 运行 `cargo test -p rgui-lang --test style_macro` 与 `cargo test -p rgui-lang --test compile_fail`，确认合法用例通过且旧失败夹具已迁移。
- [x] 用 `apply_patch` 新增上述 15 个非法夹具，分别覆盖：`overflow: Clip`、`overflow-x: CLIP`、`overflow-y: clip extra`；空边距、`-1px`、`+4px`、`10%`、`1e2px`、`NaN`、`infinite`、`4PX`、`content-box`、`padding-box`、`10 px`、`1.2.3px`、`4px extra`。
- [x] 首次运行 `cargo test -p rgui-lang --test compile_fail`，确认因缺少新 `.stderr` 而失败；随后运行 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 生成快照，逐项检查边距错误均含 `overflow-clip-margin` 属性语境且 Clip 错误指出对应属性与非法值。
- [x] 再运行 `cargo test -p rgui-lang --test compile_fail`，预期全部通过。

## Task 3：归一化布局字段、五变体投影与 Clip 区间扩展核心

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_scroll_container.rs`
- Create: `rgui-lang/tests/layout_overflow_clip.rs`

**Interfaces:**
- Consumes: `NormalizedStyle::from_style`、`normalize_length`、`ClipInterval`、`ClipAxes::clipped_by`、`NodeVisualMeta`、`LayoutBuilder::append_node` 与 `LayoutBuilder::build_node`。
- Produces: 公开归一化 `LayoutNode.overflow_clip_margin`；`ClipInterval::expanded_by(f64)`；带边距参数且仅扩展 `Clip` 轴的 `ClipAxes::clipped_by`；五变体兼容聚合投影；所有 `Overflow` 穷尽匹配适配。

- [x] 先在新文件 `rgui-lang/tests/layout_overflow_clip.rs` 添加布局模型测试：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Overflow, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn layout_node_exposes_clip_margin_and_five_variant_projection() {
    let sheet = style! { "
        .root { width: 200px; height: 140px; align-items: flex-start; flex-direction: column; }
        .cxv { width: 20px; height: 20px; overflow-x: clip; overflow-y: visible; flex-shrink: 0; }
        .vxc { width: 20px; height: 20px; overflow-x: visible; overflow-y: clip; flex-shrink: 0; }
        .cxh { width: 20px; height: 20px; overflow-x: clip; overflow-y: hidden; flex-shrink: 0; }
        .cxs { width: 20px; height: 20px; overflow-x: clip; overflow-y: scroll; flex-shrink: 0; }
        .margin { width: 20px; height: 20px; overflow: clip; overflow-clip-margin: 12px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="cxv" class="cxv" />
            <Panel id="vxc" class="vxc" />
            <Panel id="cxh" class="cxh" />
            <Panel id="cxs" class="cxs" />
            <Panel id="margin" class="margin" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 140));
    let cxv = node_by_id(&tree, "cxv");
    let vxc = node_by_id(&tree, "vxc");
    let cxh = node_by_id(&tree, "cxh");
    let cxs = node_by_id(&tree, "cxs");
    let margin = node_by_id(&tree, "margin");

    assert_eq!((cxv.overflow_x, cxv.overflow_y, cxv.overflow), (Overflow::Clip, Overflow::Visible, Overflow::Clip));
    assert_eq!((vxc.overflow_x, vxc.overflow_y, vxc.overflow), (Overflow::Visible, Overflow::Clip, Overflow::Clip));
    assert_eq!((cxh.overflow_x, cxh.overflow_y, cxh.overflow), (Overflow::Clip, Overflow::Hidden, Overflow::Hidden));
    assert_eq!((cxs.overflow_x, cxs.overflow_y, cxs.overflow), (Overflow::Clip, Overflow::Scroll, Overflow::Scroll));
    assert_eq!(tree.nodes()[0].overflow_clip_margin, 0.0);
    assert_eq!(margin.overflow_clip_margin, 12.0);
}
```

- [x] 在 `rgui-lang/src/layout.rs` 的 `#[cfg(test)] mod tests` 先追加失败单元测试，锁定 `ClipInterval::expanded_by` 的正常扩展、零边距与空区间行为。
- [x] 运行 `cargo test -p rgui-lang --test layout_overflow_clip` 与 `cargo test -p rgui-lang --lib clip_interval_expansion`，确认按预期编译失败，错误指出缺少 `LayoutNode.overflow_clip_margin`、`Overflow::Clip` 穷尽分支或 `ClipInterval::expanded_by`。
- [x] 在 `NormalizedStyle` 增加 `overflow_clip_margin: f32`，`from_style` 使用 `normalized_length(style.overflow_clip_margin)`；在 `LayoutNode` 的 `overflow_y` 后新增 `pub overflow_clip_margin: f32`；在 `NodeVisualMeta` 增加同名字段。
- [x] 在 `LayoutBuilder::append_node` 写入 `overflow_clip_margin: norm.overflow_clip_margin` 并把同值复制到 `visual_meta`；在 `synthetic_node` 构造器补充 `overflow_clip_margin: 0.0`。
- [x] 确认 `aggregate_overflow` 保留 Task 1 的五变体强度顺序；对 `rgui-lang/tests/layout_scroll_container.rs` 的 `scroll_scene` 穷尽 `match` 增加 `Overflow::Clip => ("clip", "tall")` 及对应的样式/视图分支，不得误改既有 `Auto`/`Hidden` 分支。
- [x] 在 `ClipInterval` 实现以下纯函数，并在 `clipped_by` 之前完成单元测试：

```rust
fn expanded_by(self, margin: f64) -> Self {
    if !self.is_positive() || !margin.is_finite() || margin <= 0.0 {
        return self;
    }
    let margin = margin.min(f64::from(MAX_LAYOUT_EXTENT));
    let start = self.start - margin;
    let end = self.end + margin;
    if start.is_finite() && end.is_finite() && end > start {
        Self { start, end }
    } else {
        Self::empty()
    }
}
```

- [x] 将 `ClipAxes::clipped_by` 签名扩展为 `clipped_by(self, border_box: Rect, overflow_x: Overflow, overflow_y: Overflow, overflow_clip_margin: f32)`，按轴分支：`Visible` 保持继承区间；`Clip` 使用 `ClipInterval::from_axis(...).expanded_by(margin)` 后与继承区间求交；`Hidden | Scroll | Auto` 只与未扩展边框区间求交。`margin` 必须通过 `f64::from(normalize_length(overflow_clip_margin))` 取得。
- [x] 在 `LayoutBuilder::build_node` 与 `apply_visual_geometry` 两处传递归一化边距：前者更新初始 `ancestor_clip.clipped_by(..., norm.overflow_clip_margin)`，后者更新最终权威 `effective_clip.clipped_by(..., meta.overflow_clip_margin)`；不得在 `display_list` 或 `hit_test` 增加任何扩展逻辑。
- [x] 重新运行 `cargo test -p rgui-lang --test layout_overflow_clip`、`cargo test -p rgui-lang --lib clip_interval_expansion` 与 `cargo test -p rgui-lang --test layout_scroll_container`，预期全部通过。

## Task 4：锁定 Clip 静态裁剪、定位组合与显示/命中一致语义

**Files:**
- Modify: `rgui-lang/tests/layout_overflow_clip.rs`
- Modify: `rgui-lang/src/layout.rs`（仅在新增测试暴露缺口时修正共享裁剪路径）
- Modify: `rgui-lang/tests/hit_testing.rs`（仅在需要覆盖共享命中回归时追加断言）

**Interfaces:**
- Consumes: 五变体 `Overflow`、`LayoutNode.overflow_clip_margin`、`ClipAxes::clipped_by`、`LayoutTree::display_list` 与 `LayoutTree::hit_test`。
- Produces: `Clip` 的静态裁剪身份在混合轴、嵌套裁剪、相对/绝对/粘性/固定组合与空交集中均只经最终 `clip_rect` 生效的回归测试与必要修正。

- [x] 先在 `rgui-lang/tests/layout_overflow_clip.rs` 增加 `clip_margin_expands_only_valid_clip_axes_across_five_variants`，构造 `Clip+Visible`、`Clip+Hidden`、`Clip+Scroll`、`Clip+Auto`、`Clip+Clip` 五组等尺寸容器与溢出后代，断言只有 `Clip` 轴按边距扩展，其他轴保持未扩展边框盒区间，且 `overflow` 聚合投影遵循 `Visible < Clip < Hidden < Auto < Scroll`。
- [x] 追加 `clip_container_does_not_clip_itself_and_nested_clip_intervals_intersect_per_axis`，断言容器自身 `border_box`/`clip_rect` 不受自身 `Clip` 或边距影响；嵌套两个 `Clip` 容器依次扩展各自最终边框盒后逐轴求交，并同时与目标视口求交，结果不改变任一层布局几何或父子关系。
- [x] 追加 `relative_absolute_and_sticky_descendants_consume_clip_margin_after_visual_offsets`，覆盖相对定位、绝对定位与粘性节点在祖先 `Clip` 扩展区间内的可见裁剪；断言定位包含块、尺寸、原点、粘性求解结果和被裁后代完整 `border_box` 不因边距变化，且 `Clip` 节点不被选为粘性同轴滚动参考。
- [x] 追加 `fixed_subtrees_escape_ancestor_clip_margin_and_nested_fixed_resets_to_viewport`，让固定节点及其固定子树位于带大边距的 `Clip` 祖先内部且越过祖先边框，断言固定节点与固定子树以目标视口为裁剪基准，不受祖先 `Clip`/边距/滚动影响；再嵌套一层更靠内的固定节点，断言其再次将双轴裁剪区间重置为目标视口。
- [x] 追加 `fixed_node_own_clip_margin_still_clips_nonfixed_descendants`，断言固定节点自身或固定子树内部祖先设置的 `Clip` 与 `overflow-clip-margin` 仍按有效性逐轴裁剪内部非固定后代，而不会因固定边界的祖先隔离被错误跳过。
- [x] 追加 `display_commands_and_hit_test_share_final_clip_rect_with_clip_margin`，遍历所有 `DrawCommand::FillRect`/`StrokeRect`，按命令矩形匹配可见节点并断言每条命令的 `clip` 等于 `Some(Clip::new(node.clip_rect))`；再分别验证扩展区间内可命中、紧邻扩展边界外不可命中，且 `display_list` 与 `hit_test` 不得二次解释 `Clip` 或边距。
- [x] 追加 `empty_clipped_descendant_keeps_geometry_but_has_no_command_or_hit`，构造扩展后仍与视口或另一裁剪祖先无正面积交集的后代，断言 `clip_rect == Rect::new(0.0, 0.0, 0.0, 0.0)`、`visible == false`、完整 `border_box`/`parent`/`source_path` 保留、不生成对应绘制命令且不参与命中。
- [x] 运行 `cargo test -p rgui-lang --test layout_overflow_clip`，确认新增组合测试按预期暴露尚未贯通的定位/固定/命中路径；逐项定位到 `LayoutBuilder::build_node`、`apply_visual_geometry` 或共享最终几何求交处修复根因，不得在 `display_list` 或 `hit_test` 中添加裁剪解释分支。
- [x] 审查 `rgui-lang/src/layout.rs` 中所有 `clipped_by` 调用与固定边界分支，确保每个调用都传入对应归一化边距、`Visible` 不裁剪、`Hidden | Scroll | Auto` 不扩展、`Clip` 仅在对应轴扩展，且固定边界先重置双轴裁剪基准再应用目标视口与内部裁剪。
- [x] 运行 `cargo test -p rgui-lang --test layout_overflow_clip`、`cargo test -p rgui-lang --test layout_overflow_clipping`、`cargo test -p rgui-lang --test layout_per_axis_clipping` 与 `cargo test -p rgui-lang --test hit_testing`，确认静态裁剪、混合轴、定位、固定、显示与命中回归全部通过。

## Task 5：锁定运行时 Clip 非滚动身份与 sync 隔离

**Files:**
- Modify: `rgui-runtime/tests/wheel_per_axis.rs`
- Modify: `rgui-runtime/src/runtime.rs`（仅在新增测试暴露缺口时修正显式可滚动判定）

**Interfaces:**
- Consumes: `InteractionRuntime::dispatch(InputEvent::Wheel)`、`InteractionRuntime::sync`、`LayoutTree::applied_scroll_offset` 与 `is_scrollable_overflow` 的显式 `Scroll | Auto` 语义。
- Produces: 仅含 `Clip`/`Hidden`/`Visible` 的父链不产生滚轮更新，`sync` 仅在至少一个轴仍为 `Scroll`/`Auto` 时保留滚动键并逐轴钳制，非有限滚轮仍原子无副作用。

- [x] 先在 `rgui-runtime/tests/wheel_per_axis.rs` 追加 `wheel_with_only_clip_hidden_visible_ancestors_leaves_state_unchanged`，让命中目标位于 `Clip`、`Hidden` 与 `Visible` 祖先链内且没有 `Scroll`/`Auto` 祖先，记录布局、焦点并派发含正负分量的 `Wheel`，断言返回空消息且布局、焦点和全部实际生效偏移保持不变。
- [x] 追加 `sync_removes_scroll_keys_when_every_axis_becomes_clip_hidden_or_visible`，先对可滚动容器完成真实滚轮累计并确认存在非零生效偏移，再通过 `sync` 把 x/y 两轴改为 `Clip`/`Hidden`/`Visible` 组合，断言旧路径键被移除、`applied_scroll_offset` 不再返回非零偏移且后续滚轮仍为空消息。
- [x] 追加 `sync_retains_mixed_scroll_key_and_clamps_only_scrollable_axes`，覆盖 `Clip+Scroll`、`Auto+Clip` 两种同步结果：断言任一轴仍为 `Scroll`/`Auto` 时键保留，`Clip` 轴旧偏移归零，可滚动轴在真实滚动范围内钳制；再同步为仅 `Clip`/`Hidden` 后确认键整体移除。
- [x] 在现有非有限滚轮用例前后加入 `Clip` 祖先场景，派发 `NaN`、正负无穷坐标与增量的 `Wheel` 事件，断言始终空消息、不改变布局、焦点与滚动状态，不触发额外布局重算行为。
- [x] 运行 `cargo test -p rgui-runtime --test wheel_per_axis`，确认运行时隔离测试结果；若失败，仅在 `scroll_ancestor_at`、`sync` 或可滚动判定处保持显式 `Scroll | Auto` 分支并修复根因，不得让 `Clip` 进入滚动范围、滚轮路由、`source_path` 保留或粘性滚动参考。
- [x] 重新运行 `cargo test -p rgui-runtime --test wheel_per_axis` 与既有 `cargo test -p rgui-runtime`，确认运行时公开状态形状、四变体滚轮路由与同步行为无回归。

## Task 6：数值安全、重复布局与 CPU/GPU 双后端证明

**Files:**
- Modify: `rgui-lang/tests/layout_overflow_clip.rs`
- Modify: `rgui-lang/tests/layout_overflow_clipping.rs`（仅在补齐旧四变体与零偏移基线断言时追加）
- Create: `apps/rgui-vertical-slice/tests/clip_margin.rs`

**Interfaces:**
- Consumes: `normalize_length`、`normalized_length`、`ClipAxes::clipped_by`、`compute_layout`、`compute_layout_with_scroll_offsets`、`CpuRenderer::render` 与 `GpuRenderer::render`。
- Produces: 负值/非有限/超限边距、零视口、极端盒约束与五变体混合场景的有限确定性证据，以及 CPU/GPU 消费同一 `DisplayList` 的像素一致性测试。

- [x] 先在 `rgui-lang/tests/layout_overflow_clip.rs` 追加 `programmatic_clip_margin_is_normalized_for_negative_nan_infinite_and_huge_values`，通过 `StyleSheet`/`StyleRule` 直接构造 `Style { overflow_clip_margin: Some(value), overflow: Some(Overflow::Clip), ..Style::default() }`，覆盖负数、`f32::NAN`、正负无穷、`f32::MAX` 与大正有限值；断言对应 `LayoutNode.overflow_clip_margin` 分别为 `0.0` 或有限钳制值，所有 `border_box`/`content_box`/`clip_rect` 坐标与尺寸均有限且宽高非负。
- [x] 追加 `zero_viewport_extreme_box_constraints_and_mixed_five_variant_tree_are_finite_and_repeatable`，组合零尺寸视口、极端 `padding`/`min-width`/`max-width`/`min-height`/`max-height`、五变体混合轴、嵌套 `Clip` 大边距与定位后代；连续两次调用 `compute_layout` 并断言 `LayoutTree` 逐项相等，全部几何有限且非负宽高，不出现 panic。
- [x] 追加 `clip_margin_defaults_preserve_four_variant_and_zero_offset_baseline`，在同一旧四变体样式树上比较默认零边距、`compute_layout` 与空 `ScrollOffset` 的 `compute_layout_with_scroll_offsets`，断言逐项一致、默认样式节点 `overflow_clip_margin == 0.0`、`visible` 与 `clip_rect` 未改变。
- [x] 创建 `apps/rgui-vertical-slice/tests/clip_margin.rs`，构造包含背景色、边框、五变体混合轴、`overflow: clip` 边距扩展、嵌套 `Clip`、相对/绝对/粘性位移与固定逃逸子树的内存场景；从同一 `LayoutTree.display_list()` 分别交给 `CpuRenderer` 和 `GpuRenderer`，断言二者目标尺寸一致、帧缓冲长度一致、像素结果有限且最大通道差 `max_diff <= 3`。
- [x] 在 `apps/rgui-vertical-slice/tests/clip_margin.rs` 中沿用显式 GPU 不可用处理：仅当 `GpuRenderer::new()` 返回 `RenderError::GpuUnavailable(reason)` 时输出明确的 `SKIP` 诊断并结束 GPU 比较；其他初始化错误、渲染错误或像素超差必须使测试失败，不得静默回退 CPU。
- [x] 在 CPU/GPU 场景断言扩展后的裁剪区域确实改变可见像素覆盖：边距内已绘制、扩展外仍被裁剪，嵌套交集与固定子树逃逸后的覆盖符合 `LayoutNode.clip_rect`，从而证明双后端比较覆盖了本轮新增行为而非仅复跑旧画面。
- [x] 运行 `cargo test -p rgui-lang --test layout_overflow_clip`、`cargo test -p rgui-lang --test layout_overflow_clipping` 与 `cargo test -p rgui-vertical-slice --test clip_margin`，确认数值安全、重复布局与 CPU/GPU 场景全部通过；若出现几何不确定或像素越界，先定位归一化/扩展/求交根因再重跑。

## Task 7：同步文档到版本 1.12 并移除过期能力声明

**Files:**
- Modify: `docs/layout-geometry.md`
- Modify: `docs/language-subset.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`

**Interfaces:**
- Consumes: 已批准的规格、本轮实际实现与 Task 1–6 的真实测试结果。
- Produces: 版本 `1.12` 的布局几何、编译期语言、架构、框架蓝图与验证记录，清晰区分已实现基础能力与非目标。

- [x] 更新 `docs/layout-geometry.md` 的文档定位、对应规格与版本状态，说明 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}`、五变体聚合优先级 `Visible < Clip < Hidden < Auto < Scroll`、`Style.overflow_clip_margin` 与 `LayoutNode.overflow_clip_margin` 的默认/级联/归一化、`Clip` 不滚动且不建立滚动容器、边距仅扩展有效 `Clip` 轴、嵌套与视口逐轴求交、定位/固定组合以及 `clip_rect` 为显示和命中唯一几何来源。
- [x] 在该文公开 API、布局语义与非目标章节移除“`overflow: clip` 尚未实现”的过期声明，准确保留 `clip-path`、圆角精确裁剪、滚动条、惯性/平滑/吸附、滚动事件、完整 CSS `overflow-clip-margin` 与滚动耦合、`transform`/`translate`、grid、文本测量与增量布局等非目标。
- [x] 更新 `docs/language-subset.md` 的 `style!` 属性表与静态语法说明：`overflow`/`overflow-x`/`overflow-y` 大小写敏感接受五值并支持源码顺序折叠；`overflow-clip-margin` 仅接受无符号有限非负裸数字或小写 `px`，拒绝空值、符号、百分比、指数、非有限值、错误大小写、box 关键字、空格、多小数点与额外 token，并保留 `overflow-clip-margin` 属性语境诊断；同步更新诊断夹具清单与 `rgui-lang/tests/ui/pass/style_valid.rs` 覆盖说明。
- [x] 更新 `docs/architecture.md` 中语言层与布局层描述，记录五变体、独立裁剪边距级联、`Clip` 静态非滚动身份、共享最终 `clip_rect`、固定子树隔离与运行时仅将 `Scroll`/`Auto` 视为可滚动；移除“`overflow: clip` 尚未实现”的旧声明，保持下游 `DisplayList` 与 CPU/GPU 消费边界不变。
- [x] 更新 `docs/framework-blueprint.md` 基线日期为 `2026-12-31`，同步更新 6.1 分层能力、6.4 布局与几何、6.8 状态事件运行时以及成熟度差距/版本表；新增 `1.12` 版本行记录 `Overflow::Clip`、基础 `overflow-clip-margin`、静态非滚动隔离、五变体投影、固定/定位组合与双后端验证，并保留完整 CSS 裁剪、滚动系统、文本、grid、增量布局等差距。
- [x] 在全部实现与 Task 8 质量命令实际执行后，更新 `docs/verification.md` 追加本轮日期、范围、实际执行的每条验证命令与真实退出码/结果、CPU/GPU 实际是否可用及任何 `GpuUnavailable` 显式跳过原因、双后端通道差、OpenSpec 校验结果与未归档/门禁状态；不得预填未执行命令或虚构测试数字。
- [x] 检查五份文档与已批准规格的术语、API 名、默认值、优先级、语法边界和非目标一致，确认不再残留将 `Overflow` 描述为四变体或宣称 `overflow: clip` 未实现的当前态语句。

## Task 8：审查、质量门禁、证据登记与交付审批

**Files:**
- Create: `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-review.md`
- Create: `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-consistency.md`
- Modify: `openspec/changes/layout-overflow-clip-foundation/tasks.md`（仅在实际完成并验证后勾选）
- Modify: `docs/superpowers/plans/2026-12-31-layout-overflow-clip-foundation.md`（仅在全部验证与一致性检查实际完成后更新状态与复选框）

**Interfaces:**
- Consumes: 本轮实现、测试、文档、OpenSpec 任务、ECC 语言与安全审查、全部质量命令与交付门禁脚本。
- Produces: 零未解决发现的 ECC 审查、可复现验证证据、任务/计划状态一致性与最终交付审批请求。

- [x] 在任何 Rust 源码编辑发生前确认已加载 ECC `rust-patterns` 与 `rust-testing`；若尚未加载，立即停止源码编辑并先完成加载，再继续已批准计划的实现步骤。
- [x] 实现完成后加载 ECC `security-review`，重点审查 `overflow-clip-margin` 非有限/负值/极大值归一化、`f64` 范围求交与无 panic、空交集归一化、`Clip` 不进入滚动状态或滚轮路由、固定边界隔离、显示/命中只消费 `clip_rect`、无 `unsafe`、无运行期样式解析器、无新增依赖或反向 DAG 边；将审查范围、发现与解决证据写入 `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-review.md`。
- [x] 运行 `cargo fmt --all -- --check`，记录真实退出码与结果；若失败，仅对本次变更文件运行 `cargo fmt --all` 后重新检查。
- [x] 运行 `cargo clippy --workspace --all-targets --all-features -- -D warnings`，逐项修复本次变更引入的诊断并重新运行至通过，记录真实结果。
- [x] 运行 `cargo test --workspace --all-features`，确认所有单元、集成、宏与双后端测试通过并记录真实结果。
- [x] 运行 `cargo test -p rgui-workspace-checks`，确认组件依赖、工作区边界与禁用运行期依赖审计通过并记录真实结果。
- [x] 运行 `cargo run -p rgui-vertical-slice -- --backend both`，记录 CPU/GPU 实际输出、生成证据与显式 `GpuUnavailable` 情况（如有），不得将跳过描述为 GPU 实测通过。
- [x] 运行 `cargo metadata --no-deps --format-version 1`、`openspec validate --strict --no-interactive` 与 `git diff --check`，分别记录真实退出码与结果；任何非零结果先修复再重跑。
- [x] 使用交付门禁证据脚本为本轮实际执行的格式、静态分析、测试、工作区审计、垂直切片、元数据、OpenSpec 与差异检查登记 `command` 证据；仅登记已真实运行并具有退出码的命令。
- [x] 将文档最终同步到本轮实际结果，更新 `openspec/changes/layout-overflow-clip-foundation/tasks.md` 与实际完成并验证一致的计划复选框/执行状态；在交付前不得归档或同步主规格。
- [x] 编写 `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-consistency.md`，逐项核对已批准规格、提案、设计、计划、实际实现、文档、验证命令结果与 OpenSpec 任务，确认五变体、独立级联、静态 `Clip` 身份、仅 `Clip` 轴扩展、固定隔离、显示/命中一致、非目标与版本 `1.12` 声明完全一致，记录 `open_findings = 0`。
- [x] 通过交付门禁脚本登记 ECC 审查与一致性审计证据，运行 `gate.py` 确认 `reviewed`、`verified` 与 `consistency_verified` 全部通过且下一门禁为 `delivery_approved`；随后只创建 `delivery_approved` 人工审批请求并停止，等待用户明确发送对应一次性批准行。
