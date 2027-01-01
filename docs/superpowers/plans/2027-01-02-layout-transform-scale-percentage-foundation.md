# Layout Transform Scale Percentage Foundation Implementation Plan

> **执行状态：实现已完成、审查与验证完成，等待最终交付审批。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付 `1.24` 的受限编译期百分比缩放：`style!` 在编译期接受 `scale`、`scaleX`、`scaleY` 的有限十进制无单位值与紧邻小写 `%` 的百分比，以 `f64` 执行 `percent / 100.0` 后折回有限 `f32` 比例并归正负零；公开 `Transform::Scale { x: f32, y: f32 }`、`TransformFunction::Scale { x: f32, y: f32 }`、布局归一、原点/列表/祖先组合、精确几何、裁剪、命中及 CPU/GPU/runtime 契约保持不变，并迁移已确认变为合法的 UI 夹具与五份 `1.24` 文档。

**Architecture:** 唯一生产代码修改落在过程宏解析边界 `rgui-macros/src/css.rs`：新增统一 `parse_scale_argument`，对 `scale`、`scaleX`、`scaleY` 每个参数执行严格语法校验、百分比无量纲折算与负零归一，只展开既有的 `Transform::Scale`/`TransformFunction::Scale` 字面量，不提前钳制、不保留源码 `%` 身份、不新增公开类型或运行期解析。`rgui-lang` 的公开模型、`normalize_transform_scale_component`、`TransformList::new`、布局求解与图形后端不增加字段、分支或 shader 布局；其余工作全部是红灯测试、夹具迁移、双后端/runtime 回归、ECC 审查、文档与全量证据。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`、`trybuild` UI 套件、集成/离屏渲染测试和 Delivery Conductor 门禁。

**Spec:** `openspec/changes/layout-transform-scale-percentage-foundation/proposal.md`、`design.md`、`tasks.md`、`specs/layout-transform-scale-percentage-foundation/spec.md`、`specs/compile-time-language/spec.md`、`specs/layout-transform-scale-origin/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在用户对计划令牌明确回复前，不修改 Rust 源码、测试、实现文档或已批准 OpenSpec 文件；计划阶段所有复选框保持 `- [ ]`。获批后若发现规格冲突，停止并报告，不用代码静默覆盖规格。
- 首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载并执行 Rust 专项审查与 `security-review`。每个审查发现先补失败测试或夹具，再修复并复跑。
- 公开模型固定不变：`Transform::Scale { x: f32, y: f32 }`、`TransformFunction::Scale { x: f32, y: f32 }`、`Style.transform: Option<Transform>`、`TransformList` 1 至 8 项容量与派生保持原样；不得新增 `ScaleValue`、缩放百分比枚举、`Length` 缩放字段或重复公开类型。
- `scale`、`scaleX`、`scaleY` 的每个参数先去外围 ASCII 空白；合法形式仅为有限 ASCII 十进制无单位值，或同一十进制点数紧邻小写 `%`。数值可选单个 `+`/`-`、至少一位数字、至多一个小数点；百分比输入与 `%` 之间不得有空白。
- 拒绝 `px`、`em`/`rem`/`pt` 等其他单位、`calc()`、表达式、指数、非有限字面量、`50 %`、`%50`、`50%%`、`50%px`、错误大小写、空/多余/尾随逗号参数、嵌套括号、相邻函数无 ASCII 空白、错误列表分隔和第 9 项；不得生成降级样式、仅 `px` 回退或部分 AST。
- 百分比仅在宏编译期按有限校验后的十进制点数执行 `f64` 运算 `percent / 100.0`，再转有限 `f32`；负零归 `+0.0`，宏不做上限钳制。无单位值继续使用既有 `parse_plain_decimal`，负零归 `+0.0`。
- 布局继续经既有 `normalize_transform_scale_component`：有限缩放分量钳制到 `±1_000_000.0`，程序化非有限值回退 `1.0`，负零归 `+0.0`。`scale(500000000%)` 的宏与公开 `Style` 载荷保持 `5_000_000.0`，布局结果与 `scale(5000000)` 一起归一为 `1_000_000.0`。
- `scale(50%)` 与 `scale(0.5)`、`scaleX(50%)` 与 `scaleX(0.5)`、`scaleY(-100%)` 与 `scaleY(-1)` 的公开 `Style`、`Transform`、`TransformFunction`、`transform_list` 和最终布局几何完全相等；明确不保留源码 `%` 与无单位词法身份。`scale(100%)`、`scale(0%)` 等显式写法保留 `Some` 身份，不折叠为缺省。
- 缩放百分比是无量纲比例，不进入 `Length`、平移或 `transform-origin` 解析，不依赖 `border_box`、祖先、包含块、滚动或变换后的中间盒。原点、单 `Translate` 直接路径、单次 `T(origin) ∘ M ∘ T(-origin)`、列表 `F1 ∘ ... ∘ Fn`、祖先 `parent ∘ own` 与布局求解隔离保持不变。
- 保持精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部圆角/描边 SDF 与 `stacking_order` 语义；零百分比/零轴缩放和组合奇异仿射不可见、无命令且不可命中，负百分比保持精确反射。
- 不新增第三方依赖、`unsafe`、运行期 CSS/几何解析器、JIT、tracing GC、GPU 字段/分支或 shader 布局变更；成熟库评估保持 `cssparser`、`lightningcss`、`euclid`、`kurbo` 均不引入并在文档与审查中一致。
- GPU 不可用时只接受显式 `RenderError::GpuUnavailable(reason)`：必须断言 `reason` 非空并输出带场景名的跳过日志；其他初始化或渲染错误必须失败。不得把 GPU 不可用记录为 GPU 通过。
- 未经 `delivery_approved` 不归档、不提交、不推送、不发布、不部署；OpenSpec `tasks.md` 与本计划复选框只在对应命令或测试真实完成后勾选。

### Task 1: 门禁与只读基线

**Files:**
- Read: `.codex/delivery-state.json`
- Read: `openspec/changes/layout-transform-scale-percentage-foundation/{proposal.md,design.md,tasks.md}`
- Read: `openspec/changes/layout-transform-scale-percentage-foundation/specs/**/spec.md`
- Read: `rgui-macros/src/css.rs`
- Read: `rgui-lang/tests/ui/{pass,fail}/`
- Read: `rgui-lang/tests/style_transform_scale_macro.rs`
- Read: `rgui-lang/tests/style_transform_axis_functions_macro.rs`
- Read: `rgui-lang/tests/layout_transform_scale*.rs`
- Read: `rgui-graphics-cpu/tests/transform_origin_percentage.rs`
- Read: `rgui-graphics-gpu/tests/transform_origin_percentage.rs`
- Read: `rgui-runtime/tests/transform_origin_percentage.rs`

**Interfaces:**
- Consumes: 已批准规格与 `plan_approved` 门禁、既有缩放模型/归一/测试夹具。
- Produces: 可复现的只读基线、实际夹具清单与已加载的 Rust ECC 语言技能上下文。

- [x] **Step 1: 确认计划已批准并记录只读基线**

在用户批准计划且 `gate.py --advance --json` 进入 `PLAN_APPROVED` 后运行：

```bash
git status --short
git diff --check
git diff --stat
rg --files rgui-lang/tests/ui/pass rgui-lang/tests/ui/fail
cargo test -p rgui-lang --test style_transform_scale_macro --all-features
cargo test -p rgui-lang --test style_transform_axis_functions_macro --all-features
cargo test -p rgui-lang --test layout_transform_scale --all-features
cargo test -p rgui-lang --test layout_transform_scale_numeric --all-features
cargo test -p rgui-lang --test layout_transform_scale_queries --all-features
cargo test -p rgui-lang --test layout_transform_scale_clipping --all-features
cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: `PLAN_APPROVED`；工作区初始改动仅为既有未跟踪 `.codex/` 与 OpenSpec 变更目录；所有基线测试通过；记录实际 UI 夹具清单与输出，不修改源码。

- [x] **Step 2: 加载 Rust ECC 技能并核对实现入口**

在首次编辑 Rust 文件前加载 `ecc:rust-patterns` 与 `ecc:rust-testing`；核对 `rgui-macros/src/css.rs` 中 `parse_transform_axis_argument`、`parse_plain_decimal` 与 `scale`/`scaleX`/`scaleY` 三个调用点，以及 `normalize_transform_scale_component` 的现有归一契约。

Expected: 后续实现遵守函数式优先、纯函数边界、无 `unsafe`、无运行期解析；任何与规格冲突的现状立即报告而不静默绕过。

### Task 2: 宏、模型与 UI 红灯测试及夹具迁移

**Files:**
- Create: `rgui-lang/tests/style_transform_scale_percentage_macro.rs`
- Create: `rgui-lang/tests/style_transform_scale_percentage_model.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_scale_percentage_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_invalid_units.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_invalid_units.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_invalid_spacing.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_invalid_spacing.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_malformed.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_malformed.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_numeric_syntax.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_numeric_syntax.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_arguments.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_arguments.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_list_and_adjacent.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_scale_percent_list_and_adjacent.stderr`
- Delete: `rgui-lang/tests/ui/fail/style_transform_scale_percent.rs`
- Delete: `rgui-lang/tests/ui/fail/style_transform_scale_percent.stderr`
- Modify: `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs`
- Modify: `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.stderr`
- Modify: `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_units.rs`
- Modify: `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_units.stderr`

**Interfaces:**
- Consumes: `rgui_lang::{style, Transform, TransformFunction, TransformList}`、既有 trybuild 范围 `tests/ui/pass/*.rs` 与 `tests/ui/fail/*.rs`。
- Produces: `scale`/`scaleX`/`scaleY` 百分比合法矩阵、无单位/百分比公开 `Style` 等价断言、完整非法语法拒绝矩阵及精确迁移后的 UI 夹具。

- [x] **Step 1: 写编译期展开与公开模型红灯测试**

在 `style_transform_scale_percentage_macro.rs` 覆盖 `scale(50%)`、`scale(-12.5%)`、`scale(+0.5)`、`scale(50%, 2)`、`scale(2, -25%)`、`scale(50%, 150%)`、`scaleX(50%)`、`scaleY(-100%)`、`scale(-0%)`、外围空白如 `scale( +50% ,\n -25% )`、`scaleX( 50% )`、`scaleY( -100% )` 与 1、2、8 项含百分比缩放的混合有序列表。断言精确 `f32` 值（如 `(50.0_f64 / 100.0) as f32`）、`scale(a)` 双轴同值、`scale(a, b)` 分轴、`scaleX` 缺省 `y = 1.0`、`scaleY` 缺省 `x = 1.0`、`-0%` 两轴 bits 为 `+0.0`、列表顺序与容量、显式 `Some` 身份。

在 `style_transform_scale_percentage_model.rs` 比较 `scale(50%)`/`scale(0.5)`、`scale(-12.5%)`/`scale(-0.125)`、`scaleX(50%)`/`scaleX(0.5)`、`scaleY(-100%)`/`scaleY(-1)`、`scale(50%, 2)`/`scale(0.5, 2)`、`scale(2, -25%)`/`scale(2, -0.25)` 的 `Style.transform`、`TransformFunction` 与 `transform_list` 逐字段相等；断言 `scale(100%)`、`scale(0%)`、`scaleX(1)`、`scaleY(0)` 保持 `Some`，重复声明只保留最后一次，`scale(500000000%)` 公开载荷为 `5_000_000.0` 而宏不提前钳制，公共字段类型仍为 `f32`。

在 `rgui-lang/tests/ui/pass/style_transform_scale_percentage_valid.rs` 放置同一合法语法子集作为 compile-pass 守护。

Expected: 新测试已写入但实现尚缺，随后红灯必须表现为 `%` 被既有 `parse_plain_decimal` 拒绝或展开值缺失，而不是测试夹具自身语法错误。

- [x] **Step 2: 写非法语法编译失败矩阵并迁移三处合法化夹具**

新增非法 UI 夹具分别覆盖：

- `invalid_units.rs`：`scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(1em)`、`scaleX(1rem)`、`scaleY(3pt)`。
- `invalid_spacing.rs`：`scale(50 %)`、`scale(50 % )`、`scaleX(50 %)`、`scaleY(50 %)`、`scale(50%, 2 %)`。
- `malformed.rs`：`scale(%50)`、`scale(50%%)`、`scale(50%px)`、`scale(50%deg)`、`scale(%)`。
- `numeric_syntax.rs`：`scale(1e2)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、`scale(NaN%)`、`scale(inf%)`、`scale(1.2.3%)`、`scale(++1%)`、`scale(1 2%)`、`scale(999999999999999999999999999999999999999999%)`。
- `arguments.rs`：`scale()`、`scale(1,)`、`scale(1, 2, 3)`、`scaleX(1, 2)`、`scaleX()`、`scaleY()`、`scale((50%))`、`Scale(50%)`、`SCALEX(50%)`、`ScaleY(50%)`。
- `list_and_adjacent.rs`：`scale(50%)scale(0.5)`、函数间逗号、错误列表分隔，以及第 9 项含百分比缩放的列表。

迁移规则逐项落实且保留其余拒绝矩阵：

- 删除 `style_transform_scale_percent.rs` 与 `.stderr`（原唯一断言 `scale(50%)` 失败）；合法性改由新增 compile-pass 与宏/模型测试覆盖。
- `style_transform_axis_functions_units.rs` 删除 `scaleY(50%)`，保留 `translateY(2em)`、`translateX(1rem)`、`translateY(3pt)`、`scaleX(2px)`、`scaleX(2em)`、`scaleY(-1.5deg)` 六项继续失败，并同步压缩后的真实行号。
- `style_transform_translate_percent_invalid_units.rs` 删除 `scale(50%)` 与 `scaleY(50%)`，保留 `translate(2em, 0%)`、`translateX(1rem)`、`translateY(3pt)`、`scaleX(2px)` 四项继续失败，并同步 `scaleX(2px)` 的新行号。
- 不修改且继续保留 `style_transform_scale_unit.rs`、`scale_exponent`、`scale_expression`、`scale_extra_token`、`scale_non_finite`、`scale_overflow`、`scale_empty_argument`，以及 `rotate`/`skew`/`matrix` 百分比失败夹具。

使用以下命令生成新 `.stderr` 并人工核对源码定位、`transform`/函数语境与具体非法原因：

```bash
TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: `.stderr` 与真实编译器输出一致；所有 `scale(1px)`、其他单位、畸形 `%`、数值/参数错误、相邻函数、9 项列表及非缩放函数百分比仍失败；已合法化的三个夹具不再要求失败。

- [x] **Step 3: 确认红灯并记录根因**

运行：

```bash
cargo test -p rgui-lang --test style_transform_scale_percentage_macro --all-features
cargo test -p rgui-lang --test style_transform_scale_percentage_model --all-features
cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: 宏与模型测试因 `%` 尚未被接受而失败，compile-pass 因 `scale(50%)` 被拒绝而失败；记录真实失败输出，不先改生产代码。非法编译矩阵的成功拒绝不等于新功能已通过。

### Task 3: 实现宏编译期百分比缩放解析与展开

**Files:**
- Modify: `rgui-macros/src/css.rs`

**Interfaces:**
- Consumes: `parse_transform_axis_argument(raw, property, closure)`、`parse_plain_decimal(raw, property)`、既有 `TransformSpec::Scale { x, y }` 展开与列表容量检查。
- Produces: `fn parse_scale_argument(&self, raw: &str, property: &str) -> syn::Result<f32>`；`scale`、`scaleX`、`scaleY` 三个入口统一调用，保持诊断语境 `transform` / `transform scaleX` / `transform scaleY`。

- [x] **Step 1: 新增统一 `parse_scale_argument` 并替换三处调用**

在 `rgui-macros/src/css.rs` 的解析器实现中加入：

```rust
fn parse_scale_argument(&self, raw: &str, property: &str) -> syn::Result<f32> {
    let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
    let Some(number) = trimmed.strip_suffix('%') else {
        return self.parse_plain_decimal(trimmed, property);
    };
    if number
        .chars()
        .any(|character| character.is_ascii_whitespace())
    {
        return Err(self.error(format!("非法 {property} 数值 '{trimmed}'")));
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
        return Err(self.error(format!("非法 {property} 数值 '{trimmed}'")));
    }
    let percent = number
        .parse::<f64>()
        .map_err(|_| self.error(format!("非法 {property} 数值 '{trimmed}'")))?;
    if !percent.is_finite() {
        return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
    }
    let scaled = percent / 100.0;
    let parsed = scaled as f32;
    if !parsed.is_finite() {
        return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
    }
    Ok(if parsed == 0.0 { 0.0 } else { parsed })
}
```

将 `scaleX` 轴参数改为：

```rust
self.parse_transform_axis_argument(rest, value, "scaleX", |raw, _| {
    self.parse_scale_argument(raw, "transform scaleX")
})?
```

`scaleY` 同样改为 `self.parse_scale_argument(raw, "transform scaleY")`；`scale(a)` 与 `scale(a, b)` 的两参数解析都改为 `self.parse_scale_argument(argument, "transform")`，单参数继续令 `y = x`，`scaleX` 继续固定 `y = 1.0`，`scaleY` 继续固定 `x = 1.0`。

Expected: 百分比路径拒绝数值与 `%` 间空白、畸形符号、指数、非有限和 `f32` 溢出，以 `f64` 除法折算、负零归 `+0.0`，不钳制；无单位路径保持既有 `parse_plain_decimal` 行为，公开模型、布局和渲染代码零改动。

- [x] **Step 2: 格式化并复跑宏、模型、旧契约与 trybuild**

```bash
cargo fmt --all
cargo test -p rgui-macros --all-features
cargo test -p rgui-lang --test style_transform_scale_percentage_macro --all-features
cargo test -p rgui-lang --test style_transform_scale_percentage_model --all-features
cargo test -p rgui-lang --test style_transform_scale_macro --all-features
cargo test -p rgui-lang --test style_transform_axis_functions_macro --all-features
cargo test -p rgui-lang --test compile_fail --all-features
```

Expected: 全部通过；合法矩阵精确展开，非法矩阵全部 compile-fail，既有无单位缩放和轴函数测试无回归，`compile_fail` 的 `.stderr` 与当前诊断完全匹配。

### Task 4: 布局归一、等价、组合、精确几何与命中

**Files:**
- Create: `rgui-lang/tests/layout_transform_scale_percentage_numeric.rs`
- Create: `rgui-lang/tests/layout_transform_scale_percentage_composition.rs`
- Create: `rgui-lang/tests/layout_transform_scale_percentage_geometry.rs`
- Read/verify only: `rgui-lang/src/layout.rs`、`rgui-lang/src/style.rs`

**Interfaces:**
- Consumes: Task 3 展开后的 `Transform::Scale`/`TransformFunction::Scale` 公开值、`compute_layout`、`TransformList`、`normalize_transform_scale_component`、精确多边形/裁剪/命中 API。
- Produces: 数值安全、归一顺序、百分比/无单位等价、原点/列表/祖先组合、布局求解隔离、精确凸几何与奇异/反射证据；预期生产布局与样式代码无需修改。

- [x] **Step 1: 写归一、负零、极端值与程序化非有限测试**

在 `layout_transform_scale_percentage_numeric.rs` 对同时带 border/padding 的节点比较百分比与无单位等价值的 `LayoutNode.scale`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、`clip_rect`、`visible` 与命中结果，并覆盖缺省、`10px 20px`、`10% 20px`、`0% 50%`、`100% 100%`、负/越界 `-25% 150%` 原点。

断言 `scale(-0%)` 与 `scaleX(-0%)`/`scaleY(-0%)` 的宏值及布局分量 bits 均为 `+0.0`；`scale(500000000%)` 与 `scale(5000000)` 的公开 `Style` 都保持 `5_000_000.0`，布局 `scale` 都钳制为 `1_000_000.0`，负向同理为 `-1_000_000.0`。通过程序化 `Style`/`Transform`/`TransformFunction` 注入 `f32::NAN`、`f32::INFINITY`、`-f32::INFINITY` 与 `f32::MAX`，断言非有限回退 `1.0`、有限极端值钳制、所有公共几何值有限且零为 `+0.0`、重复 `compute_layout` 结果逐字段确定一致。

Expected: 先运行新测试确认能够编译并经过真实布局；若发现宏未钳制之外的归一偏差，按根因修复并复跑，不弱化 `±1_000_000.0` 或 `+0.0` 断言。

- [x] **Step 2: 写原点、列表、祖先与布局求解隔离测试**

在 `layout_transform_scale_percentage_composition.rs` 覆盖单个 `Scale`、`scaleX(50%)`、`scaleY(-100%)`、`scale(150%, -100%)`、混合轴 `scale(50%, 2)`/`scale(2, -25%)`、百分比/无单位缩放列表、百分比/px 平移、旋转、skew 与 matrix 组合，使用 `Transform::List`/`transform_list`、`local_to_final`、`border_polygon` 与 `content_polygon` 对比等价值，并验证列表顺序不可交换。

用显式期望矩阵断言单个 `Translate` 继续走直接路径，其余单函数/列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`、后代保持 `parent ∘ own`。对同一节点分别以百分比缩放与无单位等价值、以及移除缩放后的样式布局，比较正常流、flex 布局、尺寸、margin/padding/border、定位、滚动范围/偏移、粘性输入、未缩放包含块尺寸、`source_path` 与布局修订；切换写法不得改变这些布局求解输入。

Expected: 百分比与无单位等价场景的公开变换列表、仿射与精确多边形逐项一致；布局盒、滚动/定位输入和修订不变，单次原点与祖先/列表顺序无回归。

- [x] **Step 3: 写精确几何、奇异、反射、裁剪与命中测试**

在 `layout_transform_scale_percentage_geometry.rs` 组合 `scale(50%)`、`scale(150%, -100%)`、`scaleX(0%)`、`scaleY(0%)`、`scale(0%)`、混合轴、百分比/越界原点和含百分比缩放的列表，搭配 `overflow: clip`、`overflow-clip-margin`、圆角/描边显示字段与裁剪祖先。断言与无单位等价值 `border_polygon`/`content_polygon`/`clip_polygon` 精确相等，`border_box`/`clip_rect` 仅作保守 AABB；在 AABB 角外但精确凸多边形内、精确多边形外、裁剪边界内外和逆仿射本地边框边界选取确定点验证 `hit_test` 与 `stacking_order`，确保 AABB 角外不误命中。

对零百分比、零轴缩放、零矩阵与组合奇异仿射断言 `local_to_final.inverse()` 为 `None`、节点不可见、无显示命令、不可命中且数值有限；对负百分比断言负行列式反射保持精确边界与可命中。验证显示命令仍保留局部 `rect`、圆角、描边宽度并使用单一最终 `Affine2D`，不新增后端字段或分支。

Expected: 全部几何/命中测试通过；奇异无 AABB 误判，负反射准确；若测试暴露既有管线回归，先补最小失败断言再修复根因。

- [x] **Step 4: 复跑缩放布局回归套件**

```bash
cargo test -p rgui-lang --test layout_transform_scale_percentage_numeric --all-features
cargo test -p rgui-lang --test layout_transform_scale_percentage_composition --all-features
cargo test -p rgui-lang --test layout_transform_scale_percentage_geometry --all-features
cargo test -p rgui-lang --test layout_transform_scale --all-features
cargo test -p rgui-lang --test layout_transform_scale_numeric --all-features
cargo test -p rgui-lang --test layout_transform_scale_queries --all-features
cargo test -p rgui-lang --test layout_transform_scale_clipping --all-features
```

Expected: 新旧缩放布局测试全部通过，公开模型、布局求解与几何契约保持不变。

### Task 5: CPU、GPU 与无窗口 runtime 回归

**Files:**
- Create: `rgui-graphics-cpu/tests/transform_scale_percentage.rs`
- Create: `rgui-graphics-gpu/tests/transform_scale_percentage.rs`
- Create: `rgui-runtime/tests/transform_scale_percentage.rs`

**Interfaces:**
- Consumes: 最终 `Affine2D`、`DisplayList`、精确 `Clip`、本地圆角/描边 SDF、`GpuRenderer`、`RenderError::GpuUnavailable`、`InteractionRuntime`、`InputEvent` 与布局显示快照。
- Produces: CPU/GPU 同场景一致性（或显式 GPU 不可用原因）、不可逆命令语义与无窗口交互/事件/滚动回归证据。

- [x] **Step 1: 写 CPU 与 GPU 同一显示列表回归**

在 `rgui-graphics-cpu/tests/transform_scale_percentage.rs` 与 `rgui-graphics-gpu/tests/transform_scale_percentage.rs` 中使用不依赖 `rgui-lang` 的本地场景构造器，以显式 `Affine2D` 表示 `scale(50%)` 等百分比折算后的比例并与无单位等价值生成同一 `DisplayList`；覆盖单轴/双轴缩放、混合轴、百分比平移与原点、旋转/skew/有序列表、负行列式反射、裁剪凸半平面、局部圆角/描边、不可逆命令。断言命令保留局部矩形、圆角、描边宽度与单一最终仿射；CPU 与 GPU 渲染结果在既有回归容差内一致，精确裁剪与局部 SDF 像素正确。

GPU 初始化只允许显式 `GpuUnavailable(reason)` 跳过：

```rust
fn render_gpu_or_skip(list: &DisplayList, scene: &str) -> Option<Frame> {
    let mut renderer = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform scale percentage {scene}: explicit GpuUnavailable: {reason}");
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    Some(renderer.render(list).expect("GPU render"))
}
```

Expected: CPU 测试通过；GPU 在可用环境通过或仅以非空 `GpuUnavailable` 原因显式跳过；其他错误与前后端不一致一律失败，不伪造 GPU 通过。

- [x] **Step 2: 写无窗口 runtime 交互测试**

在 `rgui-runtime/tests/transform_scale_percentage.rs` 沿用 `rgui-runtime/tests/transform_origin_percentage.rs` 的 `InteractionRuntime`、`InputEvent`、`press`/`release`/`wheel`/`tab`、事件绑定与快照模式，比较 `scale(50%)`、`scaleX(50%)`、`scaleY(-100%)`、混合轴/列表与无单位等价值的 `focus`、`LayoutTree`、`DisplayList`、滚动偏移和命中结果。

覆盖精确裁剪内点可命中、AABB 角外/精确裁剪外不命中、负反射/旋转后本地边界命中、事件正确冒泡与焦点/显示同步、滚动后局部盒/原点不变而最终平移与命中点跟随、奇异缩放节点不可见/无命令/不可命中、滚动与其他交互继续工作，以及既有 `invalid_points()`/非法 delta 事件脚本不 panic 且不产生意外事件。

Expected: runtime 无窗口测试全部通过；百分比缩放与等价值交互真值一致，奇异节点不可命中，非法事件安全，布局与显示保持同步。

- [x] **Step 3: 运行双后端与 runtime 回归**

```bash
cargo test -p rgui-graphics-cpu --test transform_scale_percentage --all-features
cargo test -p rgui-graphics-gpu --test transform_scale_percentage --all-features
cargo test -p rgui-runtime --test transform_scale_percentage --all-features
```

Expected: CPU/runtime 与可用 GPU 通过；若发生 `GpuUnavailable`，原样记录非空原因并在后续报告注明 GPU 测试跳过，不写成 GPU 通过。

### Task 6: ECC Rust 与安全审查

**Files:**
- Read: 全量源码/测试/OpenSpec/文档差异与 `.codex/delivery-state.json`
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-scale-percentage-foundation-review.md`
- Modify only when a finding requires a fix: 对应失败测试/夹具与 `rgui-macros/src/css.rs` 或其它规格允许文件

**Interfaces:**
- Consumes: Task 2 至 Task 5 的实现、测试输出、迁移夹具与成熟库评估。
- Produces: ECC Rust 专项与安全审查报告，最终 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`。

- [x] **Step 1: 加载 ECC 审查技能并逐项审计**

加载 `ecc:rust-patterns`、`ecc:rust-testing` 与 `ecc:security-review`，检查：缩放单位矩阵只接受有限十进制无单位/`%` 且拒绝 `px` 等；数值校验在 `parse::<f64>` 前后与 `as f32` 后都有限，负零归正零，宏不钳制；公开 `f32` 模型和 `TransformList` 无迁移/新类型；布局归一顺序和非有限回退不变；单次原点/列表/祖先与精确几何/命中未改；无运行期解析、无新依赖、无 `unsafe`、无 GPU 字段/分支/shader 布局变化；诊断语境和 `.stderr` 精确匹配；测试覆盖所有规格场景且无被弱化的断言。

Expected: 审查发现全部有明确代码/测试证据；若需读取其它 ECC Rust 细节，只加载相关技能，不并行启动第二套主流程。

- [x] **Step 2: 对每个发现先补失败测试再修复并复跑**

发现缺陷时先增加最小失败测试或 UI 夹具，确认红灯根因后作最小修复，再复跑 Task 2 至 Task 5 对应测试。将审查范围、每条发现的证据/修复/回归结果、成熟库评估核对（`cssparser`、`lightningcss`、`euclid`、`kurbo` 均不引入）、最终 `open_findings = 0`、`findings_resolved = true`、`security_checked = true` 写入审查报告。

Expected: 无未解决发现；报告与实际差异、测试输出一致，不虚构缺失环境或检查结果。

### Task 7: 更新五份 1.24 文档

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`

**Interfaces:**
- Consumes: 已批准规格、设计决策、实际代码、迁移夹具、Task 2 至 Task 6 真实输出。
- Produces: 五份一致的 `1.24` 当前版本文档，去除“缩放百分比非法/未实现”的旧陈述，保留历史章节并把全量结果待 Task 8 真实填写。

- [x] **Step 1: 更新语言子集、布局几何与架构文档**

`docs/language-subset.md`：记录 `scale`/`scaleX`/`scaleY` 仅接受有限 ASCII 十进制无单位与紧邻小写 `%`、外围空白和拒绝矩阵、编译期 `f64` 折算到有限 `f32`、负零归正零、不提前钳制、公开 `f32` 模型不变、`50%` 与 `0.5` 等价且不保留源码身份、显式 `Some` 与列表/重复声明规则，以及诊断语境。

`docs/layout-geometry.md`：记录宏后仍经 `normalize_transform_scale_component`（有限钳制 `±1_000_000.0`、非有限回退 `1.0`、负零归正零）、缩放百分比不依赖 `border_box`、百分比与无单位最终仿射/精确多边形/裁剪/命中/圆角描边一致、原点/单 `Translate`/单次原点/列表/祖先顺序、零轴/零矩阵奇异和负反射、保守 AABB 与精确凸几何。

`docs/architecture.md`：记录分界为宏编译期解析并折算 → 既有 `f32` 公开模型 → 既有布局归一与视觉几何 → CPU/GPU/runtime 共消费同一最终真值；无运行期 CSS/几何解析器、无新字段/分支/shader 布局、无新依赖、无 `unsafe`、JIT 或 tracing GC。

Expected: 三份文档与实现、规格和真实代码完全一致，不把其他变换函数百分比或缩放 `px` 写成合法。

- [x] **Step 2: 更新蓝图与验证文档并明确非目标**

`docs/framework-blueprint.md`：把当前能力描述更新至 `1.24`，记录百分比缩放与平移/原点组合、列表和组件/脚本状态驱动的既有透明传递，以及公开 API 未迁移、无双模型回退。

`docs/verification.md`：记录实际迁移的 `style_transform_scale_percent.rs` 删除、两个多错误夹具的精确删行/行号变化、新增合法/非法 UI 矩阵与宏/模型/布局/CPU/GPU/runtime 测试；列出 Task 2 至 Task 6 已实际运行的命令与结果，并声明全量结果将在 Task 8 运行后据实补全。不得把未运行的命令写成通过。

五份文档均明确非目标：`scale` 的 `px`/`em`/`rem`/`pt` 等单位、`calc()`/表达式/指数、`ScaleValue` 或源码 `%` 身份、其他变换函数百分比、三维/透视、`matrix3d`、`clip-path`、动画、grid、文本测量、增量布局、运行期 CSS/几何解析、新第三方依赖、`unsafe`、JIT 与 tracing GC。保留成熟库四候选评估及自研理由，不改写无关历史版本章节。

Expected: 五份文档术语、边界、真实夹具清单和已有命令证据一致。

### Task 8: 全量验证、一致性审计与交付门禁

**Files:**
- Modify: `docs/verification.md`（仅补入 Task 8 真实全量结果与跳过语义）
- Modify: `openspec/changes/layout-transform-scale-percentage-foundation/tasks.md`（仅在对应工作真实完成后勾选）
- Modify: 本计划（仅在任务真实完成后勾选并更新执行状态）
- Create: `docs/superpowers/reviews/2027-01-02-layout-transform-scale-percentage-foundation-consistency.md`

**Interfaces:**
- Consumes: Task 1 至 Task 7 的实际实现、夹具、审查报告、五份文档、命令输出与 target 测量。
- Produces: 零未解决发现的一致性报告、真实命令证据，以及停在 `delivery_approved` 待用户接受的交付包。

- [x] **Step 1: 运行 OpenSpec 严格校验**

```bash
openspec validate layout-transform-scale-percentage-foundation --strict --no-interactive
openspec validate --specs --strict --no-interactive
```

Expected: 变更级严格校验通过；全量规格校验记录真实结果，既有与本变更无关的基线警告不静默修改，任何本变更导致的失败必须修复后重跑。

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

Expected: 逐条记录真实退出码与关键输出；任何失败先定位根因、补测试并修复后复跑。GPU/CUDA 不可用时仅接受 Task 5 已实现的显式 `GpuUnavailable` 语义，原样记录非空原因，不把其他失败记为通过。

- [x] **Step 3: 检查编译产物上限与禁止项**

```bash
scripts/check-target-size.sh
```

Expected: `target/` 不超过 5,000,000,000 bytes；若脚本非零，执行 `cargo clean` 后重新运行必要验证并再次检查，记录最终真实结果。核对 `git diff`、依赖图与 `cargo metadata --no-deps --format-version 1`：无新增第三方依赖、无 `unsafe`、无运行期 CSS/几何解析器/解释器/JIT/tracing GC、无公开 `ScaleValue` 或字段迁移、无布局求解/GPU 字段/分支/shader 布局改动、无额外后端文件。

- [x] **Step 4: 补全验证文档、勾选真实完成项并写一致性报告**

将 Task 8 的真实全量命令、退出码、关键输出、GPU 跳过原因（若有）与 target 测量补入 `docs/verification.md`；只勾选已由命令/测试证明完成的 `tasks.md` 与本计划步骤，把本计划顶部状态更新为“实现、审查、验证与一致性复核完成；等待 `delivery_approved`”。

创建 `docs/superpowers/reviews/2027-01-02-layout-transform-scale-percentage-foundation-consistency.md`，逐项记录：规格覆盖、公开类型/字段一致、`f64` 折算与归一顺序、宏/模型/布局/几何/双后端/runtime 实际命令结果、UI 夹具迁移事实与未迁移清单、五份 `1.24` 文档一致、四候选库评估、审查发现归零、无 `unsafe`/新依赖/后端改动、target 大小、GPU 可用性或跳过原因、未解决问题为空。

Expected: 报告与 `tasks.md`/计划/文档/实际 diff 完全一致，所有本变更复选框已勾选且无虚构证据。

- [x] **Step 5: 记录命令/审查证据并推进已验证门禁**

对 Task 8 实际运行且通过的每条全量命令，使用真实命令文本、实际结果与退出码调用 `record.py --kind command`，例如：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind command --json --data '{"command":"cargo test --workspace --all-features","result":"passed","exit_code":0}'
```

将其余已执行命令按同一格式逐条登记真实结果。随后登记审查证据并推进已验证阶段：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --json --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":false,"open_findings":0,"report":"docs/superpowers/reviews/2027-01-02-layout-transform-scale-percentage-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
```

Expected: 审查证据被接受并进入 `REVIEWED`；若门禁提示缺失命令证据，以真实已执行结果补录后推进，不伪造。

- [x] **Step 6: 登记一致性审计并进入 CONSISTENCY_VERIFIED**

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --json --data '{"report":"docs/superpowers/reviews/2027-01-02-layout-transform-scale-percentage-foundation-consistency.md","findings_resolved":true,"open_findings":0,"tasks_updated":true}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
```

Expected: 阶段为 `CONSISTENCY_VERIFIED` 或对应已验证阶段已记录；若审计发现未勾选步骤、过期声明或缺失报告，按真实状态修复并重跑相关验证，不绕过门禁。

- [x] **Step 7: 校验证据、请求 delivery_approved 后立即停止**

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request --base-dir /Users/chenchao/Documents/code/rust/RUST-GUI --json
```

Expected: 证据校验通过、hooks 受信、阶段为 `CONSISTENCY_VERIFIED`、下一门禁为 `delivery_approved`。立即停止；按三段式展示实际修改文件、真实命令及结果、审查/一致性结论、已知风险、target 大小、`approve.py` 原始审批摘要和精确 `批准 <token>` 行。未获用户对该令牌明确批准前，不执行规格同步/归档、提交、推送、发布或部署。

## Self-Review

- **规格覆盖：** Task 2/3 覆盖受限无单位/`%` 语法、外围空白、严格十进制、混合轴、单轴缺省、编译期 `f64` 折算、有限 `f32`、负零、不提前钳制、公开 `f32` 模型与源码身份取舍、显式 `Some`、重复声明、1/2/8 项列表、完整拒绝矩阵和三处夹具迁移；Task 4 覆盖布局归一顺序、极端/程序化非有限、原点/列表/祖先、单 `Translate`、布局求解隔离、精确凸几何、奇异/反射、裁剪与命中；Task 5 覆盖 CPU/GPU 同显示列表、局部 SDF、不可逆命令、显式 `GpuUnavailable` 与无窗口 runtime；Task 6 覆盖 ECC Rust/安全审查；Task 7 覆盖五份 `1.24` 文档、实际夹具与成熟库评估；Task 8 覆盖严格校验、全量命令、target 限额、证据与 `delivery_approved` 停点。
- **接口一致：** 计划统一使用公开 `Transform::Scale { x: f32, y: f32 }`、`TransformFunction::Scale { x: f32, y: f32 }`、`Style.transform: Option<Transform>`、`TransformList` 1 至 8 项、`parse_scale_argument(&self, raw, property)`、`normalize_transform_scale_component` 与 `±1_000_000.0` 归一；明确无 `ScaleValue`、无 `Length` 缩放字段、无新枚举变体。
- **诊断与夹具：** Task 2 逐个列出合法/非法语法、`.stderr` 生成命令及三个迁移文件的实际删行与必须继续失败的其他单位/函数百分比；诊断保持 `transform` / `transform scaleX` / `transform scaleY` 语境，不误删仍应失败夹具。
- **TDD 先红后绿：** Task 2 先写并确认宏/模型/compile-pass 红灯；Task 3 只以统一解析实现转绿；Task 4/5 先写数值、组合、几何、双后端与 runtime 测试；Task 6 每个审查发现必须先补失败测试或夹具再修。
- **命令与门禁：** 每个任务给出明确文件、接口、步骤、命令和期望结果；全量命令与证据登记完整；仅实际完成后勾选复选框；`plan_approved` 前不写实现，`delivery_approved` 前不归档、不提交、不推送、不部署。
- **无占位符：** 计划不含未决设计项、待定文件、泛化“类似任务”或未说明的测试；成熟库四候选、非目标、GPU 跳过规则和最终人工停点均已明确。
