# Layout Transform Translate Percentage Foundation Implementation Plan

> **执行状态：实现、审查、验证与一致性复核已完成；等待 `delivery_approved`。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付版本 `1.22` 的受限编译期百分比平移能力：`translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)` 接受有限 `px`/无单位像素和紧邻 `%` 的百分比，并允许按轴混合；坐标复用公开 `Length::{Px, Percent}`，百分比仅在元素最终本地 `border_box` 已知后按对应轴解析，同时保持列表顺序、单一原点、祖先传播、元数据、显式零、精确几何、命中与 CPU/GPU/runtime 契约。

**Architecture:** 只在既有编译期宏、公开变换模型与布局视觉几何三个阶段扩展。`rgui-macros/src/css.rs` 把 `TransformSpec::Translate` 坐标改为 `LengthSpec`，由 `parse_translate_coordinate` 严格解析可选 `px` 与紧邻 `%`，未指定轴生成 `Length::Px(0.0)`。`rgui-lang/src/style.rs` 将 `Transform::Translate` 与 `TransformFunction::Translate` 字段迁移为 `Length`，在 `TransformList::new` 中作 signed 归一且保留单位身份。`rgui-lang/src/layout.rs` 在 `apply_visual_geometry` 已取得最终本地 `border_box` 后，用纯函数以 `f64` 解析同轴百分比并构造最终 `Affine2D`，不新增运行期 CSS/几何解析器、依赖、GPU 字段或后端分支。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`；`trybuild` pass/fail 夹具、集成测试、CPU/GPU 离屏渲染、文档守卫与 Delivery Conductor 门禁。

**Spec:** `openspec/changes/layout-transform-translate-percentage-foundation/proposal.md`、`design.md`、`tasks.md` 及 `specs/layout-transform-translate-percentage-foundation/spec.md`、`specs/compile-time-language/spec.md`、`specs/layout-transform-translate/spec.md`、`specs/layout-transform-axis-functions-foundation/spec.md`、`specs/layout-transform-list-foundation/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在 `plan_approved` 门禁通过前，只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、测试、文档或其他实现路径。本计划所有复选框保持 `- [ ]`。
- 不修改已批准的 `proposal.md`、`design.md`、`tasks.md` 与 `specs/**/spec.md`；实现若发现规格冲突，停止并报告，不得用代码静默覆盖。
- 首次编辑 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载 `security-review` 并执行 ECC Rust 与安全审查。每个审查发现先补失败测试或夹具，再修复并复跑。
- 公开模型固定复用既有 `Length`：`Transform::Translate { x: Length, y: Length }` 与 `TransformFunction::Translate { x: Length, y: Length }`。不新增 `TranslatePercent`、专用坐标类型、公开枚举变体或依赖。
- `scale` 保持 `f32`；`scale`/`scaleX`/`scaleY`、`rotate`、`skew`/`skewX`/`skewY` 与 `matrix` 继续拒绝百分比。`scale(a)` 单参数继续表示 `(a, a)`；`translate(a)` 单参数表示 `(a, 0)`。
- 函数名严格区分 ASCII 大小写且紧邻 `(`；参数数量、逗号、ASCII 空白分隔列表、1 至 8 项容量与重复声明整体替换规则不变。拒绝 `calc()`、其他单位、表达式、科学计数法指数、非有限字面量、空/额外/尾随/双逗号参数、畸形/嵌套括号、错误大小写、函数名与 `(` 间空白、数字与单位间空白、无空白相邻函数、逗号分隔函数与第 9 项。
- 平移载荷 signed 归一固定为：非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`、保留 `Px`/`Percent` 身份。不得对平移复用非负布局长度归一，不得在 `TransformList::new` 中把百分比折算为像素或折叠显式零项。
- 百分比只按元素自身最终本地 `border_box` 解析：x 用宽度、y 用高度，包含自身 border 与 padding。基准不是 `content_box`、祖先尺寸、包含块、滚动偏移、原点或前一项变换后的尺寸。解析公式固定为 `f64::from(base) * f64::from(percent) / 100.0`，随后按 `±(f32::MAX / 4.0)` 钳制、非有限归零、负零归正零；`Px` 直接使用 signed 归一值。
- 列表严格保持 `F1 ∘ F2 ∘ ... ∘ Fn`，每个平移项在原始位置使用同一最终本地 `border_box` 解析，不重排、不折叠、不去重。单个 `Transform::Translate` 保留直接平移等价路径；单个 `Scale` 与完整列表使用一次 `T(origin) ∘ M ∘ T(-origin)`；后代保持 `local_to_final = parent ∘ own`。
- `LayoutNode.transform_list` 保留带 `Length` 身份、顺序与显式零项的规范化列表。`LayoutNode.translate: Point` 仅对单个 `Transform::Translate` 投影解析后的像素；单元素 `Transform::List`、多函数列表及其他函数回退既有默认旧字段投影。显式零 `translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)` 与混合零项仍保持 `Some` 与有效 transform 身份。
- 不改变正常流、flex、尺寸、定位、滚动范围/偏移、粘性、包含块、`source_path`、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部 SDF、显示列表与 CPU/GPU 的同一 `Affine2D` 契约；不新增 GPU uniform/storage 字段、后端分支或 shader 布局。
- 必须迁移已确认的两个旧 UI 夹具：`rgui-lang/tests/ui/fail/style_transform_percent.rs` 中 `translate(10%, 20%)` 在 `1.22` 起合法，转为 compile-pass 并移除对应失败 `.stderr`；`rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs` 仅移除首行 `translateX(10%)` 并同步 `.stderr`，保留其中 `translateY(2em)`、`translateX(1rem)`、`translateY(3pt)`、`scaleX(2px)`、`scaleY(50%)`、`scaleX(2em)` 与 `scaleY(-1.5deg)` 继续失败。`style_transform_scale_percent.rs`、`style_transform_rotate_percent.rs`、`style_transform_skew_percent.rs` 与 `style_transform_matrix_percent.rs` 必须继续失败，不得迁移为合法。
- 不新增依赖、`unsafe`、运行期 CSS/几何解析器、JIT、tracing GC、三维/透视、`matrix3d`、`clip-path`、动画、grid、文本测量或增量布局；新增能力须通过现有 `rgui-workspace-checks` 依赖与许可证检查。
- 在 `delivery_approved` 前不得归档、提交、推送、发布或部署；不得伪造 GPU 通过、夹具迁移或命令结果。GPU/CUDA 不可用时保持显式 `RenderError::GpuUnavailable(reason)` 语义并如实记录。

## File Map

### Production files

- Modify: `rgui-macros/src/css.rs` — `TransformSpec::Translate` 改用 `LengthSpec`；`parse_translate_coordinate` 返回 `LengthSpec` 并严格支持 `px`/`%`；未指定轴生成 `LengthSpec::Px(0.0)`；单函数与列表项通过既有 `expand_length` 生成 `Length`。
- Modify: `rgui-lang/src/style.rs` — `Transform::Translate`/`TransformFunction::Translate` 字段迁移为 `Length`；`EMPTY_TRANSFORM_FUNCTION` 改为 `Length::Px(0.0)`；`normalize_transform_function` 使用保留 `Px`/`Percent` 身份的 signed 载荷归一；`TransformList::new` 不折算百分比、不折叠显式零项。
- Modify: `rgui-lang/src/layout.rs` — 新增纯函数解析单个 `Length` 平移分量、带最终本地宽高的列表仿射路径，以及带最终本地宽高的旧字段投影；在 `apply_visual_geometry` 传入 `local_border_box.width`/`height`，保持单 `Translate` 直接路径、列表一次原点和 `parent ∘ own`。
- Modify: 仓内所有因公开字段迁移而需要更新的 Rust 构造器、模式匹配、宏展开、示例与测试（由编译器穷举发现），包括但不限于 `rgui-lang/src/**/*.rs`、`rgui-lang/tests/*.rs`、`rgui-graphics-cpu/tests/*.rs`、`rgui-graphics-gpu/tests/*.rs`、`rgui-runtime/tests/*.rs` 与 `rgui-vertical-slice/src/**/*.rs`。不通过宽泛文本替换改变 `Scale` 或其他函数字段。

### Tests and fixtures

- Create: `rgui-lang/tests/style_transform_translate_percentage_macro.rs` — 宏解析、`Length` 字段、别名等价、混合坐标、显式零、列表顺序与 8 项容量。
- Create: `rgui-lang/tests/style_transform_translate_percentage_model.rs` — 程序化构造的 signed 归一、范围钳制、非有限值、负零、百分比身份保留与显式零不折叠。
- Create: `rgui-lang/tests/layout_transform_translate_percentage_geometry.rs` — `border_box` 基准、精确多边形/AABB、列表顺序、单一原点、祖先传播与命中。
- Create: `rgui-lang/tests/layout_transform_translate_percentage_metadata.rs` — `transform_list` 身份/顺序、旧字段投影、单元素列表回退、显式零身份与 `transform_origin`。
- Create: `rgui-lang/tests/layout_transform_translate_percentage_numeric.rs` — 负百分比、零尺寸、极端值、`f64` 中间精度、重复布局确定性、非有限程序化输入与无 panic。
- Create: `rgui-lang/tests/layout_transform_translate_percentage_isolation.rs` — 正常流/flex/定位/滚动/粘性/包含块/`source_path` 不变，仅最终视觉几何变化。
- Create: `rgui-lang/tests/layout_transform_translate_percentage_geometry.rs` 内命中与裁剪断言，或复用 `rgui-lang/tests/layout_transform_list_hit.rs` 模式补充百分平移逆仿射命中、圆角/描边局部 SDF 与裁剪后命中。
- Create: `rgui-lang/tests/ui/pass/style_transform_translate_percent.rs` — 由旧 `style_transform_percent.rs` 迁移的合法百分比平移。
- Create: `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_units.rs` — 平移百分比/像素之外的非法单位与仍拒绝百分比的缩放用例。
- Create: `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_syntax.rs` — `calc()`、表达式、指数、非有限、空/额外/尾随/双逗号、畸形/嵌套括号、错误大小写、函数名与 `(` 间空白、数字与单位间空白。
- Create: `rgui-lang/tests/ui/fail/style_transform_translate_percent_list_boundaries.rs` — 无空白相邻函数、逗号分隔函数与第 9 项。
- Modify/Delete: `rgui-lang/tests/ui/fail/style_transform_percent.rs` 与 `.stderr` — 转为 compile-pass，移除失败夹具及对应 `.stderr`。
- Modify: `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs` 与 `.stderr` — 仅移除已合法的 `translateX(10%)` 行并同步真实诊断。
- Create: `rgui-graphics-cpu/tests/transform_translate_percentage.rs` — CPU 离屏像素与同一最终仿射。
- Create: `rgui-graphics-gpu/tests/transform_translate_percentage.rs` — GPU 同契约，显式处理 `GpuUnavailable`。
- Create: `rgui-runtime/tests/transform_translate_percentage.rs` — 无窗口交互与显示列表同一命中/渲染契约。
- Create: `tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs` — `1.22` 文档与历史守卫。

### Documentation and reviews

- Modify: `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` — 更新到 `1.22` 并记录真实验证结果。
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-review.md` — ECC Rust/安全审查报告。
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-consistency.md` — OpenSpec/计划/文档/证据一致性报告。
- Modify: `openspec/changes/layout-transform-translate-percentage-foundation/tasks.md` — 仅在对应工作真实完成后勾选。
- Modify: 本计划文件 — 仅在全部真实完成后更新复选框与顶部执行状态。

## Task 1：门禁确认、技能加载与只读基线

**Files:**
- Read: `.codex/delivery-state.json`、已批准 OpenSpec 文档、`rgui-macros/src/css.rs`、`rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`

**Interfaces:**
- Consumes: 用户批准的规格 token `6njQR-9Nzw0Nn-TR`、`SPEC_APPROVED` 阶段、`next_gate = plan_ready`。
- Produces: 计划证据与 `plan_ready` 通过状态；仍需下一道 `plan_approved` 人工审批。

- [x] **Step 1：核对计划门禁并记录计划证据**

确认 `.codex/delivery-state.json` 中 `gates.spec_ready == true`、`gates.spec_approved == true`、`gates.plan_ready == false`，本计划位于允许写入的 `docs/superpowers/plans/`。由 Delivery Conductor 记录计划并推进门禁：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind plan --data '{
  "path": "docs/superpowers/plans/2027-01-01-layout-transform-translate-percentage-foundation.md",
  "test_strategy": ["unit tests", "integration tests", "UI compile-pass/fail", "layout geometry/hit tests", "CPU/GPU render tests", "runtime interaction tests", "docs guards"],
  "source": "superpowers"
}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate plan_approved --request
```

Expected: `plan_ready == true`，阶段停在 `PLAN_APPROVED`，`approve.py` 输出精确 `批准 <token>` 行。收到用户对该精确令牌的明确批准前立即停止，不修改任何实现路径。

- [x] **Step 1.2：计划获批后加载 ECC Rust 技能并做只读基线**

首次编辑任何 Rust 源码前先读取：

```bash
cat /Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-patterns/SKILL.md
cat /Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-testing/SKILL.md
```

再确认规格与基线夹具，不作修改：

```bash
openspec validate layout-transform-translate-percentage-foundation --strict --no-interactive
openspec validate --specs --strict --no-interactive
git status --short
cat rgui-lang/tests/ui/fail/style_transform_percent.rs
cat rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs
```

Expected: OpenSpec 严格校验通过；两个旧失败夹具分别包含 `translate(10%, 20%)` 与首行 `translateX(10%)`；记录实际工作区状态，不覆盖已有用户改动。

## Task 2：测试先行与夹具迁移

**Files:**
- Create: `rgui-lang/tests/style_transform_translate_percentage_macro.rs`
- Create: `rgui-lang/tests/style_transform_translate_percentage_model.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_translate_percent.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_units.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_syntax.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_translate_percent_list_boundaries.rs`
- Modify/Delete: `rgui-lang/tests/ui/fail/style_transform_percent.rs` 与 `.stderr`
- Modify: `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs` 与 `.stderr`

**Interfaces:**
- Consumes: 既有 `style!`、`Transform`、`TransformFunction`、`TransformList`、`Length`、`trybuild` pass/fail 入口 `rgui-lang/tests/compile_fail.rs`。
- Produces: 先红后绿的编译期模型测试、公开 `Length` 字段断言、显式零与对账、完整拒绝矩阵及同步的真实 `.stderr`。

- [x] **Step 2.1：编写公开模型与宏解析失败测试**

创建 `rgui-lang/tests/style_transform_translate_percentage_macro.rs`，至少包含以下断言结构：

```rust
use rgui_lang::{style, Length, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

#[test]
fn translate_percentages_preserve_length_fields_and_axis_aliases() {
    let sheet = style! { "
        .both { transform: translate(10%, 20%); }
        .single { transform: translate(25%); }
        .px { transform: translate(12px, -4.5px); }
        .mixed { transform: translate(10%, 6px); }
        .mx { transform: translateX(-50%); }
        .my { transform: translateY(25%); }
        .spaced { transform: translate( -10% , +20px ); }
        .zero { transform: translate(0%, -0.0px); }
        .list { transform: translate(10%, 20%) translateX(5%) scaleY(2); }
        .repeat { transform: translate(1%, 2%); transform: translateX(3%); }
    " };

    assert_eq!(sheet.rules()[0].style.transform, Some(Transform::Translate {
        x: Length::Percent(10.0), y: Length::Percent(20.0),
    }));
    assert_eq!(sheet.rules()[1].style.transform, Some(Transform::Translate {
        x: Length::Percent(25.0), y: Length::Px(0.0),
    }));
    assert_eq!(sheet.rules()[2].style.transform, Some(Transform::Translate {
        x: Length::Px(12.0), y: Length::Px(-4.5),
    }));
    assert_eq!(sheet.rules()[3].style.transform, Some(Transform::Translate {
        x: Length::Percent(10.0), y: Length::Px(6.0),
    }));
    assert_eq!(sheet.rules()[4].style.transform, Some(Transform::Translate {
        x: Length::Percent(-50.0), y: Length::Px(0.0),
    }));
    assert_eq!(sheet.rules()[5].style.transform, Some(Transform::Translate {
        x: Length::Px(0.0), y: Length::Percent(25.0),
    }));
    assert_eq!(sheet.rules()[6].style.transform, Some(Transform::Translate {
        x: Length::Percent(-10.0), y: Length::Px(20.0),
    }));
    assert_eq!(sheet.rules()[7].style.transform, Some(Transform::Translate {
        x: Length::Percent(0.0), y: Length::Px(0.0),
    }));
    assert_eq!(sheet.rules()[8].style.transform, Some(list(&[
        TransformFunction::Translate { x: Length::Percent(10.0), y: Length::Percent(20.0) },
        TransformFunction::Translate { x: Length::Percent(5.0), y: Length::Px(0.0) },
        TransformFunction::Scale { x: 1.0, y: 2.0 },
    ])));
    assert_eq!(sheet.rules()[9].style.transform, Some(Transform::Translate {
        x: Length::Percent(3.0), y: Length::Px(0.0),
    }));
}

#[test]
fn translate_percentage_aliases_are_equivalent_and_lists_keep_capacity() {
    let sheet = style! { "
        .tx_a { transform: translateX(50%); }
        .tx_b { transform: translate(50%, 0%); }
        .ty_a { transform: translateY(-25%); }
        .ty_b { transform: translate(0px, -25%); }
        .eight { transform:
            translate(1%, 2px) scaleX(2) rotate(30deg) skewX(10deg)
            scaleY(-0.5) translateY(7%) matrix(1, 0, 0, 1, 4, 5) translateX(0%); }
    " };
    assert_eq!(sheet.rules()[0].style.transform, sheet.rules()[1].style.transform);
    assert_eq!(sheet.rules()[2].style.transform, sheet.rules()[3].style.transform);
    match sheet.rules()[4].style.transform {
        Some(Transform::List(functions)) => assert_eq!(functions.len(), 8),
        other => panic!("expected eight-item list, got {other:?}"),
    }
}
```

同时创建 `rgui-lang/tests/style_transform_translate_percentage_model.rs`，覆盖程序化 signed 归一：

```rust
use rgui_lang::{Length, TransformFunction, TransformList};

fn normalized(function: TransformFunction) -> TransformFunction {
    TransformList::new(&[function]).expect("one function").as_slice()[0]
}

#[test]
fn translate_length_payloads_are_normalized_without_losing_unit_identity() {
    assert_eq!(normalized(TransformFunction::Translate {
        x: Length::Percent(f32::NAN), y: Length::Px(f32::NEG_INFINITY),
    }), TransformFunction::Translate {
        x: Length::Percent(0.0), y: Length::Px(0.0),
    });
    assert_eq!(normalized(TransformFunction::Translate {
        x: Length::Percent(f32::MAX), y: Length::Px(-f32::MAX),
    }), TransformFunction::Translate {
        x: Length::Percent(f32::MAX / 4.0), y: Length::Px(-(f32::MAX / 4.0)),
    });
    match normalized(TransformFunction::Translate {
        x: Length::Percent(-0.0), y: Length::Px(-0.0),
    }) {
        TransformFunction::Translate { x: Length::Percent(xv), y: Length::Px(yv) } => {
            assert_eq!(xv.to_bits(), 0.0_f32.to_bits());
            assert_eq!(yv.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unit identity must be preserved, got {other:?}"),
    }
}
```

Run:

```bash
cargo test -p rgui-lang --test style_transform_translate_percentage_macro --test style_transform_translate_percentage_model
```

Expected: FAIL（红灯）；宏当前仍拒绝 `%`，且公开 `Transform::Translate`/`TransformFunction::Translate` 字段仍是 `f32`，无法满足 `Length` 断言。

- [x] **Step 2.2：迁移旧 UI 夹具并新增拒绝矩阵**

把 `rgui-lang/tests/ui/fail/style_transform_percent.rs` 的合法样本迁移到 `rgui-lang/tests/ui/pass/style_transform_translate_percent.rs`，至少包含：

```rust
fn main() {
    let _ = rgui_lang::style! { ".ok { transform: translate(10%, 20%) translateX(-50%) translateY(25%); }" };
}
```

删除旧失败文件及其 `.stderr`。从 `style_transform_axis_functions_units.rs` 仅移除首行 `translateX(10%)`，保留其余 7 个仍非法输入。

新增以下 `rgui-lang/tests/ui/fail/` 夹具，每个文件以独立 `let _ = rgui_lang::style! { ... };` 覆盖一个或多个独立错误：

- `style_transform_translate_percent_invalid_units.rs`：`translate(2em, 0%)`、`translateX(1rem)`、`translateY(3pt)`、`scale(50%)`、`scaleX(2px)`、`scaleY(50%)`。
- `style_transform_translate_percent_invalid_syntax.rs`：`translate(calc(10% + 2px), 0)`、`translate(1e2%, 0)`、`translate(9999999999999999999999999999999999999999%, 0)`、`translate(, 10%)`、`translate(10%,)`、`translate(10%, 20%, 30%)`、`translate(10%, , 20%)`、`translate(10%, 20%`、`translate((10%), 20%)`、`translate(10 %, 0)`、`translateX (10%)`、`TranslateX(10%)`、`translateX(10%, 20%)`。
- `style_transform_translate_percent_list_boundaries.rs`：`translate(10%, 20%)translateX(5%)`、`translateX(10%) translateY(20%), scale(2)`、由 `translate(10%, 20%)` 加 8 个合法函数组成的第 9 项列表。

复查以下既有夹具保持原样并继续 `compile_fail`：`style_transform_scale_percent.rs`、`style_transform_rotate_percent.rs`、`style_transform_skew_percent.rs`、`style_transform_matrix_percent.rs`，以及现有空/畸形/大小写/列表边界夹具。

Run:

```bash
cargo test -p rgui-lang --test compile_fail
```

Expected: FAIL（红灯）；新合法 pass 夹具和百分比 `trybuild` 输入当前被宏拒绝，已删除的旧失败样本不再位于 `fail/`。在实现阶段完成后若仅有预期的 `.stderr` 差异，可运行 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 生成真实诊断，再逐条审查差异，绝不接受无关变更。

## Task 3：编译期解析、公开 `Length` 模型与最终边框盒解析

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/layout.rs`

**Interfaces:**
- Consumes: 既有 `LengthSpec::{Px, Percent}`、`parse_transform_axis_argument`、`expand_length`、`Length::{Px, Percent}`、`MAX_TRANSFORM_TRANSLATE_COMPONENT = f32::MAX / 4.0`、`MAX_LAYOUT_EXTENT = f32::MAX / 4.0`、`TransformList::new`、`NormalizedStyle`、`NodeVisualMeta`、`apply_visual_geometry`、`append_node`。
- Produces: `parse_translate_coordinate(&self, raw: &str, full_value: &str) -> syn::Result<LengthSpec>`；`TransformSpec::Translate { x: LengthSpec, y: LengthSpec }`；公开 `Translate` 的 `Length` 字段；纯函数平移解析、列表仿射与旧字段投影路径。

- [x] **Step 3.1：实现宏编译期百分比解析与展开**

在 `rgui-macros/src/css.rs` 中将 `TransformSpec::Translate { x, y }` 改为 `LengthSpec`。将 `parse_translate_coordinate` 改为返回 `LengthSpec`，仅对外层 ASCII 空白做裁剪后检测紧邻后缀：

- 后缀 `%`：对前缀执行与当前平移数值相同的严格有限十进制校验（可选单符号、ASCII 数字、至多一个小数点、至少一个数字、不得含空白），成功后返回 `LengthSpec::Percent(value)`。
- 后缀 `px`：对前缀执行同一严格校验，成功后返回 `LengthSpec::Px(value)`。
- 无后缀：对整个裁剪后 token 执行同一严格校验，成功后返回 `LengthSpec::Px(value)`；零值归正零。
- 必须拒绝 `10 %`、`10 px`、`calc(...)`、指数、多小数点、非有限溢出及任何其他单位；不得调用会再次 trim 内部空白的 helper 从而误接收单位前空白。

让 `translateX`/`translateY` 的未指定轴与 `translate` 单参数的 `y` 均生成 `LengthSpec::Px(0.0)`。单函数展开使用现有 `expand_length`：

```rust
TransformSpec::Translate { x, y } => {
    let x = expand_length(x);
    let y = expand_length(y);
    quote! { rgui_lang::Transform::Translate { x: #x, y: #y } }
}
```

列表项同理生成 `TransformFunction::Translate { x: #x, y: #y }`。不修改 `scale`、角度、矩阵、函数名大小写检查、紧邻 `(` 检查、容量或列表分隔逻辑。

Run:

```bash
cargo test -p rgui-macros
cargo test -p rgui-lang --test style_transform_translate_percentage_macro --test style_transform_translate_percentage_model
```

Expected: 宏解析与字段断言开始驱动 `rgui-lang` 公开模型迁移；在模型迁移完成前仍可能因 `f32`/`Length` 类型不匹配失败。

- [x] **Step 3.2：迁移公开模型与 signed 归一**

在 `rgui-lang/src/style.rs` 中将两个 `Translate` 变体的 `x`/`y` 字段改为 `Length`。把 `EMPTY_TRANSFORM_FUNCTION` 迁移为 `TransformFunction::Translate { x: Length::Px(0.0), y: Length::Px(0.0) }`。

新增私有纯函数对 `Length` 做 signed 归一，例如 `normalize_transform_translate_length(value: Length) -> Length`：对 `Px`/`Percent` 载荷调用既有 signed 平移归一，非有限归 `0.0`、有限钳制到 `±MAX_TRANSFORM_TRANSLATE_COMPONENT`、负零归正零，原样返回对应单位变体。`normalize_transform_function` 的两个 `Translate` 分支改用该函数；`TransformList::new` 继续逐项归一但绝不解析 `Percent`、不折叠显式零。

保持 `Scale` 与 `normalize_transform_scale_component` 不变。由编译器穷举提示更新所有 `Transform::Translate`/`TransformFunction::Translate` 构造和模式匹配：像素测试迁移为 `Length::Px(...)`，需要锁定新能力处使用 `Length::Percent(...)`；不修改其他函数语义。

Run:

```bash
cargo check --workspace --all-targets --all-features
cargo test -p rgui-lang --test style_transform_translate_percentage_macro --test style_transform_translate_percentage_model
```

Expected: PASS；若 `cargo check` 仍报旧构造器/模式匹配，逐一在 `rgui-lang`、图形后端、runtime 与 vertical-slice 中机械迁移，直到 workspace 类型检查通过。

- [x] **Step 3.3：在最终本地 `border_box` 阶段解析百分比**

在 `rgui-lang/src/layout.rs` 新增纯解析函数，拟为：

```rust
fn resolve_translate_component(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => normalize_signed(value),
        Length::Percent(percent) => {
            let resolved = f64::from(normalize_length(base)) * f64::from(percent) / 100.0;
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
```

`base` 必须是元素自身最终本地 `border_box` 的对应轴尺寸，并在 `f64` 域完成乘法与除法后再钳制，避免极大有限百分比先转成 `f32` 无穷而被错误归零。`Percent` 载荷本身已由 `TransformList::new` signed 归一，但解析函数仍须对无符号宽度/高度使用非负布局归一，对结果做非有限归零、范围钳制与负零归正零。

新增/调整布局纯函数并保持以下边界：

- `transform_function_affine`（或带最终本地宽高的专用版本）对 `Translate { x, y }` 以同一 `border_box.width`/`height` 解析 x/y，再调用 `Affine2D::translation`；其余函数保持现有 `f32` 路径。
- `transform_list_affine` 接收最终本地宽高，按列表原始顺序逐项以 `acc.after(...)` 组合；每个 `Translate` 都使用传入的同一原始宽高，不把前一项变换后的盒或结果作为基准。
- `legacy_transform_fields` 接收最终本地宽高，仅当 `single_transform_function` 是单个 `TransformFunction::Translate` 时投影已解析的 `Point::new(resolve(x, width), resolve(y, height))`；单元素 `Transform::List` 与多函数列表继续因 `single_transform_function` 返回 `None` 而使用默认 `(0, 0)`，`Scale`/`Rotate`/`Skew`/`Matrix` 投影规则不变。
- `own_visual_affine` 接收最终本地宽高：`Some(Transform::Translate { .. })` 保持直接平移等价路径，不额外套用原点；`None` 返回 identity；其余单个 `Scale` 与完整列表继续只应用一次 `T(origin) ∘ M ∘ T(-origin)`。
- 在 `apply_visual_geometry` 的既有 `let own_affine = own_visual_affine(...)` 处传入 `node.local_border_box.width`/`height`，该时刻 `local_border_box` 已由最终布局确定。`append_node` 在推入 `LayoutNode` 前用同一 `local_border_box` 宽高调用 `legacy_transform_fields`，`transform_list: norm.transform` 原样保留 `Length` 身份与顺序，`translate` 字段只是像素投影。

不得修改布局求解函数、`node.translate` 到布局尺寸的反向写回、定位/滚动/粘性/包含块逻辑、显示列表结构或 GPU 协议。

Run:

```bash
cargo test -p rgui-lang --test style_transform_translate_percentage_macro --test style_transform_translate_percentage_model
cargo test -p rgui-lang --test compile_fail
```

Expected: 宏/模型测试 PASS；完成 `.stderr` 真实同步后 `compile_fail` PASS，且旧 scale/rotate/skew/matrix 百分比夹具仍失败。

## Task 4：语义测试、旧调用迁移与跨后端回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_translate_percentage_geometry.rs`
- Create: `rgui-lang/tests/layout_transform_translate_percentage_metadata.rs`
- Create: `rgui-lang/tests/layout_transform_translate_percentage_numeric.rs`
- Create: `rgui-lang/tests/layout_transform_translate_percentage_isolation.rs`
- Create: `rgui-graphics-cpu/tests/transform_translate_percentage.rs`
- Create: `rgui-graphics-gpu/tests/transform_translate_percentage.rs`
- Create: `rgui-runtime/tests/transform_translate_percentage.rs`
- Modify: `rgui-runtime/tests/transform_translate.rs` 及编译器发现的其他旧 `f32` Translate 构造/断言

**Interfaces:**
- Consumes: Task 3 的 `Length` 模型与最终 `border_box` 解析；既有 `LayoutNode.local_border_box`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、`translate`、`scale`、`rotate`、`transform_list`、`transform_origin`、`source_path`、`hit_test`、显示列表与 `Affine2D`。
- Produces: 覆盖规格全部验收面的先红后绿测试与真实 CPU/GPU/runtime 证据。

- [x] **Step 4.1：新增几何、顺序、原点与祖先测试**

在 `layout_transform_translate_percentage_geometry.rs` 先写失败测试，覆盖：

1. 元素最终本地 `border_box` 为确定尺寸且包含 padding/border 时，`translate(25%, 50%)` 的 x 位移等于 `0.25 * local_border_box.width`、y 等于 `0.50 * local_border_box.height`；用 `content_box` 或祖先/包含块尺寸计算会得到不同值，断言不对应后者。
2. `translateX(p%)` 的 y 为零、`translateY(p%)` 的 x 为零；`translate(p%, qpx)` 混合坐标各自正确；负百分比产生反向位移。
3. 列表 `translate(10%, 20%) scale(2, 1)` 与 `scale(2, 1) translate(10%, 20%)` 在显式原点 `(0, 0)` 下产生不同的精确 `local_to_final` 平移项，证明按 `F1 ∘ F2` 顺序、平移在原始位置使用同一原始宽度，不重排不折叠。
4. 单 `Translate` 直接路径不把原点代入平移结果；完整列表与单 `Scale` 只应用一次 `T(origin) ∘ M ∘ T(-origin)`；单元素列表不改变语义。
5. 祖先有 `scale`/`rotate` 时，子元素百分比平移仍按子元素自身最终本地 `border_box` 解析，最终 `local_to_final == parent_affine.after(child_own_affine)`，不按祖先尺寸或祖先缩放后的尺寸解析。
6. 精确 `border_polygon`/`content_polygon` 顶点与解析后仿射一致，`clip_polygon` 保持现有裁剪交叠语义，AABB 为变换后多边形的保守包围；逆仿射命中在位移后新位置命中、原位不命中，裁剪外不命中；圆角/描边局部 SDF 与显示列表一致。

Run:

```bash
cargo test -p rgui-lang --test layout_transform_translate_percentage_geometry
```

Expected: 新增语义若在 Task 3 完成前运行则 FAIL；在 Task 3 最小实现后按失败断言纠正实现直至 PASS，不允许通过放宽容差掩盖基准或顺序错误。

- [x] **Step 4.2：新增元数据与布局隔离测试**

在 `layout_transform_translate_percentage_metadata.rs` 覆盖：

- 单个 `Transform::Translate` 的 `LayoutNode.translate` 是解析后的像素 `Point`：`Px` 直接投影，`Percent` 按最终本地 `border_box` 对应轴解析，混合坐标各自投影。
- `LayoutNode.transform_list` 仍保存 `Some(TransformList)`，列表项为 `TransformFunction::Translate { x: Length::Percent(...), y: Length::Px(...) }` 原单位身份、原顺序与显式零；像素投影不覆盖列表中的百分比。
- 单元素 `Transform::List`、多函数列表、`Scale`/`Rotate`/`Skew`/`Matrix` 的旧 `translate` 字段继续使用既有默认投影（默认 `(0, 0)`）。
- `translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)`、`translate(0%, 10px)` 的 `transform_list` 为 `Some`、列表长度与项保持、`stacking_context`/有效 transform 身份不丢失；重复声明仍整体替换为最后一个声明。

在 `layout_transform_translate_percentage_isolation.rs` 比较无 transform 与加入/移除/重排/改变百分比平移、原点与列表的布局树：

- 正常流坐标、flex 分配、`width`/`height`、padding/border/content box 尺寸、相对/绝对/固定定位偏移、`source_path`、包含块矩形、`relative_offset`、滚动范围与滚动偏移、粘性位移输入均逐项相等。
- 仅 `local_to_final`、`border_polygon`、`content_polygon`、`border_box`/`content_box` 的最终视觉几何、显示列表、裁剪结果、可见性与命中结果允许变化。
- 重复执行布局对同一输入产生位级相同的有限几何与元数据。

Run:

```bash
cargo test -p rgui-lang --test layout_transform_translate_percentage_metadata --test layout_transform_translate_percentage_isolation
```

Expected: PASS；任何布局求解字段变化都视为回归，不得通过更新无关快照掩盖。

- [x] **Step 4.3：新增数值安全与边界测试**

在 `layout_transform_translate_percentage_numeric.rs` 覆盖：

- `base` 含前后 padding/border、零宽/零高、正负百分比、`±0%`、`±0px`、有限极端百分比与极大 border box；解析结果始终有限、范围不超过 `±(f32::MAX / 4.0)`、负零输出位模式为正零。
- 程序化构造 `Length::Percent(f32::NAN)`、`INFINITY`、`NEG_INFINITY`、`f32::MAX`、`-f32::MAX` 与 `Length::Px(-0.0)`，经 `TransformList::new` 与布局后仍保留单位身份且数值安全，不 panic。
- 选择一个大小使 `base * percent / 100` 只有在 `f64` 计算后才可准确区分/钳制；断言不会因过早 `f32` 转换得到无穷或错误零值，超出平移范围时钳制到 `±(f32::MAX / 4.0)`。
- 单 `Translate`、单元素列表、混合列表、单 `Scale` 与奇异/退化组合下的解析对照，既有奇异降级（有限确定、`inverse() == None`、`visible == false`、无显示命令、不可命中）保持不变。

Run:

```bash
cargo test -p rgui-lang --test layout_transform_translate_percentage_numeric
```

Expected: PASS；若出现 `NaN`/无穷/负零/未钳制或 panic，修根因在纯解析与归一，不在测试侧遮掩。

- [x] **Step 4.4：迁移旧测试并新增 CPU/GPU/runtime 回归**

先运行：

```bash
cargo check --workspace --all-targets --all-features
```

对 `Transform::Translate`/`TransformFunction::Translate` 的每个 `f32` 类型不匹配，均在保持原数值与测试意图的前提下迁移为 `Length::Px(...)`，包括 `rgui-runtime/tests/transform_translate.rs` 及所有宏/模型测试；不得改动 `Scale` 或无关几何预期。

Create backend/runtime tests:

- `rgui-graphics-cpu/tests/transform_translate_percentage.rs`：使用布局最终 `Affine2D` 与显示列表渲染边界像素，断言平移量与边框/圆角/描边像素位置与基线一致；验证同一解析结果被 CPU 消费。
- `rgui-graphics-gpu/tests/transform_translate_percentage.rs`：复用现有 GPU 显式跳过模式；成功时断言与 CPU/基线一致，不可用时不伪造通过，只接受 `RenderError::GpuUnavailable(reason)` 并记录真实原因。
- `rgui-runtime/tests/transform_translate_percentage.rs`：无窗口交互验证显示列表/命中在百分比平移后使用同一最终 `Affine2D`，指针位置命中新位置而非原始位置，并确认布局与显示列表无独立几何分叉。

Run:

```bash
cargo test -p rgui-graphics-cpu --test transform_translate_percentage --test transform_axis_functions
cargo test -p rgui-graphics-gpu --test transform_translate_percentage --test transform_axis_functions
cargo test -p rgui-runtime --test transform_translate_percentage --test transform_translate --test transform_axis_functions --test transform_list
cargo test -p rgui-lang --test layout_transform_axis_functions_semantics --test layout_transform_axis_functions_metadata --test layout_transform_axis_functions_numeric --test layout_transform_list_isolation --test layout_transform_list_hit --test layout_transform_skew_display
```

Expected: CPU/runtime/layout 回归 PASS；GPU 通过或按每项真实 `GpuUnavailable` 跳过并记录，不得以跳过计作 GPU 已通过。

## Task 5：文档升级、成熟库评估与文档守卫

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Create: `tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs`

**Interfaces:**
- Consumes: Task 3–4 的真实实现、夹具迁移结果和命令输出；既有 `transform_axis_functions_docs.rs`、`transform_list_docs.rs` 等历史守卫。
- Produces: `1.22` 当前能力文档、四候选库“不引入”评估、真实验证记录与不破坏历史章节的文档守卫。

- [x] **Step 5.1：先写 `1.22` 文档守卫失败测试**

创建 `tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs`，读取五份文档并先断言当前能力关键词，例如 `1.22`、`translate(10%, 20%)`、`translateX(-50%)`、`Length::Percent`、`最终本地 border_box`、`f64`、`T(origin) ∘ M ∘ T(-origin)`、`F1 ∘ F2`、`parent ∘ own`、四个库名 `cssparser`、`lightningcss`、`euclid`、`kurbo` 与“不引入”。已确认当前 `docs/language-subset.md` 顶部存在 `版本状态：2027-01-01，版本 \`1.21\` 在 \`1.20\``，`docs/layout-geometry.md` 顶部存在 `> 版本状态：2027-01-01，版本 \`1.21\` 在 \`1.20\``；更新为 `1.22` 顶部版本状态后，这两处旧状态原句应消失。只对已确认的真实旧状态原句写 `assert!(!doc.contains(...))`，不得误删历史版本记录或削弱旧守卫。

Run:

```bash
cargo test -p rgui-workspace-checks --test transform_translate_percentage_docs
```

Expected: FAIL；五份文档尚未更新到 `1.22`。

- [x] **Step 5.2：升级五份文档并记录成熟库评估**

- `docs/language-subset.md`：将顶部版本状态更新为 `版本状态：2027-01-01，版本 \`1.22\` 在 \`1.21\` 单轴函数基础上...`，并写明 `1.22` 的 `translate(x, y)`、单参数 `translate(x)`、`translateX(x)`、`translateY(y)`；每个坐标可选 `px`/无单位有限十进制与紧邻 `%` 的有限十进制百分比，允许按轴混合；未指定轴 `Px(0.0)`；公开字段迁移为 `Length`；显式零不折叠；完整拒绝矩阵（包括仍有单位/百分比限制的其他函数与列表边界）；旧夹具精确迁移事实；四候选库与自研原因。
- `docs/layout-geometry.md`：将顶部版本状态更新为 `> 版本状态：2027-01-01，版本 \`1.22\` 在 \`1.21\` 单轴函数基础上...`，并写明最终本地 `border_box` 宽/高基准（含 border/padding，不含 content/祖先/包含块/滚动/原点/中间变换）、`f64` 公式与 signed 归一/钳制/负零；单平移直接路径、列表每个平移在原位置解析、`F1 ∘ F2 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own`；`transform_list` 保留 `Length` 与显式零，`translate: Point` 仅单 `Translate` 投影，单元素列表/多函数列表回退默认；精确凸几何/裁剪/AABB/逆仿射命中/局部 SDF/CPU+GPU 同契约；布局隔离与非目标。
- `docs/architecture.md`：写明宏只在编译期展开、布局最终阶段解析、无运行期 CSS/几何解析器、无新公开变体/依赖/GPU 字段/后端分支，所有后端消费同一 `Affine2D` 与显示契约。
- `docs/framework-blueprint.md`：追加真实日期版本 `1.22` 行，概述百分比平移、模型迁移、基准/列表/原点/祖先/元数据、数值安全、几何/双后端、夹具迁移与后续非目标。
- `docs/verification.md`：追加 `1.22` 专属验证章节；先记录 Task 1–4 实际执行命令与真实结果，最终验证后在 Task 6 补入完整真实退出码、测试摘要、GPU 真实状态、target 大小、OpenSpec/工作区检查结果；不预填未执行结果。

在语言与几何文档均记录成熟库评估，结论全部“不引入”：

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 token 解析，与 `style!` 编译期强类型展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 覆盖完整 CSS 变换与打包流程，超出受限百分比平移范围并扩大构建/依赖面，不能替代过程宏强类型展开 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 不是 CSS 函数/百分比基准解析器，通用类型不能替代既有 `Affine2D` 的有限钳制、奇异与精确凸几何契约 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，曲线/路径库使用广 | 本轮复用既有 `Length`、仿射/裁剪与布局路径，引入只增加依赖与 API 面 | 不引入 |

自研原因：项目已有 `Length`、受限过程宏数值解析、`TransformList` 归一、`Affine2D`、精确凸裁剪与双后端显示契约；本轮只扩展一个严格后缀分支、平移字段类型和最终 `border_box` 纯解析路径，无成熟库能在不违反“无运行期解析器、不新增重复模型/依赖、无 unsafe”的前提下降低复杂度。

Run:

```bash
cargo test -p rgui-workspace-checks --test transform_translate_percentage_docs --test transform_axis_functions_docs --test transform_list_docs --test transform_skew_docs --test transform_matrix_docs
cargo test -p rgui-workspace-checks --test dependency_policy
```

Expected: PASS；`1.22` 新守卫、历史 `1.18`/`1.21`/列表/矩阵/切变文档守卫及依赖策略全部通过。

## Task 6：ECC 审查、完整验证、一致性复核与交付审批停点

**Files:**
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-review.md`
- Create: `docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-consistency.md`
- Modify: `docs/verification.md`（补入真实命令结果）
- Modify: `openspec/changes/layout-transform-translate-percentage-foundation/tasks.md`（仅真实完成后）
- Modify: 本计划文件（仅真实完成后更新状态与复选框）

**Interfaces:**
- Consumes: Task 3–5 的代码、测试、夹具、文档与实测输出；Delivery Conductor `.codex/delivery-state.json` 与门禁脚本。
- Produces: ECC Rust/security 审查零未决发现、真实全量验证结果、一致性证据与 `delivery_approved` 审批请求；不执行归档、提交、推送、发布或部署。

- [x] **Step 6.1：加载 ECC `security-review` 并完成 Rust/安全审查**

读取 `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/security-review/SKILL.md`，按 `rust-patterns`、`rust-testing` 与安全审查检查实际 diff：公开 `Length` 字段迁移完整性、宏严格后缀与无运行期解析回退、`f64` 钳制与非有限/负零安全、最终 `border_box` 基准、列表顺序/单一原点/祖先传播、元数据与显式零、无 `unsafe`、无新增依赖/GPU 字段/后端分支、测试是否真实覆盖规格。将审查范围、发现（或无发现）、修复与复测结果写入 review 报告；任何发现先补失败测试/夹具再修复并复跑受影响命令，直至 `open_findings == 0`。

- [x] **Step 6.2：运行完整验证并记录真实结果**

依次执行：

```bash
openspec validate layout-transform-translate-percentage-foundation --strict --no-interactive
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

Expected: 所有命令退出码为 0；`cargo run -p rgui-vertical-slice -- --backend both` 在 GPU 不可用时仅按既有显式 `GpuUnavailable` 语义记录真实原因，不伪造 GPU 通过。若 `scripts/check-target-size.sh` 报告 `target/` 超过 5,000,000,000 bytes，执行 `cargo clean` 后按磁盘允许范围重跑验证并重新检查 target 大小；未通过不得声称完成或测试通过。把实际命令、退出码、测试数量/摘要、GPU 状态、target 大小与任何已知历史警告写入 `docs/verification.md` 和 review 报告，不编造结果。

- [x] **Step 6.3：完成一致性复核并推进到交付审批**

在 `docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-consistency.md` 记录：OpenSpec 全部验收项与实际测试映射；夹具迁移与实际 diff 一致；文档当前状态与代码/测试一致；五份文档真实命令结果与最终输出一致；无未勾选已完成工作；依赖/许可证与无 `unsafe` 结论；`open_findings = 0`、`findings_resolved = true`、`tasks_updated = true`。仅将真实完成的 `openspec/changes/layout-transform-translate-percentage-foundation/tasks.md` 与计划复选框勾选，并把本计划顶部状态更新为“实现、审查、验证与一致性复核已完成；等待 `delivery_approved`”。

先运行一致性过期声明检查，确认文档与计划中不存在待办占位标记或声称已完成但无证据的项目；然后记录真实证据并推进：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --json --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":false,"open_findings":0,"report":"docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --json --data '{"report":"docs/superpowers/reviews/2027-01-01-layout-transform-translate-percentage-foundation-consistency.md","findings_resolved":true,"open_findings":0,"tasks_updated":true,"checks":[{"path":"docs/language-subset.md","pattern":"版本状态：2027-01-01，版本 `1.21` 在 `1.20`","expect":"absent","description":"当前语言文档顶部版本状态已从 1.21 更新为 1.22"},{"path":"docs/layout-geometry.md","pattern":"版本状态：2027-01-01，版本 `1.21` 在 `1.20`","expect":"absent","description":"当前几何文档顶部版本状态已从 1.21 更新为 1.22"}]}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance --json
```

注意：`consistency_audit` 的 `checks` 使用 Step 5.1 已确认的顶部旧版本状态原句；若实现时文档实际文本与当前读取结果不同，则以再次只读核对后的真实旧原句为准，不得伪造、不得删除历史章节，也不得为匹配证据改动已批准规格。

- [x] **Step 6.4：验证证据与宿主信任，请求 `delivery_approved` 后停止**

运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

Expected: `verify_evidence.py` 通过、hooks 受信、阶段为 `CONSISTENCY_VERIFIED`、下一门禁为 `delivery_approved`。立即停止实现、验证、归档、提交或部署，使用强制三段式汇报展示实际变更文件、真实命令与结果、ECC 审查/一致性结论、已知风险、target 大小、最终阶段与门禁，并原样展示 `approve.py --gate delivery_approved --request` 的审批摘要和精确 `批准 <token>` 行。未收到用户对该精确令牌的明确批准前，不执行规格同步、归档、提交、推送、发布或部署，也不声称最终交付完成。

## Self-Review

- **规格覆盖：** Task 1 覆盖门禁与只读基线；Task 2 覆盖先红测试、公开 `Length` 字段和精确旧夹具迁移；Task 3 覆盖严格 `px`/`%` 编译期解析、公开模型迁移、signed 归一并保留身份、最终本地 `border_box` 的 `f64` 解析、列表原始位置解析、单平移直接路径、单次原点、旧字段投影与元数据保留；Task 4 覆盖几何/顺序/原点/祖先/元数据/隔离/命中/数值/CPU/GPU/runtime 与旧调用迁移；Task 5 覆盖五文档、四候选库、自研原因、真实命令记录与旧守卫；Task 6 覆盖 ECC 审查、全量工作区验证、target 限额、一致性证据和 `delivery_approved` 停点。
- **接口一致：** 公开语言、布局、图形与总控计划使用同一接口与公式；清单清楚区分真实当前限制与历史文档，夹具迁移只涉及已确认的两个旧文件，`scale`/`rotate`/`skew`/`matrix` 的百分比夹具保持失败。
- **TDD 先红后绿：** Task 2 先写模型/宏/UI 红灯测试，Task 3 做最小实现，Task 4 先补语义/数值/隔离/双后端测试再纠偏，Task 5 先写文档守卫再升级文档；审查发现同样先补失败测试。
- **无占位符：** 所有路径、接口、语法、数值规则、基准、夹具、命令、预期结果、证据报告和人工停点均为确定内容，不含未决设计项或模糊委派。
- **门禁纪律：** 当前所有复选框未勾选；`plan_approved` 前不修改实现路径，不修改已批准 OpenSpec，不绕过一致性/审批脚本，不提前归档、提交、推送、发布或部署，不伪造 GPU 或验证证据。
