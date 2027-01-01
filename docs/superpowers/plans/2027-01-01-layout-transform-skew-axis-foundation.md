# Layout Transform Skew Axis Foundation Implementation Plan

> **执行状态：实现、审查、验证与一致性复核已完成；等待 delivery_approved。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付版本 `1.20` 的受限静态二维 `skewX(<angle>deg)`/`skewY(<angle>deg)` 编译期语法，将其分别映射到既有 `Transform::Skew { x_degrees: a, y_degrees: 0.0 }` 与 `Transform::Skew { x_degrees: 0.0, y_degrees: b }`，并完整继承列表、原点、祖先传播、元数据、数值、奇异、裁剪、命中与 CPU/GPU 契约。

**Architecture:** 只修改 `rgui-macros/src/css.rs` 的编译期解析与展开：在 `parse_transform_list` 白名单加入精确区分大小写的 `skewX`/`skewY`，在 `parse_transform` 的通用 `skew` 分支前匹配 `skewX(`/`skewY(`，并复用 `parse_transform_skew_angle`、`parse_plain_decimal` 与 `TransformSpec::Skew`。公开 `Transform`、`TransformFunction`、`TransformList`、`Affine2D`、布局、裁剪、命中、CPU、GPU 与 runtime 均不新增变体、字段或分支；测试锁定语法、语义等价、旧字段投影、存在性与双后端一致。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`；`trybuild` pass/fail 夹具、集成测试、CPU/GPU 离屏渲染、文档守卫与交付门禁。

**Spec:** `openspec/changes/layout-transform-skew-axis-foundation/proposal.md`、`design.md`、`tasks.md` 及 delta specs：`specs/layout-transform-skew-axis-foundation/spec.md`、`specs/compile-time-language/spec.md`、`specs/layout-transform-skew-foundation/spec.md`、`specs/layout-transform-list-foundation/spec.md`、`specs/layout-transform-rotate-affine/spec.md`、`specs/layout-transform-translate/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在获得 `plan_approved` 前不修改任何实现、测试或文档文件；本计划所有复选框保持 `- [ ]`。在 `delivery_approved` 前不得提交、发布、部署、归档或宣称最终交付完成。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 与验收标准；若实现发现冲突，停止并说明，不得用代码静默覆盖规格。
- 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；完成实现后加载 `security-review` 并执行 ECC Rust 代码审查。所有发现先补失败测试，再修复并复跑。
- 不新增 `Transform`、`TransformFunction` 或 `TransformList` 变体及字段；不新增依赖、`unsafe`、运行期 CSS 解析器、GPU uniform/storage 字段、shader 分支或后端专用几何。
- `skewX(a)` 必须展开为 `TransformSpec::Skew { x_degrees: a, y_degrees: 0.0 }`，`skewY(b)` 必须展开为 `TransformSpec::Skew { x_degrees: 0.0, y_degrees: b }`；单函数生成既有 `Transform::Skew`，列表项生成既有 `TransformFunction::Skew`。
- 单轴函数名严格区分大小写且必须紧邻 `(`；恰好 1 个无逗号参数；仅允许可选 `+`/`-`、ASCII 数字、至多一个小数点和紧邻小写 `deg`；结果必须为有限 `f32`。拒绝错误大小写、多参数、逗号、其他单位、`calc()`、表达式、科学计数法、非有限值、空参数、嵌套/畸形括号、函数名与括号间空白、额外 token、错误列表分隔、无空白相邻函数与第 9 项。
- `skewX(a) == skew(a) == skew(a, 0)`，`skewY(b) == skew(0, b)`；列表保持 `F1 ∘ ... ∘ Fn`，整表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，祖先传播保持 `parent ∘ own`。
- 单个 `skewX`/`skewY` 保留旧 `skew_x_degrees`/`skew_y_degrees` 投影；多函数列表旧字段回退默认值；显式 `skewX(0deg)`/`skewY(0deg)` 保持 `Some` 与有效 transform 身份，仅 `transform-origin` 不建立有效 transform。
- 复用 `Affine2D::skew_degrees` 与既有归一、精确凸多边形、裁剪、保守 AABB、逆仿射命中、局部 SDF、奇异/溢出降级和 CPU/GPU 契约；有限角钳制到 `±(f32::MAX / 4.0)`，非有限归 `0.0`，负零归 `+0.0`。
- 文档必须记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 四个候选及全部“不引入”的成熟库评估结论，并保留旧 1.17/1.19 文档守卫。

## 文件与接口清单

**实现文件：**
- Modify `rgui-macros/src/css.rs`：支持精确 `skewX(`/`skewY(` 分派、列表白名单、单参数校验与诊断；复用 `parse_transform_skew_angle` 与 `TransformSpec::Skew`。

**编译期测试：**
- Create `rgui-lang/tests/style_transform_skew_axis_macro.rs`：单轴展开、等价映射、混合列表顺序、8 项容量、空白/符号/小数/负零、显式零、重复声明及旧枚举形状穷尽匹配。
- Create `rgui-lang/tests/ui/pass/style_transform_skew_axis_valid.rs`：合法单函数与混合列表 compile-pass 夹具。
- Modify `rgui-lang/tests/ui/fail/style_transform_skew_x_alias.rs` 与 `.stderr`：迁移为 `skewx(10deg)` 错误大小写夹具。
- Modify `rgui-lang/tests/ui/fail/style_transform_skew_y_alias.rs` 与 `.stderr`：迁移为 `skewy(10deg)` 错误大小写夹具。
- Modify `rgui-lang/tests/ui/fail/style_transform_list_invalid_function.rs` 与 `.stderr`：迁移为 `translate(10px, 0px) skewZ(10deg)` 未知列表函数夹具。
- Create `rgui-lang/tests/ui/fail/style_transform_skew_axis_case.rs`、`style_transform_skew_axis_arguments.rs`、`style_transform_skew_axis_units.rs`、`style_transform_skew_axis_numeric.rs`、`style_transform_skew_axis_syntax.rs`、`style_transform_skew_axis_list.rs` 及各自 `.stderr`：完整拒绝矩阵。

**语义与几何测试：**
- Create `rgui-lang/tests/layout_transform_skew_axis_semantics.rs`：与 `skew` 等价、列表顺序、单次原点、祖先传播。
- Create `rgui-lang/tests/layout_transform_skew_axis_metadata.rs`：`transform_list`、旧字段投影、显式零、仅原点、布局隔离与重复确定性。
- Create `rgui-lang/tests/layout_transform_skew_axis_geometry.rs`：精确多边形/裁剪、保守 AABB、逆仿射命中与布局输入不变。
- Create `rgui-lang/tests/layout_transform_skew_axis_singular.rs`：单轴组合奇异、近奇异、映射溢出、不可见、无命令、不可命中与有限确定。
- Create `rgui-lang/tests/layout_transform_skew_axis_numeric.rs`：共享归一、负零、极端有限角、周期与 `0/45/90/135deg` 仿射系数。
- Create `rgui-graphics-cpu/tests/transform_skew_axis.rs`：同一显示契约、局部圆角/描边 SDF、精确裁剪与奇异跳过。
- Create `rgui-graphics-gpu/tests/transform_skew_axis.rs`：GPU 同契约；仅 `RenderError::GpuUnavailable(reason)` 可显式 `SKIP`，其他初始化错误必须 panic。
- Create `rgui-runtime/tests/transform_skew_axis.rs`：无窗口命中、焦点、冒泡、重复同步与奇异/极端不可交互回归。

**文档与守卫：**
- Modify `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`：升级至 `1.20`，记录语法、映射、等价、拒绝矩阵、成熟库评估、夹具迁移、真实命令与非目标。
- Create `tools/rgui-workspace-checks/tests/transform_skew_axis_docs.rs`：锁定五份文档与 `1.20` 关键事实，保留旧 `transform_skew_docs.rs`、`transform_matrix_docs.rs` 与 `transform_list_docs.rs`。

**审查与一致性产物：**
- Create `docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-review.md`：ECC Rust 与安全审查记录、发现及修复证据。
- Create `docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-consistency.md`：逐项规格与测试/文档/证据一致性审计。

## Task 1：严格编译期 `skewX`/`skewY` 解析与宏展开

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_skew_axis_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_skew_axis_valid.rs`
- Modify/Create: 上述迁移与拒绝矩阵 `.rs`/`.stderr` 夹具

**Interfaces:**
- Consumes: 现有 `TransformSpec::Skew { x_degrees: f32, y_degrees: f32 }`、`parse_transform_list`、`parse_transform`、`parse_transform_skew_angle`、`parse_plain_decimal`、`skew_suffix_error`、`MAX_TRANSFORM_FUNCTIONS = 8`。
- Produces: `parse_transform_skew_axis(&self, rest: &str, full_value: &str, axis: &str) -> syn::Result<f32>`；单轴函数只产生既有 `TransformSpec::Skew`，展开目标仍为既有 `Transform::Skew` / `TransformFunction::Skew`。

- [x] **Step 1：加载 ECC Rust 技能并写失败测试与夹具**

加载 `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-patterns/SKILL.md` 与同目录 `rust-testing/SKILL.md`。创建 `rgui-lang/tests/style_transform_skew_axis_macro.rs`，至少包含以下真实断言；同时创建 compile-pass 夹具覆盖合法单函数、混合列表、8 项列表、ASCII 空白、符号、小数、负零与重复声明。

```rust
use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

fn assert_positive_zero(value: f32) {
    assert_eq!(value.to_bits(), 0.0_f32.to_bits(), "expected +0.0, got {value:?}");
}

fn classify_legacy_transform(transform: Transform) -> u8 {
    match transform {
        Transform::Translate { .. } => 0,
        Transform::Scale { .. } => 1,
        Transform::Rotate { .. } => 2,
        Transform::Skew { .. } => 3,
        Transform::Matrix { .. } => 4,
        Transform::List(_) => 5,
    }
}

fn classify_legacy_function(function: TransformFunction) -> u8 {
    match function {
        TransformFunction::Translate { .. } => 0,
        TransformFunction::Scale { .. } => 1,
        TransformFunction::Rotate { .. } => 2,
        TransformFunction::Skew { .. } => 3,
        TransformFunction::Matrix { .. } => 4,
    }
}

#[test]
fn single_axis_functions_map_to_existing_skew_variant() {
    let sheet = style! { "
        .x { transform: skewX(20deg); }
        .y { transform: skewY(-30.5deg); }
        .spaced { transform: skewX( 12deg ); }
        .signed { transform: skewY(+15.25deg); }
        .wrapped { transform: skewX(225deg); }
        .zero_x { transform: skewX(-0.0deg); }
        .zero_y { transform: skewY(+0.0deg); }
    " };

    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Skew { x_degrees: 20.0, y_degrees: 0.0 }));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Skew { x_degrees: 0.0, y_degrees: -30.5 }));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Skew { x_degrees: 12.0, y_degrees: 0.0 }));
    assert_eq!(sheet.rules()[3].style.transform, Some(Transform::Skew { x_degrees: 0.0, y_degrees: 15.25 }));
    assert_eq!(sheet.rules()[4].style.transform, Some(Transform::Skew { x_degrees: 225.0, y_degrees: 0.0 }));
    for rule in [&sheet.rules()[5], &sheet.rules()[6]] {
        match rule.style.transform {
            Some(Transform::Skew { x_degrees, y_degrees }) => {
                assert_positive_zero(x_degrees);
                assert_positive_zero(y_degrees);
            }
            other => panic!("expected explicit zero skew, got {other:?}"),
        }
    }
    assert_eq!(classify_legacy_transform(Transform::Skew { x_degrees: 1.0, y_degrees: 0.0 }), 3);
    assert_eq!(classify_legacy_function(TransformFunction::Skew { x_degrees: 1.0, y_degrees: 0.0 }), 3);
}

#[test]
fn single_axis_functions_participate_in_ordered_mixed_lists_and_replacement() {
    let sheet = style! { "
        .pair { transform: skewX(20deg) skewY(-10deg); }
        .eight { transform:
            translate(1px, 2px) skewX(10deg) rotate(30deg) skew(5deg, -4deg)
            scale(2, 3) skewY(-15deg) matrix(1, 0, 0, 1, 4, 5) skewX(2deg); }
        .repeat { transform: skewY(10deg); transform: skewX(25deg) skewY(-5deg); }
    " };

    assert_eq!(sheet.rules()[0].style.transform, Some(list(&[
        TransformFunction::Skew { x_degrees: 20.0, y_degrees: 0.0 },
        TransformFunction::Skew { x_degrees: 0.0, y_degrees: -10.0 },
    ])));
    let eight = match sheet.rules()[1].style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected eight-item list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(eight.as_slice()[1], TransformFunction::Skew { x_degrees: 10.0, y_degrees: 0.0 });
    assert_eq!(eight.as_slice()[5], TransformFunction::Skew { x_degrees: 0.0, y_degrees: -15.0 });
    assert_eq!(eight.as_slice()[7], TransformFunction::Skew { x_degrees: 2.0, y_degrees: 0.0 });
    assert_eq!(sheet.rules()[2].style.transform, Some(list(&[
        TransformFunction::Skew { x_degrees: 25.0, y_degrees: 0.0 },
        TransformFunction::Skew { x_degrees: 0.0, y_degrees: -5.0 },
    ])));
}
```

`rgui-lang/tests/ui/pass/style_transform_skew_axis_valid.rs` 的真实主体：

```rust
fn main() {
    let _ = rgui_lang::style! { "
        .x { transform: skewX(20deg); }
        .y { transform: skewY(-30.5deg); }
        .spaced { transform: skewX( 12deg ); }
        .zero { transform: skewY(-0.0deg); }
        .mixed { transform: translate(10px, 0px) skewX(20deg) skewY(-10deg) matrix(1, 0, 0, 1, 0, 0) rotate(30deg); }
    " };
}
```

迁移三份旧夹具并保持各自文件名：

```rust
// style_transform_skew_x_alias.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewx(10deg); }" };
}

// style_transform_skew_y_alias.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewy(10deg); }" };
}

// style_transform_list_invalid_function.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translate(10px, 0px) skewZ(10deg); }" };
}
```

新增六个拒绝矩阵夹具，每个文件中的每个 `style!` 调用都是独立非法样本：

```rust
// style_transform_skew_axis_case.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewx(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewy(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: SKEWX(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: SkewX(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: SkewY(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew_X(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY3d(10deg); }" };
}

// style_transform_skew_axis_arguments.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg, 20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10deg, 20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg,); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(,10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg; }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10deg)); }" };
}

// style_transform_skew_axis_units.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(10); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10DEG); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(0.5turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(100grad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10 deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(calc(10deg)); }" };
}

// style_transform_skew_axis_numeric.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg + 5deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(1e2deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(NaNdeg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(infinitydeg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(--10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(1.2.3deg); }" };
}

// style_transform_skew_axis_syntax.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX (10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX((10deg)); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10deg(1)); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg)skewY(20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg), skewY(20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg); skewY(20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg) skewY(20deg) extra; }" };
}

// style_transform_skew_axis_list.rs
fn main() {
    let _ = rgui_lang::style! { "
        .bad { transform: translate(1px, 0px) skewX(10deg) skewY(20deg) scale(2) rotate(5deg) skew(1deg) matrix(1, 0, 0, 1, 0, 0) translate(2px, 0px) skewX(1deg) skewY(2deg); }
    " };
}
```

Run: `cargo test -p rgui-lang --test style_transform_skew_axis_macro`

Expected: FAIL；当前宏将 `skewX`/`skewY` 当作非法别名，宏测试无法编译。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL；合法 pass 夹具因 `skewX`/`skewY` 尚未被接受而失败。

- [x] **Step 2：最小实现列表白名单、精确单轴分派与严格单参数校验**

在 `rgui-macros/src/css.rs` 修改 `parse_transform_list`：

```rust
let supported_name = matches!(
    name,
    "translate" | "scale" | "rotate" | "skew" | "skewX" | "skewY" | "matrix"
);
```

同步将列表错误文案中的支持集合更新为 `translate/scale/rotate/skew/skewX/skewY/matrix`，保持 ASCII 字母扫描、函数名紧邻 `(`、ASCII 空白分隔与 1..=8 项限制。不得把 `skewX`/`skewY` 改成大小写不敏感。

在 `parse_transform` 中、通用 `skew(` 分支之前加入精确分派，并新增单轴 helper；`parse_transform_skew_angle` 保持唯一角度解析器，不复制十进制、单位、有限性或负零规则：

```rust
if let Some(rest) = trimmed.strip_prefix("skewX(") {
    let x_degrees = self.parse_transform_skew_axis(rest, value, "skewX")?;
    return Ok(TransformSpec::Skew { x_degrees, y_degrees: 0.0 });
}
if let Some(rest) = trimmed.strip_prefix("skewY(") {
    let y_degrees = self.parse_transform_skew_axis(rest, value, "skewY")?;
    return Ok(TransformSpec::Skew { x_degrees: 0.0, y_degrees });
}
```

```rust
fn parse_transform_skew_axis(
    &self,
    rest: &str,
    full_value: &str,
    axis: &str,
) -> syn::Result<f32> {
    let Some(body) = rest.strip_suffix(')') else {
        return Err(self.error(format!(
            "非法 transform {axis} 语法 '{full_value}'，缺少右括号、括号或额外 token"
        )));
    };
    if body.contains('(') || body.contains(')') {
        return Err(self.error(format!(
            "非法 transform {axis} 语法 '{full_value}'，不允许嵌套括号、表达式或额外 token"
        )));
    }
    if body.contains(',') {
        return Err(self.error(format!(
            "非法 transform {axis} 参数数量 '{full_value}'，只接受恰好 1 个无逗号 deg 参数"
        )));
    }
    let trimmed_body = body.trim_matches(|character: char| character.is_ascii_whitespace());
    if trimmed_body.is_empty() {
        return Err(self.error(format!(
            "非法 transform {axis} 参数为空 '{full_value}'，必须提供 1 个 deg 角度"
        )));
    }
    self.parse_transform_skew_angle(trimmed_body, full_value)
}
```

扩展通用 `skew` 前缀诊断：对 `skewx`/`skewy`/`SKEWX`/`SkewX`/`SkewY`、`skew_X`、`skewY3d` 等 skew-like 输入，返回 `transform` 语境并明确包含 `skewX`/`skewY` 的 `syn::Error`。保留通用 `skew(...)` 现有双参数行为，不改变 `parse_transform_skew`。

Run: `cargo test -p rgui-lang --test style_transform_skew_axis_macro --test style_transform_skew_macro --test style_transform_list_macro`

Expected: PASS；新增单轴映射、8 项列表、负零与重复声明通过，旧 `skew` 与列表测试无回归。

- [x] **Step 3：生成并锁定真实编译失败诊断**

运行 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 生成六个新夹具与三份迁移夹具的真实 `.stderr`，逐个核对：错误 span 指向 `style!` 调用；消息包含 `transform` 及对应 `skewX`/`skewY`、函数大小写/参数/单位/数值/括号原因或列表 ASCII 空白分隔语境；不存在降级样式。随后运行 `cargo test -p rgui-lang --test compile_fail`。

Expected: PASS；所有 pass 夹具编译通过，全部 fail 夹具与精确 `.stderr` 匹配。

Run: `cargo test -p rgui-macros`

Expected: PASS；过程宏 crate 测试全部通过。

## Task 2：API 等价、列表顺序、原点、祖先与节点元数据

**Files:**
- Create: `rgui-lang/tests/layout_transform_skew_axis_semantics.rs`
- Create: `rgui-lang/tests/layout_transform_skew_axis_metadata.rs`

**Interfaces:**
- Consumes: `style!` 展开后的 `Transform::Skew` / `TransformFunction::Skew`、`compute_layout(&ViewNode<()>, &StyleSheet, RenderTarget) -> LayoutTree`、`LayoutNode::{local_to_final, border_polygon, content_polygon, clip_polygon, transform_list, skew_x_degrees, skew_y_degrees, visible, stacking_context}`、`Affine2D::{translation, skew_degrees, after, inverse}`。
- Produces: 锁定 `skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`、列表首/中/尾与容量、整表单一原点、祖先 `parent ∘ own`、旧字段投影、列表回退默认与显式零存在性的回归测试。

- [x] **Step 1：写失败语义与元数据测试**

创建 `rgui-lang/tests/layout_transform_skew_axis_semantics.rs`，完整主体如下：

```rust
use rgui_graphics_core::{Affine2D, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn single_axis_matches_double_axis_exactly_in_layout_and_polygons() {
    let alias_sheet = style! { "
        .root { width: 280px; height: 180px; }
        .x { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skewX(45deg); }
        .y { position: absolute; left: 60px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skewY(-30.5deg); }
    " };
    let canonical_sheet = style! { "
        .root { width: 280px; height: 180px; }
        .x1 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(45deg); }
        .x2 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(45deg, 0deg); }
        .y2 { position: absolute; left: 60px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(0deg, -30.5deg); }
    " };
    let alias_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="x" class="x" /><Panel id="y" class="y" />
    </Row> };
    let canonical_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="x1" class="x1" /><Panel id="x2" class="x2" /><Panel id="y2" class="y2" />
    </Row> };
    let alias_tree = compute_layout(&alias_view, &alias_sheet, RenderTarget::new(280, 180));
    let canonical_tree = compute_layout(&canonical_view, &canonical_sheet, RenderTarget::new(280, 180));
    let x = node_by_id(&alias_tree, "x");
    let x1 = node_by_id(&canonical_tree, "x1");
    let x2 = node_by_id(&canonical_tree, "x2");
    let y = node_by_id(&alias_tree, "y");
    let y2 = node_by_id(&canonical_tree, "y2");
    assert_eq!(x.transform_list, Some(rgui_lang::TransformList::new(&[
        rgui_lang::TransformFunction::Skew { x_degrees: 45.0, y_degrees: 0.0 },
    ]).expect("skewX alias")));
    assert_eq!(y.transform_list, Some(rgui_lang::TransformList::new(&[
        rgui_lang::TransformFunction::Skew { x_degrees: 0.0, y_degrees: -30.5 },
    ]).expect("skewY alias")));
    for (alias, canonical) in [(x, x1), (x, x2), (y, y2)] {
        assert_eq!(alias.transform_list, canonical.transform_list);
        assert_eq!(alias.local_to_final, canonical.local_to_final);
        assert_eq!(alias.border_polygon, canonical.border_polygon);
        assert_eq!(alias.content_polygon, canonical.content_polygon);
        assert_eq!(alias.clip_polygon, canonical.clip_polygon);
        assert_eq!(alias.local_to_final.inverse().is_some(), canonical.local_to_final.inverse().is_some());
        assert_eq!((alias.border_box, alias.content_box), (canonical.border_box, canonical.content_box));
        assert_eq!(alias.border_box, alias.border_polygon.bounds());
        assert_eq!(alias.clip_rect, alias.clip_polygon.bounds());
    }
    let expected = Affine2D::translation(10.0, 20.0)
        .after(Affine2D::translation(4.0, 3.0))
        .after(Affine2D::skew_degrees(45.0, 0.0))
        .after(Affine2D::translation(-4.0, -3.0));
    assert_eq!(x.local_to_final, expected);
    assert_eq!(x.border_polygon, rgui_graphics_core::ConvexPolygon::from_rect(x.local_border_box).transformed(expected));
    assert_eq!(y.local_to_final, Affine2D::translation(60.0, 20.0)
        .after(Affine2D::translation(4.0, 3.0))
        .after(Affine2D::skew_degrees(0.0, -30.5))
        .after(Affine2D::translation(-4.0, -3.0)));
}

#[test]
fn lists_keep_order_apply_origin_once_and_propagate_parent_after_own() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .forward { position: absolute; left: 20px; top: 10px; width: 50px; height: 20px; transform-origin: 8px 4px; transform: skewX(20deg) translate(10px, 0px); }
        .reverse { position: absolute; left: 100px; top: 10px; width: 50px; height: 20px; transform-origin: 8px 4px; transform: translate(10px, 0px) skewX(20deg); }
        .parent { position: absolute; left: 20px; top: 80px; width: 100px; height: 60px; transform-origin: 10px 5px; transform: rotate(30deg) skewX(15deg); }
        .child { position: absolute; left: 5px; top: 2px; width: 8px; height: 6px; transform-origin: 2px 1px; transform: skewY(-10deg) scale(2, 0.5); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="forward" class="forward" /><Panel id="reverse" class="reverse" />
        <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let forward = node_by_id(&tree, "forward");
    let reverse = node_by_id(&tree, "reverse");
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");
    let expected_forward = Affine2D::translation(20.0, 10.0)
        .after(Affine2D::translation(8.0, 4.0))
        .after(Affine2D::skew_degrees(20.0, 0.0))
        .after(Affine2D::translation(10.0, 0.0))
        .after(Affine2D::translation(-8.0, -4.0));
    let expected_reverse = Affine2D::translation(100.0, 10.0)
        .after(Affine2D::translation(8.0, 4.0))
        .after(Affine2D::translation(10.0, 0.0))
        .after(Affine2D::skew_degrees(20.0, 0.0))
        .after(Affine2D::translation(-8.0, -4.0));
    assert_eq!(forward.local_to_final, expected_forward);
    assert_eq!(reverse.local_to_final, expected_reverse);
    assert_ne!(forward.local_to_final, reverse.local_to_final);
    let parent_list = Affine2D::rotation_degrees(30.0).after(Affine2D::skew_degrees(15.0, 0.0));
    let expected_parent = Affine2D::translation(20.0, 80.0)
        .after(Affine2D::translation(10.0, 5.0))
        .after(parent_list)
        .after(Affine2D::translation(-10.0, -5.0));
    let child_list = Affine2D::skew_degrees(0.0, -10.0).after(Affine2D::scaling(2.0, 0.5));
    let expected_child = expected_parent
        .after(Affine2D::translation(5.0, 2.0))
        .after(Affine2D::translation(2.0, 1.0))
        .after(child_list)
        .after(Affine2D::translation(-2.0, -1.0));
    assert_eq!(parent.local_to_final, expected_parent);
    assert_eq!(child.local_to_final, expected_child);
}
```

语义测试使用相同样式位置的 alias/canonical 两棵布局树逐节点精确比较，不依赖不存在的 `Rect`/`ConvexPolygon` 平移辅助；逐节点断言覆盖 `transform_list`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、AABB、`clip_rect` 与逆矩阵存在性，并用显式 `Affine2D` 与 `ConvexPolygon::from_rect(...).transformed(...)` 核对期望几何。

创建 `rgui-lang/tests/layout_transform_skew_axis_metadata.rs`，核心断言如下：

```rust
use rgui_graphics_core::{Affine2D, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn metadata_projection_explicit_zero_and_origin_only_follow_existing_rules() {
    let sheet = style! { "
        .root { width: 320px; height: 160px; align-items: flex-start; }
        .x { position: absolute; left: 10px; top: 10px; width: 40px; height: 20px; transform: skewX(12deg); }
        .y { position: absolute; left: 60px; top: 10px; width: 40px; height: 20px; transform: skewY(-7.5deg); }
        .zero_x { position: absolute; left: 110px; top: 10px; width: 40px; height: 20px; transform: skewX(0deg); }
        .zero_y { position: absolute; left: 160px; top: 10px; width: 40px; height: 20px; transform: skewY(0deg); }
        .mixed { position: absolute; left: 10px; top: 60px; width: 80px; height: 20px; transform: translate(10px, 0px) skewX(20deg) skewY(-10deg); }
        .origin { position: absolute; left: 120px; top: 60px; width: 40px; height: 20px; transform-origin: 7px 9px; }
        .plain { position: absolute; left: 180px; top: 60px; width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="x" class="x" /><Panel id="y" class="y" /><Panel id="zero_x" class="zero_x" /><Panel id="zero_y" class="zero_y" />
        <Panel id="mixed" class="mixed" /><Panel id="origin" class="origin" /><Panel id="plain" class="plain" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 160));
    let x = node_by_id(&tree, "x");
    let y = node_by_id(&tree, "y");
    assert_eq!((x.skew_x_degrees, x.skew_y_degrees), (12.0, 0.0));
    assert_eq!((y.skew_x_degrees, y.skew_y_degrees), (0.0, -7.5));
    assert_eq!(x.transform_list.expect("single skewX list").len(), 1);
    assert_eq!(y.transform_list.expect("single skewY list").len(), 1);
    let zero_x = node_by_id(&tree, "zero_x");
    let zero_y = node_by_id(&tree, "zero_y");
    assert!(zero_x.transform_list.is_some() && zero_y.transform_list.is_some());
    assert!(zero_x.stacking_context && zero_y.stacking_context);
    let mixed = node_by_id(&tree, "mixed");
    assert_eq!((mixed.skew_x_degrees, mixed.skew_y_degrees), (0.0, 0.0));
    assert_eq!(mixed.transform_list.expect("mixed list").len(), 3);
    let origin = node_by_id(&tree, "origin");
    assert_eq!(origin.transform_list, None);
    assert_eq!(origin.transform_origin, Point::new(7.0, 9.0));
    assert_eq!((origin.local_border_box, origin.local_content_box), (Rect::new(0.0, 0.0, 40.0, 20.0), Rect::new(0.0, 0.0, 40.0, 20.0)));
    assert_eq!(origin.local_to_final, Affine2D::translation(120.0, 60.0));
    assert_eq!(origin.border_box, Rect::new(120.0, 60.0, 40.0, 20.0));
    assert!(!origin.stacking_context);
    let plain = node_by_id(&tree, "plain");
    assert_eq!(plain.transform_list, None);
    assert_eq!((plain.local_border_box, plain.local_content_box), (Rect::new(0.0, 0.0, 40.0, 20.0), Rect::new(0.0, 0.0, 40.0, 20.0)));
    assert_eq!(plain.local_to_final, Affine2D::translation(180.0, 60.0));
    assert_eq!(plain.border_box, Rect::new(180.0, 60.0, 40.0, 20.0));
    assert_eq!(compute_layout(&view_node, &sheet, RenderTarget::new(320, 160)), tree);
}
```

Run: `cargo test -p rgui-lang --test layout_transform_skew_axis_semantics --test layout_transform_skew_axis_metadata`

Expected: Step 1 编译失败，诊断指向尚未支持的 `skewX`/`skewY` 宏输入；Task 1 完成后该命令应直接 PASS，若暴露布局差异则保留测试并定位根因。

- [x] **Step 2：确认复用路径并补齐所有等价/投影边界断言**

核对 `rgui-lang/src/layout.rs`：`normalized_transform_list` 将 `Transform::Skew` 包为单元素既有列表，`legacy_transform_fields` 投影 `(x_degrees, y_degrees)`，`transform_function_affine` 仍调用 `Affine2D::skew_degrees`，`own_visual_affine` 对非 `Translate` 只组合一次 `T(origin) ∘ M ∘ T(-origin)`。不新增单轴专用布局函数或条件。补齐 0/45/135/225/+15/-30.5 度、缺省与显式原点、列表首/中/尾、8 项、程序化单项 `Skew` 列表旧字段回退默认、滚动/粘性/相对/绝对/固定子节点布局输入不变与两次布局完全相等的断言。若某断言失败，在最小范围修复公共路径，禁止在测试侧放宽。

Run: `cargo test -p rgui-lang --test layout_transform_skew_axis_semantics --test layout_transform_skew_axis_metadata --test layout_transform_list_metadata --test layout_transform_skew_affine`

Expected: PASS；新增语义与元数据测试及既有列表、`skew` 布局测试全部通过。

## Task 3：精确几何、数值、奇异与 CPU/GPU/runtime 回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_skew_axis_geometry.rs`
- Create: `rgui-lang/tests/layout_transform_skew_axis_singular.rs`
- Create: `rgui-lang/tests/layout_transform_skew_axis_numeric.rs`
- Create: `rgui-graphics-cpu/tests/transform_skew_axis.rs`
- Create: `rgui-graphics-gpu/tests/transform_skew_axis.rs`
- Create: `rgui-runtime/tests/transform_skew_axis.rs`

**Interfaces:**
- Consumes: `Affine2D::{skew_degrees, inverse, map_point}`、`TransformList::new`、`compute_layout`、`LayoutTree::hit_test`、`DisplayList::{fill_rect_with_affine, stroke_rect_with_affine}`、`CpuRenderer::render`、`GpuRenderer::{new, render}`、`InteractionRuntime::{new, layout, dispatch, focused_node, sync}`。
- Produces: 非奇异精确多边形/裁剪/保守 AABB/逆命中，奇异与溢出不可见不可命中，数值归一与精确系数，CPU/GPU 同一局部 SDF 契约与 runtime 交互回归。

- [x] **Step 1：写失败几何、数值与交互测试**

`layout_transform_skew_axis_geometry.rs` 核心测试：

```rust
use rgui_graphics_core::{ConvexPolygon, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!((actual - expected).abs() <= 1e-5 * scale, "expected {expected}, got {actual}");
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon) {
    assert_close(actual.area(), expected.area());
    assert_eq!(actual.vertices().len(), expected.vertices().len());
    for vertex in actual.vertices() {
        assert!(
            expected.vertices().iter().any(|candidate| (candidate.x - vertex.x).abs() <= 1e-4 && (candidate.y - vertex.y).abs() <= 1e-4),
            "vertex {vertex:?} missing from {expected:?}"
        );
    }
}

#[test]
fn skew_axis_uses_exact_polygon_clip_aabb_and_inverse_hit_without_adding_layout_inputs() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 90px; height: 90px; overflow: clip; }
        .shape { position: absolute; left: 25px; top: 20px; width: 70px; height: 24px; transform-origin: 10px 5px; transform: skewX(-30deg); z-index: 5; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root"><Column id="clip" class="clip"><Panel id="shape" class="shape" /></Column></Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 180));
    let clip = node_by_id(&tree, "clip");
    let shape = node_by_id(&tree, "shape");
    assert_eq!(shape.border_polygon, ConvexPolygon::from_rect(shape.local_border_box).transformed(shape.local_to_final));
    assert_eq!(shape.border_box, shape.border_polygon.bounds());
    assert_ne!(shape.border_polygon, ConvexPolygon::from_rect(shape.border_box));
    let clip_border_polygon = ConvexPolygon::from_rect(clip.local_border_box).transformed(clip.local_to_final);
    let expected_clip = clip_border_polygon.intersection(&clip.clip_polygon);
    assert_polygon_close(&shape.clip_polygon, &expected_clip);
    let inside = shape.local_to_final.map_point(Point::new(35.0, 12.0)).expect("finite inverse mapping");
    assert!(shape.border_polygon.contains(inside));
    assert_eq!(tree.hit_test(inside), Some(shape.id));
    let outside = shape.local_to_final.map_point(Point::new(-1.0, 12.0)).expect("finite mapping");
    assert_ne!(tree.hit_test(outside), Some(shape.id));
    let corner = Point::new(shape.border_box.x + 0.5, shape.border_box.y + 0.5);
    assert!(!shape.border_polygon.contains(corner));
    assert_ne!(tree.hit_test(corner), Some(shape.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
}
```

`clip` 节点自身的 `clip_polygon` 是继承的有效裁剪（不含自身边框），因此子节点 `shape.clip_polygon` 必须与 `clip_border_polygon.intersection(&clip.clip_polygon)` 按 `assert_polygon_close` 近似比较（复用 `layout_transform_list_clipping.rs` 的多边形比较 helper），不得与 `shape.border_polygon` 自交或使用不存在的 `Option` 适配。同时断言 `shape.local_border_box`、`local_content_box`、尺寸与无 transform 对照相同，并覆盖 `skewY`、混合列表、裁剪边界内外点、AABB 四个非多边形角。

`layout_transform_skew_axis_singular.rs` 核心断言：

```rust
use rgui_graphics_core::{Color, DrawCommand, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).expect("missing node")
}

#[test]
fn composed_singular_and_extreme_axis_skews_are_finite_invisible_skipped_and_unhittable() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .normal { position: absolute; left: 10px; top: 10px; width: 80px; height: 60px; background-color: #00aa00; }
        .singular_clip { position: absolute; left: 120px; top: 10px; width: 80px; height: 60px; transform: skewX(45deg) skew(45deg, 45deg); background-color: #ff0000; }
        .singular_matrix { position: absolute; left: 10px; top: 90px; width: 60px; height: 40px; transform: skewY(-30deg) matrix(1, 0, 0, 0, 0, 0); background-color: #0000ff; }
        .extreme { position: absolute; left: 120px; top: 90px; width: 60px; height: 40px; transform: skewX(90deg); background-color: #00ffff; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="normal" class="normal" /><Panel id="singular_clip" class="singular_clip" />
        <Panel id="singular_matrix" class="singular_matrix" /><Panel id="extreme" class="extreme" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 180));
    let normal = node_by_id(&tree, "normal");
    for id in ["singular_clip", "singular_matrix", "extreme"] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
        if let Some(point) = node.local_to_final.map_point(Point::new(node.local_border_box.width / 2.0, node.local_border_box.height / 2.0)) {
            assert_ne!(tree.hit_test(point), Some(node.id), "{id}");
        }
        for value in [node.border_box.x, node.border_box.y, node.local_to_final.a, node.local_to_final.b, node.local_to_final.c, node.local_to_final.d, node.local_to_final.tx, node.local_to_final.ty] {
            assert!(value.is_finite(), "{id}: {value:?}");
        }
    }
    let commands = tree.display_list().commands;
    assert_eq!(commands.len(), 1);
    match &commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.color, Color::rgb(0, 170, 0));
            assert_eq!(fill.rect, normal.local_border_box);
            assert_eq!(fill.affine, normal.local_to_final);
        }
        other => panic!("expected only normal fill command, got {other:?}"),
    }
    assert_eq!(tree, compute_layout(&view_node, &sheet, RenderTarget::new(260, 180)));
    assert_eq!(tree.hit_test(Point::new(40.0, 35.0)), Some(normal.id));
}
```

显示命令按结构化 `DrawCommand::FillRect` 断言唯一命令的颜色、`rect` 与 `affine` 均属于可见 `normal` 节点，奇异/极端节点零命令；不得用 Debug 字符串匹配节点 ID。同时增加近奇异缩放列表、祖先奇异、映射溢出、零视口与连续两次命中确定性断言。

`layout_transform_skew_axis_numeric.rs` 核心断言：

```rust
use rgui_graphics_core::Affine2D;
use rgui_lang::{TransformFunction, TransformList};

#[test]
fn skew_axis_normalization_and_exact_affine_coefficients_are_shared() {
    let normalized = TransformList::new(&[
        TransformFunction::Skew { x_degrees: f32::INFINITY, y_degrees: f32::NEG_INFINITY },
        TransformFunction::Skew { x_degrees: -0.0, y_degrees: -0.0 },
        TransformFunction::Skew { x_degrees: f32::MAX, y_degrees: f32::MIN },
    ]).expect("safe normalized list");
    assert_eq!(normalized.as_slice()[0], TransformFunction::Skew { x_degrees: 0.0, y_degrees: 0.0 });
    match normalized.as_slice()[1] {
        TransformFunction::Skew { x_degrees, y_degrees } => {
            assert_eq!(x_degrees.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y_degrees.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(normalized.as_slice()[2], TransformFunction::Skew { x_degrees: f32::MAX / 4.0, y_degrees: -f32::MAX / 4.0 });
    assert_eq!(Affine2D::skew_degrees(45.0, 0.0), Affine2D { a: 1.0, b: 0.0, c: 1.0, d: 1.0, tx: 0.0, ty: 0.0 });
    assert_eq!(Affine2D::skew_degrees(0.0, 135.0), Affine2D { a: 1.0, b: -1.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 });
    assert_eq!(Affine2D::skew_degrees(225.0, 0.0), Affine2D::skew_degrees(45.0, 0.0));
    assert_eq!(Affine2D::skew_degrees(90.0, 0.0).c, f32::MAX / 4.0);
    assert_eq!(Affine2D::skew_degrees(f32::NAN, -0.0), Affine2D::IDENTITY);
}
```

补充宏输出保留 `225deg`/`405deg` 存储角不按周期改写、程序化直接 `Transform::Skew` 归一与布局旧字段一致、`90deg` 有限钳制与重复计算无 panic 的断言。

- [x] **Step 2：先确认红测，再写 CPU/GPU/runtime 契约测试**

新增 CPU、GPU、runtime 文件。CPU/GPU 用 `Affine2D::translation(24.0, 24.0).after(Affine2D::skew_degrees(20.0, 0.0)).after(Affine2D::translation(-12.0, -12.0))` 建同一类局部矩形显示命令，断言命令保存本地 `rect`/`corner_radius`/`stroke_width`、`affine` 等于最终矩阵，映射中心像素可见、精确裁剪外与 AABB 非多边形角透明，奇异组合不产生像素。GPU 初始化 helper 必须为：

```rust
fn render_gpu_or_skip(list: &rgui_graphics_core::DisplayList, scene: &str) -> Option<rgui_graphics_core::Frame> {
    let mut renderer = match rgui_graphics_gpu::GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(rgui_graphics_core::RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU skew axis {scene}: explicit GpuUnavailable: {reason}");
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    Some(renderer.render(list).expect("GPU render"))
}
```

runtime 测试引用 `mod support;`，复用 `TestEvent`、`press`、`release`、`invalid_points` 与 `VIEWPORT`。以 `.button { transform-origin: 30px 10px; transform: skewX(30deg); }` 验证精确裁剪命中、焦点、释放冒泡、同步后焦点保留与无效坐标不更新布局；以 `skewX(45deg) matrix(1, 0, 0, 0, 0, 0)` 和 `skewX(90deg)` 验证奇异/极端按钮不可命中、不获焦、不派发事件。

Run: `cargo test -p rgui-lang --test layout_transform_skew_axis_geometry --test layout_transform_skew_axis_singular --test layout_transform_skew_axis_numeric`

Run: `cargo test -p rgui-graphics-cpu --test transform_skew_axis`

Run: `cargo test -p rgui-graphics-gpu --test transform_skew_axis`

Run: `cargo test -p rgui-runtime --test transform_skew_axis`

Expected: 新测试先验证并锁定既有公共几何/显示管线；若出现与规格不符的真实失败，保留断言并修复公共路径。GPU 仅允许真实 `GpuUnavailable` 输出 `SKIP`，其余情况必须 `PASS` 或失败并修复。

- [x] **Step 3：运行既有 1.19 管线回归与垂直切面**

Run: `cargo test -p rgui-lang --test layout_transform_skew_hit --test layout_transform_list_singular --test layout_transform_list_numeric --test layout_transform_matrix_affine --test layout_transform_list_metadata`

Run: `cargo test -p rgui-graphics-cpu --test transform_list`

Run: `cargo test -p rgui-graphics-gpu --test transform_list`

Run: `cargo test -p rgui-runtime --test transform_skew`

Run: `cargo run -p rgui-vertical-slice -- --backend both`

Expected: 除 GPU 测试真实 `GpuUnavailable` 外全部 PASS；旧 `skew`、`matrix`、列表、`Clip`、GPU uniform/storage 与像素基线无回归。

## Task 4：更新 1.20 文档、成熟库评估与文档守卫

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Create: `tools/rgui-workspace-checks/tests/transform_skew_axis_docs.rs`

**Interfaces:**
- Consumes: 五份现有文档的 `1.17`/`1.19` 章节与 `tools/rgui-workspace-checks/tests/transform_matrix_docs.rs` 的 include_str 守卫模式。
- Produces: 版本 `1.20` 当前状态文档、四候选项成熟库评估、三组夹具迁移说明、真实验证记录与五文档守卫；旧守卫保持通过。

- [x] **Step 1：写失败文档守卫**

创建 `tools/rgui-workspace-checks/tests/transform_skew_axis_docs.rs`：

```rust
const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_20_documents_skew_axis_syntax_mapping_and_equivalence() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.20"));
        assert!(document.contains("skewX"));
        assert!(document.contains("skewY"));
        assert!(document.contains("Transform::Skew"));
        assert!(document.contains("TransformFunction::Skew"));
        assert!(document.contains("f32::MAX / 4.0"));
    }
    assert!(LANGUAGE.contains("skewX(<angle>deg)"));
    assert!(LANGUAGE.contains("skewY(<angle>deg)"));
    assert!(LANGUAGE.contains("skewX(a) == skew(a) == skew(a, 0)"));
    assert!(LANGUAGE.contains("skewY(b) == skew(0, b)"));
    assert!(LANGUAGE.contains("显式 skewX(0deg)/skewY(0deg)"));
    assert!(GEOMETRY.contains("Affine2D::skew_degrees"));
    assert!(GEOMETRY.contains("T(origin) ∘ M ∘ T(-origin)"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(GEOMETRY.contains("F1 ∘ ... ∘ Fn"));
    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(ARCHITECTURE.contains("无 GPU 专用 skewX/skewY 分支"));
    assert!(BLUEPRINT.contains("| 1.20 | 2027-01-01 |"));
    assert!(BLUEPRINT.contains("显式零有效 transform 身份"));
    assert!(BLUEPRINT.contains("奇异/溢出不可见不可命中"));
}

#[test]
fn version_1_20_documents_library_evaluation_migration_and_non_goals() {
    for document in [LANGUAGE, GEOMETRY] {
        assert!(document.contains("成熟库评估与自研边界"));
        assert!(document.contains("cssparser"));
        assert!(document.contains("lightningcss"));
        assert!(document.contains("euclid"));
        assert!(document.contains("kurbo"));
        assert!(document.contains("不引入"));
    }
    assert!(LANGUAGE.contains("1.20 单轴切变夹具"));
    assert!(GEOMETRY.contains("夹具迁移与剩余非目标"));
    assert!(GEOMETRY.contains("显式 skewX(0deg)/skewY(0deg)"));
    assert!(LANGUAGE.contains("matrix3d"));
    assert!(LANGUAGE.contains("rad/turn/grad/%"));
    assert!(LANGUAGE.contains("calc()"));
    assert!(LANGUAGE.contains("clip-path"));
    assert!(LANGUAGE.contains("无 unsafe"));
    assert!(!LANGUAGE.contains("仅支持小写 translate/scale/rotate/skew/matrix"));
    assert!(!LANGUAGE.contains("不支持 skewX/skewY"));
    assert!(!GEOMETRY.contains("skewX/skewY 未实现"));
}

#[test]
fn version_1_20_verification_is_recorded_and_previous_guards_remain() {
    assert!(VERIFICATION.contains("## 33. 2027-01-01"));
    assert!(VERIFICATION.contains("1.20"));
    assert!(VERIFICATION.contains("skewX"));
    assert!(VERIFICATION.contains("skewY"));
    assert!(VERIFICATION.contains("成熟库评估"));
    assert!(VERIFICATION.contains("GpuUnavailable"));
}
```

Run: `cargo test -p rgui-workspace-checks --test transform_skew_axis_docs`

Expected: FAIL；文档尚未包含 `1.20` 单轴切变、评估与验证记录。

- [x] **Step 2：文档升级至 1.20 并清除当前状态中的旧限制**

在五份文档中新增/更新 `1.20` 当前版本章节，保持历史版本记录事实不变：

- `docs/language-subset.md`：写明精确 `skewX(<angle>deg)`/`skewY(<angle>deg)`、严格单参数十进制规则、到既有 `Transform::Skew`/`TransformFunction::Skew` 的映射、与 `skew` 等价、8 项列表、显式零、完整拒绝矩阵、三份旧夹具迁移、四候选成熟库表及全部非目标；当前能力列表不再写 `skewX`/`skewY` 非法或未实现。
- `docs/layout-geometry.md`：写明 `Affine2D::skew_degrees(x,y)` 系数、`F1 ∘ ... ∘ Fn`、一次 `T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own`、旧字段投影、有限归一、`0/45/90/135deg` 系数、精确凸多边形/裁剪/保守 AABB/逆命中/局部 SDF、奇异与溢出降级、CPU/GPU 同契约、成熟库评估与剩余非目标。
- `docs/architecture.md`：写明宏只在编译期展开为既有 `Skew`，无新枚举/字段/运行期 CSS 解析器、无 GPU 专用 `skewX`/`skewY` 分支或 uniform/storage 字段，所有后端消费同一显示契约。
- `docs/framework-blueprint.md`：新增 `| 1.20 | 2027-01-01 |` 能力行，记录显式零有效 transform 身份、单轴切变列表、奇异/溢出不可见不可命中与后续非目标。
- `docs/verification.md`：在执行 Task 5 全部命令后追加 `## 33. 2027-01-01：受限静态二维 skewX/skewY 单轴切变（1.20）`，只写真实命令、退出码、测试数量、夹具迁移、GPU 真实状态、target 大小与剩余非目标；GPU `GpuUnavailable` 按真实 `SKIP` 记录。

成熟库评估表在语言与几何文档中包含四行：`cssparser`（MPL-2.0，运行期 token 解析冲突，不引入）、`lightningcss`（MPL-2.0，完整 CSS/构建面过重，不引入）、`euclid`（MPL-2.0，通用几何不能承载现有有限钳制/奇异契约且不解析函数，不引入）、`kurbo`（Apache-2.0 OR MIT，路径曲线导向且已有 `Affine2D` 足够，不引入）；结论说明自研范围仅为两个严格单参数编译期函数分派，复用既有角度解析与仿射。

Run: `cargo test -p rgui-workspace-checks --test transform_skew_axis_docs --test transform_skew_docs --test transform_matrix_docs --test transform_list_docs`

Expected: PASS；1.20 新守卫与历史 1.17/1.19/列表守卫全部通过。

## Task 5：ECC 审查、全量验证、证据与交付审批停点

**Files:**
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-review.md`
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-consistency.md`
- Modify: `openspec/changes/layout-transform-skew-axis-foundation/tasks.md`
- Modify: `docs/superpowers/plans/2027-01-01-layout-transform-skew-axis-foundation.md`（仅完成后切换执行状态与复选框）

**Interfaces:**
- Consumes: Task 1–4 的代码、测试、文档与真实命令输出；Delivery Conductor 的 `.codex/delivery-state.json`。
- Produces: ECC Rust/security 审查零未决发现、完整验证记录、OpenSpec 与计划任务勾选、一致性审计报告，以及 `delivery_approved` 人工审批请求；不执行归档。

- [x] **Step 1：执行 ECC Rust 与安全审查**

加载 `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/security-review/SKILL.md` 与 `rust-patterns`、`rust-testing`，审查 `rgui-macros/src/css.rs`、全部新增测试与五份文档。重点核对：精确大小写与函数名紧邻 `(`、单参数无逗号、复用角度解析、错误诊断、负零/有限值、不含 `unsafe`/新依赖/运行期 CSS 解析器/后端专用分支/GPU 字段。每个发现先添加失败测试或夹具，再修复并复跑受影响测试。把审查范围、发现、修复与最终 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false` 写入 `docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-review.md`。

- [x] **Step 2：运行完整质量门禁并记录真实结果**

依次执行并记录每条命令、退出码和实际摘要：

```bash
openspec validate layout-transform-skew-axis-foundation --strict --no-interactive
openspec validate --specs --strict --json --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

要求：格式、Clippy、workspace 测试、文档守卫、垂直切面、metadata 与 diff 全部退出码 `0`；`scripts/check-target-size.sh` 必须证明 `target/` 不超过 5,000,000,000 bytes，若超限执行 `cargo clean` 后重跑受影响构建与检查，未通过不得记录 `verified`。GPU 仅当真实返回 `RenderError::GpuUnavailable(reason)` 时记录 `SKIP` 并保留原因，任何其他初始化错误必须失败并修复。将真实结果写入 `docs/verification.md` 第 33 节并复跑 `cargo test -p rgui-workspace-checks`。

- [x] **Step 3：完成 ECC 发现、任务与一致性审计**

确认全部审查发现已修复、无未决项；将 `openspec/changes/layout-transform-skew-axis-foundation/tasks.md` 所有真实完成的条目更新为 `[x]`，将本计划所有真实完成步骤改为 `[x]` 并更新顶部执行状态为 `> **执行状态：实现、审查、验证与一致性复核已完成；等待 delivery_approved。**`。创建 `docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-consistency.md`，逐条对照全部 delta specs 检查语法、映射、等价、列表、原点、祖先、元数据、显式零、归一/奇异、精确几何/裁剪/命中、CPU/GPU/runtime、夹具迁移、四候选库评估、五文档、旧守卫与非目标，写出 `open_findings = 0` 及实际证据路径。若发现缺口，新增失败测试并修复后重跑受影响的全部验证命令与目标体积检查。

使用 Delivery Conductor 记录真实审查、命令、任务更新与一致性审计（以下为阶段完成时执行的命令格式）：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --json --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":false,"open_findings":0,"report":"docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --json --data '{"report":"docs/superpowers/reviews/2027-01-01-layout-transform-skew-axis-foundation-consistency.md","findings_resolved":true,"open_findings":0,"tasks_updated":true,"checks":[{"path":"docs/language-subset.md","pattern":"不支持 skewX/skewY","expect":"absent","description":"当前语言文档不得再把单轴函数列为非法"},{"path":"docs/layout-geometry.md","pattern":"skewX/skewY 未实现","expect":"absent","description":"当前几何文档不得再把单轴函数列为未实现"}]}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
```

每条 `record.py --kind command` 必须以 Task 1–4 与 Step 2 中真实执行结果填写，例如：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind command --json --data '{"command":"cargo test --workspace --all-features","result":"passed","exit_code":0}'
```

逐条将 `openspec validate ...`、`cargo fmt ...`、`cargo clippy ...`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata ...`、`git diff --check`、`scripts/check-target-size.sh` 替换为该格式的真实命令与真实结果；失败后修复并通过的命令只记录最终真实通过结果，同时在 `docs/verification.md` 保留失败—修复—复跑事实。

- [x] **Step 4：验证证据与宿主信任，请求 `delivery_approved` 后停止**

运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

确认 `verify_evidence.py` 通过、hooks 受信、当前阶段为 `CONSISTENCY_VERIFIED`、`next_gate` 为 `delivery_approved`。随后向用户用三段式汇报展示已变更文件、真实验证命令及结果、审查与一致性结论、最终阶段/门禁状态、已知风险与 GPU 真实状态，并完整展示 `approve.py --gate delivery_approved --request` 返回的审批摘要及脚本输出的精确批准令牌行后立即停止，不得自行拼写或替代令牌。未收到该精确批准前，不执行归档、提交、发布或部署，也不声称最终交付完成。

## Self-Review

- **规格覆盖：** Task 1 覆盖严格语法、宏展开、完整拒绝矩阵与三份夹具迁移；Task 2 覆盖 API 等价、列表顺序、容量、单一原点、祖先传播、旧字段投影、显式零与布局隔离；Task 3 覆盖数值归一、精确几何/裁剪/保守 AABB/逆命中/局部 SDF、奇异/溢出、CPU/GPU/runtime 与 1.19 回归；Task 4 覆盖五文档、四候选库评估、非目标与旧守卫；Task 5 覆盖 ECC 审查、全量门禁、一致性审计与 `delivery_approved` 停点。
- **接口一致性：** 全计划统一使用 `TransformSpec::Skew`、`Transform::Skew`、`TransformFunction::Skew`、`parse_transform_skew_axis`、`parse_transform_skew_angle`、`Affine2D::skew_degrees`、`MAX_TRANSFORM_FUNCTIONS = 8`、`T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own` 与 `f32::MAX / 4.0`；不引入新公开类型或后端接口。
- **TDD 与证据：** 每个新行为先写失败测试/夹具并确认红，再最小实现并复跑；没有把预期命令结果当作已执行证据，Task 5 要求仅记录真实退出码与输出。
- **门禁纪律：** 所有复选框保持 `- [ ]`；计划获批前只写计划目录；不模拟审批、不改写已批准规格、不包含归档执行步骤、不宣称最终交付完成。
