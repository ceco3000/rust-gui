# Layout Transform Origin Percentage Foundation Implementation Plan

> **执行状态：已完成并归档。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付 `1.23` 的受限编译期百分比 `transform-origin`：`style!` 将恰好两个像素、百分比或按轴混合坐标编译为公开 `TransformOrigin { x: Length, y: Length }`，两轴经过 signed 归一，百分比仅在节点最终本地 `border_box` 确定后以 `f64` 解析，并保持显式零、缺省中心、单次原点、单 `Translate`、列表与祖先顺序、精确几何、命中及 CPU/GPU/runtime 契约。

**Architecture:** 修改只落在三个既有边界：`rgui-macros/src/css.rs` 复用 `LengthSpec` 与严格十进制规则在编译期展开 `TransformOrigin`；`rgui-lang/src/style.rs` 新增并重导出公开值类型，将 `Style.transform_origin` 从 `Option<Point>` 迁移为 `Option<TransformOrigin>` 并复用 signed 归一；`rgui-lang/src/layout.rs` 在 `append_node` 已取得最终本地 `border_box` 后把 `Option<TransformOrigin>` 纯函数解析为 `LayoutNode.transform_origin: Point`，继续沿既有 `own_visual_affine`、精确多边形、裁剪、显示与命中路径传播。图形后端和 runtime 不增加字段、分支或 shader 布局，只新增消费同一真值的回归测试。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`、`trybuild` UI 套件、集成/离屏渲染测试和 Delivery Conductor 门禁。

**Spec:** `openspec/changes/layout-transform-origin-percentage-foundation/proposal.md`、`design.md`、`tasks.md`、`specs/layout-transform-origin-percentage-foundation/spec.md`、`specs/compile-time-language/spec.md`、`specs/layout-transform-scale-origin/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在用户对计划令牌明确回复前，不修改 Rust 源码、测试、文档或已批准 OpenSpec 文件；计划阶段所有复选框保持 `- [ ]`。获批后若发现规格冲突，停止并报告，不用代码静默覆盖规格。
- 首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载并执行 Rust 专项审查与 `security-review`。每个审查发现先补失败测试或夹具，再修复并复跑。
- 公开模型固定为 `#[derive(Debug, Clone, Copy, PartialEq)] pub struct TransformOrigin { pub x: Length, pub y: Length }`，从 `rgui_lang` 重导出；`Style.transform_origin` 为 `Option<TransformOrigin>`，`LayoutNode.transform_origin` 保持解析后的 `Point`；不新增专用百分比枚举或重复类型。
- `style!` 的 `transform-origin` 必须恰好两个 ASCII 空白分隔坐标；每轴接受有限 ASCII 十进制，可选单个 `+`/`-`、至多一个小数点且至少一位数字；无单位或紧邻小写 `px` 为 `Length::Px`，紧邻 `%` 为 `Length::Percent`；允许按轴混合与外围 ASCII 空白；负零归正零；保留 `非法 transform-origin 参数 '{value}'` 与 `非法 transform-origin 坐标 '{value}'` 诊断语境。
- 拒绝关键字、空值、单值、三值以上、`calc()`、指数、非有限字面量、其他单位、大写单位、数字与单位间空白、缺失坐标和畸形标点；不生成运行期 CSS/几何解析器、降级样式或部分 AST。
- 两轴载荷使用同一 signed 归一：非有限值归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，保留 `Px`/`Percent` 身份；规范化阶段不得把百分比提前折算为像素。
- 百分比只在最终本地 `border_box` 已知后解析：x 使用 `border_box.width`，y 使用 `border_box.height`；公式为 `f64::from(normalize_length(base)) * f64::from(normalized_percent) / 100.0`，随后钳制到 `±(f32::MAX / 4.0)`、非有限归零、负零归正零。基准包含自身 border 与 padding，不使用 `content_box`、祖先、包含块、滚动或变换后的中间盒；负百分比和越界原点合法，零尺寸轴归零。
- `None` 保持中心；显式 `50% 50%`、`0px 0%`、`0% 0%`、`100% 100%` 保持 `Some`；仅原点声明不建立 `has_transform`、`transform_list`、层叠上下文或包含块候选；`has_transform` 仍严格等于 `Style.transform.is_some()`。
- 单个 `Transform::Translate` 保持不依赖原点的直接平移路径；其余单函数和完整列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`；列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`，后代保持 `parent ∘ own`；不重排、不折叠、不修改正常流、flex、尺寸、定位、滚动、粘性或包含块求解。
- 保持 `border_polygon`、`content_polygon`、`clip_polygon`、保守 AABB、`visible`、局部圆角/描边逆仿射 SDF、`hit_test`、栈顺序、显示列表和 `Clip::new(rect)` 兼容；不新增后端字段、后端分支、GPU uniform/storage 字段或 shader 布局。
- 不新增第三方依赖、`unsafe`、解释器、JIT、tracing GC 或外部 VM。`target/` 超过 5 GB 时执行 `cargo clean` 后重试，不提交 `target/`。
- 只能在用户批准 `delivery_approved` 后执行规格同步、归档、提交、推送、发布或部署；未经明确要求不提交、不推送。

## File Structure

- 修改 `rgui-macros/src/css.rs`：`TransformOriginSpec` 两轴改为 `LengthSpec`，严格解析并展开 `rgui_lang::TransformOrigin` 与 `Length`。
- 修改 `rgui-lang/src/style.rs`：新增公开 `TransformOrigin`，迁移 `Style.transform_origin` 与归一辅助函数。
- 修改 `rgui-lang/src/lib.rs`：重导出 `TransformOrigin`。
- 修改 `rgui-lang/src/layout.rs`：迁移 `NormalizedStyle.transform_origin`，新增轴解析纯函数，在最终 `border_box` 后解析为 `Point`。
- 新增 `rgui-lang/tests/style_transform_origin_percentage_macro.rs`：宏展开、混合单位、显式零与重复声明。
- 新增 `rgui-lang/tests/style_transform_origin_percentage_model.rs`：公开模型、派生、级联与仅原点身份。
- 新增 `rgui-lang/tests/view_transform_origin_percentage.rs`：`view!` 透明保留类、节点结构与强类型样式解析；新增 `rgui-lang/tests/ui/pass/script_transform_origin_valid.rs` 与 `rgui-lang/tests/ui/fail/script_transform_origin_type_mismatch.rs` 锁定 `script!` 状态切换和类型错误。
- 新增 `rgui-lang/tests/layout_transform_origin_percentage_numeric.rs`：最终 `border_box` 基准、border/padding、负/越界百分比、零轴、极端值、负零与重复布局。
- 新增 `rgui-lang/tests/layout_transform_origin_percentage_composition.rs`：单 `Translate`、单函数单次原点、列表顺序、单元素、祖先组合及布局求解隔离。
- 新增 `rgui-lang/tests/layout_transform_origin_percentage_geometry.rs`：精确多边形、裁剪、AABB、可见性、逆仿射命中与奇异组合。
- 新增 `rgui-graphics-cpu/tests/transform_origin_percentage.rs`、`rgui-graphics-gpu/tests/transform_origin_percentage.rs` 与 `rgui-runtime/tests/transform_origin_percentage.rs`：双后端显示、局部 SDF、裁剪、命中、气泡、同步与非法输入。
- 新增/迁移 `rgui-lang/tests/ui/pass/style_transform_origin_percentage_valid.rs` 与相关 compile-fail 夹具：从失败矩阵移除 `10% 20px`，补充完整拒绝矩阵并迁移 `style_transform_scale_valid.rs`。
- 机械迁移全仓 `Style { transform_origin: Some(Point::new(...)) }`、模式匹配和断言；由编译器穷尽检查防止遗漏。
- 修改 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`：更新至 `1.23` 并记录真实证据。

### Task 1: 门禁核对与执行基线

**Files:**
- Read: `openspec/changes/layout-transform-origin-percentage-foundation/tasks.md`
- Read: `rgui-macros/src/css.rs`、`rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs`、`rgui-lang/src/layout.rs`
- Read: `rgui-lang/tests/compile_fail.rs` 与 `rgui-lang/tests/ui/`

**Interfaces:**
- Consumes: 已批准的 OpenSpec 规格、设计、验收标准和计划令牌。
- Produces: `PLAN_APPROVED` 下的实现基线、ECC Rust 技能已加载的工作上下文。

- [x] **Step 1: 核对批准后的门禁与干净基线**

批准后运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py
git status --short
```

Expected: 阶段为 `PLAN_APPROVED`，下一门禁为实现/审查流程；工作树只包含本计划与已批准 OpenSpec 变更，无意外用户改动。若阶段仍为 `PLAN_READY` 或存在未批准令牌，立即停止，不编辑源码。

- [x] **Step 2: 加载首批 ECC Rust 技能并记录基线源码事实**

读取 `ecc:rust-patterns` 与 `ecc:rust-testing` 技能说明，逐项确认 `rgui-macros/src/css.rs` 的 `TransformOriginSpec`/`parse_transform_origin`/`parse_plain_decimal`、`rgui-lang/src/style.rs` 的 `Length`/归一辅助和 `Style.transform_origin`、`rgui-lang/src/layout.rs` 的 `NormalizedStyle`/`resolve_transform_origin`/`append_node`/`own_visual_affine` 与批准规格一致。

Expected: 若实现点与规格存在实质冲突，停止并报告规格冲突；否则进入测试先行。

### Task 2: 先写编译期、公开模型与夹具红灯测试

**Files:**
- Create: `rgui-lang/tests/style_transform_origin_percentage_macro.rs`
- Create: `rgui-lang/tests/style_transform_origin_percentage_model.rs`
- Create: `rgui-lang/tests/view_transform_origin_percentage.rs`
- Create: `rgui-lang/tests/ui/pass/script_transform_origin_valid.rs`
- Create: `rgui-lang/tests/ui/fail/script_transform_origin_type_mismatch.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_origin_percentage_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_keyword_pair.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_empty.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_calc.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_non_finite.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_uppercase_unit.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_double_percent.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_space_before_unit.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_missing_second.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_origin_malformed_punctuation.rs`
- Modify: `rgui-lang/tests/ui/pass/style_transform_scale_valid.rs`
- Delete: `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs` and `style_transform_origin_percent.stderr`

**Interfaces:**
- Consumes: 计划中的公开字段 `Style.transform_origin: Option<TransformOrigin>`、`TransformOrigin { x: Length, y: Length }` 和宏输入语法。
- Produces: 覆盖合法展开、模型/级联及拒绝矩阵的红灯测试。

- [x] **Step 1: 写宏展开与级联测试**

在 `rgui-lang/tests/style_transform_origin_percentage_macro.rs` 写入完整断言，核心如下：

```rust
use rgui_lang::{style, Length, TransformOrigin};

#[test]
fn transform_origin_percentages_preserve_length_fields_and_cascade() {
    let sheet = style! { "
        .both { transform-origin: 10% 20%; }
        .zero_x { transform-origin: 0% 50%; }
        .bottom_right { transform-origin: 100% 100%; }
        .mixed { transform-origin: -12.5% +4px; }
        .px_percent { transform-origin: 1.25px 2.5%; }
        .zero { transform-origin: 0px 0%; }
        .spaced { transform-origin:   -0.0%   -0.0px  ; }
        .repeat { transform-origin: 10% 20%; transform-origin: 30px 40%; }
    " };

    assert_eq!(sheet.rules()[0].style.transform_origin, Some(TransformOrigin { x: Length::Percent(10.0), y: Length::Percent(20.0) }));
    assert_eq!(sheet.rules()[1].style.transform_origin, Some(TransformOrigin { x: Length::Percent(0.0), y: Length::Percent(50.0) }));
    assert_eq!(sheet.rules()[2].style.transform_origin, Some(TransformOrigin { x: Length::Percent(100.0), y: Length::Percent(100.0) }));
    assert_eq!(sheet.rules()[3].style.transform_origin, Some(TransformOrigin { x: Length::Percent(-12.5), y: Length::Px(4.0) }));
    assert_eq!(sheet.rules()[4].style.transform_origin, Some(TransformOrigin { x: Length::Px(1.25), y: Length::Percent(2.5) }));
    assert_eq!(sheet.rules()[5].style.transform_origin, Some(TransformOrigin { x: Length::Px(0.0), y: Length::Percent(0.0) }));
    assert_eq!(sheet.rules()[6].style.transform_origin, Some(TransformOrigin { x: Length::Percent(0.0), y: Length::Px(0.0) }));
    assert_eq!(sheet.rules()[7].style.transform_origin, Some(TransformOrigin { x: Length::Px(30.0), y: Length::Percent(40.0) }));
    assert_eq!(sheet.rules()[0].style.transform, None);
    match sheet.rules()[6].style.transform_origin {
        Some(TransformOrigin { x: Length::Percent(x), y: Length::Px(y) }) => {
            assert_eq!(x.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("expected normalized mixed zero, got {other:?}"),
    }
}
```

Expected: 首次运行时因 `TransformOrigin` 尚不存在而编译失败，确认测试确实挑战新增公开 API。

- [x] **Step 2: 写公开模型、派生、级联与仅原点身份测试**

在 `rgui-lang/tests/style_transform_origin_percentage_model.rs` 写入：

```rust
use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Length, Selector, SelectorPart, Style, StyleQuery, StyleRule,
    StyleSheet, Tag, TransformOrigin, ViewNode,
};

fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

#[test]
fn transform_origin_is_public_copy_value_with_length_axes() {
    assert_traits::<TransformOrigin>();
    let origin = TransformOrigin { x: Length::Percent(25.0), y: Length::Px(-4.0) };
    assert_eq!(origin.clone(), origin);
    assert_eq!(Style::default().transform_origin, None);
    let style = Style { transform_origin: Some(origin), ..Style::default() };
    assert_eq!(style.transform_origin, Some(origin));
    assert_eq!(style.transform, None);
}

fn class_selector(name: &str) -> Selector {
    Selector {
        segments: vec![vec![SelectorPart::Class(name.to_owned())]],
    }
}

#[test]
fn transform_origin_cascades_independently_and_only_origin_has_no_transform_identity() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Percent(10.0),
                    y: Length::Percent(20.0),
                }),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Percent(50.0),
                }),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base"],
        ancestors: &[],
    });
    assert_eq!(
        resolved.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Percent(50.0),
        })
    );
    assert_eq!(resolved.transform, None);

    let only_origin = style! { "
        .root { width: 100px; height: 60px; }
        .only { width: 80px; height: 40px; transform-origin: 10% 20px; }
    " };
    let root: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="only" class="only" />
        </Row>
    };
    let tree = compute_layout(&root, &only_origin, RenderTarget::new(100, 60));
    let only = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("only"))
        .expect("only-origin node");
    assert_eq!(only.transform_list, None);
    assert_eq!(only.local_to_final, Affine2D::IDENTITY);
    assert_eq!(only.transform_origin, Point::new(8.0, 20.0));
}
```

同时断言 `StyleSheet::merge` 的规则合并继续保留最后声明的整体原点、显式零保持 `Some`，并核对 `LayoutNode` 不存在独立于 `Style.transform.is_some()` 的仅原点 transform 身份。

在 `rgui-lang/tests/view_transform_origin_percentage.rs` 使用同一 `style!` 样式表与 `view!` 生成的 `Column`/`Panel` 节点，断言节点类名、嵌套与 `ViewNode` 结构未改写，并按最终类名解析出的 `Style.transform_origin` 保持 `TransformOrigin` 的 `Px`/`Percent` 单位与显式 `Some`。在 `script_transform_origin_valid.rs` 中声明 `State { origin: TransformOrigin, style: Style }`，用 `script!` 把 `state.origin` 在 `Length::Px(8.0)` 与 `Length::Percent(25.0)` 之间切换后写入 `state.style.transform_origin = Some(state.origin)`，断言运行结果保留最新单位身份；在 `script_transform_origin_type_mismatch.rs` 尝试把 `Some(Point::new(1.0, 2.0))` 写入 `state.style.transform_origin`，断言编译失败且诊断定位该赋值。

Expected: 首次运行红灯，原因是新公开类型与字段迁移尚不存在。

- [x] **Step 3: 迁移旧 UI 夹具并写完整合法/拒绝夹具**

删除 `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs` 与其 `.stderr`，因为 `10% 20px` 在 `1.23` 合法。新增 `rgui-lang/tests/ui/pass/style_transform_origin_percentage_valid.rs`：

```rust
use rgui_lang::{style, Length, TransformOrigin};

fn main() {
    let sheet = style! { "
        .a { transform-origin: 10% 20%; }
        .b { transform-origin: 10% 20px; }
        .c { transform-origin: -12.5% +4px; }
        .d { transform-origin: -0.0% -0.0px; }
        .e { transform-origin: 0px 100%; }
    " };
    assert_eq!(sheet.rules()[1].style.transform_origin, Some(TransformOrigin { x: Length::Percent(10.0), y: Length::Px(20.0) }));
}
```

把 `style_transform_scale_valid.rs` 的 `Point` 导入/断言迁移为 `TransformOrigin` 与 `Length::Px`。新增每个拒绝夹具各含一条非法声明，覆盖：`top left`、空值、`calc(10%) 20px`、`NaN 0`、`10PX 20px`、`10%% 20%`、`10 % 20px`、`10%`、`10% 20% 30%`、`10% 20px,`；继续保留并运行 `style_transform_origin_property.rs`、`style_transform_origin_single_value.rs`、`style_transform_origin_three_values.rs`、`style_transform_origin_exponent.rs`、`style_transform_origin_expression.rs`、`style_transform_origin_unit.rs`。为新增夹具生成并逐条人工核对 `.stderr`，确认均定位源码且包含 `transform-origin` 与参数数量或坐标语境，不更新为无关错误。

Expected: UI pass 与模型/宏测试因缺少新类型失败；新增 fail 夹具在实现前也应失败，但原因是缺少 `TransformOrigin`/旧语义接受错误，而非夹具语法错误。实现后合法 pass 夹具（含 `script_transform_origin_valid.rs`）必须编译通过，所有 fail 夹具（含脚本类型错误）必须继续通过 `trybuild` 的预期编译失败比较。

### Task 3: 实现宏解析、公开模型并迁移全仓构造

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: 编译器报出的全部仓内 `transform_origin` 构造、断言、模式匹配与夹具

**Interfaces:**
- Consumes: Task 2 的红灯测试与已批准语法/模型规格。
- Produces: `rgui_lang::TransformOrigin`、`Style.transform_origin: Option<TransformOrigin>`、编译期 `LengthSpec::{Px, Percent}` 展开。

- [x] **Step 1: 实现严格坐标解析并保持诊断**

在 `rgui-macros/src/css.rs` 将 `TransformOriginSpec` 改为：

```rust
struct TransformOriginSpec {
    x: LengthSpec,
    y: LengthSpec,
}
```

`parse_transform_origin(value: &str)` 使用 `split_ascii_whitespace()` 恰好取两个 token，否则返回 `非法 transform-origin 参数 '{value}'`；坐标解析按紧邻后缀分支：

```rust
fn parse_origin_coordinate(value: &str) -> Option<LengthSpec> {
    if let Some(number) = value.strip_suffix('%') {
        parse_plain_decimal(number).map(LengthSpec::Percent)
    } else if let Some(number) = value.strip_suffix("px") {
        parse_plain_decimal(number).map(LengthSpec::Px)
    } else {
        parse_plain_decimal(value).map(LengthSpec::Px)
    }
}
```

任一坐标返回 `None` 时仍报告 `非法 transform-origin 坐标 '{value}'`；不改变 `parse_plain_decimal` 的有限十进制、单符号、单小数点、至少一位数字、有限性与负零规则，不修改其他 transform 函数解析器。

- [x] **Step 2: 展开为公开 TransformOrigin 与 Length**

把宏展开替换为：

```rust
let transform_origin = expand_optional(style.transform_origin.map(|origin| {
    let x = expand_length(origin.x);
    let y = expand_length(origin.y);
    quote! { rgui_lang::TransformOrigin { x: #x, y: #y } }
}));
```

确认 `view!`/`script!` 不解析或改写 `Style.transform_origin`，仅透明传递强类型值。

- [x] **Step 3: 新增公开模型、重导出并迁移 Style**

在 `rgui-lang/src/style.rs` 增加：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformOrigin {
    pub x: Length,
    pub y: Length,
}
```

将 `Style.transform_origin` 改为 `Option<TransformOrigin>`，保留 `self.transform_origin = other.transform_origin.or(self.transform_origin)`；在 `rgui-lang/src/lib.rs` 重导出 `TransformOrigin`，不修改 `Point` 或 `LayoutNode.transform_origin` 类型。

- [x] **Step 4: 机械迁移仓内全部调用点并编译验证**

把仓内 `Some(Point::new(x, y))` 形式的原点构造/断言改为 `Some(TransformOrigin { x: Length::Px(x), y: Length::Px(y) })`，使用已有 `Percent` 值时保持百分比身份；不得只迁移已知文件列表，必须依据 `cargo check --workspace --all-targets --all-features` 的穷尽报错逐项修正，并检查 `rgui-lang/tests/ui/pass/**` 与文档代码块。

运行：

```bash
cargo test -p rgui-lang --test style_transform_origin_percentage_macro --all-features
cargo test -p rgui-lang --test style_transform_origin_percentage_model --all-features
cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: 宏/模型测试通过；编译通过夹具通过；旧与新增拒绝夹具按预期失败且 `.stderr` 匹配；无仓内旧 `Option<Point>` 类型错误。

### Task 4: 实现 signed 归一与最终 border_box 延迟解析

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_origin_percentage_numeric.rs`
- Create: `rgui-lang/tests/layout_transform_origin_percentage_composition.rs`

**Interfaces:**
- Consumes: `TransformOrigin { x: Length, y: Length }`、`Style.transform_origin: Option<TransformOrigin>`、最终 `border_box` 与 `NormalizedStyle`。
- Produces: `NormalizedStyle.transform_origin: Option<TransformOrigin>`、`resolve_transform_origin(value: Option<TransformOrigin>, width: f32, height: f32) -> Point`、`LayoutNode.transform_origin: Point`。

- [x] **Step 1: 写数值、基准、组合与隔离的失败测试**

在 `layout_transform_origin_percentage_numeric.rs` 创建 `assert_positive_zero`、`assert_node_safe`、`assert_repeatable` 与 `node_by_id` 辅助，测试节点尺寸 `(80, 40)`、padding/border 使 content box 更小且祖先尺寸不同，断言：

```rust
assert_eq!(padded.local_border_box.width, 80.0);
assert_eq!(padded.local_border_box.height, 40.0);
assert_eq!(padded.local_content_box.width, 70.0);
assert_eq!(padded.local_content_box.height, 30.0);
assert_eq!(node_by_id(&tree, "zero_x").transform_origin, Point::new(0.0, 30.0));
assert_eq!(node_by_id(&tree, "bottom_right").transform_origin, Point::new(80.0, 40.0));
assert_eq!(node_by_id(&tree, "mixed").transform_origin, Point::new(-10.0, 4.0));
assert_eq!(node_by_id(&tree, "negative").transform_origin, Point::new(-20.0, 60.0));
assert_eq!(node_by_id(&tree, "overflow").transform_origin, Point::new(160.0, -4.0));
```

覆盖 `(0,40)`、`(80,0)` 零轴、`None` 解析为中心、显式 `50% 50%` 与 `None` 数值等价但 `Style.transform_origin` 仍为 `Some`、负零归正零、`f64::from(base) * f64::from(percent) / 100.0` 与 `f32` 直接乘积不同的精度断言、连续两次 `compute_layout` 相等及所有公开值有限。程序化注入 `Px(-0.0)`、`Percent(-0.0)`、`NaN`、`±INFINITY`、`f32::MAX`、`f32::MIN`，验证两轴归一为 `0.0`/`±(f32::MAX / 4.0)` 且保留单位，最终布局不 panic、结果安全。

在 `layout_transform_origin_percentage_composition.rs` 写单 `translate`、`scale`/`rotate`/`skew`/`matrix`、单元素列表、有序混合列表、`translateX`/`translateY` 等价、旋转/缩放祖先 `parent ∘ own` 的精确仿射断言；加入同一节点/祖先在 `None`、`0% 0%`、`100% 100%`、`10% 20px` 与 `Px`/`Percent` 切换之间比较正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 的测试，断言除视觉几何外全部逐项一致。

Expected: 首次运行时因 `Style.transform_origin` 已是新类型但布局仍把新类型当 `Point` 或未正确解析而失败，确认数值/基准断言在实现前转红。

- [x] **Step 2: 抽取并复用 signed 归一**

在 `rgui-lang/src/style.rs` 把既有有限/钳制/负零逻辑整理为 `pub(crate) fn normalize_signed_length(value: Length) -> Length`，返回相同变体：

```rust
pub(crate) fn normalize_signed_length(value: Length) -> Length {
    match value {
        Length::Px(value) => Length::Px(normalize_signed_component(value)),
        Length::Percent(value) => Length::Percent(normalize_signed_component(value)),
    }
}

fn normalize_signed_component(value: f32) -> f32 {
    if !value.is_finite() {
        0.0
    } else {
        let clamped = value.clamp(-(f32::MAX / 4.0), f32::MAX / 4.0);
        if clamped == 0.0 { 0.0 } else { clamped }
    }
}
```

让既有 `TransformList::new` 平移归一调用该函数，保持其所有现有行为；在 `NormalizedStyle::from_style` 中对 `transform_origin` 的 `x`/`y` 调用同一函数，保留 `Option` 与单位身份，不解析百分比。

- [x] **Step 3: 在最终本地 border_box 后解析原点**

在 `rgui-lang/src/layout.rs` 将 `NormalizedStyle.transform_origin` 改为 `Option<TransformOrigin>`，并实现纯函数：

```rust
fn resolve_origin_axis(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => normalize_signed(value),
        Length::Percent(percent) => {
            let resolved = f64::from(normalize_length(base))
                * f64::from(normalize_signed(percent))
                / 100.0;
            if !resolved.is_finite() {
                0.0
            } else {
                let clamped = resolved.clamp(
                    -f64::from(MAX_LAYOUT_EXTENT),
                    f64::from(MAX_LAYOUT_EXTENT),
                ) as f32;
                if clamped == 0.0 { 0.0 } else { clamped }
            }
        }
    }
}

fn resolve_transform_origin(
    value: Option<TransformOrigin>,
    width: f32,
    height: f32,
) -> Point {
    match value {
        Some(origin) => Point::new(
            resolve_origin_axis(origin.x, width),
            resolve_origin_axis(origin.y, height),
        ),
        None => Point::new(normalize_length(width) * 0.5, normalize_length(height) * 0.5),
    }
}
```

保持调用点在 `append_node` 的最终 `border_box` 与规范化样式已知之后，不把解析移到计算 `content_box`、祖先尺寸、包含块或中间变换之前。保持 `own_visual_affine` 的单个 `Transform::Translate` 直接路径与其余单函数/列表的一次 `T(origin) ∘ M ∘ T(-origin)`，不改变列表顺序、祖先 `parent ∘ own` 或 `has_transform`。

- [x] **Step 4: 运行数值与组合测试转绿**

运行：

```bash
cargo test -p rgui-lang --test layout_transform_origin_percentage_numeric --all-features
cargo test -p rgui-lang --test layout_transform_origin_percentage_composition --all-features
cargo test -p rgui-lang --test layout_transform_origin_percentage_macro --all-features
cargo test -p rgui-lang --test style_transform_origin_percentage_model --all-features
```

Expected: 全部通过，覆盖精确最终 `border_box` 基准、border/padding、零轴、负/越界、极端值与负零、单 `Translate`、单次原点、列表/祖先顺序及布局求解隔离。

### Task 5: 精确几何、双后端与 runtime 回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_origin_percentage_geometry.rs`
- Create: `rgui-graphics-cpu/tests/transform_origin_percentage.rs`
- Create: `rgui-graphics-gpu/tests/transform_origin_percentage.rs`
- Create: `rgui-runtime/tests/transform_origin_percentage.rs`

**Interfaces:**
- Consumes: 最终 `LayoutNode.local_to_final`、`transform_origin`、精确多边形、裁剪、显示列表与 `Clip`。
- Produces: 精确凸几何、AABB、可见性、逆仿射命中、局部圆角/描边、CPU/GPU 和交互一致性证据。

- [x] **Step 1: 写精确几何与奇异测试**

在 `layout_transform_origin_percentage_geometry.rs` 对 `0% 0%`、`50% 50%`、`100% 100%`、负百分比和越界原点分别结合 `scale`、旋转、skew、matrix、有序列表与裁剪祖先，显式计算期望 `T(origin) ∘ M ∘ T(-origin)` 与 `parent ∘ own`，断言四角映射、`border_polygon`/`content_polygon`/`clip_polygon` 精确凸变换/凸交、`border_box`/`clip_rect` 仅是保守 AABB、`visible` 不使用 AABB 角外误判、`hit_test` 仅命中精确裁剪且逆仿射后位于本地边框盒内的点。加入 `scaleX(0)`、零矩阵、奇异列表与祖先组合，断言最终仿射不可逆、不可见、无显示命令、不可命中且全部值有限。

Expected: 运行测试并核对精确多边形、裁剪、可见性与命中真值；若发现几何偏差，先保留失败断言定位解析或传播根因并修复，不得弱化 AABB/凸几何断言。

- [x] **Step 2: 写 CPU 与 GPU 显示契约测试**

在 `rgui-graphics-cpu/tests/transform_origin_percentage.rs` 构造含像素/百分比/混合原点、单轴/双轴缩放、矩阵、有序列表、负行列式、旋转、skew、裁剪祖先、局部圆角与描边的 `DisplayList`，断言命令保留局部矩形/圆角/描边与单一最终 `Affine2D`，精确凸裁剪和局部圆角/描边 SDF 在像素上正确，并与等价像素原点基线逐像素一致。

在 `rgui-graphics-gpu/tests/transform_origin_percentage.rs` 使用同一场景，分别渲染百分比原点与等价像素原点基线并断言既有容差内一致。GPU 初始化仅允许如下显式跳过：

```rust
fn render_gpu_or_skip(list: &DisplayList, scene: &str) -> Option<Frame> {
    let mut renderer = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform-origin percentage {scene}: {reason}");
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    Some(renderer.render(list).expect("GPU render"))
}
```

其他初始化错误、渲染错误或前后端不一致均视为失败；不得伪造 GPU 通过。

Expected: CPU 测试通过；GPU 测试在可用环境中通过，在明确的 `GpuUnavailable` 语义下以非空原因显式跳过。

- [x] **Step 3: 写无窗口 runtime 交互测试**

在 `rgui-runtime/tests/transform_origin_percentage.rs` 使用 `InteractionRuntime`、`InputEvent` 与显示列表快照，覆盖百分比/混合原点节点及裁剪祖先的显示、精确命中、AABB 角外不命中、裁剪/不可逆节点不命中、气泡、同步、滚动偏移和非法 `Point`/delta 事件。为同一场景分别用等价像素原点与百分比原点布局，断言显示与命中一致，并断言切换原点不会改变未缩放布局求解结果。

Expected: 显示列表、命中目标、气泡、同步与重复同步全部通过，奇异/不可逆节点不可命中且无命令。

### Task 6: ECC 审查、成熟库评估与 1.23 文档

**Files:**
- Read/Load: ECC `rust-patterns`、`rust-testing`、`security-review`
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-review.md`
- Modify: `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`

**Interfaces:**
- Consumes: Task 2 至 Task 5 的实现、测试与实际验证输出。
- Produces: 零未解决发现的 Rust/安全审查记录与一致的 `1.23` 文档。

- [x] **Step 1: 执行 ECC Rust 与安全审查**

按 `ecc:rust-patterns`、`ecc:rust-testing` 检查公开字段迁移、函数式纯解析、错误诊断、signed 归一、`f64` 有限性、最终 `border_box` 时序、`Some`/`None` 身份、单 `Translate`/单次原点/列表/祖先、无 `unsafe`、无新依赖、无运行期解析器、无后端字段或分支改动。加载 `ecc:security-review` 审查恶意/极端输入、有限性/panic 风险、宏展开输入边界与 GPU/runtime 跳过语义。

将每条发现先转成失败测试或夹具，再修复并复跑对应命令。把审查范围、发现、处理与最终 `0` 个未解决发现写入 `docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-review.md`；若仍有未解决发现，不进入文档结论与验证阶段。

Expected: 审查报告记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`，并有真实测试/命令证据支撑。

- [x] **Step 2: 记录成熟库评估与选择自研原因**

在设计评审/最终文档中保留并核对以下四个候选评估：`cssparser`（MPL-2.0，成熟但面向运行期 CSS token 解析，与禁止运行期 CSS 解析器及编译期展开红线冲突，不引入）；`lightningcss`（MPL-2.0，完整 CSS 解析/转换超出受限子集并扩大构建/依赖面，不引入）；`euclid`（MPL-2.0，通用几何类型不能替代项目 `Affine2D` 的有限钳制、奇异与凸几何契约，不引入）；`kurbo`（Apache-2.0 OR MIT，路径/曲线库不能减少本轮 `Length`/`TransformOrigin`/比例解析复杂度，不引入）。结论必须是仅扩展既有 `Length`、`Affine2D` 与纯布局解析器，无新增依赖、`unsafe`、运行期解析器、JIT 或 tracing GC。

Expected: 五份文档和审查记录对候选许可证、维护/契合度、不引入原因与自研边界表述一致，不虚构在线依赖检查结果。

- [x] **Step 3: 更新五份 1.23 文档**

逐份核对当前内容后更新至版本 `1.23`：`docs/language-subset.md` 记录精确语法、`Length` 展开、`TransformOrigin` 公开字段迁移与诊断；`docs/layout-geometry.md` 记录 signed 归一、`f64` 最终本地 `border_box` 公式、显式零/缺省中心、单 `Translate`/单次原点/列表/祖先及精确几何；`docs/architecture.md` 记录宏→模型→布局纯解析边界与无后端改动；`docs/framework-blueprint.md` 记录公开 API 迁移与组件/脚本状态驱动；`docs/verification.md` 记录实际迁移的 UI 夹具、真实命令与退出结果、GPU 跳过语义（若发生）和剩余非目标。删除所有把 `transform-origin` 百分比列为非法或未实现的当前陈述，同时明确保留关键字、单值简写、`calc()`、其他单位、`matrix3d`、三维/透视、`clip-path`、动画、grid、文本测量、增量布局与运行期解析为不支持。

Expected: 五份文档均与最终代码、夹具、审查和真实命令输出一致；历史版本章节不篡改，当前版本顶部状态与证据同步更新。

### Task 7: 全量验证、一致性审计与交付门禁

**Files:**
- Modify: `openspec/changes/layout-transform-origin-percentage-foundation/tasks.md`（仅在对应工作真实完成后勾选）
- Modify: 本计划（仅在任务真实完成后勾选并更新执行状态）
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-consistency.md`

**Interfaces:**
- Consumes: 已实现代码、迁移夹具、审查报告、五份文档与 Task 1 至 Task 6 的真实输出。
- Produces: 完整验证记录、零发现一致性审计，以及停在 `delivery_approved` 待用户接受的交付包。

- [x] **Step 1: 运行 OpenSpec 严格校验**

```bash
openspec validate layout-transform-origin-percentage-foundation --strict --no-interactive
openspec validate --specs --strict --no-interactive
```

Expected: 变更级校验通过；全量规格校验真实记录结果，已知既有 `openspec/specs/layout-flex-wrap/spec.md` 超长 requirement 警告不修改基线；任何新增失败必须修复后重跑。

- [x] **Step 2: 运行全工作区格式、lint、测试、垂直切面与元数据检查**

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
```

Expected: 每条命令记录真实退出码和关键输出；任何失败先定位根因、补测试并修复后复跑。GPU/CUDA 不可用时只接受 Runtime 测试中既有的显式 `GpuUnavailable` 语义并原样记录原因，不把其他失败记为通过。

- [x] **Step 3: 检查编译产物上限与禁止项**

```bash
scripts/check-target-size.sh
```

Expected: `target/` 不超过 5,000,000,000 bytes；若脚本非零，执行 `cargo clean` 后重新运行必要验证并再次检查，记录最终真实结果。核对 `git diff` 与依赖图确认无 `unsafe`、新第三方依赖、运行期 CSS/几何解析器、JIT、tracing GC、GPU 字段/分支或 shader 布局变更。

- [x] **Step 4: 更新任务/计划、写一致性报告并登记真实证据**

只勾选已由命令和测试证明完成的 `tasks.md` 与本计划步骤，把计划顶部状态更新为“实现、审查、验证与一致性复核完成；等待 `delivery_approved`”。在一致性报告逐项记录：规格覆盖、类型/字段一致、夹具迁移事实、五份文档一致、成熟库评估、审查发现归零、实际命令结果、target 大小、无 `unsafe`/新依赖/后端改动、未解决问题为空。

按实际状态运行一致性过期声明检查与证据登记：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --json --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":false,"open_findings":0,"report":"docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --json --data '{"report":"docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-consistency.md","findings_resolved":true,"open_findings":0,"tasks_updated":true}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
```

Expected: 一致性审计零发现并进入 `CONSISTENCY_VERIFIED`；若门禁拒绝，按实际缺失证据补齐，不伪造记录。

- [x] **Step 5: 验证证据与宿主信任，请求 delivery_approved 后停止**

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

Expected: 证据校验通过、hooks 受信、阶段为 `CONSISTENCY_VERIFIED`、下一门禁为 `delivery_approved`。立即停止，不使用三段式汇报以外的提前归档/提交/推送/发布/部署；展示实际修改文件、真实验证命令与结果、审查/一致性结论、已知风险、target 大小及 `approve.py` 原始审批摘要和精确 `批准 <token>` 行。未收到用户对该令牌的明确批准前，不执行规格同步、归档、提交或推送。

## Self-Review

- **规格覆盖：** Task 2/3 覆盖编译期合法语法、公开 `TransformOrigin`/`Length`、独立级联、显式零、重复声明、完整拒绝矩阵、旧夹具迁移与全仓构造迁移；Task 4 覆盖 signed 归一、最终本地 `border_box` 基准、border/padding、零轴、负/越界、非有限/极端值、单 `Translate`、单次原点、列表与祖先、布局求解隔离；Task 5 覆盖精确凸几何、AABB、可见性、裁剪、逆仿射命中、局部 SDF、CPU/GPU 与 runtime；Task 6 覆盖 ECC Rust/安全审查、四候选库评估与五份 `1.23` 文档；Task 7 覆盖严格校验、全工作区命令、target 限额、一致性证据与 `delivery_approved` 停点。
- **接口一致：** 计划统一使用 `TransformOrigin { pub x: Length, pub y: Length }`、`Style.transform_origin: Option<TransformOrigin>`、`LayoutNode.transform_origin: Point`、`Option<Point>` 旧值机械迁移到 `Option<TransformOrigin>`；归一与 `f64` 公式在实现片段、测试与文档要求中使用同一名称、类型与边界。
- **TDD 先红后绿：** Task 2 先写宏/模型/UI 红灯测试，Task 3 作最小实现并迁移调用点；Task 4 先写数值/组合/隔离红灯测试再实现解析；Task 5 先写几何/双后端/runtime 测试；Task 6 审查发现必须先补失败测试再修复。
- **无占位符：** 所有任务给出明确文件、接口、代码片段、命令、预期结果与人工停点，不含未决设计项；任务按执行者可直接照做的粒度拆分。
- **门禁纪律：** 拟定计划期间不修改源码、测试、文档实现内容或已批准 OpenSpec；所有复选框保持 `- [ ]`；`plan_approved` 前不执行实现命令，不绕过审批、证据或一致性门禁，不提前归档、提交、推送、发布或部署。
