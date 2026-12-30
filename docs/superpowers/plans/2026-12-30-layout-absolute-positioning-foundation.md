# 绝对定位与最近定位祖先包含块基础实现计划

> **执行状态：已完成实现、验证与归档。**

> **For agentic workers:** 按本计划逐任务执行 TDD：先写失败测试，再做最小实现，复跑后记录真实结果。未获用户明确要求时不得执行 `git commit`、创建分支、推送、同步规格或归档。

**Goal / 目标：** 在现有 `position: static|relative`、五字段样式级联、正常流 flex、最终视觉几何、固定视口裁剪、显示列表、命中测试与静态 `z-index` 基础上，交付蓝图第 6.1、6.4 节的下一组独立能力：公开 `Position::Absolute`、编译期 `style!` 语法、最近相对/绝对定位祖先或目标视口包含块、绝对节点脱离正常流、确定性横纵轴尺寸与 inset 求解、绝对节点后代内容盒参照、隐藏祖先裁剪、显示/命中/层叠一致性与数值安全。缺省、`Static`、既有 `Relative`、`320 x 200` 垂直切片与 CPU/GPU 像素基线必须保持不变。

**Architecture / 架构：** 公开样式类型位于 `rgui-lang/src/style.rs`，由 `rgui-lang/src/lib.rs` 重导出。`rgui-macros/src/css.rs` 在编译期白名单解析 `absolute` 并直接展开 `rgui_lang::Position::Absolute`，不引入运行期解析。`rgui-lang/src/layout.rs` 在正常流遍历中分离 `parent_content_box` 与 `absolute_containing_block`：绝对子节点不进入 flex 分配和父级固有尺寸；定位祖先以尚未叠加视觉偏移的正常流 `content_box` 成为后代包含块；整棵树求解完成后由现有视觉阶段统一累计相对偏移、生成最终 `content_box`、裁剪与可见性。`LayoutTree::display_list`、`hit_test` 与 `apply_stacking_order` 继续只消费最终几何、元数据与源先序，不因绝对定位引入第二套渲染或排序路径。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；沿用 `trybuild`、集成测试与 CPU/GPU 离屏渲染验证。不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-absolute-positioning-foundation/proposal.md`
- `openspec/changes/layout-absolute-positioning-foundation/design.md`
- `openspec/changes/layout-absolute-positioning-foundation/specs/layout-absolute-positioning/spec.md`
- `openspec/changes/layout-absolute-positioning-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-absolute-positioning-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-absolute-positioning-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-absolute-positioning-foundation` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏、`Cargo.toml` 或项目文档。首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现后加载 `security-review` 并完成专项审查。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`；若实现中发现规格冲突，停止并走规格重新审批，不用代码静默覆盖规格。
- `Position` 保持 `Debug + Clone + Copy + PartialEq + Eq`，新增 `Absolute` 并由根模块重导出；`Inset::{Auto, Px(f32), Percent(f32)}`、`Style` 五字段、`Default + Clone + PartialEq` 与逐字段 `apply_over` 不变，`Length` 非负契约不被放宽。
- `style!` 大小写敏感地接受 `static`、`relative`、`absolute`；`absolute` 直接展开为 `rgui_lang::Position::Absolute`，同规则重复声明取最后一次。`fixed`、`sticky`、`ABSOLUTE`、空值与额外 token 继续编译失败并包含 `position` 语境诊断；不引入运行期解析。
- 绝对节点包含块为最近归一化为 `Relative` 或 `Absolute` 的祖先的未视觉平移正常流 `content_box`；静态中间节点不建立包含块；不存在定位祖先时使用目标视口；根节点自身绝对定位也使用目标视口，静态根不因位于根位置成为后代包含块。
- 绝对节点完全脱离父级 flex 正常流：不参与行分组、`grow`/`shrink`、交叉轴拉伸、`order`、gap 计数、游标推进、父自动尺寸或父固有尺寸贡献；仍保留直接父子关系、`children` 顺序、`source_path`、节点 ID 源先序与确定性重复布局。
- 绝对节点自身 `relative_offset` 恒为 `(0, 0)`；仅 `Position::Relative` 解析本地相对偏移。绝对节点后代以该节点求解后的正常流 `content_box` 排布，百分比尺寸、inset 与 gap 均参照该内容盒；相对祖先偏移只在最终视觉阶段累计一次。
- 每轴求解必须满足：两侧指定且尺寸自动时 `max(0, cb_size - start - end - 2 * margin)` 并受 `min/max` 约束；两侧指定且尺寸明确时起点侧优先；仅终点侧指定时以终点边锚定；两侧未指定时落在包含块起点加无负值 `margin`；`Auto` 与缺省均视为未指定；`ContentBox` 语义与非拉伸自动尺寸沿用既有 `resolve_border_size` 路径。
- 非有限 inset 归一化为数值零但保留“已指定”语义；百分比乘法、拉伸、坐标、padding 内缩与视觉累计使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。所有最终矩形有限、宽高非负、`content_box` 不越出 `border_box`；允许负坐标表达视口外或包含块起点左上方位置。
- `position: absolute` 不自动创建层叠上下文；根节点始终创建，非根节点仅在显式整数 `z-index` 时创建；既有负/正常/正分组、同值源先序、显示列表升序与命中降序不变。
- 本轮不实现固定/粘性定位、完整 CSS 包含块选择（`transform`/`filter`/`contain`/滚动）、自动对齐或自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、`transform`/`translate`、滚动、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点系统。
- 未经运行验证不得声称完成；最终验证命令、退出状态与关键结果必须写入 `docs/verification.md`，任务清单只勾选有真实证据的条目。

## Task 1：公开 `Position::Absolute`、样式级联与根模块重导出

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Verify: `rgui-lang/src/lib.rs`（保持 `Position` 根模块重导出）
- Modify: `rgui-lang/tests/style_model.rs`

**Interfaces:**

- Consumes：现有公开 `Position::{Static, Relative}`、`Inset::{Auto, Px(f32), Percent(f32)}`、`Style` 五字段与 `Style::apply_over` 逐字段 `or` 级联。
- Produces：`Position::Absolute` 公开变体与 `Debug + Clone + Copy + PartialEq + Eq`；根模块可直接导入并穷举三个变体；默认与显式覆盖语义不变。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/style_model.rs` 增加 trait、根导出、构造、复制、比较与穷举匹配断言。
- [x] 增加 `Style::default()` 五字段全为 `None` 以及显式 `Absolute`、显式 `Auto` 与非定位字段互不串扰的级联测试。
- [x] 保留 `Length::Px(-1.0)` 不属于合法非负长度语义的既有断言，不把 signed inset 规则扩散给 `Length`。

```rust
fn assert_position_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}

#[test]
fn absolute_position_is_public_reexported_and_matches_all_variants() {
    assert_position_traits::<Position>();
    let value = Position::Absolute;
    let copied = value;
    assert_eq!(value, copied);
    assert_ne!(value, Position::Static);
    assert_ne!(value, Position::Relative);
    let label = match copied {
        Position::Static => "static",
        Position::Relative => "relative",
        Position::Absolute => "absolute",
    };
    assert_eq!(label, "absolute");
    assert_eq!(Style::default().position, None);
    assert_eq!(Style::default().top, None);
    assert_eq!(Style::default().right, None);
    assert_eq!(Style::default().bottom, None);
    assert_eq!(Style::default().left, None);
}
```

```rust
#[test]
fn apply_over_absolute_and_none_preserve_independent_inset_fields() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                position: Some(Position::Relative),
                top: Some(Inset::Px(1.0)),
                right: Some(Inset::Px(2.0)),
                bottom: Some(Inset::Px(3.0)),
                left: Some(Inset::Px(4.0)),
                width: Some(Length::Px(40.0)),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                position: Some(Position::Absolute),
                top: Some(Inset::Auto),
                bottom: Some(Inset::Percent(5.0)),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.position, Some(Position::Absolute));
    assert_eq!(resolved.top, Some(Inset::Auto));
    assert_eq!(resolved.right, Some(Inset::Px(2.0)));
    assert_eq!(resolved.bottom, Some(Inset::Percent(5.0)));
    assert_eq!(resolved.left, Some(Inset::Px(4.0)));
    assert_eq!(resolved.width, Some(Length::Px(40.0)));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
```

**预期：** `Position::Absolute` 尚不存在，测试无法编译；不得通过删除穷举分支或改成通配分支绕过红灯。

### Step 3：最小实现

- [x] 编辑前加载 ECC `rust-patterns` 与 `rust-testing`。
- [x] 在 `rgui-lang/src/style.rs` 的公开 `Position` 中增加 `Absolute`，保持 derive、字段顺序语义与 `Option<Position>` 默认 `None`。
- [x] 保持 `Style::apply_over` 的 `other.position.or(self.position)` 与四边 `other.*.or(self.*)` 不变，不修改 `Inset`、`Length` 或其他样式字段。
- [x] 确认 `rgui-lang/src/lib.rs` 的现有 `pub use style::{... Position ...}` 已足以从根模块导入 `Position::Absolute`，不生成重复导出。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo fmt --all -- --check
```

**检查点：** `Position::Absolute` 可导入、复制、比较与穷举匹配；五字段缺省与覆盖互不串扰；`Inset`、`Length` 与其它样式字段无回归。

## Task 2：`style!` 编译期支持 `position: absolute` 与 trybuild 夹具迁移

**Files:**

- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_position_absolute.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_position_absolute.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_position_absolute_case.rs`
- Add: `rgui-lang/tests/ui/fail/style_invalid_position_absolute_case.stderr`

**Interfaces:**

- Consumes：Task 1 的公开 `Position::Absolute`；现有 `CssParser::parse_position`、`PositionSpec`、`expand_optional` 与 `style!` 编译期白名单。
- Produces：大小写敏感接受 `static|relative|absolute` 并直接展开 `rgui_lang::Position::Absolute`；既有非法定位关键字、空值、错误大小写、额外 token 与 inset 诊断保持。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/style_macro.rs` 增加 `absolute` 展开与重复声明最后生效断言。
- [x] 在 `rgui-lang/tests/ui/pass/style_valid.rs` 增加合法 `position: absolute`、重复声明与四边已有 signed inset 组合。
- [x] 将原先把 `position: absolute` 视为失败的夹具迁移为通过用例，并新增 `ABSOLUTE` 失败夹具；保留并核对 `fixed`、`sticky`、`RELATIVE`、空值、额外 token 失败夹具与 `.stderr`。

```rust
#[test]
fn style_macro_expands_absolute_and_last_position_wins() {
    let sheet = style! { "
        .item {
            position: relative;
            top: -1.5;
            right: +12px;
            bottom: auto;
            left: -25%;
            position: absolute;
        }
    " };
    let style = &sheet.rules()[0].style;
    assert_eq!(style.position, Some(Position::Absolute));
    assert_eq!(style.top, Some(Inset::Px(-1.5)));
    assert_eq!(style.right, Some(Inset::Px(12.0)));
    assert_eq!(style.bottom, Some(Inset::Auto));
    assert_eq!(style.left, Some(Inset::Percent(-25.0)));
}
```

```rust
fn main() {
    let _ = rgui_lang::style! { ".x { position: ABSOLUTE; }" };
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**预期：** 合法 `absolute` 仍被 `parse_position` 拒绝，宏测试失败；迁移后的合法夹具无法通过，新增 `ABSOLUTE` 失败夹具尚无对应预期诊断。

### Step 3：最小实现

- [x] 在 `PositionSpec` 增加 `Absolute`；`parse_position` 仅在精确匹配 `"absolute"` 时返回新变体，保持 `fixed`、`sticky`、空值、错误大小写与额外 token 进入现有错误路径。
- [x] 在宏展开的 `position` 匹配中把 `PositionSpec::Absolute` 直接映射为 `rgui_lang::Position::Absolute`；不保存原始字符串，不增加运行期解析。
- [x] 不修改 `parse_length`、`parse_inset`、非负 `Length` 规则或其它属性解析；重复声明继续由 `StyleSpec` 最后写入覆盖。
- [x] 运行 `compile_fail` 后逐条核对诊断包含 `position` 语境与所拒绝的输入，不盲目覆盖 `.stderr`；仅更新因夹具迁移产生且人工核验正确的期望输出。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo fmt --all -- --check
```

**检查点：** `position: absolute` 编译期展开为 `Position::Absolute`，重复声明取最后一次；`fixed`、`sticky`、`ABSOLUTE`、空值与额外 token 均编译失败且诊断清晰；既有 inset 与长度解析无回归。

## Task 3：布局归一化、包含块传递状态与绝对节点零相对偏移

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_absolute_positioning.rs`

**Interfaces:**

- Consumes：Task 1 的 `Position::Absolute`、现有 `NormalizedStyle::{from_style, relative_offset}`、`normalize_inset`、`TraversalContext`、`LayoutBuilder::build_node` 与 `Rect` 有限归一化辅助。
- Produces：`TraversalContext.absolute_containing_block: Rect`；仅定位节点为后代更新包含块的纯辅助；`Position::Absolute` 的本地 `relative_offset` 恒为零且不把非有限 inset 误变为未指定。

### Step 1：先写失败测试

- [x] 在 `rgui-lang/tests/layout_absolute_positioning.rs` 建立 `class_rule`、`node_by_id`、`assert_point`、`assert_rect` 与 `assert_geometry_safe` 辅助，并断言带非零 inset 的绝对节点公开 `position == Absolute`、`relative_offset == (0, 0)`。
- [x] 在 `rgui-lang/src/layout.rs` 的测试模块增加包含块选择与 inset 归一化单元测试：静态节点继承传入包含块；`Relative` 与 `Absolute` 节点使用未视觉平移的正常流 `content_box`；非有限程序化 inset 归一化为零但仍保留“已指定”分支。
- [x] 保留现有静态、相对定位与缺省基线断言，确保新增状态不改变无定位场景。

```rust
use rgui_graphics_core::{RenderTarget, Rect};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Position, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn absolute_node_metadata_never_uses_relative_offset() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .abs { position: absolute; left: 20px; top: 30px; width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="abs" class="abs" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let node = node_by_id(&tree, "abs");
    assert_eq!(node.position, Position::Absolute);
    assert_eq!(node.relative_offset, rgui_graphics_core::Point::new(0.0, 0.0));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --lib layout::tests
```

**预期：** 包含块传递字段与选择辅助尚不存在，单元测试无法编译；绝对节点在任务边界仍可能参与正常流，后续任务将以几何断言逐项驱动排除与求解。

### Step 3：最小实现

- [x] 在 `TraversalContext` 增加 `absolute_containing_block: Rect`，初始值在 `compute_layout` 中固定为目标视口，与 `ancestor_clip` 分离。
- [x] 增加私有无副作用辅助：`Position::Static` 返回继承的 `absolute_containing_block`；`Position::Relative` 或 `Position::Absolute` 返回当前节点尚未叠加相对视觉偏移的正常流 `content_box` 归一化结果。不在此任务引入根节点特殊分支，根自身求解在 Task 5 使用传入视口。
- [x] 保持 `NormalizedStyle::relative_offset` 只对 `Position::Relative` 计算；`Static` 与 `Absolute` 直接返回零，不读取四边 inset 生成偏移。
- [x] 核对 `normalize_inset` 对 `Px`/`Percent` 的 `NaN`、正负无穷返回 `Some(Px(0.0))` 或等价的已指定数值零，绝不返回 `None`/`Auto`；`Auto` 与缺省才表示未指定。
- [x] 暂不改变父级 flex 分配或正常流矩形，保持下一步测试红灯可定位到真实缺口。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --lib layout::tests
cargo test -p rgui-lang --test layout_relative_positioning
```

**检查点：** 包含块状态独立于裁剪状态；静态/相对/绝对归一化正确；绝对节点不产生本地相对偏移；既有相对定位测试全部通过。

## Task 4：绝对节点脱离正常流并保留源树身份与顺序

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_absolute_positioning.rs`
- Modify: `rgui-lang/tests/layout_flex_wrap.rs`

**Interfaces:**

- Consumes：Task 3 的 `absolute_containing_block` 与归一化状态；现有 `LayoutBuilder::build_node` flex 分配、`intrinsic_size`、`append_node`、`source_path` 与 `children`。
- Produces：绝对子节点完全排除出父级 flex 与固有尺寸；先解析全部子项、分别确定正常流与绝对子项矩形，再按源索引递归建树；节点 ID、`source_path`、`children` 与源先序稳定。

### Step 1：先写失败测试

- [x] 在 `layout_absolute_positioning.rs` 增加行/列、换行、`order`、`grow`/`shrink`、交叉轴拉伸与 gap 场景：仅把子节点改为 `position: absolute` 后，正常流兄弟位置与尺寸、父边框盒与父内容盒均与无该节点基线一致。
- [x] 增加只有绝对子节点的自动尺寸父容器：自动宽高只保留 padding，不被绝对子节点或其 gap 撑开。
- [x] 比较带绝对子节点的视图与移除绝对子节点的正常流基线，逐项断言父/兄弟尺寸不变、`children` 仍按源顺序包含绝对节点、绝对节点 `source_path` 不变、节点 ID 按源先序确定，连续两次布局一致。
- [x] 在 `layout_flex_wrap.rs` 增加绝对节点不参与换行与 gap 计数的回归断言。

```rust
#[test]
fn absolute_children_leave_flex_flow_and_keep_tree_order() {
    let sheet = style! { "
        .root { width: 300px; height: 120px; align-items: flex-start; column-gap: 10px; }
        .auto-row { column-gap: 10px; align-items: flex-start; }
        .normal { width: 30px; height: 20px; flex-shrink: 0; }
        .abs { position: absolute; width: 90px; height: 70px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="auto_row" class="auto-row">
                <Panel id="first" class="normal" />
                <Panel id="abs" class="abs" />
                <Panel id="second" class="normal" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 120));
    let parent = node_by_id(&tree, "auto_row");
    let first = node_by_id(&tree, "first");
    let second = node_by_id(&tree, "second");
    assert_eq!(parent.border_box.width, 70.0);
    assert_eq!(first.border_box.x, 0.0);
    assert_eq!(second.border_box.x, 40.0);
    let child_ids: Vec<_> = parent.children.iter().map(|id| tree.node(*id).unwrap().source_id.as_deref()).collect();
    assert_eq!(child_ids, vec![Some("first"), Some("abs"), Some("second")]);
    assert_eq!(node_by_id(&tree, "abs").source_path, vec![0, 1]);
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_flex_wrap
```

**预期：** 当前 `build_node` 与 `intrinsic_size` 遍历全部子节点，绝对子节点仍占用主轴空间、gap 与自动父尺寸，断言失败。

### Step 3：最小实现

- [x] 在父节点子项预处理中先解析全部子节点样式，再按 `position == Position::Absolute` 拆分正常流索引与绝对索引；`flex_items`、`outer_main`、`hypothetical_cross`、`outer_cross`、`positioning_order`、行分组、`resolve_flex_main` 与游标只消费正常流索引。
- [x] `intrinsic_size` 过滤绝对子节点，主轴 gap 只按正常流子节点数量扣除；若没有正常流子节点，则内容贡献为零，仅保留 padding。
- [x] 为正常流子节点保留既有矩形计算；为绝对子节点建立统一求解调用点，并先用本任务所需的最小默认分支（包含块起点加 margin、排除绝对后代后的固有尺寸，受 `min/max` 约束）生成有限边框盒，Task 5 将该调用点补全为全部 inset 分支。
- [x] 将正常流与绝对子节点结果按原始源索引合并后递归调用 `build_node`，确保节点 ID、`source_path`、`children` 与源先序不因后置求解漂移。
- [x] 绝对节点的 `order` 只保留为节点样式元数据，不能影响父级 `positioning_order`；父级 `children` 仍包含全部直接子节点。
- [x] 不改变正常流 flex 分配公式、`append_node` 公开字段和层叠排序。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_flex_wrap
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test layout_pipeline
```

**检查点：** 绝对节点对父级 flex、gap、自动尺寸、兄弟位置无贡献；直接父子、源路径、节点顺序、ID 与重复布局确定；现有正常流与换行测试通过。

## Task 5：横纵轴 inset 尺寸与原点求解、根绝对定位与嵌套包含块

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_absolute_positioning.rs`
- Modify: `rgui-lang/tests/layout_box_model.rs`

**Interfaces:**

- Consumes：Task 3 的包含块状态与归一化；Task 4 的建树顺序与绝对子调用点；现有 `resolve_border_size`、`clamped_extent`、`clamped_coordinate`、`resolve_inset_distance`、`intrinsic_size`。
- Produces：两轴一致的绝对定位尺寸/原点解析；四边锚定、自动拉伸、起点优先、终点锚定、默认起点、百分比、`ContentBox`、`min/max`、margin、零包含块、绝对根与嵌套绝对定位的确定有限结果。

### Step 1：先写失败测试

- [x] 增加包含块为 `(10, 10, 180, 80)` 的定位父内容盒场景：`left/right/top/bottom` 双指定自动拉伸得到 `150 x 60`；明确 `width/height` 时 `left/top` 优先；仅 `right/bottom` 终点锚定；四边未指定落在包含块起点；`Auto` 回退到另一侧。
- [x] 覆盖正负 `px`/百分比、`margin` 计入起点与终点锚定、`min/max` 约束、`ContentBox` 显式尺寸加 padding、自动不拉伸使用固有尺寸、零宽/零高包含块使百分比解析为零。
- [x] 覆盖最近 `Relative` 祖先、中间静态节点跳过、最近 `Absolute` 祖先、无定位祖先与静态根回退视口、绝对根自身相对视口求解；隐藏祖先、视口外祖先与零尺寸祖先仍保持确定参照。
- [x] 覆盖绝对节点内正常流子节点使用其求解后内容盒的百分比尺寸/inset/gap，以及绝对节点内嵌绝对节点继续以该绝对节点内容盒为包含块；相对祖先偏移不参与任何包含块求解。

```rust
#[test]
fn absolute_axes_stretch_anchor_and_default_to_start() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .cb { position: relative; width: 200px; height: 100px; padding: 10px; flex-shrink: 0; align-items: flex-start; }
        .stretch { position: absolute; left: 10px; right: 20px; top: 5px; bottom: 15px; }
        .end { position: absolute; width: 30px; height: 20px; right: 12px; bottom: 8px; }
        .explicit { position: absolute; width: 60px; height: 20px; left: 5px; right: 7px; top: 4px; bottom: 9px; }
        .default_start { position: absolute; width: 25px; height: 15px; }
        .auto_end { position: absolute; width: 25px; height: 15px; left: auto; right: 10px; top: auto; bottom: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="cb" class="cb">
                <Panel id="stretch" class="stretch" />
                <Panel id="end" class="end" />
                <Panel id="explicit" class="explicit" />
                <Panel id="default_start" class="default_start" />
                <Panel id="auto_end" class="auto_end" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(node_by_id(&tree, "stretch").border_box, Rect::new(20.0, 15.0, 150.0, 60.0));
    assert_rect(node_by_id(&tree, "end").border_box, Rect::new(148.0, 62.0, 30.0, 20.0));
    assert_rect(node_by_id(&tree, "explicit").border_box, Rect::new(15.0, 14.0, 60.0, 20.0));
    assert_rect(node_by_id(&tree, "default_start").border_box, Rect::new(10.0, 10.0, 25.0, 15.0));
    assert_rect(node_by_id(&tree, "auto_end").border_box, Rect::new(155.0, 65.0, 25.0, 15.0));
}
```

```rust
#[test]
fn absolute_root_uses_viewport_and_nested_absolute_uses_resolved_content_box() {
    let root_sheet = style! { "
        .root { position: absolute; width: 40px; height: 20px; right: 10px; bottom: 5px; padding: 4px; }
        .nested { position: absolute; right: 0px; bottom: 0px; width: 8px; height: 6px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="nested" class="nested" /></Row>
    };
    let tree = compute_layout(&view_node, &root_sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    let nested = node_by_id(&tree, "nested");
    assert_rect(root.border_box, Rect::new(270.0, 175.0, 40.0, 20.0));
    assert_rect(root.content_box, Rect::new(274.0, 179.0, 32.0, 12.0));
    assert_rect(nested.border_box, Rect::new(298.0, 185.0, 8.0, 6.0));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_box_model
```

**预期：** 当前绝对子节点只有默认起点/固有尺寸分支或无求解路径，拉伸、终点锚定、起点优先、根绝对定位、百分比包含块与嵌套内容盒断言失败。

### Step 3：最小实现

- [x] 实现每轴私有解析函数，输入包含块起点/尺寸、起止 `Option<Inset>`、显式 `Length`、固有尺寸、归一化 margin、padding、`BoxSizing` 与 `min/max`，返回有限 `(origin, border_size)`；横轴映射 `left/right`，纵轴映射 `top/bottom`。
- [x] 用 `Option<Inset>` 是否为 `Some(Px(_))` 或 `Some(Percent(_))` 判断该侧已指定；`Some(Inset::Auto)` 与 `None` 为未指定；非有限 inset 归一化为零后仍保持已指定。`resolve_inset_distance` 使用 `f64` 换算百分比，包含块尺寸先归一化为有限非负值。
- [x] 尺寸求解保持规格顺序：尺寸明确时调用 `resolve_border_size`；自动且两侧均指定时计算 `max(0.0, cb_size - start - end - 2 * margin)`，直接作为边框盒尺寸并受解析后的 `min/max` 约束，不再叠加 padding；自动且未拉伸时把排除绝对后代后的 `intrinsic_size` 作为候选并受 `min/max` 约束。
- [x] 原点求解保持规格顺序：起点已指定（包括明确尺寸过约束）时 `cb_start + start + margin`；仅终点指定时 `cb_end - end - margin - border_size`；两侧均未指定时 `cb_start + margin`；所有 `f64` 中间值经 `clamped_coordinate`/`clamped_extent` 转回有限 `f32`。
- [x] `compute_layout` 中仅对 `Position::Absolute` 根调用同一轴求解函数，包含块为目标视口，自动未拉伸尺寸使用根固有尺寸；非绝对根保留原目标视口填充路径。
- [x] 构建子遍历时，仅当当前节点归一化 `position` 为 `Relative` 或 `Absolute` 才把当前节点未视觉平移的 `content_box` 作为后代 `absolute_containing_block`，否则原样传递；当前绝对节点自身仍使用进入函数时收到的包含块求解，嵌套绝对节点随后收到其父绝对节点的内容盒。
- [x] `content_box` 继续通过 `clamped_content_box` 由当前正常流边框盒按 padding 内缩得到；不在求解中读写相对偏移或待应用的祖先偏移。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_box_model
cargo test -p rgui-lang --test layout_relative_positioning
```

**检查点：** 四边锚定、拉伸下限、起点优先、终点锚定、默认起点、`Auto`、正负 px/百分比、margin、`ContentBox`、`min/max`、零包含块、绝对根、静态中间节点跳过与嵌套绝对定位全部符合规格；相对定位行为不变。

## Task 6：最终几何、裁剪、显示/命中、层叠独立与数值安全

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_absolute_positioning.rs`
- Modify: `rgui-lang/tests/layout_overflow_clipping.rs`
- Modify: `rgui-lang/tests/hit_testing.rs`
- Modify: `rgui-lang/tests/layout_stacking_contexts.rs`

**Interfaces:**

- Consumes：Task 5 的正常流与绝对定位求解几何；现有 `apply_visual_geometry`、`apply_stacking_order`、`LayoutTree::display_list`、`hit_test`、`clamped_coordinate` 与 `MAX_LAYOUT_EXTENT`。
- Produces：绝对定位与相对偏移共同形成的最终视觉真值；隐藏祖先裁剪、视口外保留几何但不可见、显示/命中一致、绝对定位不创建层叠上下文、极端输入有限确定与重复布局稳定。

### Step 1：先写失败测试

- [x] 在 `layout_overflow_clipping.rs` 与 `layout_absolute_positioning.rs` 覆盖：隐藏定位祖先裁剪绝对后代且不裁自身；绝对后代部分越界、完全移出视口或隐藏边界后保留完整最终 `border_box` 且 `visible == false`，移回后恢复；嵌套隐藏祖先产生逐层有限零面积交集。
- [x] 在 `hit_testing.rs` 断言 `display_list` 只输出可见节点且按最终 `stacking_order` 升序使用最终 `border_box`/`clip_rect`；`hit_test` 按降序同时检查裁剪与边框，重叠绝对节点、祖先相对偏移与隐藏裁剪组合返回正确 ID，非有限点返回 `None`。
- [x] 在 `layout_stacking_contexts.rs` 比较仅添加 `position: absolute` 的视图与无定位基线：绝对节点 `z_index`、`stacking_context`、`stacking_order` 不因绝对定位自动改变；与 `z-index: -1/0/1`、同值兄弟和嵌套上下文重叠时继续按最终顺序绘制与命中。
- [x] 在 `layout_absolute_positioning.rs` 用程序化 `Style` 注入 `NaN`/正负无穷 inset、极大 px/百分比、极大 margin/`min/max` 与极大相对祖先偏移，断言非有限 inset 仍按已指定零参与拉伸，全部最终几何经 `assert_geometry_safe` 通过，连续两次布局逐字段相同。
- [x] 覆盖 `content_box` 始终由最终 `border_box` 按 padding 内缩且不越界，包括过量 padding、绝对拉伸被 `max-width`/`max-height` 钳小和负坐标场景。

```rust
#[test]
fn hidden_positioned_ancestor_clips_absolute_descendant_and_preserves_geometry() {
    let sheet = style! { "
        .root { width: 200px; height: 150px; align-items: flex-start; }
        .clip { position: relative; width: 80px; height: 60px; overflow: hidden; flex-shrink: 0; }
        .partial { position: absolute; left: 60px; top: 30px; width: 60px; height: 60px; }
        .outside { position: absolute; left: 100px; top: 10px; width: 30px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="partial" class="partial" />
                <Panel id="outside" class="outside" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 150));
    let partial = node_by_id(&tree, "partial");
    let outside = node_by_id(&tree, "outside");
    assert_rect(partial.border_box, Rect::new(60.0, 30.0, 60.0, 60.0));
    assert_rect(partial.clip_rect, Rect::new(60.0, 30.0, 20.0, 30.0));
    assert!(partial.visible);
    assert_rect(outside.border_box, Rect::new(100.0, 10.0, 30.0, 20.0));
    assert!(outside.clip_rect.width == 0.0 && outside.clip_rect.height == 0.0);
    assert!(!outside.visible);
    assert!(tree.hit_test(rgui_graphics_core::Point::new(70.0, 40.0)).is_some());
    assert!(tree.hit_test(rgui_graphics_core::Point::new(110.0, 20.0)).is_none());
}
```

```rust
#[test]
fn non_finite_absolute_insets_remain_specified_zero_and_geometry_stays_finite() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("root".into())]] },
            style: Style { width: Some(rgui_lang::Length::Px(320.0)), height: Some(rgui_lang::Length::Px(200.0)), ..Style::default() },
        },
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("abs".into())]] },
            style: Style {
                position: Some(Position::Absolute),
                left: Some(rgui_lang::Inset::Px(f32::NAN)),
                right: Some(rgui_lang::Inset::Px(f32::INFINITY)),
                top: Some(rgui_lang::Inset::Px(f32::NEG_INFINITY)),
                bottom: Some(rgui_lang::Inset::Percent(f32::NAN)),
                margin: Some(f32::MAX),
                ..Style::default()
            },
        },
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="abs" class="abs" /></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_geometry_safe(&first);
    let node = node_by_id(&first, "abs");
    assert_eq!(node.relative_offset, rgui_graphics_core::Point::new(0.0, 0.0));
    assert_eq!(format!("{:?}", first.nodes()), format!("{:?}", second.nodes()));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_stacking_contexts
```

**预期：** 在裁剪、命中、层叠与极端数值场景中，当前实现仍可能把绝对节点放在正常流、把非有限 inset 当作未指定或用未钳制中间值计算；对应可见性、裁剪、顺序或有限几何断言失败。

### Step 3：最小实现

- [x] 保持 `apply_visual_geometry` 以任务 4/5 得到的正常流/绝对求解 `border_box` 为基准，仅累计节点自身与祖先本地 `relative_offset`；绝对节点本地偏移为零，确保祖先相对偏移只累计一次。
- [x] 在最终视觉阶段按要求重算最终 `content_box`、固定目标视口与全部 `Overflow::Hidden` 祖先最终边框的 `clip_rect`、以及 `visible`；移出裁剪时只改变 `visible`，不清空几何、关系、来源或层叠字段。
- [x] 保持 `display_list` 与 `hit_test` 为纯消费者，不重新解析样式、绝对包含块或偏移；检查空/零宽高裁剪、非有限命中点与最终 `stacking_order`。
- [x] 检查 `apply_stacking_order` 的上下文条件仍仅依赖根节点与显式整数 `z-index`，绝对节点不自动获得 `stacking_context`；不读取 `position` 改变分组顺序。
- [x] 在绝对尺寸、inset 换算、拉伸、margin、`min/max`、padding 内缩与偏移累计处统一使用 `f64` 受控中间值并钳制到 `MAX_LAYOUT_EXTENT`；负坐标保留，宽高下限为零，`content_box` 由有限最终边框盒内缩。
- [x] 不改变现有 `LayoutNode` 公开字段语义；如新增私有辅助，不得扩张公开 API 或引入 `unsafe`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_relative_positioning
```

**检查点：** 最终几何、裁剪、可见性、显示列表、命中与层叠全部共享最终真值；隐藏祖先正确裁剪绝对后代；绝对定位不创建上下文；非有限与极大数值安全且重复布局确定。

## Task 7：完整回归矩阵与 CPU/GPU 垂直切片一致性

**Files:**

- Modify: `rgui-lang/tests/layout_absolute_positioning.rs`
- Modify: `rgui-lang/tests/layout_tree.rs`
- Modify: `rgui-lang/tests/layout_pipeline.rs`
- Modify: `apps/rgui-vertical-slice/tests/vertical_slice.rs`

**Interfaces:**

- Consumes：Task 1-6 的样式、宏、求解、最终几何与层叠实现；现有 CPU/GPU `RenderBackend`、`RenderError::GpuUnavailable`、`CpuRenderer`、`GpuRenderer` 与 `DisplayList` 单一消费路径。
- Produces：绝对定位完整回归矩阵、既有 `320 x 200` 与相对/裁剪/层叠基线无回归证据、新增绝对定位场景 CPU/GPU 目标尺寸与命令列表一致且像素差不超过既有容差。

### Step 1：先写失败测试

- [x] 在 `layout_absolute_positioning.rs` 汇总端到端断言：复杂树同时包含静态容器、相对祖先偏移、绝对拉伸、终点锚定、嵌套绝对节点、隐藏裁剪、负坐标、极端数值与显式正负 `z-index`，断言查询、显示列表与命中一致，连续两次布局完全确定。
- [x] 在 `layout_tree.rs` 与 `layout_pipeline.rs` 保持现有缺省/相对场景基线，并增加同一视图只把某节点从正常流改绝对定位后，除目标与视觉相关节点外节点关系、源路径、顺序与 unaffected 几何不变的回归。
- [x] 在 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 新增绝对定位纯色矩形场景，覆盖拉伸、单侧锚定、嵌套绝对、相对祖先累计、隐藏裁剪与显式 `z-index`；CPU 断言重叠/裁剪/底层/边界像素，GPU 按既有 `GpuUnavailable` 显式跳过模式验证同一命令列表、目标尺寸与容差内像素一致。
- [x] 保留既有 `320 x 200` 垂直切片、clipped layout、overlapping z-index 与 relative positioning CPU/GPU 测试不删减、不放宽容差。

```rust
#[test]
fn absolute_positioning_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .clip { position: relative; left: 10px; top: 5px; width: 100px; height: 70px; overflow: hidden; flex-shrink: 0; background-color: #ff0000; }
        .panel { position: absolute; left: 20px; right: 20px; top: 10px; bottom: 10px; background-color: #00ff00; }
        .badge { position: absolute; right: 0px; bottom: 0px; width: 20px; height: 20px; background-color: #ffff00; }
        .sliver { position: absolute; left: 80px; top: 10px; width: 30px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="panel" class="panel"><Panel id="badge" class="badge" /></Panel>
                <Panel id="sliver" class="sliver" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &styles, RenderTarget::new(120, 100));
    let list = tree.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(50, 30), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(75, 55), Some([255, 255, 0, 255]));
    assert_eq!(cpu.pixel(100, 25), Some([0, 0, 255, 255]));
    assert_eq!(cpu.pixel(115, 25), Some([0, 0, 0, 255]));
    assert_eq!(cpu.pixel(20, 10), Some([255, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU absolute positioning: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu.rgba8.iter().zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    assert!(max_diff <= 3, "absolute positioning max channel diff: {max_diff}");
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test layout_pipeline
cargo test -p rgui-vertical-slice --test vertical_slice
```

**预期：** 新增端到端复杂场景、基线保持断言与绝对定位 CPU 像素断言尚未具备完整实现时失败；GPU 可用环境下若 CPU 渲染失败或两后端不一致也失败。

### Step 3：最小实现

- [x] 仅在实现缺口位于公开行为或辅助边界时修补，不通过放宽断言、删除节点、改变 z-index 规则或使用近似常量掩盖错误。
- [x] 确认 `DisplayList` 未新增平台/后端专用分支；CPU 与 GPU 均从 `LayoutTree::display_list` 消费相同命令、裁剪与颜色。
- [x] 保持 GPU `RenderError::GpuUnavailable(reason)` 显式输出跳过原因并返回；GPU 可用时任何其它初始化错误与像素不一致仍直接失败。
- [x] 检查 `layout_tree`/`layout_pipeline` 的既有 `320 x 200` 基线、相对定位、盒模型、clip 与 z-index 结果未被改写。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test layout_pipeline
cargo test -p rgui-lang --test layout_box_model
cargo test -p rgui-lang --test layout_flex_wrap
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-vertical-slice --test vertical_slice
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
```

**检查点：** 新增绝对定位矩阵与既有布局、裁剪、层叠、命中、视口示例和垂直切片全部通过；CPU/GPU 使用相同显示列表并在既有 `<= 3` 容差内一致；未运行或 GPU 不可用项有明确记录。

## Task 8：文档更新、ECC 审查、完整质量门禁与一致性复核

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-absolute-positioning-foundation/tasks.md`
- Add: `docs/superpowers/reviews/2026-12-30-layout-absolute-positioning-foundation-review.md`
- Add: `docs/superpowers/reviews/2026-12-30-layout-absolute-positioning-foundation-consistency.md`

**Interfaces:**

- Consumes：Task 1-7 的代码、测试、实际命令输出与退出状态；ECC `rust-patterns`、`rust-testing`、`security-review` 检查结果；已批准规格中的全部 Requirement/Scenario。
- Produces：能力、限制、版本 `1.7` 与真实验证证据一致的文档；ECC 与安全审查记录；逐条 Requirement/Scenario 一致性复核；仅在验证通过后勾选任务清单的更新。

### Step 1：先写失败测试

- [x] 建立文档断言清单：`docs/language-subset.md` 记录三值 `position` 与宏白名单；`docs/layout-geometry.md` 记录最近定位祖先包含块、简化 inset 求解、脱离正常流与最终几何；`docs/architecture.md` 记录包含块状态与最终阶段职责；`docs/framework-blueprint.md` 第 6.1、6.4 节与版本/成熟度表推进到 `1.7`；`docs/verification.md` 只含真实命令与结果。
- [x] 在一致性复核文档先列出每条规格 Requirement/Scenario 与对应测试映射，缺失项留作待证明检查，不预填“通过”。
- [x] 先执行只读文档检索确认上述能力描述与限制尚未更新，作为文档阶段的真实红灯证据。

```bash
rg -n "Position::Absolute|position: absolute|最近定位祖先|1\\.7" docs/language-subset.md docs/layout-geometry.md docs/architecture.md docs/framework-blueprint.md docs/verification.md
openspec validate layout-absolute-positioning-foundation --strict --no-interactive
```

### Step 2：运行测试确认失败

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
```

**预期：** 文档检索尚未覆盖全部绝对定位契约时返回缺失；实现证据未写入前不把任何未运行命令写成通过。若代码质量门禁失败，先修复实现并复跑相关测试，再进入文档结论。

### Step 3：最小实现

- [x] 更新 `docs/language-subset.md`：记录 `Position::{Static, Relative, Absolute}` 根导出与 trait、`Style` 五字段级联、`style!` 大小写敏感 `static|relative|absolute`、既有 signed inset 规则，以及 `fixed`/`sticky`/错误大小写/空值/额外 token 编译失败；不引入运行期解析。
- [x] 更新 `docs/layout-geometry.md`：记录最近 `Relative`/`Absolute` 祖先未视觉平移正常流 `content_box` 或目标视口包含块、静态祖先跳过、绝对根与零包含块；记录脱离 flex、固有尺寸排除、起始侧优先、自动拉伸公式与零下限、单侧/无侧/margin、`ContentBox` 与 `min/max`；记录绝对节点 `relative_offset` 恒零、后代百分比参照、祖先偏移最终累计一次、固定视口与隐藏祖先裁剪、显示/命中/层叠规则。
- [x] 更新 `docs/architecture.md`：说明 `parent_content_box` 与 `absolute_containing_block` 分离、正常流/绝对求解/最终视觉阶段边界、布局节点与树关系保留、显示与命中纯消费、CPU/GPU 单一 `DisplayList`，并声明无新依赖/解析器/`unsafe`。
- [x] 更新 `docs/framework-blueprint.md` 第 6.1、6.4 节、成熟度表与版本表至 `1.7`：将静态/相对/绝对定位简化基础与最近定位祖先包含块标记为当前已实现子集；明确仍未实现固定/粘性定位、完整 CSS 包含块（`transform`/`filter`/`contain`/滚动）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、`transform`/`translate`、滚动、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点。
- [x] 执行 ECC `rust-patterns`、`rust-testing` 与 `security-review` 专项检查并写入 `docs/superpowers/reviews/2026-12-30-layout-absolute-positioning-foundation-review.md`：覆盖公开 API/trait/默认/穷举匹配、宏 XML 无关上下文严格白名单与诊断、包含块与正常流分离、脱离 flex、每轴公式与 `f64` 钳制、零/极端输入、`content_box` 内缩、裁剪/命中/层叠独立、无运行期解析/`unsafe`/新依赖/反向边。
- [x] 运行完整质量门禁并将每条实际命令、退出状态、测试数量与关键结果写入 `docs/verification.md`；GPU 不可用必须记录 `GpuUnavailable` 原因，不得写成实际像素验证通过。
- [x] 在 `docs/superpowers/reviews/2026-12-30-layout-absolute-positioning-foundation-consistency.md` 逐条映射全部 Requirement/Scenario：公开类型与级联、宏合法/非法、包含块路径与回退、隐藏/视口外/零尺寸祖先、脱离正常流与源树身份、双向拉伸与零下限、`ContentBox`/`min/max`/margin、单侧/无侧/`Auto`/正负 px 百分比、根与嵌套绝对、后代内容盒、相对偏移恒零且不重复累计、隐藏裁剪与移出恢复、显示/命中、层叠不自动创建、非有限与极大值有限确定、重复布局、既有基线与 CPU/GPU 一致、文档边界与真实证据。
- [x] 仅在所有门禁真实通过且审查无未解决阻塞项后更新 `openspec/changes/layout-absolute-positioning-foundation/tasks.md` 勾选已完成条目；不修改已批准规格，不在 `plan_approved` 或 `delivery_approved` 未通过时同步规格、归档、提交、创建分支或推送。

### Step 4：复跑并检查

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
cargo metadata --no-deps --format-version 1
openspec validate layout-absolute-positioning-foundation --strict --no-interactive
git diff --check
```

**检查点：** 格式、Clippy、workspace 测试、workspace 检查工具、双后端垂直切片、视口示例、依赖元数据、OpenSpec 严格校验与差异检查均有真实结果；ECC/安全审查与一致性复核无未解决阻塞项；文档与蓝图准确区分当前绝对定位简化基础与未实现能力；`tasks.md` 只勾选有证据条目。

> **执行状态：已完成实现、验证与归档。**
