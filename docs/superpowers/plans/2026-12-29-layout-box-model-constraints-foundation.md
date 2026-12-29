# 盒模型、百分比长度与独立间距基础实现计划

> **执行状态：已完成实现与验证，等待交付确认。**

> **For agentic workers:** 必须在 `plan_approved` 通过后，按本计划逐任务实施。每个任务先写失败测试，再写最小实现并复跑验证；未获用户明确要求时不得执行 `git commit`、创建分支或推送。

**Goal / 目标：** 在现有像素布局与多行 flex 之上建立下一组盒模型基础能力：公开 `Length::{Px, Percent}` 与 `BoxSizing::{BorderBox, ContentBox}`，支持百分比尺寸/约束/间距、`box-sizing` 转换、独立 `row-gap`/`column-gap` 与 `gap` 回退，并保持缺省像素几何、`LayoutTree` 共享真值、命中、显示列表、组件与 CPU/GPU 基线兼容。

**Architecture / 架构：** 公开样式类型位于 `rgui-lang/src/style.rs` 并由 `rgui-lang/src/lib.rs` 重导出；静态声明解析与 codegen 位于 `rgui-macros/src/css.rs`，只展开公开 Rust 类型，不引入运行期解析。布局求解集中在 `rgui-lang/src/layout.rs`：先为根节点建立目标视口包含块、为子项建立直接父容器同物理轴内容盒包含块，再按 `box-sizing` 与 `min/max` 顺序解析最终边框盒；`intrinsic_size` 在无确定包含块时采用确定百分比归零规则；实际 flex 求解分别解析物理 `row_gap`/`column_gap` 并按 `Row`/`Column` 映射到主轴与折行行间。最终几何仍只通过现有 `border_box`/`content_box` 进入 `LayoutTree`、显示列表、命中与 CPU/GPU 渲染。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`/`rgui-macros`/`rgui-graphics-core`/`rgui-graphics-cpu`/`rgui-graphics-gpu`/`rgui-vertical-slice` 与 CPU/GPU 离屏验证；不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-box-model-constraints-foundation/proposal.md`
- `openspec/changes/layout-box-model-constraints-foundation/design.md`
- `openspec/changes/layout-box-model-constraints-foundation/specs/layout-box-model/spec.md`
- `openspec/changes/layout-box-model-constraints-foundation/specs/layout-flex-wrap/spec.md`
- `openspec/changes/layout-box-model-constraints-foundation/specs/layout-constraints-flex/spec.md`
- `openspec/changes/layout-box-model-constraints-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-box-model-constraints-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-box-model-constraints-foundation` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏或 `Cargo.toml`。
- 公开 API 迁移必须显式完成：`Style` 的 `gap`、`width`、`height`、`min_width`、`max_width`、`min_height`、`max_height` 改为 `Option<Length>`；`padding`、`margin`、`border_width`、`border_radius` 保持 `Option<f32>`，`flex_basis` 保持 `Option<FlexBasis>`。直接构造 `Style` 的调用方改为 `Length::Px(...)`；`style!` 旧像素与裸数字写法保持可用。
- `Length` 必须实现 `Debug + Clone + Copy + PartialEq`；`BoxSizing` 必须实现 `Debug + Clone + Copy + PartialEq + Eq`；`Style` 保持 `Default + Clone + PartialEq`，全部新增字段缺省为 `None`。
- `Style::apply_over` 对全部新增和迁移字段逐字段覆盖；`Some(Length::Px(0.0))`、`Some(Length::Percent(0.0))` 与 `Some(BoxSizing::BorderBox)` 都是有效覆盖；`gap`、`row_gap`、`column_gap` 互相独立，声明任意一个不得清除另外两个。
- `style!` 只接受静态白名单：`box-sizing` 接受 `border-box`/`content-box`；七个尺寸/约束字段与 `gap`/`row-gap`/`column-gap` 接受非负有限 ASCII 十进制数字，后缀可为空、`px` 或 `%`；`padding`/`margin`/`flex-basis`/`border-width`/`border-radius` 的百分比继续编译失败；宏不得生成运行期解析路径。
- 百分比解析规则：根尺寸与约束相对目标视口同一物理轴；子项相对直接父容器 `content_box` 同一物理轴；`row-gap`/`column-gap` 分别相对容器内容高度/宽度；`gap` 百分比按对应物理轴分别解析。合法百分比可大于 `100%` 并允许溢出，结果仍须有限钳制。无确定包含块时，百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束。
- `box_sizing` 缺省 `BorderBox`；`ContentBox` 只把显式 `width`/`height`（含百分比解析结果）从内容盒转换为“解析值 + `2 * padding`”的边框盒候选；自动尺寸两种盒模型走同一固有尺寸路径；`min/max` 始终约束最终边框盒且 `max < min` 时 `min` 优先；`content_box` 始终由最终 `border_box` 按 `padding` 内缩并钳制，不越出边框盒；`border_width` 只绘制；`flex-basis: Px` 本轮仍按边框盒基值解释。
- 物理间距映射：`Row` 的主轴项间距与换行分组使用 `column_gap`，行盒交叉间距使用 `row_gap`；`Column` 的主轴项间距使用 `row_gap`，行盒交叉间距使用 `column_gap`；具体轴未声明时回退 `gap`，均未声明时为 `0`。行首、行尾、容器端点与单子项不注入间距。
- `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`；程序化样式中 `NaN`、正负无穷、负数与负百分比归一化为 `0.0`，极大有限值钳制到 `MAX_LAYOUT_EXTENT`；百分比与累加使用 `f64` 中间量，百分比乘法非有限时按 `MAX_LAYOUT_EXTENT` 处理；最终矩形坐标有限、宽高非负，`content_box` 不越出 `border_box`，相同输入重复计算结果逐项一致。
- 保持 `LayoutTree::children`、`source_path`、`stacking_order`、`clip_rect`、`visible` 与节点顺序规则不变；显示列表和命中只消费布局树几何，不新增第二套盒模型计算；CPU 与 GPU 继续消费同一显示列表。
- 明确不实现：`auto` margin/约束、`calc()`、`em`/`rem`/`vw`/`vh`、宽高比、基线对齐、wrap-aware/完整 CSS 固有尺寸、`padding`/`margin`/`flex-basis` 百分比、grid、绝对/固定/粘性定位、`overflow`/滚动、嵌套裁剪、`z-index`/层叠上下文、RTL/逻辑属性、文本/图片测量、增量布局、稳定节点身份、DPI/像素网格取整、原生窗口集成、运行期解析器、JIT、tracing GC、`unsafe` 或新依赖。
- 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review`。未实际运行通过的命令不得写入 `docs/verification.md`，未完成验证不得同步规格或归档。

## File Map

### 核心实现

- Modify: `rgui-lang/src/style.rs` — 公开 `Length`/`BoxSizing`、迁移 `Style` 长度字段、增加独立间距与 `box_sizing`、更新 `apply_over`。
- Modify: `rgui-lang/src/lib.rs` — 从语言根模块重导出 `Length` 与 `BoxSizing`。
- Modify: `rgui-macros/src/css.rs` — 扩展 `StyleSpec`、静态长度/百分比/盒模型解析、声明分派与结构体展开。
- Modify: `rgui-lang/src/layout.rs` — 长度归一化与解析、确定包含块、`box-sizing` 转换、`min/max` 顺序、固有尺寸规则、物理间距解析及 flex 求解集成。
- Modify: `apps/rgui-vertical-slice/examples/layout_viewports.rs` — 增加使用百分比、`content-box` 与独立间距的双视口渲染场景，保留旧 `320 x 200` 基线。
- Modify: `components/rgui-component-*`、`apps/rgui-vertical-slice` 与既有测试中由编译器发现的直接 `Style` 构造点 — 迁移长度字段到 `Length::Px(...)`，不改变 `style!` 源码或既有布局语义。

### 测试与夹具

- Add: `rgui-lang/tests/style_model.rs` — 公开类型、默认值、逐字段级联与独立间距字段测试。
- Modify: `rgui-lang/tests/style_macro.rs` — 迁移旧长度断言到 `Length::Px`，新增百分比、独立间距、`box-sizing` 与重复声明测试。
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs` — 加入全部新合法声明。
- Add: `rgui-lang/tests/ui/fail/style_invalid_box_sizing.rs` + `.stderr`。
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_negative.rs` + `.stderr`。
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_units.rs` + `.stderr`。
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_syntax.rs` + `.stderr`。
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_overflow.rs` + `.stderr`。
- Add: `rgui-lang/tests/ui/fail/style_invalid_percent_restricted.rs` + `.stderr`。
- Modify: `rgui-lang/tests/compile_fail.rs` — 为新增失败夹具登记测试条目。
- Add: `rgui-lang/tests/layout_box_model.rs` — 百分比包含块、根视口参照、`box-sizing`、约束顺序、固有尺寸与数值安全测试。
- Add: `rgui-lang/tests/layout_spacing.rs` — 独立间距回退、物理轴映射、换行、`justify-content`、`align-content` 与端点规则测试。
- Modify: `rgui-lang/tests/layout.rs`、`rgui-lang/tests/layout_tree.rs`、`rgui-lang/tests/layout_flex_wrap.rs`、`rgui-lang/tests/layout_pipeline.rs`、`rgui-lang/tests/hit_testing.rs` — 迁移直接 `Style` 构造并补充共享几何/零回归断言。

### 文档与治理

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`（第 6.1、6.4 节）
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-box-model-constraints-foundation/tasks.md`（仅在对应任务完成且验证通过后勾选）

## Task 1：公开长度/盒模型类型、`Style` 迁移与逐字段级联

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Add: `rgui-lang/tests/style_model.rs`
- Modify: 由 `cargo check --workspace --all-targets` 定位的既有直接 `Style` 构造测试与组件调用方

**Interfaces:**

- Consumes：现有 `Style`、`Style::apply_over`、`StyleSheet::resolve`、`rgui_lang` 根重导出。
- Produces：公开 `rgui_lang::Length::{Px(f32), Percent(f32)}`、`rgui_lang::BoxSizing::{BorderBox, ContentBox}`；`Style` 七个长度字段为 `Option<Length>`，新增 `row_gap: Option<Length>`、`column_gap: Option<Length>`、`box_sizing: Option<BoxSizing>`；`Style::apply_over` 逐字段覆盖且三个间距字段互不清除。

### Step 1：先写失败的公开模型与级联测试

在 `rgui-lang/tests/style_model.rs` 增加：

```rust
use rgui_lang::{
    BoxSizing, Length, Selector, SelectorPart, Style, StyleQuery, StyleRule, StyleSheet, Tag,
};

fn class_selector(name: &str) -> Selector {
    Selector {
        segments: vec![vec![SelectorPart::Class(name.to_string())]],
    }
}

#[test]
fn public_length_and_box_sizing_types_are_reexported_and_default_to_none() {
    assert_eq!(Length::Px(12.5), Length::Px(12.5));
    assert_eq!(Length::Percent(50.0), Length::Percent(50.0));
    assert_eq!(BoxSizing::BorderBox, BoxSizing::BorderBox);
    assert_eq!(BoxSizing::ContentBox, BoxSizing::ContentBox);

    let style = Style::default();
    assert_eq!(style.gap, None);
    assert_eq!(style.row_gap, None);
    assert_eq!(style.column_gap, None);
    assert_eq!(style.box_sizing, None);
    assert_eq!(style.width, None);
    assert_eq!(style.height, None);
    assert_eq!(style.min_width, None);
    assert_eq!(style.max_width, None);
    assert_eq!(style.min_height, None);
    assert_eq!(style.max_height, None);
}

#[test]
fn apply_over_cascades_explicit_zero_and_content_box_without_clearing_specific_gaps() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                gap: Some(Length::Px(12.0)),
                row_gap: Some(Length::Px(20.0)),
                width: Some(Length::Px(100.0)),
                box_sizing: Some(BoxSizing::ContentBox),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                gap: Some(Length::Px(0.0)),
                width: Some(Length::Percent(0.0)),
                box_sizing: Some(BoxSizing::BorderBox),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    });
    assert_eq!(resolved.gap, Some(Length::Px(0.0)));
    assert_eq!(resolved.row_gap, Some(Length::Px(20.0)));
    assert_eq!(resolved.column_gap, None);
    assert_eq!(resolved.width, Some(Length::Percent(0.0)));
    assert_eq!(resolved.box_sizing, Some(BoxSizing::BorderBox));
}
```

再增加一个级联测试，验证基础规则分别声明 `gap`/`row_gap`/`column_gap` 时，后续未声明具体轴的规则只覆盖自身字段，另两个字段保留原值。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
```

预期编译失败：`Length`、`BoxSizing` 尚未公开，`Style` 的七个长度字段仍为 `Option<f32>`，缺少 `row_gap`/`column_gap`/`box_sizing`。

### Step 3：最小实现

- 在 `rgui-lang/src/style.rs` 新增 `#[derive(Debug, Clone, Copy, PartialEq)] pub enum Length { Px(f32), Percent(f32) }` 与 `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum BoxSizing { BorderBox, ContentBox }`。
- 将 `Style::gap`、`width`、`height`、`min_width`、`max_width`、`min_height`、`max_height` 改为 `Option<Length>`；新增 `row_gap`、`column_gap`、`box_sizing`；保持 `Style` 的 `Default + Clone + PartialEq`。
- 在 `Style::apply_over` 中为全部字段写 `self.field = other.field.or(self.field);`，包括新增的 `box_sizing`、`row_gap`、`column_gap`；不得实现任何“设置 `gap` 时清空具体轴”的隐式重置。
- 在 `rgui-lang/src/lib.rs` 的 `pub use style::{...}` 中加入 `BoxSizing` 与 `Length`。
- 运行 `cargo check --workspace --all-targets`，将所有直接构造 `Style` 长度字段的测试、组件与示例迁移为 `Length::Px(...)`；`padding`/`margin`/`border_width`/`border_radius`/`flex_basis` 不做类型迁移。
- 更新 `rgui-lang/tests/style_macro.rs` 中旧宏断言：`Some(180.0)` 改为 `Some(Length::Px(180.0))` 等；`style!` 输入字符串不得改写为显式枚举。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo check --workspace --all-targets
```

**检查点：** 新公开类型可从 `rgui_lang` 根模块构造与匹配；`Style` 迁移无遗漏；显式零值与 `BoxSizing::BorderBox` 可覆盖旧值；三个间距字段级联互不清除。

## Task 2：`style!` 静态长度、百分比、盒模型与诊断

**Files:**

- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Modify: `rgui-lang/tests/compile_fail.rs`
- Add: `rgui-lang/tests/ui/fail/style_invalid_box_sizing.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_negative.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_units.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_syntax.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_length_overflow.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_percent_restricted.rs` + `.stderr`

**Interfaces:**

- Consumes：现有 `StyleSpec`、`CssParser::apply_declaration`、`parse_length`、`parse_weight`、`expand_style` 与 `expand_optional` 模式。
- Produces：本地静态 `LengthSpec::{Px(f32), Percent(f32)}` 与 `BoxSizingSpec` 解析结果；`width`/`height`/四向 `min/max`/`gap`/`row-gap`/`column-gap` 展开为 `Some(rgui_lang::Length::Px(...))` 或 `Some(rgui_lang::Length::Percent(...))`；`box-sizing` 展开为 `Some(rgui_lang::BoxSizing::...)`；同规则重复属性以最后一次为准；非法值全部在编译期失败。

### Step 1：先写失败的宏展开与编译失败测试

在 `rgui-lang/tests/style_macro.rs` 增加：

```rust
#[test]
fn style_macro_parses_percent_lengths_specific_gaps_and_box_sizing() {
    let sheet = style! { "
        .content {
            box-sizing: content-box;
            width: 50%;
            height: 120px;
            min-width: 40;
            max-width: 90%;
            min-height: 10%;
            max-height: 80px;
            gap: 10px;
            row-gap: 5%;
            column-gap: 2.5%;
        }
        .override {
            box-sizing: border-box;
            width: 10px;
            width: 20%;
            gap: 3px;
            gap: 0%;
            row-gap: 7px;
            row-gap: 5%;
            column-gap: 8px;
            column-gap: 6%;
        }
    " };
    let content = &sheet.rules()[0].style;
    assert_eq!(content.box_sizing, Some(BoxSizing::ContentBox));
    assert_eq!(content.width, Some(Length::Percent(50.0)));
    assert_eq!(content.height, Some(Length::Px(120.0)));
    assert_eq!(content.min_width, Some(Length::Px(40.0)));
    assert_eq!(content.max_width, Some(Length::Percent(90.0)));
    assert_eq!(content.min_height, Some(Length::Percent(10.0)));
    assert_eq!(content.max_height, Some(Length::Px(80.0)));
    assert_eq!(content.gap, Some(Length::Px(10.0)));
    assert_eq!(content.row_gap, Some(Length::Percent(5.0)));
    assert_eq!(content.column_gap, Some(Length::Percent(2.5)));

    let override_style = &sheet.rules()[1].style;
    assert_eq!(override_style.box_sizing, Some(BoxSizing::BorderBox));
    assert_eq!(override_style.width, Some(Length::Percent(20.0)));
    assert_eq!(override_style.gap, Some(Length::Percent(0.0)));
    assert_eq!(override_style.row_gap, Some(Length::Percent(5.0)));
    assert_eq!(override_style.column_gap, Some(Length::Percent(6.0)));
}
```

在 `rgui-lang/tests/ui/pass/style_valid.rs` 追加覆盖像素、裸数字、百分比、`box-sizing`、`row-gap`、`column-gap` 的合法样式。新增失败夹具分别覆盖：

- `style_invalid_box_sizing.rs`：`box-sizing: padding-box`。
- `style_invalid_length_negative.rs`：`width: -1px`、`min-width: -5%`、`row-gap: -2%`。
- `style_invalid_length_units.rs`：`width: 50em`、`height: 2rem`、`gap: calc(10%)`、`width: auto`、`min-width: auto`。
- `style_invalid_length_syntax.rs`：`width: 1.2.3%`、`height: 50%%`、`column-gap:`、`gap: +5px`、`width: 5 px`。
- `style_invalid_length_overflow.rs`：足以解析为 `f32::INFINITY` 的超长纯十进制百分比（例如 `width: 999999999999999999999999999999999999999999999999999999999999999999999999999999%`）。
- `style_invalid_percent_restricted.rs`：`padding: 5%`、`margin: 5%`、`flex-basis: 50%`、`border-width: 10%`、`border-radius: 50%`。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

预期失败：宏尚不识别 `box-sizing`/`row-gap`/`column-gap`，长度解析只接受像素，百分比声明报未知后缀或属性错误。

### Step 3：最小实现

- 在 `rgui-macros/src/css.rs` 将 `StyleSpec` 中七个长度字段改为 `Option<LengthSpec>`，新增 `row_gap`、`column_gap` 与 `box_sizing: Option<BoxSizingSpec>`；保留 `padding`、`margin`、`border_width`、`border_radius` 为 `Option<f32>`，`flex_basis` 保持 `Option<FlexBasisSpec>`。
- 将通用长度解析拆为两条明确路径：
  - `parse_length(value, property)` 返回 `LengthSpec`：先按现有规则验证至少一位 ASCII 数字、至多一个小数点、只允许数字与 `.`；若以单个 `%` 结尾则剥离后按 `f32` 解析并验证有限，否则允许空后缀或 `px` 后缀；剥离后缀后的正文不得为空、不得含符号/指数/空白；验证 `parsed.is_finite()`。
  - `parse_pixel_length(value, property)` 继续返回 `f32`，明确拒绝 `%`，供 `padding`、`margin`、`border_width`、`border_radius` 与 `flex-basis` 使用。
- 在 `CssParser::apply_declaration` 中分派 `row-gap`、`column-gap` 与 `box-sizing`；`parse_box_sizing` 只接受 `border-box` 与 `content-box`，否则返回带属性名和值上下文的静态编译错误。
- 在 `expand_style` 中将 `LengthSpec::Px(watts)` 展开为 `Some(rgui_lang::Length::Px(#lit))`，`LengthSpec::Percent` 展开为 `Some(rgui_lang::Length::Percent(#lit))`；`BoxSizingSpec` 展开为对应 `rgui_lang::BoxSizing::*`；结构体字面量补齐 `row_gap`、`column_gap` 与 `box_sizing`。
- 保持宏输出不含 `parse`、字符串切分或其他运行期逻辑；重复声明由 `StyleSpec` 字段覆盖自动取最后值。
- 用 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 生成新 `.stderr` 后逐条人工核对：诊断必须指向 `style!` 声明错误，且不得误放行受限属性的百分比或畸形数值。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**检查点：** 合法像素、裸数字、百分比与新盒模型属性全部展开为公开类型字面量；受限属性、负数、未知单位、`calc()`、畸形小数、额外后缀、溢出值与非法盒模型关键字全部编译失败。

## Task 3：长度归一化、百分比解析与有限钳制基础

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_box_model.rs`

**Interfaces:**

- Consumes：`Length`、`BoxSizing`、既有 `MAX_LAYOUT_EXTENT`、`clamp_axis_f64`、`clamp_axis`、`clamped_extent`、`clamped_coordinate`、`clamped_add`、`clamped_mul`、`clamped_content_box`。
- Produces：布局内部长度解析接口，概念上等价于：

```rust
enum ResolvedLength {
    Specified(f32),
    UnresolvedPercent,
}

fn normalize_length(value: f32) -> f32;
fn resolve_length(length: Length, containing_size: Option<f32>) -> ResolvedLength;
fn resolve_effective_gap(
    specific: Option<Length>,
    fallback: Option<Length>,
    containing_size: Option<f32>,
) -> f32;
fn apply_border_constraints(candidate: f32, min: Option<f32>, max: Option<f32>) -> f32;
```

`ResolvedLength::UnresolvedPercent` 必须保留“显式百分比但无包含块”的信息，供 `intrinsic_size` 对宽高/`min`/`max`/间距采用不同规则。

### Step 1：先写失败的百分比根/父包含块与数值测试

在 `rgui-lang/tests/layout_box_model.rs` 增加辅助函数与首批测试：

```rust
use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn approx_eq(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1e-3
}

fn assert_rect_approx(actual: Rect, expected: Rect) {
    assert!(
        approx_eq(actual.x, expected.x)
            && approx_eq(actual.y, expected.y)
            && approx_eq(actual.width, expected.width)
            && approx_eq(actual.height, expected.height),
        "expected {expected:?}, got {actual:?}"
    );
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn root_lengths_and_constraints_resolve_against_target_viewport_per_physical_axis() {
    let sheet = style! { "
        .root { width: 50%; height: 25%; min-width: 180px; max-width: 90%; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root" /> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_rect_approx(root.border_box, Rect::new(0.0, 0.0, 180.0, 50.0));
}

#[test]
fn child_percent_lengths_resolve_against_parent_content_box_without_swapping_axes() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; padding: 10px; align-items: flex-start; }
        .child { width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="child" class="child" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    assert_rect_approx(
        node_by_id(&tree, "child").border_box,
        Rect::new(10.0, 10.0, 90.0, 40.0),
    );
}
```

另增加一个同样的 Row 父容器测试，确认 `width: 50%` 与 `height: 50%` 始终按物理宽高解析。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_box_model
```

预期失败：旧布局将 `gap`/`width`/`height`/`min/max` 当作单一像素值，百分比无法按包含块解析。

### Step 3：最小实现

- 在 `rgui-lang/src/layout.rs` 实现 `normalize_length`：`value.is_finite()` 为假或 `value < 0.0` 时返回 `0.0`，否则返回 `value.min(MAX_LAYOUT_EXTENT)`。
- 实现 `resolve_length(length, containing_size)`：`Px(v)` 始终返回 `Specified(normalize_length(v))`；`Percent(p)` 在 `containing_size = Some(base)` 时归一化 `p`，用 `f64` 计算 `base * p / 100.0`，非有限或超过 `MAX_LAYOUT_EXTENT` 时钳制为 `MAX_LAYOUT_EXTENT` 并返回 `Specified`；没有包含块时返回 `UnresolvedPercent`。
- 实现 `resolve_effective_gap(specific, fallback, containing_size)`：先取 `specific.or(fallback)`；`None` 返回 `0.0`；`ResolvedLength::Specified(v)` 返回 `v`；`UnresolvedPercent` 返回 `0.0`。实际布局调用时传入确定的容器内容尺寸，固有尺寸测量时传入 `None`。
- 实现 `apply_border_constraints`：未设置 `min` 取下界 `0.0`，未设置 `max` 取上界 `MAX_LAYOUT_EXTENT`；当 `max < min` 时令有效上界等于 `min`；返回 `candidate.max(min).min(effective_max)` 并钳制到 `MAX_LAYOUT_EXTENT`。
- 在 `compute_layout` 中把根节点的目标视口宽高归一化后仅作为根包含块基准，不改变 `RenderTarget` 的视口裁剪矩形；确保根 `width`/`height`/`min`/`max` 的百分比使用视口同物理轴尺寸。
- 不在本任务改写 flex 求解与 `intrinsic_size`；只提供可在后续任务复用的解析与钳制基础。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_box_model
```

**检查点：** 根百分比与约束按目标视口解析；子项百分比按父内容盒同物理轴解析；无确定包含块时保留未解析百分比；极端值进入有限钳制。

## Task 4：`box-sizing` 转换、根尺寸与父内容盒包含块

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_box_model.rs`
- Modify: `rgui-lang/tests/layout_tree.rs`

**Interfaces:**

- Consumes：Task 3 的 `resolve_length`、`apply_border_constraints`、`clamped_content_box`、`NormalizedStyle`、`LayoutBuilder::build_node` 与 `append_node`。
- Produces：根与子项统一的边框盒尺寸求解顺序：解析显式长度 -> `ContentBox` 加 `2 * padding` -> 自动尺寸用固有内容加 padding -> 应用边框盒 `min/max` -> 由最终边框盒内缩得到 `content_box`；`build_node` 向子项传递父节点确定的内容盒包含块。

### Step 1：先写失败的 `box-sizing` 与约束顺序测试

在 `rgui-lang/tests/layout_box_model.rs` 增加：

```rust
#[test]
fn content_box_explicit_size_adds_padding_before_border_box_constraints() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .box { box-sizing: content-box; width: 100px; height: 40px; padding: 10px; }
        .clamped { box-sizing: content-box; width: 100px; height: 40px; padding: 10px; max-width: 90px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="box" class="box" />
            <Panel id="clamped" class="clamped" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let box_node = node_by_id(&tree, "box");
    assert_rect_approx(box_node.border_box, Rect::new(0.0, 0.0, 120.0, 60.0));
    assert_rect_approx(box_node.content_box, Rect::new(10.0, 10.0, 100.0, 40.0));

    let clamped = node_by_id(&tree, "clamped");
    assert_rect_approx(clamped.border_box, Rect::new(120.0, 0.0, 90.0, 60.0));
    assert_rect_approx(clamped.content_box, Rect::new(130.0, 10.0, 70.0, 40.0));
}

#[test]
fn auto_sizes_are_identical_for_both_box_models_and_min_wins_over_max() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .border { padding: 10px; }
        .content { box-sizing: content-box; padding: 10px; }
        .conflict { min-width: 80px; max-width: 20px; padding: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="border" class="border" />
            <Panel id="content" class="content" />
            <Panel id="conflict" class="conflict" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    assert_eq!(node_by_id(&tree, "border").border_box.width, 20.0);
    assert_eq!(node_by_id(&tree, "content").border_box.width, 20.0);
    assert_eq!(node_by_id(&tree, "conflict").border_box.width, 80.0);
}
```

再增加测试覆盖：

- `content-box` 与百分比 `width: 50%`：父内容宽 `200px`、`padding: 10px` 时边框宽为 `120px`，再将 `max-width: 50%` 改为 `30%` 后边框宽钳到 `90px`、内容宽 `70px`。
- `flex-basis: 60px` 覆盖 `content-box; width: 100px; padding: 10px` 的主轴基值，仍按 `60px` 边框基值求解；`flex-basis: auto` 回退到转换后的 `120px`。
- `border-width` 仅绘制，不改变 `content_box`；过量 `padding` 与 `max-width` 组合时 `content_box` 宽高非负且不越出 `border_box`。
- 根节点 `content-box` 显式宽高与百分比约束按目标视口解析，原点仍由统一 `margin` 决定。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_box_model
```

预期失败：`box_sizing` 尚未参与显式尺寸转换，`min/max` 仍只接受像素，子项没有确定父内容盒包含块。

### Step 3：最小实现

- 在 `NormalizedStyle` 中保留 `box_sizing: BoxSizing`（缺省 `BorderBox`）、归一化后的 `padding: f32`、`margin: f32` 与原始 `Option<Length>` 尺寸/约束/间距字段；不要把百分比提前压成单一 `f32`。
- 新增单一求解辅助（例如 `resolve_axis_border_size`），输入为显式 `Option<Length>`、自动尺寸边框候选、包含块物理轴基准、`padding`、`box_sizing`、`min: Option<Length>`、`max: Option<Length>`，输出最终有限边框尺寸：
  1. 若显式长度解析为 `Specified(value)`：`BorderBox` 候选为 `value`；`ContentBox` 候选为 `clamped_add(value, 2 * padding)`。
  2. 若显式长度为 `None` 或 `UnresolvedPercent`：使用传入的自动尺寸边框候选；在 `ContentBox` 下自动路径与 `BorderBox` 完全相同，不额外加 padding。
  3. 解析 `min` 与 `max`；`UnresolvedPercent` 的 `min` 视为 `Some(0.0)`，`UnresolvedPercent` 的 `max` 视为 `None`；用 `apply_border_constraints` 施加到边框候选。
- 根节点：自动宽高继续使用目标视口减 `2 * margin` 的既有公式后 clamp；显式宽高和约束以目标视口宽高为包含块解析；`ContentBox` 显式值先加 padding，再应用 `min/max`。
- 子项实际布局时，以直接父节点最终 `content_box.width`/`height` 构造包含块基准；物理轴不随 `FlexDirection` 交换。父节点自动尺寸已经由固有尺寸确定边框盒，因此其 `content_box` 是一次确定输入，避免循环迭代。
- `build_node` 中所有显式主轴/交叉轴尺寸及 `flex-basis: auto` 回退路径都调用该统一求解顺序；`flex-basis: Px` 直接使用归一化后的像素边框基值，不经过 `ContentBox` 转换。
- 将最终 `border_box` 交给现有 `append_node`；`content_box` 继续使用 `clamped_content_box` 从最终边框盒内缩，禁止在本任务另建第二套内容盒计算。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_box_model
cargo test -p rgui-lang --test layout_tree
```

**检查点：** `ContentBox` 显式尺寸先加 padding；自动尺寸两模式一致；`min/max` 约束最终边框盒且 `max < min` 时 `min` 获胜；`content_box` 始终安全内缩；`flex-basis: Px` 语义不变。

## Task 5：`intrinsic_size` 的无包含块百分比规则与物理像素间距

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_box_model.rs`
- Modify: `rgui-lang/tests/layout.rs`

**Interfaces:**

- Consumes：Task 3 的 `resolve_length` 与 `resolve_effective_gap`、Task 4 的 `box-sizing` 显式尺寸转换、现有递归 `intrinsic_size`。
- Produces：无确定包含块测量规则：百分比宽高与百分比 `min-*` 贡献 `0` 且百分比显式宽高不得回退到子项内容；百分比 `max-*` 不施加约束；百分比间距贡献 `0`；像素间距按物理轴分别使用 `column_gap.or(gap)` 计算宽度贡献、使用 `row_gap.or(gap)` 计算高度贡献；仍沿用既有固有尺寸公式形状。

### Step 1：先写失败的固有尺寸测试

在 `rgui-lang/tests/layout_box_model.rs` 增加：

```rust
#[test]
fn auto_parent_intrinsic_measurement_treats_percentages_as_zero_then_resolves_once() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; flex-direction: row; align-items: stretch; padding: 10px; }
        .auto-parent { padding: 5px; }
        .percent-child { width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="auto-parent" class="auto-parent">
                <Panel id="percent-child" class="percent-child" />
            </Panel>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let parent = node_by_id(&tree, "auto-parent");
    let child = node_by_id(&tree, "percent-child");
    assert!(parent.border_box.width.is_finite());
    assert!(child.border_box.width.is_finite());
    assert!(child.border_box.height.is_finite());
    assert!(child.content_box.right() <= child.border_box.right());
    assert!(child.content_box.bottom() <= child.border_box.bottom());
}

#[test]
fn intrinsic_pixel_gaps_use_physical_axes_and_percent_gaps_contribute_zero() {
    let sheet = style! { "
        .root { width: 400px; height: 300px; }
        .column { width: 200px; height: 200px; align-items: flex-start; }
        .auto-row { column-gap: 5px; row-gap: 50px; }
        .auto-column { row-gap: 7px; column-gap: 40px; }
        .item { width: 20px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column class="column">
                <Row id="auto-row" class="auto-row">
                    <Panel class="item" />
                    <Panel class="item" />
                    <Panel class="item" />
                </Row>
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(400, 300));
    assert_eq!(node_by_id(&tree, "auto-row").border_box.width, 70.0);
}
```

再增加一个对称的自动高度列测试，验证 `row-gap: 7px` 增大高度固有尺寸，而 `column-gap: 40px` 不增大高度；增加一个百分比 `max-width`/`min-width`/`gap` 的自动尺寸场景，确认 `max` 不会把固有宽度压成 `0`、`min`/间距按 `0` 贡献，取得确定包含块后实际布局再解析。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_box_model
```

预期失败：`intrinsic_size` 仍把 `Length` 当作旧像素 `f32`，无包含块百分比没有确定归零规则，无法按物理轴选择间距。

### Step 3：最小实现

- 调整 `intrinsic_size` 的显式尺寸分支：`resolve_length(width_or_height, None)` 返回 `Specified(value)` 时继续既有 `BoxSizing` 转换（`ContentBox` 显式值加 `2 * padding`）；返回 `UnresolvedPercent` 时显式尺寸按 `0` 边框候选处理，且不递归子项求内容尺寸。
- 对 `min` 与 `max` 使用同一解析：`Px` 归一化后参与约束；`Percent` 无包含块时 `min` 按 `0`、`max` 按无约束；最后用 `apply_border_constraints`。
- 无显式尺寸时走既有“子项主轴累加、交叉取最大，再加 `2 * padding` 与间距”的公式形状；每个子项贡献仍包含其约束后的边框尺寸与两侧 margin，`flex-basis` 优先级不变。
- 计算该节点宽度固有尺寸时使用 `resolve_effective_gap(style.column_gap, style.gap, None)`；计算高度固有尺寸时使用 `resolve_effective_gap(style.row_gap, style.gap, None)`。百分比因此贡献 `0`，具体轴像素值优先于 `gap`。
- 不把 `flex-wrap`、`align-content`、`align-self` 或 `order` 加入固有尺寸；不实现按可用宽度折行的固有测量。
- 实际布局之后，子项百分比在父节点已确定的 `content_box` 中重新按 Task 4 规则解析；该单次过程不得循环迭代或修改父固有测量结果。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_box_model
cargo test -p rgui-lang --test layout
```

**检查点：** 无确定包含块时百分比宽高、百分比最小约束与百分比间距按确定规则归零，百分比最大值不施加约束；像素物理轴间距保持旧统一 `gap` 的公式形状；自动父容器之后的一次包含块解析有限且确定。

## Task 6：物理 `row-gap`/`column-gap` 解析与 flex 方向映射

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_spacing.rs`

**Interfaces:**

- Consumes：Task 3 的 `resolve_effective_gap`、Task 4 的最终容器 `content_box`、`NormalizedStyle`、`FlexDirection`、`build_flex_lines`、`resolve_flex_main`、`justify_offsets`、`align_content_offsets`。
- Produces：容器实际布局时解析后的 `physical_row_gap` 与 `physical_column_gap`，再按方向映射为 `(main_gap, cross_gap)`：`Row => (column_gap, row_gap)`，`Column => (row_gap, column_gap)`；具体轴字段存在时优先于 `gap`，与声明顺序无关；所有间距百分比按对应物理轴内容尺寸解析。

### Step 1：先写失败的独立间距与物理轴映射测试

在 `rgui-lang/tests/layout_spacing.rs` 增加：

```rust
use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree};

fn approx_eq(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1e-3
}

fn assert_rect_approx(actual: Rect, expected: Rect) {
    assert!(
        approx_eq(actual.x, expected.x)
            && approx_eq(actual.y, expected.y)
            && approx_eq(actual.width, expected.width)
            && approx_eq(actual.height, expected.height),
        "expected {expected:?}, got {actual:?}"
    );
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn row_uses_column_gap_between_items_and_row_gap_between_wrapped_lines() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; row-gap: 20px; column-gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 60.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(70.0, 0.0, 60.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(0.0, 40.0, 60.0, 20.0));
}

#[test]
fn column_gap_percent_resolves_against_content_width_and_row_gap_percent_against_content_height() {
    let sheet = style! { "
        .root { width: 100px; height: 200px; gap: 10%; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 20px; height: 60px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 200));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 20.0, 60.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(0.0, 80.0, 20.0, 60.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(30.0, 0.0, 20.0, 60.0));
}
```

另增加：

- 显式 `gap: 10px` 时 `Row` 项间与行间均为 `10px`，旧值逐项一致。
- `row-gap: 0px` 覆盖 `gap: 30px` 且 `column-gap: 12px` 覆盖 `gap`，验证零值是有效覆盖而非回退。
- 只有 `gap`、只有 `row-gap`、只有 `column-gap`、三者都设置四种组合，验证“具体轴优先、否则回退 `gap`、否则 0”且与规则声明顺序无关。
- `Row` 与 `Column` 表驱动断言：记录物理行距与列距，并验证方向切换不交换百分比基准。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_spacing
```

预期失败：`Style` 已完成类型迁移，但 `NormalizedStyle` 仍只保存单一 `gap`，布局只按一个像素间距计算。

### Step 3：最小实现

- 在 `NormalizedStyle` 中保存归一化后的 `gap: Option<Length>`、`row_gap: Option<Length>`、`column_gap: Option<Length>`；不从后声明属性推断或清空其他字段。
- 在节点实际 `content_box` 已确定后计算：

```rust
let physical_row_gap = resolve_effective_gap(
    norm.row_gap,
    norm.gap,
    Some(f64::from(content.height) as f32),
);
let physical_column_gap = resolve_effective_gap(
    norm.column_gap,
    norm.gap,
    Some(f64::from(content.width) as f32),
);
let (main_gap, cross_gap) = match norm.direction {
    FlexDirection::Row => (physical_column_gap, physical_row_gap),
    FlexDirection::Column => (physical_row_gap, physical_column_gap),
};
```

  实际实现使用现有 f64 中间量与钳制辅助，不直接引入未钳制的 `as f32` 路径；上式为语义说明。
- 在 `build_node` 内用 `main_gap` 与 `cross_gap` 取代原有单一 `gap` 变量；不得在任一子路径残留旧变量作为隐式回退。
- `intrinsic_size` 继续按 Task 5 使用无包含块物理轴解析，不改为调用实际 `main_gap`/`cross_gap`。
- 为 `NormalizedStyle` 增加私有解析辅助与单元测试，覆盖具体轴像素、百分比、`gap` 回退、`None => 0` 与负值/非有限值归一化。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_spacing
```

**检查点：** `Row`/`Column` 物理映射正确；`gap` 百分比按水平/垂直各自的内容尺寸解析；具体轴覆盖与回退不依赖声明顺序；零间距是显式有效值。

## Task 7：多行 flex、主轴求解与间距消费路径集成

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_spacing.rs`
- Modify: `rgui-lang/tests/layout_flex_wrap.rs`

**Interfaces:**

- Consumes：Task 6 的 `main_gap`/`cross_gap`、现有 `build_flex_lines`、`flex_main_free_space`、`resolve_flex_main`、`justify_offsets`、`align_content_offsets`、`align_self`/stretch 与 `wrap-reverse`。
- Produces：换行比较、每行自由空间、`justify-content`、`align-content`、行盒分布与物理光标推进全部消费对应轴间距；`Row` 主轴使用 `column_gap`、行间使用 `row_gap`，`Column` 相反；单子项、空容器、端点、负自由空间与 `wrap-reverse` 语义保持。

### Step 1：先写失败的 flex 间距集成测试

在 `rgui-lang/tests/layout_spacing.rs` 增加：

```rust
#[test]
fn flex_wrap_grouping_and_justify_use_column_gap_while_lines_use_row_gap() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; column-gap: 30px; row-gap: 20px; flex-wrap: wrap; justify-content: flex-start; align-content: flex-start; align-items: flex-start; }
        .item { width: 80px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 80.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(0.0, 40.0, 80.0, 20.0));
}

#[test]
fn column_direction_uses_row_gap_for_main_grow_and_column_gap_for_wrapped_lines() {
    let sheet = style! { "
        .root { width: 100px; height: 180px; row-gap: 30px; column-gap: 15px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 20px; height: 80px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 180));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 20.0, 80.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(35.0, 0.0, 20.0, 80.0));
}
```

再增加：

- `justify-content: space-between` 与 `space-evenly` 在 `column-gap: 10px` 基础上叠加额外余量，相邻项基础间距不丢失。
- `align-content: space-between`/`space-around`/`space-evenly` 在 `row-gap: 20px` 基础上叠加额外行间余量，首行/末行与单行退化规则正确。
- `flex-grow` 行自由空间扣除 `(items - 1) * main_gap` 与两侧 margin，不扣 `cross_gap`；多行彼此独立。
- `gap: 10px` 且无具体轴时所有既有 `layout_flex_wrap` 坐标不变；`gap: 10%` 在 Row/Column 下按物理轴解析。
- 单子项、空容器与零尺寸容器不消耗项间或行间间距；超宽单项无条件进入空行；`wrap-reverse` 行起点仍使用 `cross_gap` 与最终行高。
- 每个 `align-self`/`align-items: stretch`/显式交叉尺寸/`max-*` 场景与新增间距交互后，外框与行高结果符合已批准规格。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_spacing
cargo test -p rgui-lang --test layout_flex_wrap
```

预期失败：`build_flex_lines`、`resolve_flex_main` 与 `align_content_offsets` 的调用仍传入同一间距，独立轴覆盖不生效。

### Step 3：最小实现

- `build_flex_lines` 接收 `main_gap` 并在 `used + main_gap + outer_main <= container_main` 比较中使用；首项进入空行不消耗间距。
- `flex_main_free_space` 与 `resolve_flex_main` 接收 `main_gap`，自由空间扣除 `(items - 1) * main_gap`；grow/shrink 冻结迭代不把间距纳入权重或分配。
- `justify_offsets` 只计算额外分布余量；项间物理推进始终为 `main_gap + extra_between`，端点不加间距。保留正自由空间六种模式和负/零自由空间既有回退。
- `align_content_offsets` 使用 `cross_gap` 计算自由空间与行间基础距离；`Stretch` 的 `free > 0` 均分仍不加额外行间距离；`WrapReverse` 物理行起点按最终行高与 `cross_gap` 回推。
- 检查 `Sort`/`order` 仅影响视觉项顺序，不改变间距数量；按 `source_index` 写回几何与递归建树规则不变。
- 搜索 `layout.rs` 中所有使用已移除单 `gap` 变量的路径，逐项替换为 `main_gap` 或 `cross_gap`，确保没有残留混合轴求解。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_spacing
cargo test -p rgui-lang --test layout_flex_wrap
```

**检查点：** 所有 flex 路径统一消费解析后的物理间距；`Row`/`Column` 映射一致；既有 `gap` 行为和换行、grow/shrink、`justify-content`、`align-content`、`align-self`、`order`、`wrap-reverse` 回归通过。

## Task 8：共享几何、数值安全、组件与双后端垂直切片

**Files:**

- Modify: `rgui-lang/tests/layout_box_model.rs`
- Modify: `rgui-lang/tests/layout_spacing.rs`
- Modify: `rgui-lang/tests/hit_testing.rs`
- Modify: `rgui-lang/tests/layout_tree.rs`
- Modify: `rgui-lang/tests/layout_pipeline.rs`
- Modify: `rgui-lang/tests/layout.rs`
- Modify: `apps/rgui-vertical-slice/examples/layout_viewports.rs`
- Modify: 由编译器定位的直接 `Style` 构造组件/示例调用方

**Interfaces:**

- Consumes：Task 1–7 的布局几何、`LayoutTree::display_list`、`LayoutTree::hit_test`、`build_display_list`、`CpuRenderer`、`GpuRenderer` 与 `rgui_vertical_slice` 离屏渲染入口。
- Produces：新盒模型与独立间距结果只存在于同一份 `LayoutTree` 几何；显示命令矩形等于 `border_box`、命中返回同一 `LayoutNodeId`；极端输入有限且重复计算逐项一致；桌面与移动视口新场景输出 PNG 且 CPU/GPU 帧完全一致；旧 `320 x 200` 基线无回归。

### Step 1：先写失败的跨层、数值与确定性测试

在 `rgui-lang/tests/layout_box_model.rs` 或 `layout_spacing.rs` 增加：

```rust
#[test]
fn display_list_and_hit_test_share_content_box_percent_layout_geometry() {
    let sheet = style! { "
        .root { width: 240px; height: 120px; padding: 10px; column-gap: 10px; row-gap: 8px; align-items: flex-start; background-color: #0f172a; }
        .item { box-sizing: content-box; width: 50%; height: 40px; padding: 5px; background-color: #2563eb; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="item" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    let item = node_by_id(&tree, "item");
    assert_eq!(item.border_box, Rect::new(10.0, 10.0, 120.0, 50.0));
    assert_eq!(item.content_box, Rect::new(15.0, 15.0, 110.0, 40.0));
    let point = rgui_graphics_core::Point::new(item.border_box.x + 1.0, item.border_box.y + 1.0);
    assert_eq!(tree.hit_test(point), Some(item.id));
    let fill = tree
        .display_list()
        .commands
        .iter()
        .find_map(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill)
                if fill.color == rgui_graphics_core::Color::rgb(37, 99, 235) => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.rect, item.border_box);
}
```

再增加数值安全与确定性测试，直接构造 `Style` 并使用 `Length` 传入：

- `Length::Percent(f32::NAN)`、`Length::Px(f32::INFINITY)`、`Length::Percent(-25.0)`、`Length::Percent(f32::MAX)` 与 `Length::Px(f32::MAX)` 组合出现在宽高、四向 `min/max`、`gap`/`row-gap`/`column-gap`。
- 零尺寸包含块、空容器、单子项、`padding` 大于最终边框盒、`content-box` 加小 `max-width`、超 `100%` 百分比与极大百分比。
- 对同一视图连续调用两次 `compute_layout`，断言节点数量、`border_box`、`content_box` 逐项完全相等。
- 遍历所有节点断言坐标有限、宽高有限且非负、`content_box` 不越出 `border_box`；对含 `NaN`/无穷点的 `hit_test` 返回 `None`。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_box_model
cargo test -p rgui-lang --test layout_spacing
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_tree
```

预期失败：若 Task 1–7 的几何链路正确，仅新增场景在迁移完成前可能因测试断言或 API 迁移编译失败；若数值或共享几何断言失败，必须修复实现根因而非放宽断言。

### Step 3：新增双视口垂直切片场景

- 保留 `apps/rgui-vertical-slice/examples/layout_viewports.rs` 中既有 `320 x 200` 主场景样式、节点与视口坐标不变，继续作为兼容基线。
- 新增一个明确使用 `box-sizing: content-box`、`width: 50%`/`height: 40%`（或按内容盒产生差异的百分比）、`row-gap`、`column-gap`、`flex-wrap: wrap` 的桌面/移动场景；样式只写入 `style!` 宏字符串，不改变旧场景类名语义。
- 让示例分别在 `320 x 200` 桌面与 `720 x 1280` 移动视口渲染旧场景和新盒模型场景，输出到 `artifacts/renders/`；文件名包含 `box-model` 与 `desktop`/`mobile`/`cpu`/`gpu`，避免覆盖既有证据。
- 保持 CPU 与 GPU 消费同一 `LayoutTree::display_list()`；示例必须在 CPU/GPU `rgba8` 不一致时返回非零错误，不得吞掉比较失败。
- 运行示例后检查所有 PNG 尺寸、文件存在、非零字节与 CPU/GPU 对比结果；遵循图片查看红线，只用压缩缩略图或 contact sheet 做人工确认。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_box_model
cargo test -p rgui-lang --test layout_spacing
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test layout_pipeline
cargo test -p rgui-lang --test layout
cargo run -p rgui-vertical-slice --example layout_viewports
cargo run -p rgui-vertical-slice -- --backend both
```

**检查点：** 新几何由同一 `LayoutTree` 驱动显示、命中与双后端；极端输入有限且确定；旧桌面/移动基线零回归；新场景的 CPU/GPU PNG 逐字节一致。

## Task 9：文档更新、ECC/安全审查、质量门禁与归档准备

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`（第 6.1、6.4 节）
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-box-model-constraints-foundation/tasks.md`

**Interfaces:**

- Consumes：Task 1–8 的最终实现、测试输出、`artifacts/renders/` 产物、已批准规格与蓝图能力边界。
- Produces：与代码和实际证据一致的公开 API 迁移说明、静态语法、百分比/`box-sizing`/独立间距语义、固有尺寸限制、蓝图已实现/剩余差距说明、验证记录与可归档任务清单。

### Step 1：更新能力、限制与迁移文档

- `docs/language-subset.md`：记录 `Length::{Px, Percent}` 与 `BoxSizing` 公开类型；`Style` 七个字段的 API 迁移和 `padding`/`margin`/`flex-basis` 保持旧类型；`style!` 的像素、裸数字、百分比、`box-sizing`、`row-gap`、`column-gap` 合法语法；重复属性最后值生效；受限属性百分比、负数、未知单位、`calc()`、溢出与非法盒模型关键字编译期失败；无运行期解析。
- `docs/layout-geometry.md`：记录根视口与父内容盒包含块、百分比物理轴不交换、`>100%` 溢出、`ContentBox` 转换与 `min/max` 顺序、`max < min` 时 `min` 优先、`flex-basis: Px` 边框基值、`border_width` 仅绘制、`row-gap`/`column-gap` 回退与 `Row`/`Column` 映射、无包含块固有尺寸规则、极端值归一化与有限钳制、`wrap-aware`/完整 CSS 固有尺寸仍未实现。
- `docs/architecture.md`：说明长度/百分比/盒模型求解仍全部位于 `rgui-lang`，`LayoutTree` 是唯一几何真值，显示列表、命中、CPU/GPU 不新增第二套布局逻辑；宏只做静态展开。
- `docs/framework-blueprint.md` 第 6.1、6.4 节：把本轮已实现并验证的盒模型、百分比尺寸与独立间距子集准确标为当前能力，同时保留完整布局系统剩余差距（`auto` 约束、`calc()`/相对单位、宽高比、基线对齐、完整 flex 盒模型与固有尺寸、grid、定位、滚动、裁剪、文本/图片测量、增量布局等）；保持蓝图作为框架迭代依据，不写成开发计划。

### Step 2：完成 ECC 代码审查与安全审查

- 在修改 Rust 源码前已加载 ECC `rust-patterns` 与 `rust-testing`；实现后按两项技能复核公开枚举派生、`Style` 迁移、数值类型转换、`f64` 中间量、有限钳制与测试组织。
- 执行 ECC 代码审查：检查所有长度字段迁移无遗漏、`gap`/具体轴不清除、宏无运行期解析、布局路径无残留单一 `gap`、`intrinsic_size` 无百分比循环、`content_box` 不越界、无数值溢出/未处理 `NaN`。
- 执行 `security-review`：确认无 `unsafe`、无新第三方依赖、无反向 workspace 依赖、无外部输入运行期代码执行、无日志或调试输出泄露、无与布局无关的文件改动；解决全部发现后再进入全量门禁。

### Step 3：运行完整质量门禁并记录真实结果

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-box-model-constraints-foundation --strict --no-interactive
git diff --check
```

按实际输出把命令、测试通过数量、垂直切片产物、新场景 PNG 路径与 CPU/GPU 对比结果写入 `docs/verification.md`。不得记录未实际运行的命令、未通过的检查或推测性的像素一致结论；若某命令因环境不可用失败，记录原始原因并把交付状态保持为未通过。

### Step 4：更新任务清单并准备归档

- 仅对 Task 1–8 中已经实现并有真实测试/运行证据的条目勾选 `openspec/changes/layout-box-model-constraints-foundation/tasks.md`；未通过项保持未勾选。
- 在交付门禁前做一致性复核：规格、计划、源码、测试名、宏失败夹具、文档、蓝图与 `docs/verification.md` 对同一能力边界和命令结果负责。
- 确认旧 `320 x 200` 几何与显示列表基线不变，新盒模型场景的桌面/移动 PNG 存在，CPU/GPU 输出一致，依赖与工作区边界检查无新增违例。
- 通过交付审批后再执行 OpenSpec 规格同步与归档；归档前不得提交、推送或宣称阶段完成，除非用户在当前流程中明确批准对应门禁。

**检查点：** 文档准确记录已实现能力、API 迁移和剩余差距；ECC/安全审查无未解决发现；全部质量门禁真实通过；任务清单与验证证据一致。

> **执行状态：已完成实现与验证，等待交付确认。**
