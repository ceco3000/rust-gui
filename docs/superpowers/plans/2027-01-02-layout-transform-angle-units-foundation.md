# Layout Transform Angle Units Foundation Implementation Plan

> **执行状态：已完成并归档。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付 `1.25` 的受限编译期二维角度单位：`style!` 将 `rotate`、`skew`、`skewX`、`skewY` 的有限十进制参数按紧邻且严格小写的 `deg`、`rad`、`grad`、`turn` 在编译期以 `f64` 换算为有限 `f32` 度值，负零归 `+0.0`，只展开既有 `Transform`/`TransformFunction` 的 `f32` 度字段，并完整保持旋转归一、切变存储/钳制、单轴等价、原点/列表/祖先、精确几何、裁剪、命中、局部 SDF 及 CPU/GPU/runtime 契约。

**Architecture:** 唯一生产代码改动位于 `rgui-macros/src/css.rs`：新增共用严格角度解析函数，统一执行 ASCII 空白裁剪、十进制语法校验、单位顺序识别（`grad` 必须先于 `rad`）、`f64` 换算、有限 `f32` 可表示性检查和负零归一；`rotate` 在换算后继续调用既有 `normalize_rotate_degrees`，`skew`/`skewX`/`skewY` 仅返回换算度值，不新增周期归一，`skewX(a)` 与 `skewY(b)` 继续分别固定另一轴为精确 `0.0`。`rgui-lang` 的公开模型、归一函数、布局、图形核心、CPU/GPU 后端和 runtime 不增加字段、分支、shader 布局或运行期解析器。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`、`trybuild` UI 套件、集成/离屏渲染测试和 Delivery Conductor 门禁。

**Spec:** `openspec/changes/layout-transform-angle-units-foundation/proposal.md`、`design.md`、`tasks.md`、`specs/layout-transform-angle-units-foundation/spec.md`、`specs/compile-time-language/spec.md`、`specs/layout-transform-rotate-affine/spec.md`、`specs/layout-transform-skew-foundation/spec.md`、`specs/layout-transform-skew-axis-foundation/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在用户对计划令牌明确回复前，不修改 Rust 源码、测试、实现文档或已批准 OpenSpec 文件；计划阶段所有复选框保持 `- [ ]`。获批后不得改写已批准规格；若发现冲突先报告并按已确认的公开行为契约处理，不用代码静默扩缩规格。
- 首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载并执行 Rust 专项审查与 `security-review`。每个审查发现先补失败测试或夹具，再修复并复跑。
- **既有行为冲突的明确决议：** 已批准 `design.md` 中“宏不归一旋转”和“`rotate(1turn)` 得到 `180deg`”的表述与当前源码及规格中的既有归一契约冲突。本仓库当前 `parse_transform_rotate` 明确调用 `normalize_rotate_degrees`，且 `style_transform_rotate_macro.rs`、`layout_transform_rotate_numeric.rs` 已锁定 `(-180, 180]` 半开归一（`rotate(450deg) -> 90.0`、`-180 -> 180.0`、`720 -> 0.0`）。因此实施以规格的“保持既有旋转归一”与现有测试为准：`rotate(0.5turn) -> 180.0`、`rotate(1turn) -> 0.0`、`rotate(-0.25turn) -> -90.0`，不采用设计文档中的矛盾示例，也不修改已批准 OpenSpec 文件。
- 公开模型固定不变：`Transform::Rotate { degrees: f32 }`、`Transform::Skew { x_degrees: f32, y_degrees: f32 }`、`TransformFunction::Rotate { degrees: f32 }`、`TransformFunction::Skew { x_degrees: f32, y_degrees: f32 }`、`Style.transform: Option<Transform>` 与 `TransformList` 1 至 8 项容量/顺序不变；不得新增 `Angle`、`AngleUnit`、单位字符串或重复公开类型。
- 角度参数仅由 `rotate`、`skewX`、`skewY` 的恰好 1 个参数和 `skew` 的 1 或 2 个参数消费；每参数先去外围 ASCII 空白，数值可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点，单位必须紧邻且严格小写，仅接受 `deg`、`rad`、`grad`、`turn`。双轴 `skew(a, b)` 允许两轴单位不同；`skew(a)` 的 `y_degrees` 与 `skewY(b)` 的 `x_degrees` 精确为 `+0.0`。
- 换算严格使用 `f64`：`deg = n`、`rad = (n * 180.0) / std::f64::consts::PI`、`grad = n * 0.9`、`turn = n * 360.0`。检查输入与换算结果有限、折回 `f32` 后有限可表示；负零归 `+0.0`，宏不做布局上限钳制。`grad` 识别必须先于 `rad`，避免 `grad` 被错误剥离为 `g + rad`。
- `rotate` 在单位换算后继续执行既有 `normalize_rotate_degrees`，不绕过或重复新的周期规则；`skew`/`skewX`/`skewY` 的宏与公开存储度值保持非周期，布局继续经既有 `normalize_transform_skew_degrees`（有限钳制到 `±(f32::MAX / 4.0)`、非有限归 `0.0`），`Affine2D::skew_degrees` 不改。
- 拒绝裸数字、`%`、`px`/`em`/`rem`/`pt`、任何大写/混合单位、数值与单位间空白、`calc()`、表达式、指数、`NaN`/`inf`、空/缺失/多余/尾随逗号参数、双参数 `rotate`/`skewX`/`skewY`、三参数及以上 `skew`、嵌套/畸形括号、相邻函数无 ASCII 空白、函数间逗号、额外 token 和第 9 项；`scale`/`scaleX`/`scaleY`/`translate*`/`matrix`/`transform-origin` 不接受角度单位。不得降级样式或生成部分 AST。
- 保持既有精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、逆仿射命中、局部圆角/描边 SDF、层叠顺序、单次 `T(origin) ∘ M ∘ T(-origin)`、列表 `F1 ∘ ... ∘ Fn`、单 `Translate` 直接路径、祖先 `parent ∘ own`、正常流/flex/尺寸/定位/滚动/粘性/包含块隔离。不得新增后端字段、分支、shader 布局、第三方依赖、运行期 CSS/几何解析器、`unsafe`、JIT 或 tracing GC。
- 所有新增测试必须先红后绿：只有记录真实红灯、完成对应实现并复跑转绿后才勾选步骤。GPU 测试仅在返回非空 `RenderError::GpuUnavailable(reason)` 时按显式语义跳过并原样记录，其他初始化错误和渲染错误不得记为跳过或通过。

## Task 1: 写红灯宏/模型测试并迁移、扩展 UI 夹具

**Files:**
- Create: `rgui-lang/tests/style_transform_angle_units_macro.rs`
- Create: `rgui-lang/tests/style_transform_angle_units_model.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_rotate_units_valid.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_skew_units_valid.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_skew_axis_units_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_angle_units_rotate_invalid.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_angle_units_skew_invalid.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_angle_units_non_angle.rs` 及 `.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_rotate_rad.rs` 及 `.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_rotate_turn.rs` 及 `.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_skew_rad.rs` 及 `.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_skew_turn.rs` 及 `.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_skew_grad.rs` 及 `.stderr`
- Modify: `rgui-lang/tests/ui/fail/style_transform_skew_axis_units.rs` 及 `.stderr`

**Interfaces:**
- Consumes: 现有 `style!` 宏入口、`Transform`/`TransformFunction`/`TransformList` 公开 API 和 `trybuild` 的 `tests.pass("tests/ui/pass/*.rs")` / `tests.compile_fail("tests/ui/fail/*.rs")` 收集规则。
- Produces: 四单位的编译通过、公开值载荷、单轴缺省、列表顺序、显式零、混合单位及完整拒绝矩阵的首批可执行规格。

- [x] **Step 1: 写宏展开与换算红灯测试**

在 `rgui-lang/tests/style_transform_angle_units_macro.rs` 写入：

```rust
use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn rad_to_deg(radians: f64) -> f32 {
    ((radians * 180.0) / std::f64::consts::PI) as f32
}

fn list(function: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(function).expect("valid list"))
}

fn assert_positive_zero(value: f32) {
    assert_eq!(value.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn macro_converts_all_four_units_and_preserves_rotate_normalization() {
    let sheet = style! { "
        .deg { transform: rotate(-180deg); }
        .rad { transform: rotate( 1rad ); }
        .grad { transform: rotate(200grad); }
        .half { transform: rotate(0.5turn); }
        .quarter { transform: rotate(-0.25turn); }
        .full { transform: rotate(1turn); }
        .zero { transform: rotate(-0deg); }
    " };
    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Rotate { degrees: 180.0 }));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Rotate { degrees: rad_to_deg(1.0) }));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Rotate { degrees: 180.0 }));
    assert_eq!(sheet.rules()[3].style.transform, Some(Transform::Rotate { degrees: 180.0 }));
    assert_eq!(sheet.rules()[4].style.transform, Some(Transform::Rotate { degrees: -90.0 }));
    assert_eq!(sheet.rules()[5].style.transform, Some(Transform::Rotate { degrees: 0.0 }));
    match sheet.rules()[6].style.transform {
        Some(Transform::Rotate { degrees }) => assert_positive_zero(degrees),
        other => panic!("expected explicit zero rotate, got {other:?}"),
    }
}

#[test]
fn macro_skew_and_single_axis_mapping_mix_units_without_periodic_rewrite() {
    let sheet = style! { "
        .both { transform: skew(1rad, 0.5turn); }
        .grad { transform: skew(50grad, -200grad); }
        .x { transform: skewX(100grad); }
        .y { transform: skewY(0.25turn); }
        .zero { transform: skew(-0grad, +0turn); }
        .ordered { transform: rotate(1rad) skew(50grad) skewX(0.25turn) skewY(-180deg); }
    " };
    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Skew {
        x_degrees: rad_to_deg(1.0),
        y_degrees: 180.0,
    }));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Skew {
        x_degrees: 45.0,
        y_degrees: -180.0,
    }));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Skew {
        x_degrees: 90.0,
        y_degrees: 0.0,
    }));
    assert_eq!(sheet.rules()[3].style.transform, Some(Transform::Skew {
        x_degrees: 0.0,
        y_degrees: 90.0,
    }));
    match sheet.rules()[4].style.transform {
        Some(Transform::Skew { x_degrees, y_degrees }) => {
            assert_positive_zero(x_degrees);
            assert_positive_zero(y_degrees);
        }
        other => panic!("expected explicit zero skew, got {other:?}"),
    }
    assert_eq!(sheet.rules()[5].style.transform, Some(list(&[
        TransformFunction::Rotate { degrees: rad_to_deg(1.0) },
        TransformFunction::Skew { x_degrees: 45.0, y_degrees: 0.0 },
        TransformFunction::Skew { x_degrees: 90.0, y_degrees: 0.0 },
        TransformFunction::Skew { x_degrees: 0.0, y_degrees: -180.0 },
    ])));
}
```

Expected: 首次运行因 `rad`/`grad`/`turn` 被过程宏拒绝而编译失败，确认新增行为尚未实现。

- [x] **Step 2: 写公开模型与列表等价红灯测试**

在 `rgui-lang/tests/style_transform_angle_units_model.rs` 断言：

- `rotate(180deg)`、`rotate(0.5turn)`、`rotate(200grad)` 与 `rotate(3.141592653589793rad)` 的 `Style.transform` 相等，经 `compute_layout` 得到的 `LayoutNode.transform_list` 也相等，并与直接构造 `Transform::Rotate { degrees: 180.0 }` 逐字段一致；显式 `rotate(0turn)` 与 `rotate(1turn)` 仍为 `Some`。
- `skew(50grad)` 与 `skew(45deg)`、`skewX(100grad)` 与 `skew(90deg, 0deg)`、`skewY(0.5turn)` 与 `skew(0deg, 180deg)` 相等，未指定轴使用 `to_bits()` 确认为 `+0.0`。
- 1、2、8 项含四单位混合列表保留容量、顺序、每项变体与最终变换载荷；重复声明 `.one` 与 `.list` 由后一声明整体覆盖；显式零不折叠为 `None`。
- 通过 `StyleRule` 程序化构造 `Transform::Rotate`/`Transform::Skew` 的既有字段和派生不变，不要求任何新转换 API。

Expected: 与 Step 1 一起确认宏合法输入红灯；模型断言只使用既有公开类型，不因新增 API 失败。

- [x] **Step 3: 新增 compile-pass 夹具并复查所有角度单位失败夹具**

新增三个 `tests/ui/pass/` 夹具，覆盖 `rotate`、双轴 `skew`、`skewX`/`skewY` 的四单位、外围 ASCII 空白、混合单位和显式零。逐项复查 `rgui-lang/tests/ui/`：

- 删除五个确认变为合法的失败夹具及其 `.stderr`：`style_transform_rotate_rad.rs`、`style_transform_rotate_turn.rs`、`style_transform_skew_rad.rs`、`style_transform_skew_turn.rs`、`style_transform_skew_grad.rs`；它们的合法写法改由 Step 3 的 compile-pass 与宏/模型测试覆盖。
- 修改 `style_transform_skew_axis_units.rs`，移除其中已合法的 `skewY(1rad)`、`skewY(0.5turn)`、`skewX(100grad)`，只保留仍须失败的 `skewX(10)`、`skewX(10DEG)`、`skewY(10%)`、`skewX(10 deg)`、`skewY(calc(10deg))`，同步行号与 `.stderr`。
- 保留并复查 `style_transform_rotate_uppercase.rs`、`style_transform_skew_uppercase_unit.rs`、`style_transform_skew_unit_space.rs`、`style_transform_skew_overflow.rs`、`style_transform_skew_axis_numeric.rs`、`style_transform_skew_axis_arguments.rs`、`style_transform_skew_axis_syntax.rs`、`style_transform_axis_functions_units.rs` 及其他列表/语法夹具；不得删除仍应失败的裸数字、错误大小写、空白、`%`、`calc()`、其他单位或参数错误。

新增三个失败夹具覆盖尚未由既有文件完整锁定的矩阵：旋转非法数值/单位/参数/分隔与相邻函数；skew/skewX/skewY 非法单位/数值/参数/三参/空项/尾随逗号；`scale`、`scaleX`、`scaleY`、`translate*`、`matrix`、`transform-origin` 传入角度单位及第 9 项。至少逐条包含 `rotate(10)`、`rotate(10%)`、`rotate(10Rad)`、`rotate(10 rad)`、`rotate(10px)`、`rotate(1e2rad)`、`rotate(calc(1rad))`、`rotate(NaNdeg)`、`rotate(infrad)`、`rotate()`、`rotate(1rad, 2rad)`、`rotate(1rad,)`、`rotate(1radrad)`、`skew(10)`、`skew(1rad, 2)`、`skew(1rad, 2turn, 3grad)`、`skewX(10)`、`skewX(10DEG)`、`skewX(10 deg)`、`skewY(10%)`、`skewY(calc(10deg))`、嵌套/畸形括号、错误函数大小写、函数名与 `(` 间空白、函数间无 ASCII 空白、函数间逗号、额外 token、`scale(1rad)`、`scaleX(180deg)`、`scaleY(0.5turn)`、`translateX(1rad)`、`matrix(1, 0, 0, 1, 1rad, 0)`、`transform-origin: 1rad 0turn`、第 9 项，以及不属于指数记法但纯十进制位数超过有限 `f32` 可表示范围的输入（如 `rotate(999999999999999999999999999999999999999999deg)`、`skew(999999999999999999999999999999999999999999grad, 0deg)`、`skewX(999999999999999999999999999999999999999999turn)`、`skewY(999999999999999999999999999999999999999999rad)`）。

使用以下命令生成新增或迁移后的 `.stderr`，随后逐条人工核对源码位置、`transform`/`transform-origin`/具体函数语境与非法原因：

```bash
TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: 新 pass 夹具当前因合法单位尚未支持而失败；新/保留 fail 夹具仅在 `TRYBUILD=overwrite` 同步真实诊断后稳定匹配，旧合法行不再被要求失败。

## Task 2: 实现严格共享角度解析与编译期换算

**Files:**
- Modify: `rgui-macros/src/css.rs`

**Interfaces:**
- Consumes: `parse_transform_rotate`、`parse_transform_skew`、`parse_transform_skew_axis`、`parse_transform_skew_angle`、`parse_transform_axis_argument`、`normalize_rotate_degrees` 和既有 `self.error`/`self.parse_plain_decimal` 诊断通道。
- Produces: 私有 `fn parse_angle_argument(&self, raw: &str, property: &str) -> syn::Result<f32>`，返回经 `f64` 换算、有限可表示且负零归一的 `f32` 原始度值；`rotate` 调用后继续走 `normalize_rotate_degrees`，其他三个函数直接消费该度值。

- [x] **Step 1: 添加严格十进制校验与单位换算辅助函数**

在 `rgui-macros/src/css.rs` 的解析器实现中增加一个私有辅助函数，先做纯 ASCII 十进制校验，再按 `grad`、`deg`、`rad`、`turn` 顺序剥离紧邻后缀并换算。核心语义如下（可按既有错误文案风格拆成具名纯函数，但不得改变校验集合、运算顺序或错误语境）：

```rust
fn parse_angle_argument(&self, raw: &str, property: &str) -> syn::Result<f32> {
    let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
    let invalid = || self.error(format!("非法 {property} 角度 '{trimmed}'"));
    let (number, unit) = trimmed
        .strip_suffix("grad")
        .map(|number| (number, "grad"))
        .or_else(|| trimmed.strip_suffix("deg").map(|number| (number, "deg")))
        .or_else(|| trimmed.strip_suffix("rad").map(|number| (number, "rad")))
        .or_else(|| trimmed.strip_suffix("turn").map(|number| (number, "turn")))
        .ok_or_else(invalid)?;
    if number.is_empty()
        || number.chars().any(|character| character.is_ascii_whitespace())
    {
        return Err(invalid());
    }
    let unsigned = number.strip_prefix(['+', '-']).unwrap_or(number);
    let valid = !unsigned.is_empty()
        && unsigned
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.')
        && unsigned
            .chars()
            .filter(|character| *character == '.')
            .count()
            <= 1
        && unsigned.chars().any(|character| character.is_ascii_digit());
    if !valid {
        return Err(invalid());
    }
    let value = number.parse::<f64>().map_err(|_| invalid())?;
    if !value.is_finite() {
        return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
    }
    let converted = match unit {
        "deg" => value,
        "rad" => (value * 180.0) / std::f64::consts::PI,
        "grad" => value * 0.9,
        "turn" => value * 360.0,
        _ => return Err(invalid()),
    };
    if !converted.is_finite() {
        return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
    }
    let degrees = converted as f32;
    if !degrees.is_finite() {
        return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
    }
    Ok(if degrees == 0.0 { 0.0 } else { degrees })
}
```

此函数不调用 `parse_plain_decimal` 作为中间解析，因为后者使用 `f32`，会丢失规格要求的 `f64` 单位换算与溢出前检查；它也不钳制到布局上限。错误函数须保留 `property` 中的 `transform rotate`、`transform skew`、`transform skewX` 或 `transform skewY` 语境。

- [x] **Step 2: 接入 `rotate`、`skew`、`skewX`、`skewY` 四个入口**

将 `parse_transform_rotate` 的 `deg` 专用剥离替换为 `let degrees = self.parse_angle_argument(body, "transform rotate")?;`，随后保留：

```rust
normalize_rotate_degrees(f64::from(degrees))
    .ok_or_else(|| self.error(format!("非法 transform rotate 非有限值 '{body}'")))
```

这样单位换算使用 `f64` 并按既有规则做一次 `(-180, 180]` 归一，`rotate(1turn)` 保持既有行为为 `0.0`。将 `parse_transform_skew_angle` 的 `deg` 专用逻辑替换为 `self.parse_angle_argument(raw, "transform skew")`；`parse_transform_skew` 继续处理 1 或 2 个参数、空项和混合单位，并把缺省第二轴设为 `0.0`。将 `parse_transform_skew_axis` 改为使用 `parse_transform_axis_argument` 或等价共享路径调用 `parse_angle_argument`，属性语境分别固定为 `transform skewX` 与 `transform skewY`；继续将单轴结果映射为 `Skew { x_degrees: value, y_degrees: 0.0 }` 或 `Skew { x_degrees: 0.0, y_degrees: value }`，不生成新变体。

复查所有旧 `skew_suffix_error`/`rotate_suffix_error` 分支：若不再可达则删除死代码；若保留用于更具体诊断，必须确认仍接受四种小写单位、拒绝全部旧非法矩阵，且不会把 `grad` 在 `rad` 前误判。不得修改 `parse_scale_argument`、`parse_translate_coordinate`、`parse_transform_matrix` 或 `parse_transform_origin` 的合法集合。

Expected: Task 1 的宏/模型/compile-pass 测试转绿；新 fail 夹具继续失败且 `.stderr` 反映当前实现语境。若有差异，先补测试再调整，不放宽语法。

- [x] **Step 3: 运行聚焦转绿与回归命令**

```bash
cargo test -p rgui-lang --test style_transform_angle_units_macro --all-features
cargo test -p rgui-lang --test style_transform_angle_units_model --all-features
cargo test -p rgui-lang --test style_transform_rotate_macro --all-features
cargo test -p rgui-lang --test style_transform_skew_macro --all-features
cargo test -p rgui-lang --test style_transform_skew_axis_macro --all-features
cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: 新增合法用例和既有 `deg` 归一用例全部通过；compile-fail 套件满足更新后的真实 `.stderr`，没有因实现放宽而意外通过任何非法夹具。

## Task 3: 补齐模型/列表等价与重复声明覆盖

**Files:**
- Modify: `rgui-lang/tests/style_transform_angle_units_model.rs`
- Modify: `rgui-lang/tests/style_transform_angle_units_macro.rs`

**Interfaces:**
- Consumes: Task 2 的宏展开结果、公开 `Style`/`StyleSheet`/`StyleRule`/`TransformList` API。
- Produces: 对公开 `f32` 度载荷、源码单位身份不保留、显式 `Some`、重复覆盖和 1/2/8 项列表边界的完整断言。

- [x] **Step 1: 先补模型边界测试并运行**

新增明确断言：四单位与列明等价值产生相同 `Transform`，经 `compute_layout` 得到的 `LayoutNode.transform_list` 也相同；`skewX(a)` 与 `skew(a, 0deg)`、`skewY(b)` 与 `skew(0deg, b)` 的 `Style`、列表元素类型和未指定轴 `to_bits()` 一致；1 项列表不折叠为单函数、2 项与 8 项顺序不重排；第 8 项成功而第 9 项由 compile-fail 锁定；重复声明先 `deg` 后 `rad` 或反序时只保留最后一次整体替换，`StyleSheet::merge` 保持最后声明；显式 `rotate(0turn)`、`rotate(1turn)`、`skew(0grad, 0turn)`、`skewX(360deg)`、`skewY(0rad)` 均保留 `Some`；`Transform`/`TransformFunction` 仍可使用既有 `Debug`、`Clone`、`PartialEq` 与字段构造，无公开迁移。

```bash
cargo test -p rgui-lang --test style_transform_angle_units_model --all-features
```

Expected: 初次运行检验是否暴露实现缺口；若失败先定位并补最小失败用例后修复，若通过则仅作为新增回归证据，不把 Task 2 已实现的路径误报为新一轮红灯。

- [x] **Step 2: 锁定非周期切变存储与旋转归一边界**

在宏/模型测试中断言公开 `skew(225deg, 405deg)`、`skewX(1turn)`、`skewY(100grad)` 保持宏换算后的非周期存储度值（分别为 `225/405`、`360`、`90`），不把切变改为周期归一；同时断言 `rotate(-180deg) -> 180.0`、`rotate(450deg) -> 90.0`、`rotate(0.5turn) -> 180.0`、`rotate(1turn) -> 0.0`、`rotate(-0.25turn) -> -90.0` 与既有度数契约一致。程序化构造 `f32::NAN`/无穷/负零的切变保留由 Task 4 验证，不在宏层新增钳制。

Expected: 所有模型与宏测试通过；任何与上述既有归一或非周期存储不符的结果视为实现缺陷而非更新黄金值。

## Task 4: 布局归一、极端/奇异与组合几何回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_angle_units_numeric.rs`
- Create: `rgui-lang/tests/layout_transform_angle_units_geometry.rs`
- Create: `rgui-lang/tests/layout_transform_angle_units_composition.rs`

**Interfaces:**
- Consumes: `compute_layout`、`view!`、`style!`、`LayoutNode.local_to_final`/精确多边形、`normalize_transform_rotation_degrees` 与 `normalize_transform_skew_degrees` 的既有布局结果。
- Produces: 四单位等价度数的布局数值、极端有限/奇异/反射、列表顺序、单次原点、祖先传播与布局求解隔离证据。

- [x] **Step 1: 写数值安全与归一回归**

在 `layout_transform_angle_units_numeric.rs` 复用现有 `assert_node_safe`/`assert_repeatable` 风格，检查公开几何全有限、零为正零、连续两次布局逐项相等。覆盖 `rotate(0.5turn)`、`rotate(1turn)`、`rotate(-0.25turn)`、`rotate(1rad)`、`rotate(200grad)`，断言节点 `rotate` 与等价度写法一致；覆盖 `skew(50grad, -0.25turn)`、`skewX(100grad)`、`skewY(1rad)`，断言布局 `skew_x_degrees`/`skew_y_degrees` 等于等价度写法且非周期存储保留；覆盖程序化 `f32::NAN`、`INFINITY`、负零、接近 `MAX_TRANSFORM_TRANSLATE_COMPONENT` 的切变和 `skew(45deg, 45deg)` 奇异、`skew(30deg, 60deg)` 临界、`skew(90deg, 0deg)` 映射不可逆，确认有限确定、`inverse() == None`、`visible == false`、无显示命令。

```bash
cargo test -p rgui-lang --test layout_transform_angle_units_numeric --all-features
```

Expected: 四单位布局载荷与等价 `deg` 一致；极端/奇异路径零 panic、有限且重复一致。

- [x] **Step 2: 写精确几何与组合等价**

在 `layout_transform_angle_units_geometry.rs` 对四单位的 rotate、双轴/单轴 skew 与对应 `deg` 样式逐节点断言 `transform_list`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、保守 AABB 和 `stacking_order` 相等；明确覆盖 `skewX(100grad)` 与 `skew(90deg, 0deg)`、`skewY(0.5turn)` 与 `skew(0deg, 180deg)`、混合单位 2 项及 8 项列表、不同列表顺序导致不同合成但符合 `F1 ∘ ... ∘ Fn`。覆盖缺省、像素、百分比和混合 `transform-origin`，断言单个旋转/切变与完整列表都只应用一次 `T(origin) ∘ M ∘ T(-origin)`，单 `Translate` 仍走直接平移路径；覆盖反射/零缩放/奇异矩阵组合和不可逆祖先下子节点仍有限一致且不可命中。

在 `layout_transform_angle_units_composition.rs` 对同一 `view!` 使用单位与度数两张等价样式表，断言正常流矩形、flex 布局、尺寸、定位、滚动范围/`applied_scroll_offset`、粘性输入、包含块尺寸、`source_path`、`id`、`stacking_context`、父 `local_to_final` 与 `parent ∘ own` 祖先传播一致；添加/移除/切换角度单位写法不改变布局修订或节点顺序。包含 16 层旋转祖先和零视口检查。

```bash
cargo test -p rgui-lang --test layout_transform_angle_units_geometry --all-features
cargo test -p rgui-lang --test layout_transform_angle_units_composition --all-features
```

Expected: 全部精确几何、列表、原点、祖先与布局隔离断言通过，无字段或布局算法修改需求。

## Task 5: 裁剪、命中、显示与局部 SDF 回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_angle_units_clip_hit.rs`
- Create: `rgui-lang/tests/layout_transform_angle_units_display.rs`

**Interfaces:**
- Consumes: `LayoutTree.hit_test`、`LayoutTree.display_list`、`LayoutNode.clip_polygon`/`border_polygon`/`clip_rect`、现有 `overflow-clip-margin`、圆角和描边显示命令。
- Produces: 单位写法不改变精确裁剪、保守 AABB、逆仿射命中、显示顺序、局部圆角和描边的证据。

- [x] **Step 1: 写裁剪与命中测试**

在 `layout_transform_angle_units_clip_hit.rs` 构造与等价 `deg` 完全相同的旋转/切变/混合列表场景，覆盖精确 `Clip` 与 `overflow-clip-margin`；断言 AABB 角外但非多边形内点不误命中，裁剪边界内外点按 `clip_polygon` 区分，仅当最终仿射可逆且反仿射点位于本地 `border_box` 内时命中；对不可逆/零尺寸/NAN/无限点返回无命中。使用与 `layout_transform_rotate_hit.rs` 相同的逆仿射探针，并比较单位与度数两张表对同一网格点的命中 ID 和顺序完全相等。

```bash
cargo test -p rgui-lang --test layout_transform_angle_units_clip_hit --all-features
```

Expected: 精确裁剪与命中结果和等价度数一致；AABB 仅保守，不改变逆仿射或边界包含规则。

- [x] **Step 2: 写显示与局部 SDF 测试**

在 `layout_transform_angle_units_display.rs` 比较四单位及混合列表与等价度数样式生成的 `DisplayList` 命令序列、颜色、矩形、描边宽度、圆角半径与最终 `affine`，并断言 `stacking_order` 一致。覆盖旋转/切变的圆角填充与描边、裁剪祖先、非均匀缩放和原点；断言局部圆角/描边在本地坐标保持原值并随最终仿射变形，奇异/溢出不可逆命令不产生可见绘制，零尺寸不产生伪绘制。

```bash
cargo test -p rgui-lang --test layout_transform_angle_units_display --all-features
```

Expected: 单位与等价度数显示列表完全相等；局部 SDF 输入未被预变换或改写。

## Task 6: CPU、GPU 与无窗口 runtime 回归

**Files:**
- Create: `rgui-graphics-cpu/tests/transform_angle_units.rs`
- Create: `rgui-graphics-gpu/tests/transform_angle_units.rs`
- Create: `rgui-runtime/tests/transform_angle_units.rs`

**Interfaces:**
- Consumes: 统一 `DisplayList`/`DrawCommand` 协议、`CpuRenderer`、`GpuRenderer`、`InteractionRuntime`、`RenderError::GpuUnavailable(reason)`。
- Produces: 同一显示列表在 CPU/GPU 的像素一致性或显式不可用记录，以及无窗口交互命中/焦点/滚动不回归证据。

- [x] **Step 1: 写 CPU 与 GPU 同一显示列表测试**

参照 `transform_scale_percentage.rs`，在 CPU/GPU 测试中用手工等价度仿射生成与四单位角度语义一致的同一批 `DisplayList`：旋转、双轴/单轴切变、混合列表、像素/百分比原点、精确 `Clip`、圆角填充、描边及奇异/不可逆命令。CPU 端断言像素与清理目标结果；GPU 端仅以 `match GpuRenderer::new() { Ok(_) => ..., Err(RenderError::GpuUnavailable(reason)) if !reason.trim().is_empty() => ... }` 跳过，其他初始化/渲染错误保持失败；GPU 可用时断言与 CPU 在既有渲染容差内一致，比较基准使用同一 `DisplayList`，不新增后端能力。

```bash
cargo test -p rgui-graphics-cpu --test transform_angle_units --all-features
cargo test -p rgui-graphics-gpu --test transform_angle_units --all-features
```

Expected: CPU 全过；GPU 可用时与 CPU 一致，不可用时仅记录非空 `GpuUnavailable` 原因并通过对应显式跳过分支，无伪通过。

- [x] **Step 2: 写无窗口交互重放测试**

在 `rgui-runtime/tests/transform_angle_units.rs` 使用与 `transform_scale_percentage.rs` 相同的 `InteractionRuntime::new` 无窗口路径，将四单位与等价度数样式表运行同一输入序列：指针移动/按下/释放、Tab、滚轮、无效坐标。断言单位写法不改变 `layout()`、`display_list()`、焦点、交互目标、滚动偏移与事件路由；对奇异/不可逆/零缩放变换节点断言不可命中且不消费输入，后台滚动容器仍接收滚轮事件，非法输入不改变状态。

```bash
cargo test -p rgui-runtime --test transform_angle_units --all-features
```

Expected: 单位与度数运行时快照一致；不可逆节点不截获输入，既有事件传播保持。

## Task 7: ECC Rust 与安全审查

**Files:**
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-review.md`
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-security-review.md`
- Modify: `rgui-macros/src/css.rs`（仅修复审查发现）
- Modify: 对应回归测试或 UI 夹具（每个发现先补失败用例）

**Interfaces:**
- Consumes: Task 2 至 Task 6 的生产改动、全部新增测试、UI 夹具迁移和 `security-review` 技能检查清单。
- Produces: 已解决全部发现的 Rust 专项审查报告和安全审查报告，覆盖语法拒绝矩阵、数值安全、公开兼容、无依赖/`unsafe`/运行期解析。

- [x] **Step 1: 加载 ECC Rust 专项与安全审查技能并静态审查**

阅读 `rust-patterns`、`rust-testing` 与 `security-review` 指引后审查实现：确认单位剥离顺序 `grad`、`deg`、`rad`、`turn`；确认仅接受 ASCII 数字/单小数点/单前导符号；确认 `f64` 运算后先有限检查再转 `f32` 并检查有限；确认负零统一且不引入布局钳制；确认 `rotate` 仅归一一次、`skew` 不周期化、`skewX`/`skewY` 缺省轴精确零；确认所有错误路径带上下文且不 panic、不越界、不生成部分 AST；确认无新依赖、无非安全代码、无运行期解析器、无公开类型迁移、无后端修改。

- [x] **Step 2: 修复每个发现并复跑聚焦测试**

为每个发现先新增或强化失败测试/夹具，再最小修复并复跑对应 `cargo test -p rgui-lang --test ...`、CPU/GPU/runtime 测试。将发现、红灯、修复和转绿证据写入 review 报告；剩余发现必须为零。执行 `security-review` 并记录输入边界、拒绝用例、无 `unsafe`、依赖审计和命令证据到独立安全报告。

Expected: 两份报告存在且未解决发现为零；所有发现均由真实测试证明已解决。

## Task 8: 更新 `1.25` 文档并完成全量验证

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-transform-angle-units-foundation/tasks.md`（仅勾选已真实完成项）
- Modify: 本计划（仅完成项勾选并更新状态）
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-consistency.md`

**Interfaces:**
- Consumes: Task 1 至 Task 7 的真实 diff、审查报告、夹具迁移和命令输出。
- Produces: 五份 `1.25` 文档、真实验证记录、OpenSpec 任务状态和等待 `delivery_approved` 的交付包。

- [x] **Step 1: 更新五份 `1.25` 文档与实际夹具说明**

将五份文档更新到 `1.25`，记录：四单位语法与紧邻小写约束；`f64` 公式到有限 `f32`、负零；公开 `f32` 度模型与不保留源码身份；`rotate` 保持既有 `(-180, 180]` 归一（含 `1turn -> 0` 的真实契约），`skew` 保持非周期存储及既有钳制；`skewX`/`skewY` 等价于缺省轴为 `0.0` 的 `skew`；1/2/8 项列表、单次原点与祖先；奇异/反射/溢出；精确几何/裁剪/命中/局部 SDF/CPU+GPU/runtime；成熟库四候选评估与自研理由；实际迁移的五个删除夹具与 `style_transform_skew_axis_units.rs` 改写；仍拒绝的裸数字、`%`、大小写/空白、`calc()`、表达式/指数、非有限、畸形参数、缩放/平移/矩阵/原点角度单位、第 9 项；以及 `matrix3d`、三维/透视、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT、tracing GC 等非目标。不得把未运行命令写成已验证，不改写无关历史版本章节。

- [x] **Step 2: 运行 OpenSpec 严格校验**

```bash
openspec validate layout-transform-angle-units-foundation --strict --no-interactive
openspec validate --specs --strict --no-interactive
```

Expected: 变更级与全量规格严格校验通过（或记录与本变更无关的既有基线问题，绝不修改无关规格掩盖失败）。

- [x] **Step 3: 运行完整 Rust 与仓库验证**

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
```

Expected: 逐条记录真实退出码与关键输出。任何失败先定位根因、补测试并修复后复跑；GPU/CUDA 不可用仅按非空 `GpuUnavailable` 显式语义记录，其他失败不得归为通过。`rgui-workspace-checks` 验证依赖审计、许可证、无 `unsafe` 及 workspace 约束；`cargo metadata` 确认无新增第三方依赖；`rgui-vertical-slice --backend both` 验证双后端垂直切面。

- [x] **Step 4: 检查目标体积与禁止项**

```bash
scripts/check-target-size.sh
```

Expected: `target/` 不超过 5,000,000,000 bytes。若脚本非零，执行 `cargo clean` 后重跑必要验证并再次检查并记录真实结果。复查 `git diff` 与 `cargo metadata --no-deps --format-version 1`，确认仅预期宏/测试/文档改动，无新增依赖、`unsafe`、运行期解析器/解释器/JIT/GC、公开模型迁移、后端字段/分支/shader 布局或 `target/` 提交。

- [x] **Step 5: 勾选真实完成项并写一致性报告**

将全量命令结果、退出码、关键输出、GPU 跳过原因（若有）、target 大小和夹具迁移写入 `docs/verification.md`；只勾选已有证据证明完成的 `tasks.md` 与本计划复选框，并把本计划顶部状态更新为“实现、审查、验证与一致性复核完成；等待 `delivery_approved`”。创建一致性报告，逐项核对规格覆盖、公开字段、`f64` 换算与单位顺序、旋转归一/切变非周期、单轴等价、列表/原点/祖先、几何/裁剪/命中/显示/CPU+GPU/runtime、UI 迁移事实、五份 `1.25` 文档、成熟库评估、无 `unsafe`/新依赖/后端改动、审查发现归零与 target 结果；未解决问题为空。

- [x] **Step 6: 记录证据、推进已验证门禁并请求 `delivery_approved` 后停止**

用真实命令与真实结果逐条登记证据（示例格式，结果和退出码必须替换为实际值）：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind command --json --data '{"command":"cargo test --workspace --all-features","result":"passed","exit_code":0}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --json --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":false,"open_findings":0,"report":"docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --json --data '{"report":"docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-consistency.md","findings_resolved":true,"open_findings":0,"tasks_updated":true}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request --base-dir /Users/chenchao/Documents/code/rust/RUST-GUI --json
```

若门禁提示缺失证据，仅以真实已执行结果补录后重试，不伪造、不绕过；若 `gate.py` 尚未到预期阶段，按门禁要求补齐真实任务状态与证据。达到 `CONSISTENCY_VERIFIED` 且证据校验通过后，展示实际修改文件、真实命令与结果、审查/一致性结论、已知风险、target 大小和 `approve.py` 原始审批摘要及精确 `批准 <token>` 行，立即停止。未获用户对该令牌明确批准前，不执行规格同步/归档、提交、推送、发布或部署。

## Self-Review

- **规格覆盖：** Task 1/2/3 覆盖 `rotate`/`skew`/`skewX`/`skewY` 的四单位严格语法、外围 ASCII 空白、`grad` 优先于 `rad`、`f64` 精确公式到有限 `f32`、负零、溢出不可表示编译失败、完整拒绝矩阵、显式 `Some`、重复覆盖、公开 `f32` 模型不变、单轴未指定轴精确 `0.0`、1/2/8 项列表与源码单位身份不保留；Task 4 覆盖既有旋转 `(-180, 180]` 归一、切变非周期存储/布局钳制、极端/奇异/反射/不可逆、精确几何、单次原点、祖先传播和布局隔离；Task 5 覆盖裁剪/AABB/命中/显示/局部 SDF；Task 6 覆盖 CPU/GPU 同一显示列表、显式 `GpuUnavailable` 与无窗口 runtime；Task 7 覆盖 ECC Rust/安全审查；Task 8 覆盖五份 `1.25` 文档、实际夹具迁移、成熟库评估、全量命令、target 限额、证据与 `delivery_approved` 停点。
- **冲突决议一致：** 计划所有示例和断言均以现有 `normalize_rotate_degrees` 行为为准：`rotate(0.5turn) == 180.0`、`rotate(1turn) == 0.0`，不实现 `design.md` 中矛盾的 `1turn -> 180deg`；`skew` 保持非周期，`Affine2D::skew_degrees` 不改。该决议在 Global Constraints、Task 2/3/4/8 与文档更新中一致出现，且不修改已批准 OpenSpec。
- **接口一致：** 统一使用私有 `parse_angle_argument(&self, raw, property) -> syn::Result<f32>` 作为共享角度解析入口；`rotate` 后接既有 `normalize_rotate_degrees`，`skew` 直接消费，`skewX`/`skewY` 映射为既有 `Transform::Skew` 并精确置零未指定轴；无新公开类型、字段、枚举、依赖或运行期解析器。
- **TDD 与夹具：** Task 1 先写宏/模型红灯、compile-pass 和完整非法矩阵；Task 2 仅以严格共享解析转绿；后续任务测试覆盖回归，若发现缺口必须先补失败用例；审查发现同样先失败后修复。删除的五个失败夹具均确认新语法合法，`style_transform_skew_axis_units.rs` 保留五类仍非法行，其他缩放/平移/矩阵/原点及语法矩阵不误删。
- **验证与门禁：** 每项列出具体文件、接口、步骤、命令和期望结果；全量命令、证据登记、`target/` 超限清理与最终人工停点明确；`plan_approved` 前不改实现，`delivery_approved` 前不同步/归档/提交/推送；GPU 跳过仅限非空 `GpuUnavailable`。
- **无占位符：** 计划不含 `TODO`、`TBD`、泛化占位测试或未说明文件；所有复选框在计划阶段保持 `- [ ]`，仅在实际证据完成后更新。
