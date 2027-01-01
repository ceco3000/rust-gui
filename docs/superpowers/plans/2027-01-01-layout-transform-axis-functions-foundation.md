# Layout Transform Axis Functions Foundation Implementation Plan

> **执行状态：实现、审查、验证与一致性复核已完成；等待 delivery_approved。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付版本 `1.21` 的受限静态二维单轴函数 `translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)` 编译期语法，精确映射到既有 `Transform::Translate`/`Scale` 与 `TransformFunction::Translate`/`Scale`，并完整继承列表顺序、单一原点、祖先传播、元数据、显式零身份、数值归一、奇异降级、精确几何、命中及 CPU/GPU/runtime 契约。

**Architecture:** 只修改 `rgui-macros/src/css.rs` 的编译期解析与展开。在 `parse_transform_list` 的固定白名单加入 `translateX`/`translateY`/`scaleX`/`scaleY`，在 `parse_transform` 的通用 `scale`/`translate` 分支之前精确匹配四个轴函数，并通过内部 `parse_transform_axis_argument` 复用现有 `parse_translate_coordinate` 与 `parse_plain_decimal`。不新增公开枚举变体、字段、依赖、运行期 CSS 解析器、GPU uniform/storage 字段或后端专用分支。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`；`trybuild` pass/fail 夹具、集成测试、CPU/GPU 离屏渲染、文档守卫与 Delivery Conductor 门禁。

**Spec:** `openspec/changes/layout-transform-axis-functions-foundation/proposal.md`、`design.md`、`tasks.md` 及 delta spec `specs/layout-transform-axis-functions-foundation/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在当前 `plan_approved` 门禁通过前，只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、测试、文档或其他实现路径。本计划所有复选框保持 `- [ ]`。
- 不修改已批准的 `proposal.md`、`design.md`、`tasks.md` 与 `specs/**/spec.md`；实现若发现规格冲突，停止并报告，不得用代码静默覆盖。
- 首次编辑 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载 `security-review` 并执行 ECC Rust 与安全审查。每个审查发现先补失败测试或夹具，再修复并复跑。
- 不新增公开 `Transform`/`TransformFunction`/`TransformList` 变体或字段，不新增依赖、`unsafe`、运行期 CSS 解析器、GPU uniform/storage 字段、shader 分支或后端专用几何。
- 精确映射固定为：`translateX(a)` -> `TransformSpec::Translate { x: a, y: 0.0 }`，`translateY(b)` -> `TransformSpec::Translate { x: 0.0, y: b }`，`scaleX(a)` -> `TransformSpec::Scale { x: a, y: 1.0 }`，`scaleY(b)` -> `TransformSpec::Scale { x: 1.0, y: b }`；单函数展开为既有 `Transform` 变体，列表项展开为既有 `TransformFunction` 变体。
- 函数名严格区分 ASCII 大小写且紧邻 `(`；每个轴函数必须恰有 1 个无逗号有限 `f32` 参数。平移复用 `parse_translate_coordinate`（允许可选 `px` 坐标规则），缩放复用 `parse_plain_decimal`（无单位十进制规则）；不复制数值解析逻辑。
- 必须锁定等价关系：`translateX(a) == translate(a) == translate(a, 0)`，`translateY(b) == translate(0, b)` 且不等于单参数 `translate(b)`，`scaleX(a) == scale(a, 1)`，`scaleY(b) == scale(1, b)`，单参数 `scale(a)` 继续表示 `(a, a)`。
- 1 至 8 项列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`，不重排、折叠或去重；整表只应用一次 `T(origin) ∘ M ∘ T(-origin)`；祖先传播保持 `parent ∘ own`。
- 显式 `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 必须保持 `Some` 与既有有效 transform 身份；`scaleX(0)`/`scaleY(0)` 不得折叠为缺省值。
- 平移归一保持非有限归 `0.0`、有限钳制到 `f32::MAX / 4.0`、负零归 `+0.0`；缩放归保持非有限归 `1.0`、有限钳制到 `±1_000_000.0`、负零归 `+0.0`。
- 奇异、近奇异、映射溢出或退化最终仿射必须有限、确定、无 panic，`inverse() == None`、`visible == false`、无显示命令且不可命中。
- 实现前必须复查 `rgui-lang/tests/ui/` 是否已有把四个新函数断言为非法的夹具。初始只读检查未发现可确认项，现有 `style_transform_list_invalid_function` 使用 `skewZ`；只有实现时复查确认存在相关旧夹具才迁移并同步 `.stderr`，不得虚构迁移。
- 文档必须包含 `cssparser`、`lightningcss`、`euclid`、`kurbo` 四个成熟库候选、许可证/维护/契合度与全部“不引入”的结论，并保留旧文档守卫回归。
- 在 `delivery_approved` 前不得提交、推送、发布、部署或归档，也不得把预期命令结果写成已执行证据。

## 文件与接口清单

**实现文件：**
- Modify `rgui-macros/src/css.rs`：列表白名单、四轴精确分派、单参数 helper、错误诊断与到既有 `TransformSpec::Translate`/`Scale` 的展开。

**编译期测试与夹具：**
- Create `rgui-lang/tests/style_transform_axis_functions_macro.rs`：单函数映射、1/2/8 项混合列表、顺序、空白/符号/小数/负零、显式零/单位值、重复声明及旧枚举形状检查。
- Create `rgui-lang/tests/ui/pass/style_transform_axis_functions_valid.rs`：四个轴函数单函数与混合列表 compile-pass 夹具。
- Create `rgui-lang/tests/ui/fail/style_transform_axis_functions_case.rs`：错误大小写与函数名后空白。
- Create `rgui-lang/tests/ui/fail/style_transform_axis_functions_arguments.rs`：空参数、逗号、多参数、尾随逗号、双逗号。
- Create `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs`：`translateX/Y` 非 `px` 单位或百分比，`scaleX/Y` 带 `px` 或百分比。
- Create `rgui-lang/tests/ui/fail/style_transform_axis_functions_numeric.rs`：`calc()`、表达式、指数、`NaN`、无穷和畸形数字。
- Create `rgui-lang/tests/ui/fail/style_transform_axis_functions_syntax.rs`：嵌套/缺失/多余括号、空函数、额外 token 与错误函数形态。
- Create `rgui-lang/tests/ui/fail/style_transform_axis_functions_list.rs`：无空白相邻函数、错误列表分隔、逗号分隔函数、额外 token 与第 9 项。
- 上述六个 fail 夹具各生成并锁定对应 `.stderr`。仅当复查确认存在旧轴函数非法夹具时，才迁移该旧 `.rs` 与其 `.stderr`，并在验证文档记录真实发现。

**语义、元数据与数值/几何测试：**
- Create `rgui-lang/tests/layout_transform_axis_functions_semantics.rs`：与既有 `translate`/`scale` 的等价关系、列表顺序、单一原点与祖先传播。
- Create `rgui-lang/tests/layout_transform_axis_functions_metadata.rs`：`transform_list`、旧字段投影、多函数列表回退、显式零/单位身份、仅原点与布局输入隔离。
- Create `rgui-lang/tests/layout_transform_axis_functions_numeric.rs`：归一、负零、极端有限值、精确仿射系数与重复确定性。
- Create `rgui-lang/tests/layout_transform_axis_functions_geometry.rs`：精确凸多边形、裁剪边距、保守 AABB 与逆仿射命中。
- Create `rgui-lang/tests/layout_transform_axis_functions_singular.rs`：`scaleX(0)`/`scaleY(0)`、近奇异、矩阵/祖先组合奇异、溢出、不可见、无命令与不可命中。
- Create `rgui-graphics-cpu/tests/transform_axis_functions.rs`：CPU 同一显示契约、局部圆角/描边 SDF、精确裁剪与奇异跳过。
- Create `rgui-graphics-gpu/tests/transform_axis_functions.rs`：GPU 同契约；仅真实 `RenderError::GpuUnavailable(reason)` 可显式 `SKIP`，其他初始化错误必须失败。
- Create `rgui-runtime/tests/transform_axis_functions.rs`：无窗口命中、焦点、冒泡、同步、重复确定性与奇异不可交互。

**文档与守卫：**
- Modify `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`：升级当前版本至 `1.21`，记录完整语法、映射、等价、拒绝矩阵、数值/几何/双后端、成熟库评估、夹具复查事实、真实证据与剩余非目标。
- Create `tools/rgui-workspace-checks/tests/transform_axis_functions_docs.rs`：锁定五份文档与 `1.21` 关键事实，并保留旧单轴切变、矩阵与列表文档守卫回归。

**审查与一致性产物：**
- Create `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-review.md`：ECC Rust 与安全审查范围、发现、修复、复跑和 `open_findings = 0`。
- Create `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-consistency.md`：逐项规格、测试、文档与证据一致性审计。

## Task 1：严格编译期轴函数解析与宏展开

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_axis_functions_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_axis_functions_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_axis_functions_case.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_axis_functions_arguments.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_axis_functions_numeric.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_axis_functions_syntax.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_axis_functions_list.rs`
- Create: 上述 fail 夹具各自的 `.stderr`
- Conditional modify: 仅当复查确认存在时，迁移旧 `rgui-lang/tests/ui/**` 中把四个轴函数断言为非法的夹具及其 `.stderr`

**Interfaces:**
- Consumes: `parse_transform_list`、`parse_transform`、`parse_translate_coordinate(&self, raw: &str, full_value: &str) -> syn::Result<f32>`、`parse_plain_decimal(&self, raw: &str, property: &str) -> syn::Result<f32>`、内部 `TransformSpec::Translate { x, y }`/`Scale { x, y }`、`MAX_TRANSFORM_FUNCTIONS = 8`。
- Produces: `parse_transform_axis_argument(&self, rest: &str, full_value: &str, axis: &str, parser: impl FnOnce(&str, &str) -> syn::Result<f32>) -> syn::Result<f32>`；四个精确前缀分支；仅生成既有 `TransformSpec::Translate`/`Scale`，无新公开接口。

- [x] **Step 1：加载 ECC Rust 技能，复查旧夹具并先写失败测试**

先加载 `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-patterns/SKILL.md` 与 `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-testing/SKILL.md`。在编辑任何 Rust 文件前，复查旧 UI 夹具：

```bash
rg -n "translateX|translateY|scaleX|scaleY" rgui-lang/tests/ui
```

把实际命中逐项写入审查记录：若仅命中合法新特性的待新增夹具或无命中，明确记录“无旧夹具迁移”；只有确认某个旧夹具把新合法函数断言为非法时，才把它迁移为真正非法的相邻样本并同步其 `.stderr`，不得修改无关 `style_transform_list_invalid_function`（其 `skewZ` 样本继续保留）。

创建 `rgui-lang/tests/style_transform_axis_functions_macro.rs`，至少包含以下真实测试结构；断言既有变体、精确字段、列表顺序、负零位模式和重复声明整体替换：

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
fn single_axis_functions_map_to_existing_translate_and_scale_variants() {
    let sheet = style! { "
        .tx { transform: translateX(12px); }
        .ty { transform: translateY(-4.5px); }
        .sx { transform: scaleX(2); }
        .sy { transform: scaleY(-0.5); }
        .spaced { transform: translateX( 8px ) scaleY( +1.25 ); }
        .zero_x { transform: translateX(-0.0px); }
        .zero_y { transform: translateY(-0px); }
        .zero_scale { transform: scaleX(-0.0) scaleY(-0); }
        .unit { transform: scaleX(1) scaleY(1); }
        .repeat { transform: translateX(1px); transform: scaleY(3); }
    " };

    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Translate { x: 12.0, y: 0.0 }));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Translate { x: 0.0, y: -4.5 }));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Scale { x: 2.0, y: 1.0 }));
    assert_eq!(sheet.rules()[3].style.transform, Some(Transform::Scale { x: 1.0, y: -0.5 }));
    assert_eq!(sheet.rules()[4].style.transform, Some(list(&[
        TransformFunction::Translate { x: 8.0, y: 0.0 },
        TransformFunction::Scale { x: 1.0, y: 1.25 },
    ])));
    for index in [5, 6, 7, 8] {
        assert!(sheet.rules()[index].style.transform.is_some());
    }
    assert_eq!(sheet.rules()[9].style.transform, Some(Transform::Scale { x: 1.0, y: 3.0 }));
    assert_eq!(classify_legacy_transform(Transform::Translate { x: 1.0, y: 0.0 }), 0);
    assert_eq!(classify_legacy_transform(Transform::Scale { x: 1.0, y: 2.0 }), 1);
    assert_eq!(classify_legacy_function(TransformFunction::Translate { x: 1.0, y: 0.0 }), 0);
    assert_eq!(classify_legacy_function(TransformFunction::Scale { x: 1.0, y: 2.0 }), 1);
    match sheet.rules()[5].style.transform {
        Some(Transform::Translate { x, y }) => {
            assert_positive_zero(x);
            assert_positive_zero(y);
        }
        other => panic!("expected explicit zero translate, got {other:?}"),
    }
}

#[test]
fn axis_functions_keep_order_capacity_and_alias_mapping_in_lists() {
    let sheet = style! { "
        .pair { transform: translateX(20px) scaleY(2); }
        .reverse { transform: scaleY(2) translateX(20px); }
        .eight { transform:
            translate(1px, 2px) scaleX(2) rotate(30deg) skewX(10deg)
            scaleY(-0.5) translateY(7px) matrix(1, 0, 0, 1, 4, 5) scaleX(0); }
    " };
    assert_eq!(sheet.rules()[0].style.transform, Some(list(&[
        TransformFunction::Translate { x: 20.0, y: 0.0 },
        TransformFunction::Scale { x: 1.0, y: 2.0 },
    ])));
    assert_eq!(sheet.rules()[1].style.transform, Some(list(&[
        TransformFunction::Scale { x: 1.0, y: 2.0 },
        TransformFunction::Translate { x: 20.0, y: 0.0 },
    ])));
    let eight = match sheet.rules()[2].style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected eight-item list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(eight.as_slice()[1], TransformFunction::Scale { x: 2.0, y: 1.0 });
    assert_eq!(eight.as_slice()[4], TransformFunction::Scale { x: 1.0, y: -0.5 });
    assert_eq!(eight.as_slice()[5], TransformFunction::Translate { x: 0.0, y: 7.0 });
    assert_eq!(eight.as_slice()[7], TransformFunction::Scale { x: 0.0, y: 1.0 });
}
```

创建 `rgui-lang/tests/ui/pass/style_transform_axis_functions_valid.rs`，覆盖四个合法单函数、带空白/符号/小数/负零参数、重复声明、四项混合与 8 项列表：

```rust
fn main() {
    let _ = rgui_lang::style! { "
        .tx { transform: translateX(12px); }
        .ty { transform: translateY(-0.0px); }
        .sx { transform: scaleX(+2.5); }
        .sy { transform: scaleY(-0); }
        .mixed { transform: translateX(10px) rotate(15deg) scaleY(2) skewX(5deg); }
        .eight { transform: translate(1px, 2px) translateX(3px) translateY(4px) scale(2, 3) scaleX(4) scaleY(5) rotate(30deg) matrix(1, 0, 0, 1, 0, 0); }
        .repeat { transform: scaleX(2); transform: translateY(6px); }
    " };
}
```

创建六个 fail 夹具，每个 `style!` 调用都是独立非法样本，至少覆盖如下矩阵：

```rust
// style_transform_axis_functions_case.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translatex(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: translatey(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: TRANSLATEX(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: TranslateX(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scalex(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: SCALEY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: ScaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX (10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY (2); }" };
}

// style_transform_axis_functions_arguments.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY( ); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px, 0px); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(0px, 10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2, 1); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(1, 2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px,); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2,); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(,,); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(,2); }" };
}

// style_transform_axis_functions_units.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(2em); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(1rem); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(3pt); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(50%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2em); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(-1.5deg); }" };
}

// style_transform_axis_functions_numeric.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(calc(10px)); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(calc(2)); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(10px + 2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(1 + 1); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(1e2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(2e1); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(NaNpx); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(infpx); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(infinity); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(1.2.3); }" };
}

// style_transform_axis_functions_syntax.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX((10px)); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY((2)); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px; }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2)); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(10px)px; }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2)extra; }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX; }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(); }" };
}

// style_transform_axis_functions_list.rs
fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px)scaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2)translateY(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px), scaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px)  ,  scaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px) scaleY(2) extra; }" };
    let _ = rgui_lang::style! { "
        .bad { transform: translate(1px, 0px) translateX(2px) translateY(3px) scale(2) scaleX(3) scaleY(4) rotate(5deg) matrix(1, 0, 0, 1, 0, 0) scaleX(1); }
    " };
}
```

Run: `cargo test -p rgui-lang --test style_transform_axis_functions_macro`

Expected: FAIL；当前宏白名单尚无四个轴函数，新增宏测试无法编译。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: FAIL；合法 pass 夹具因四个轴函数尚未被接受而失败。

- [x] **Step 2：最小实现白名单、精确分派、严格参数 helper 与诊断**

在 `rgui-macros/src/css.rs` 的 `parse_transform_list` 白名单加入四个名字，并把错误文案中的支持函数集合同步为 `translate/translateX/translateY/scale/scaleX/scaleY/rotate/skew/skewX/skewY/matrix`：

```rust
let supported_name = matches!(
    name,
    "translate"
        | "translateX"
        | "translateY"
        | "scale"
        | "scaleX"
        | "scaleY"
        | "rotate"
        | "skew"
        | "skewX"
        | "skewY"
        | "matrix"
);
```

在 `parse_transform` 中，在通用 `scale(` 与 `translate(` 分支之前加入四个精确前缀分支。它们复用既有坐标/十进制解析器，不新增数值规则：

```rust
if let Some(rest) = trimmed.strip_prefix("translateX(") {
    let x = self.parse_transform_axis_argument(rest, value, "translateX", |raw, full| {
        self.parse_translate_coordinate(raw, full)
    })?;
    return Ok(TransformSpec::Translate { x, y: 0.0 });
}
if let Some(rest) = trimmed.strip_prefix("translateY(") {
    let y = self.parse_transform_axis_argument(rest, value, "translateY", |raw, full| {
        self.parse_translate_coordinate(raw, full)
    })?;
    return Ok(TransformSpec::Translate { x: 0.0, y });
}
if let Some(rest) = trimmed.strip_prefix("scaleX(") {
    let x = self.parse_transform_axis_argument(rest, value, "scaleX", |raw, _| {
        self.parse_plain_decimal(raw, "transform scaleX")
    })?;
    return Ok(TransformSpec::Scale { x, y: 1.0 });
}
if let Some(rest) = trimmed.strip_prefix("scaleY(") {
    let y = self.parse_transform_axis_argument(rest, value, "scaleY", |raw, _| {
        self.parse_plain_decimal(raw, "transform scaleY")
    })?;
    return Ok(TransformSpec::Scale { x: 1.0, y });
}
```

新增内部 helper，严格要求右括号完整、无嵌套括号、无逗号、trim 后非空，再委托传入解析器：

```rust
fn parse_transform_axis_argument(
    &self,
    rest: &str,
    full_value: &str,
    axis: &str,
    parser: impl FnOnce(&str, &str) -> syn::Result<f32>,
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
            "非法 transform {axis} 参数数量 '{full_value}'，只接受恰好 1 个无逗号参数"
        )));
    }
    let trimmed_body = body.trim_matches(|character: char| character.is_ascii_whitespace());
    if trimmed_body.is_empty() {
        return Err(self.error(format!(
            "非法 transform {axis} 参数为空 '{full_value}'，必须提供恰好 1 个参数"
        )));
    }
    parser(trimmed_body, full_value)
}
```

保留 `parse_translate_coordinate` 与 `parse_plain_decimal` 作为唯一数值语法/有限性/负零入口。增加内部轴函数名诊断 helper，并在列表白名单拒绝与 `parse_transform` 兜底路径共享：当 ASCII 前缀在忽略大小写后匹配四个规范名，或规范名后出现空白再接 `(` 时，错误信息必须包含 `transform`、对应规范轴函数名及“严格区分大小写/函数名必须紧邻 `(`”原因；其他未知函数继续报告支持集合。不得把整个 transform 解析改成大小写不敏感。

Run: `cargo test -p rgui-lang --test style_transform_axis_functions_macro --test style_transform_scale_macro --test style_transform_list_macro --test style_transform_macro`

Expected: PASS；四轴映射、8 项列表、负零、重复声明与旧 `translate`/`scale`/列表测试全部通过。

- [x] **Step 3：生成并锁定真实编译失败诊断**

运行：

```bash
TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail
```

逐个检查六个新 fail 夹具及条件迁移夹具的真实 `.stderr`：诊断 span 必须落在 `style!` 调用；消息包含 `transform`、对应 `translateX`/`translateY`/`scaleX`/`scaleY` 或列表 ASCII 空白分隔语境，以及大小写、括号、参数、单位、表达式/数值或容量具体原因；不得出现降级样式或运行期解析回退。随后运行：

```bash
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-macros
```

Expected: PASS；所有 pass 夹具编译通过，全部 fail 夹具匹配精确 `.stderr`，过程宏 crate 测试通过。

## Task 2：API 等价、列表顺序、原点、祖先与节点元数据

**Files:**
- Create: `rgui-lang/tests/layout_transform_axis_functions_semantics.rs`
- Create: `rgui-lang/tests/layout_transform_axis_functions_metadata.rs`

**Interfaces:**
- Consumes: `style!` 展开后的 `Transform::Translate`/`Scale`、`TransformFunction::Translate`/`Scale`、`compute_layout(&ViewNode<()>, &StyleSheet, RenderTarget) -> LayoutTree`、`LayoutNode::{local_to_final, border_polygon, content_polygon, clip_polygon, border_box, content_box, clip_rect, clip_polygon, transform_list, visible, stacking_context}`、既有平移/缩放旧字段投影、`Affine2D::{translation, after, inverse}`。
- Produces: 锁定四轴与既有函数等价关系、单参数 `scale(a)` 不变、列表首/中/尾与 8 项容量、整表单一原点、祖先 `parent ∘ own`、旧字段投影、列表回退、显式零/单位身份与布局输入隔离回归。

- [x] **Step 1：写失败语义测试**

创建 `rgui-lang/tests/layout_transform_axis_functions_semantics.rs`。使用相同尺寸、位置、原点与背景属性分别布局 alias 与 canonical 节点，逐节点比较 `transform_list`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、AABB、`inverse().is_some()` 与完整 `LayoutTree` 的可比较字段。必须包含：

```rust
use rgui_graphics_core::{Affine2D, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .expect("missing node")
}

#[test]
fn axis_aliases_match_canonical_translate_and_scale_in_layout() {
    let alias_sheet = style! { "
        .root { width: 320px; height: 220px; }
        .tx { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translateX(12px); }
        .ty { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translateY(-4.5px); }
        .sx { position: absolute; left: 10px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scaleX(2); }
        .sy { position: absolute; left: 70px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scaleY(-0.5); }
    " };
    let canonical_sheet = style! { "
        .root { width: 320px; height: 220px; }
        .tx1 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translate(12px); }
        .tx2 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translate(12px, 0px); }
        .ty2 { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translate(0px, -4.5px); }
        .sx2 { position: absolute; left: 10px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scale(2, 1); }
        .sy2 { position: absolute; left: 70px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scale(1, -0.5); }
    " };
    let alias_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx" class="tx" /><Panel id="ty" class="ty" />
        <Panel id="sx" class="sx" /><Panel id="sy" class="sy" />
    </Row> };
    let canonical_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx1" class="tx1" /><Panel id="tx2" class="tx2" />
        <Panel id="ty2" class="ty2" /><Panel id="sx2" class="sx2" /><Panel id="sy2" class="sy2" />
    </Row> };
    let alias = compute_layout(&alias_view, &alias_sheet, RenderTarget::new(320, 220));
    let canonical = compute_layout(&canonical_view, &canonical_sheet, RenderTarget::new(320, 220));
    for (alias_id, canonical_id) in [("tx", "tx1"), ("tx", "tx2"), ("ty", "ty2"), ("sx", "sx2"), ("sy", "sy2")] {
        let left = node_by_id(&alias, alias_id);
        let right = node_by_id(&canonical, canonical_id);
        assert_eq!(left.transform_list, right.transform_list, "{alias_id} vs {canonical_id}");
        assert_eq!(left.local_to_final, right.local_to_final, "{alias_id} vs {canonical_id}");
        assert_eq!(left.border_polygon, right.border_polygon);
        assert_eq!(left.content_polygon, right.content_polygon);
        assert_eq!(left.clip_polygon, right.clip_polygon);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.clip_rect, right.clip_rect);
    }
}
```

同一文件继续覆盖：

- `translateY(b) != translate(b)`（取非零 `b`）、`scaleY(b) != scale(b)`（取 `b != 1`）、单参数 `scale(a) == scale(a, a)`。
- 四个轴函数各自处于 2/3/8 项列表首、中、尾，与 `translate`/`scale`/`rotate`/`skew`/`skewX`/`skewY`/`matrix` 混合；顺序敏感组合 `translateX(20px) scaleY(2)` 与 `scaleY(2) translateX(20px)` 严格按各自 `F1 ∘ ... ∘ Fn` 结果不同。
- 单个 `Translate` 直接平移等价路径与完整列表/单个 `Scale` 仅一次 `T(origin) ∘ M ∘ T(-origin)`；使用默认原点、显式非零原点和仅 `transform-origin` 对照。
- 平移/缩放/旋转/切变/矩阵祖先下的后代节点，分别比较 `local_to_final == parent.local_to_final.after(own)`、精确多边形与逆仿射；覆盖两个轴函数同时出现在父子节点的组合。

Run: `cargo test -p rgui-lang --test layout_transform_axis_functions_semantics`

Expected: 新增测试在实现前编译失败（首次红灯已在 Task 1 Step 1 锁定）；实现后 PASS，全部字段精确相等。

- [x] **Step 2：写并运行元数据、显式身份与布局隔离测试**

创建 `rgui-lang/tests/layout_transform_axis_functions_metadata.rs`，覆盖：

- 单个 `translateX(a)`/`translateY(b)`/`scaleX(a)`/`scaleY(b)` 的 `transform_list == Some(单元素列表)`，并核对该单元素依次映射到既有 `TransformFunction::Translate { x, y }`/`Scale { x, y }`，以及 `LayoutNode` 既有平移/缩放旧字段按对应轴精确投影。
- 多函数列表保留原始顺序与长度，旧字段回退到项目既定缺省值；不把多函数列表压缩为单轴投影。
- `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 全部保持 `Some`、`transform_list.is_some()`、既有有效 transform 身份、层叠上下文与包含块候选；仅 `transform-origin` 不建立有效 transform。
- 重复声明整体替换为最后一条列表或单函数，不存在旧声明片段残留；空/非法不会生成降级样式（由 fail 夹具锁定）。
- 同一结构下分别添加、移除、重排四个轴函数并改变参数与原点，比较正常流、尺寸、子节点顺序、flex 分配、滚动范围与偏移、粘性输入、相对定位、绝对/固定定位、包含块尺寸与 `source_path` 逐项不变，仅最终仿射/多边形/裁剪/显示/命中变化。
- 连续两次 `compute_layout` 得到的 `transform_list`、仿射、旧字段与几何逐项一致。

Run: `cargo test -p rgui-lang --test layout_transform_axis_functions_metadata`

Expected: PASS；元数据、显式零身份与布局输入隔离全部锁定，旧 `translate`/`scale`/列表元数据测试无回归。

## Task 3：数值、奇异、精确几何、双后端与 runtime 回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_axis_functions_numeric.rs`
- Create: `rgui-lang/tests/layout_transform_axis_functions_geometry.rs`
- Create: `rgui-lang/tests/layout_transform_axis_functions_singular.rs`
- Create: `rgui-graphics-cpu/tests/transform_axis_functions.rs`
- Create: `rgui-graphics-gpu/tests/transform_axis_functions.rs`
- Create: `rgui-runtime/tests/transform_axis_functions.rs`

**Interfaces:**
- Consumes: 既有 `Transform`/`TransformFunction` 归一、`Affine2D`、`LayoutTree::{hit_test, display_list}`、`ConvexPolygon`、`ClipShape`、`DrawCommand::{FillRect, ...}`、`Color`、`Frame`、CPU/GPU `Renderer` 与 runtime `TestEvent`/`press`/`release`/`invalid_points`。
- Produces: 数值归一、精确几何/裁剪/命中、奇异安全与 CPU/GPU/runtime 同一显示真值的端到端回归；不改公共实现或后端协议。

- [x] **Step 1：写数值、精确几何与奇异测试**

创建 `rgui-lang/tests/layout_transform_axis_functions_numeric.rs`，至少锁定：

```rust
use rgui_graphics_core::Affine2D;
use rgui_lang::{TransformFunction, TransformList};

#[test]
fn translate_and_scale_axis_normalization_are_shared() {
    let normalized = TransformList::new(&[
        TransformFunction::Translate { x: f32::INFINITY, y: f32::NAN },
        TransformFunction::Translate { x: -0.0, y: -0.0 },
        TransformFunction::Translate { x: f32::MAX, y: f32::MIN },
        TransformFunction::Scale { x: f32::INFINITY, y: f32::NAN },
        TransformFunction::Scale { x: -0.0, y: -0.0 },
        TransformFunction::Scale { x: f32::MAX, y: f32::MIN },
    ])
    .expect("normalized list remains valid");
    assert_eq!(normalized.as_slice()[0], TransformFunction::Translate { x: 0.0, y: 0.0 });
    assert_eq!(normalized.as_slice()[3], TransformFunction::Scale { x: 1.0, y: 1.0 });
    assert_eq!(normalized.as_slice()[2], TransformFunction::Translate { x: f32::MAX / 4.0, y: -f32::MAX / 4.0 });
    assert_eq!(normalized.as_slice()[5], TransformFunction::Scale { x: 1_000_000.0, y: -1_000_000.0 });
    match normalized.as_slice()[1] {
        TransformFunction::Translate { x, y } => {
            assert_eq!(x.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unexpected {other:?}"),
    }
    match normalized.as_slice()[4] {
        TransformFunction::Scale { x, y } => {
            assert_eq!(x.to_bits(), 1.0_f32.to_bits());
            assert_eq!(y.to_bits(), 1.0_f32.to_bits());
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(Affine2D::translation(12.0, 0.0).tx, 12.0);
    assert_eq!(Affine2D { a: 2.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 }.inverse().expect("invertible").a, 0.5);
}
```

继续覆盖：

- 宏输出保留显式 `translateX(0px)`/`translateY(0px)`/`scaleX(0)`/`scaleY(0)`/`scaleX(1)`/`scaleY(1)`，不做代数折叠；程序化直接构造 `Transform::{Translate, Scale}` 与列表走同一归一，负零归 `+0.0` 且位模式为 `0.0_f32.to_bits()`。
- 单个与列表轴函数映射到布局后 `local_to_final` 精确符合 `F1 ∘ ... ∘ Fn`；`translateX`/`translateY` 的线性系数保持 `a = 1.0, b = 0.0, c = 0.0, d = 1.0`，`scaleX`/`scaleY` 精确设置对应线性轴并保持另一轴为 `1.0`。
- 极端有限参数被限制到既有上限，组合和逆映射结果公开值均有限；重复布局与逆变换结果逐项一致，无 panic。

创建 `rgui-lang/tests/layout_transform_axis_functions_geometry.rs`，覆盖：

- 对四个轴函数单函数、混合列表及轴函数祖先，断言 `border_polygon == ConvexPolygon::from_rect(local_border_box).transformed(local_to_final)`、`content_polygon` 与 `clip_polygon` 为精确凸变换/凸交，`border_box`/`content_box`/`clip_rect` 仅保守 AABB。
- 对变形 AABB 的四个非多边形角，断言 tree 命中不误报；对精确多边形内点、逆仿射后本地边框盒边界点与外侧一点分别断言命中结果；对 `overflow-clip-margin` 在本地扩展后再随完整仿射映射，断言裁剪边界内外点。
- 核对祖先裁剪与后代轴函数组合仍先精确裁剪、再逆仿射、再本地边框盒判断。

创建 `rgui-lang/tests/layout_transform_axis_functions_singular.rs`，覆盖：

- `scaleX(0)`、`scaleY(0)`、`scaleX(0) rotate(30deg)`、`translateX(10px) scaleY(0)`、`scaleX(2) matrix(0, 0, 0, 0, 0, 0)`、非奇异轴函数置于奇异祖先下、近奇异与映射溢出组合。
- 每个退化节点所有公开几何和仿射字段有限且确定；`local_to_final.inverse() == None`、`visible == false`；显示命令中不存在该节点任何命令；其中心映射点、局部边界点及任意可见区域外的命中均不会返回该节点，重叠时返回下方可见节点或空；连续布局与连续命中两次一致且无 panic。零视口场景同样有限确定。
- 显示命令按结构化变体断言可见普通节点的 `DrawCommand::FillRect` 颜色、本地 `rect` 与最终 `affine`，不得用 Debug 字符串匹配节点标识；退化节点命令数为零。

Run: `cargo test -p rgui-lang --test layout_transform_axis_functions_numeric --test layout_transform_axis_functions_geometry --test layout_transform_axis_functions_singular`

Expected: 新增断言编译后先验证公共管线；若出现与规格不符的真实失败，保留断言并在 `rgui-macros/src/css.rs` 的最小范围内修复（不得改几何契约）。最终 PASS。

- [x] **Step 2：写 CPU/GPU/runtime 同一真值契约测试**

创建 `rgui-graphics-cpu/tests/transform_axis_functions.rs`、`rgui-graphics-gpu/tests/transform_axis_functions.rs` 与 `rgui-runtime/tests/transform_axis_functions.rs`。CPU/GPU 使用同一局部矩形显示命令与最终仿射（包含 `translateX`、`translateY`、`scaleX`、`scaleY` 单函数、混合列表、轴函数祖先裁剪、局部圆角/描边和退化命令），断言命令保留本地 `rect`/圆角/描边宽度、`affine` 等于最终矩阵；映射中心像素可见、精确裁剪外与 AABB 非多边形角透明；`scaleX(0)`/`scaleY(0)` 与奇异组合不产生像素。GPU helper 必须保持真实语义：

```rust
fn render_gpu_or_skip(
    list: &rgui_graphics_core::DisplayList,
    scene: &str,
) -> Option<rgui_graphics_core::Frame> {
    let mut renderer = match rgui_graphics_gpu::GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(rgui_graphics_core::RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU axis functions {scene}: explicit GpuUnavailable: {reason}");
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    Some(renderer.render(list).expect("GPU render"))
}
```

CPU/GPU 对比仅在双端真实产出帧时按既有容差比较；不得把初始化失败、panic 或空帧当作通过。保留既有 `transform_list`/`transform_skew` GPU uniform/storage 布局回归测试。

runtime 测试引用 `mod support;`，复用 `TestEvent`、`press`、`release`、`invalid_points` 与 `VIEWPORT`。用带 `transform-origin` 的 `translateX`/`translateY`/`scaleX`/`scaleY` 按钮验证精确裁剪命中、焦点、释放冒泡与同步后状态；用 `scaleX(0)`/`scaleY(0)`、奇异祖先和极端组合验证节点不可命中、不获焦、不派发事件；连续同步与无效坐标输入不更新布局或仿射，结果确定。

Run: `cargo test -p rgui-graphics-cpu --test transform_axis_functions`

Run: `cargo test -p rgui-graphics-gpu --test transform_axis_functions`

Run: `cargo test -p rgui-runtime --test transform_axis_functions`

Expected: CPU/runtime PASS；GPU 在真实可用时 PASS，仅在明确返回 `RenderError::GpuUnavailable(reason)` 时输出带非空原因的 `SKIP`，其他初始化错误必须 panic/修复。

- [x] **Step 3：运行 1.20 及既有管线回归**

Run: `cargo test -p rgui-lang --test layout_transform_translate --test layout_transform_scale --test layout_transform_skew_axis_semantics --test layout_transform_skew_axis_metadata --test layout_transform_skew_hit --test layout_transform_list_singular --test layout_transform_list_numeric --test layout_transform_list_metadata`

Run: `cargo test -p rgui-graphics-cpu --test transform_list --test transform_skew_axis`

Run: `cargo test -p rgui-graphics-gpu --test transform_list --test transform_skew_axis`

Run: `cargo test -p rgui-runtime --test transform_skew --test transform_skew_axis`

Run: `cargo run -p rgui-vertical-slice -- --backend both`

Expected: 除 GPU 测试真实 `GpuUnavailable` 外全部 PASS；旧 `translate`/`scale`/单轴切变/`matrix`/列表/`Clip`/GPU uniform/storage 与像素基线无回归。

## Task 4：文档升级至 1.21、成熟库评估与文档守卫

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Create: `tools/rgui-workspace-checks/tests/transform_axis_functions_docs.rs`

**Interfaces:**
- Consumes: 五份现有文档的 `1.20` 状态与 `tools/rgui-workspace-checks/tests/transform_skew_axis_docs.rs` 等 include_str 守卫模式。
- Produces: `1.21` 当前版本文档、四候选成熟库评估、真实夹具复查记录、五文档守卫与旧守卫回归；真实验证结果仅在 Task 5 命令实际完成后写入 `docs/verification.md` 第 34 节。

- [x] **Step 1：写失败文档守卫**

创建 `tools/rgui-workspace-checks/tests/transform_axis_functions_docs.rs`，使用 `include_str!("../../../docs/...")` 读取五份文档，并至少锁定：

```rust
const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_21_documents_axis_syntax_mapping_and_equivalence() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.21"));
        assert!(document.contains("translateX"));
        assert!(document.contains("translateY"));
        assert!(document.contains("scaleX"));
        assert!(document.contains("scaleY"));
        assert!(document.contains("Transform::Translate"));
        assert!(document.contains("Transform::Scale"));
        assert!(document.contains("TransformFunction::Translate"));
        assert!(document.contains("TransformFunction::Scale"));
    }
    assert!(LANGUAGE.contains("translateX(a) == translate(a) == translate(a, 0)"));
    assert!(LANGUAGE.contains("translateY(b) == translate(0, b)"));
    assert!(LANGUAGE.contains("scaleX(a) == scale(a, 1)"));
    assert!(LANGUAGE.contains("scaleY(b) == scale(1, b)"));
    assert!(LANGUAGE.contains("单参数 scale(a)"));
    assert!(LANGUAGE.contains("显式 translateX(0px)"));
    assert!(GEOMETRY.contains("F1 ∘ ... ∘ Fn"));
    assert!(GEOMETRY.contains("T(origin) ∘ M ∘ T(-origin)"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(GEOMETRY.contains("f32::MAX / 4.0"));
    assert!(GEOMETRY.contains("±1_000_000.0"));
    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(ARCHITECTURE.contains("无 GPU 专用 translateX/translateY/scaleX/scaleY 分支"));
    assert!(BLUEPRINT.contains("| 1.21 | 2027-01-01 |"));
    assert!(VERIFICATION.contains("## 34. 2027-01-01"));
    assert!(VERIFICATION.contains("1.21"));
}

#[test]
fn version_1_21_documents_library_evaluation_fixture_stance_and_non_goals() {
    for document in [LANGUAGE, GEOMETRY] {
        assert!(document.contains("成熟库评估与自研边界"));
        for candidate in ["cssparser", "lightningcss", "euclid", "kurbo"] {
            assert!(document.contains(candidate), "missing {candidate}");
        }
        assert!(document.contains("不引入"));
    }
    assert!(LANGUAGE.contains("夹具复查"));
    assert!(LANGUAGE.contains("第 9 项"));
    assert!(LANGUAGE.contains("matrix3d"));
    assert!(LANGUAGE.contains("calc()"));
    assert!(LANGUAGE.contains("clip-path"));
    assert!(LANGUAGE.contains("无 unsafe"));
    assert!(!LANGUAGE.contains("不支持 translateX/translateY/scaleX/scaleY"));
    assert!(!GEOMETRY.contains("translateX/translateY/scaleX/scaleY 未实现"));
}
```

在运行前先用 `rg -n` 核对文档中实际存在的旧限制短语，把 guard 的 absent 断言改为已确认的当前状态短语；不得把历史版本章节误判为当前限制，也不得删除真实历史记录。

Run: `cargo test -p rgui-workspace-checks --test transform_axis_functions_docs`

Expected: FAIL；五份文档尚未升级到 `1.21`。

- [x] **Step 2：升级语言、几何、架构、蓝图文档并补齐验证骨架**

保持历史版本记录事实不变，更新当前能力状态：

- `docs/language-subset.md`：写明四个严格语法的名称、紧邻 `(`、大小写敏感、恰好一个无逗号参数、平移可选 `px` 规则与缩放无单位十进制规则；列出四条精确映射；写明全部等价关系、单参数 `scale(a)` 不变、1 至 8 项列表、重复声明替换、显式零/单位值保持 `Some`；列出完整拒绝矩阵与剩余非目标；记录真实夹具复查结论（无确认旧夹具时不写迁移）；包含四候选库评估表与全部“不引入”的结论。
- `docs/layout-geometry.md`：记录四条映射、`F1 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own`、旧字段投影与多函数列表回退；写明平移非有限归 `0.0`/有限钳制 `f32::MAX / 4.0`/负零归正零，缩放非有限归 `1.0`/有限钳制 `±1_000_000.0`/负零归正零；记录 `scaleX(0)`/`scaleY(0)`、近奇异、溢出与退化降级，精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、裁剪边距、逆仿射命中、局部 SDF、CPU/GPU 同契约；附成熟库评估与剩余非目标。
- `docs/architecture.md`：写明宏只在编译期展开为既有 `Translate`/`Scale` 值，无新公开变体/字段/依赖/运行期 CSS 解析器、无 GPU 专用 `translateX/translateY/scaleX/scaleY` 分支或 uniform/storage 字段，所有后端消费同一显示契约。
- `docs/framework-blueprint.md`：新增 `| 1.21 | 2027-01-01 |` 行，记录四轴函数语法、映射/等价、列表/原点/祖先、显式零身份、数值/奇异、精确几何/双后端、夹具复查结论与后续非目标。
- `docs/verification.md`：追加 `## 34. 2027-01-01：受限静态二维 translateX/translateY/scaleX/scaleY 单轴函数（1.21）` 章节骨架，先只记录 Task 1–4 实际已执行的命令、结果、夹具复查事实和已确认范围；不预填 Task 5 尚未执行的结果。Task 5 完成全部命令后把真实退出码、测试摘要、GPU 状态、target 大小与双后端证据补入同一节。

成熟库评估表在语言与几何文档中均含四行，结论全部为“不引入”：`cssparser`（MPL-2.0，Servo 生态活跃、CSS token 解析使用广；运行期 token 解析与本项目编译期展开及无运行期 CSS 解析器红线冲突）、`lightningcss`（MPL-2.0，维护活跃、完整 CSS 解析/转换使用广；范围与构建依赖面远超受限单函数并无法替代过程宏强类型展开）、`euclid`（MPL-2.0，Servo 生态活跃、二维几何使用广；不是函数解析器，通用变换类型不能替代现有 `Affine2D` 有限钳制、奇异与精确凸几何契约）、`kurbo`（Apache-2.0 OR MIT，Linebender 生态活跃、曲线/路径库使用广；本轮只增语法并完全复用既有仿射，引入扩大依赖而能力不增）。自研原因说明：项目已有固定白名单过程宏、坐标/十进制解析与 `Affine2D`/凸裁剪，本轮只在编译期增加四个单参数分派并复用既有字段，自研范围最小、无 `unsafe`、无新依赖且满足许可证审计。

Run: `cargo test -p rgui-workspace-checks --test transform_axis_functions_docs --test transform_skew_axis_docs --test transform_skew_docs --test transform_matrix_docs --test transform_list_docs`

Expected: PASS；`1.21` 新守卫与历史 `1.17`/`1.19`/`1.20`/列表文档守卫全部通过。

## Task 5：ECC 审查、全量验证、证据与交付审批停点

**Files:**
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-review.md`
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-consistency.md`
- Modify: `openspec/changes/layout-transform-axis-functions-foundation/tasks.md`
- Modify: `docs/superpowers/plans/2027-01-01-layout-transform-axis-functions-foundation.md`（仅全部真实完成后更新复选框与状态）
- Modify: `docs/verification.md`（仅补入真实命令与结果）

**Interfaces:**
- Consumes: Task 1–4 的代码、测试、夹具、文档与真实命令输出；Delivery Conductor `.codex/delivery-state.json` 与门禁脚本。
- Produces: ECC Rust/security 审查零未决发现、真实命令证据、OpenSpec 与计划任务状态、一致性审计报告，以及 `delivery_approved` 人工审批请求；不执行归档。

- [x] **Step 1：执行 ECC Rust 与安全审查**

加载 `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/security-review/SKILL.md`、同目录 `rust-patterns/SKILL.md` 与 `rust-testing/SKILL.md`，审查 `rgui-macros/src/css.rs`、全部新增测试/夹具与五份文档。重点核对：四轴精确分支在通用 `scale`/`translate` 之前、函数名紧邻 `(`、严格大小写、单参数无逗号、复用坐标/十进制解析、诊断包含 transform 与轴函数/列表语境、无降级值、数值有限性/负零、无新公开变体/字段/依赖/`unsafe`/运行期解析器/GPU 专用分支/uniform-storage 改动。每个发现先补失败测试或夹具再修复并复跑。创建 `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-review.md`，记录范围、实际发现（可为无发现）、修复与复跑证据，最终明确 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。

- [x] **Step 2：运行完整质量门禁并记录真实结果**

依次执行并逐条记录命令、退出码与实际摘要：

```bash
openspec validate layout-transform-axis-functions-foundation --strict --no-interactive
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

记录规则：

- 格式、Clippy、workspace 测试、文档守卫、垂直切面、metadata 与 diff 必须以真实退出码为准；只有实际退出码为 `0` 才写通过。
- `openspec validate --specs --strict --json --no-interactive` 存在已确认的历史基线：初始为 `26/27`，仅无关旧规格 `layout-flex-wrap` 有警告。记录真实结果并明确该历史警告，不得修复无关规格，也不得把 `26/27` 写成全部规格无警告通过；若出现任何新的规格错误，先修复本变更后再复跑。
- `scripts/check-target-size.sh` 必须证明 `target/` 不超过 5,000,000,000 bytes；若超限执行 `cargo clean` 后重跑受影响构建/检查，未通过不得标记验证完成。
- GPU 测试仅在真实返回 `RenderError::GpuUnavailable(reason)` 时记录 `SKIP` 及原因；任何其他初始化错误必须失败并修复，绝不伪造 GPU 通过。
- 将真实命令、退出码、测试数量/摘要、GPU 状态、双后端证据与 target 大小写入 `docs/verification.md` 第 34 节，随后重跑 `cargo test -p rgui-workspace-checks`。

使用 Delivery Conductor 逐条记录真实命令结果，格式如下（仅以实际结果替换 result/exit_code）：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind command --json --data '{"command":"cargo test --workspace --all-features","result":"passed","exit_code":0}'
```

对 `openspec validate ...`、`cargo fmt ...`、`cargo clippy ...`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata ...`、`git diff --check`、`scripts/check-target-size.sh` 每条命令都分别记录真实 command/result/exit_code；失败后修复再通过时，在 `docs/verification.md` 保留真实失败—修复—复跑事实。

- [x] **Step 3：完成一致性审计并更新任务状态**

确认审查发现全部关闭后，创建 `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-consistency.md`，逐条对照 delta spec 的四个 Requirement 与全部 Scenario，核对：四函数严格语法与拒绝矩阵、精确映射与开放变体不变、等价关系与单参数 `scale(a)` 不变、列表容量/顺序、单次原点与祖先传播、元数据/旧字段投影/显式零身份、布局隔离、归一/负零/钳制、奇异/近奇异/溢出、精确几何/裁剪/AABB/逆命中/局部 SDF、CPU/GPU/runtime、真实夹具复查结论、四候选库评估、五文档/旧守卫、真实命令证据和非目标。写出 `open_findings = 0`、`findings_resolved = true`、`tasks_updated = true` 与实际证据路径；若发现缺口，先新增失败测试修复，再重跑受影响测试、完整命令与目标体积检查。

仅将真实完成的 `openspec/changes/layout-transform-axis-functions-foundation/tasks.md` 条目与本计划步骤更新为已完成复选标记，并更新计划顶部执行状态为“实现、审查、验证与一致性复核已完成；等待 `delivery_approved`”。不得在证据齐备前勾选。

记录审查与一致性证据并推进阶段：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --json --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":false,"open_findings":0,"report":"docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --json --data '{"report":"docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-consistency.md","findings_resolved":true,"open_findings":0,"tasks_updated":true,"checks":[{"path":"docs/language-subset.md","pattern":"不支持 translateX/translateY/scaleX/scaleY","expect":"absent","description":"当前语言文档不得再把四轴函数列为非法"},{"path":"docs/layout-geometry.md","pattern":"translateX/translateY/scaleX/scaleY 未实现","expect":"absent","description":"当前几何文档不得再把四轴函数列为未实现"}]}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
```

若一致性 checks 的实际禁止短语与 Step 1 核对到的文档表述不同，使用已确认的真实当前状态短语，且不得伪造通过。

- [x] **Step 4：验证证据与宿主信任，请求 `delivery_approved` 后停止**

运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

确认 `verify_evidence.py` 通过、hooks 受信、阶段为 `CONSISTENCY_VERIFIED`、下一门禁为 `delivery_approved`。随后用三段式汇报展示实际变更文件、真实命令与结果（含历史 `layout-flex-wrap` 警告与 GPU 真实状态）、审查/一致性结论、已知风险、target 大小、最终阶段与门禁，并完整展示 `approve.py --gate delivery_approved --request` 返回的审批摘要和脚本输出的精确批准令牌行后立即停止。未收到该精确批准前，不执行规格同步、归档、提交、推送、发布或部署，也不声称最终交付完成。

## Self-Review

- **规格覆盖：** Task 1 覆盖四函数精确语法、白名单、分派、严格单参数 helper、完整拒绝矩阵、旧夹具复查与真实 `.stderr`；Task 2 覆盖四条映射、全部等价关系、单参数 `scale(a)` 不变、列表容量/顺序、单次原点、祖先传播、元数据/显式身份与布局隔离；Task 3 覆盖归一/负零/极端值、`scaleX(0)`/`scaleY(0)`/近奇异/溢出、精确凸几何/裁剪/AABB/逆命中/局部 SDF、CPU/GPU/runtime 与旧基线；Task 4 覆盖五文档、第 34 节、四候选库“不引入”、夹具事实与旧守卫；Task 5 覆盖 ECC Rust/安全审查、完整真实门禁、一致性审计和交付审批停点。
- **接口一致：** 全计划只使用既有 `TransformSpec::Translate`/`Scale`、`Transform::Translate`/`Scale`、`TransformFunction::Translate`/`Scale`、`parse_translate_coordinate`、`parse_plain_decimal`、`Affine2D`、`F1 ∘ ... ∘ Fn`、`T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own`、`f32::MAX / 4.0`、`±1_000_000.0` 与 `MAX_TRANSFORM_FUNCTIONS = 8`；不新增公开类型、字段、依赖或后端接口。
- **TDD 先红后绿：** Task 1 先写宏测试/合法 pass 与完整 fail 矩阵并确认红，再最小实现并以 `TRYBUILD=overwrite` 锁定真实 `.stderr`；Task 2–4 先写失败语义/元数据/数值/几何/双后端/文档守卫再验证或修复；每个审查发现也先补失败测试。
- **无占位符：** 本计划列出精确文件、接口、分支映射、helper 签名、合法/非法输入、测试类别、真实命令、退出码规则、证据路径与审批停点，不含未决项或模糊步骤。
- **门禁纪律：** 计划阶段复选框全部保持未勾选；`plan_approved` 前不修改实现路径；不修改已批准规格；不复写历史警告；不虚构夹具迁移、GPU 结果或验证证据；不执行归档、提交、推送、发布或部署。
