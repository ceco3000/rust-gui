# 受限静态二维 matrix 仿射矩阵基础实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. 必须按任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实验证结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不模拟批准、不改写已批准规格、不跳过人工门禁。

> **执行状态：实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。**

**Goal:** 在版本 `1.18` 的受限静态二维变换、1–8 项有序 `TransformList`、精确凸裁剪与双后端渲染基础上，交付版本 `1.19` 的受限静态二维 `matrix(a, b, c, d, tx, ty)`：公开 `Transform::Matrix` 与 `TransformFunction::Matrix`，执行有限分量归一，按 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty` 映射为单一 `Affine2D`，沿用 `F1 ∘ ... ∘ Fn` 列表顺序、单一 `transform-origin` 共轭 `T(origin) ∘ M ∘ T(-origin)` 与 `parent ∘ own` 祖先传播，并让节点元数据、精确几何、奇异降级、逆仿射命中、局部 SDF、CPU/GPU 与无窗口交互共享同一最终真值。

**Architecture:** `rgui-lang/src/style.rs` 继续拥有公开 `Transform`、`TransformFunction`、固定内联 `TransformList` 与共享归一函数；`rgui-lang/src/layout.rs` 只把含矩阵的规范化列表折叠为一个 `Affine2D`，随后围绕一次原点组合自身视觉仿射并沿用既有可见性、多边形、裁剪、显示列表与命中管线；`rgui-macros/src/css.rs` 只增加编译期 `TransformSpec::Matrix` 与六参数严格解析。CPU、GPU、无窗口运行时与垂直切面继续消费同一 `DisplayList` 和最终几何，不新增矩阵专用后端分支、GPU 字段、运行期解析器、第三方依赖、`unsafe`、JIT 或 tracing GC。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`；单元/集成测试、`trybuild` 编译期 pass/fail 夹具、CPU/GPU 渲染测试、无窗口交互测试与文档/依赖守卫。

**Spec:** `openspec/changes/layout-transform-matrix-foundation/proposal.md`、`design.md`、`tasks.md`，以及 9 份 delta specs：`layout-transform-matrix-foundation`、`compile-time-language`、`layout-transform-translate`、`layout-transform-scale-origin`、`layout-transform-rotate-affine`、`layout-transform-skew-foundation`、`layout-transform-list-foundation`、`layout-transform-containment`、`layout-tree-foundation`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在 `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；本计划所有复选框保持 `- [ ]`。在 `delivery_approved` 前不得提交、推送、归档或宣称最终交付完成；计划步骤不包含任何自动版本控制操作。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若发现规格冲突，停止并向用户说明，不得静默改写契约。
- 首次修改 Rust 源码前完整加载 ECC `rust-patterns` 与 `rust-testing`；实现后加载 ECC `security-review` 并执行 ECC Rust 代码审查。发现问题先用失败测试复现，再修复、复跑并记录。
- 公开 API 精确新增 `Transform::Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 }` 与 `TransformFunction::Matrix { a, b, c, d, tx, ty }`；既有四函数、`Transform::List`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformList`、`TransformListError` 与 `Style.transform: Option<Transform>` 保持兼容。
- `Transform`、`TransformFunction`、`TransformList` 保持 `Debug + Clone + Copy + PartialEq`，`TransformListError` 保持 `Debug + Clone + Copy + PartialEq + Eq`；`TransformList::new` 仍拒绝空切片与第 9 项，不折叠、不去重、不删除显式单位或零矩阵。
- 矩阵分量归一精确执行：有限值钳制到 `±(f32::MAX / 4.0)`，`a`/`d` 非有限回退 `1.0`，`b`/`c`/`tx`/`ty` 非有限回退 `0.0`，所有负零归正零；`TransformList::new` 与布局归一复用同一规则。
- `style!` 仅接受大小写敏感且与 `(` 紧邻的 `matrix(...)`；恰好 6 个逗号分隔参数，每项去外围 ASCII 空白后允许一个可选 `+`/`-`、ASCII 数字与至多一个小数点且至少含一个数字，必须解析为有限 `f32`；拒绝单位、百分比、`calc()`、指数、非有限值、嵌套/错误/多余括号、额外 token、错误列表分隔、相邻函数无空白、大写、`matrix3d` 与第 9 项。
- 矩阵映射公式精确为 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`；列表从 `Affine2D::IDENTITY` 执行 `acc = acc.after(function)`，即 `F1 ∘ ... ∘ Fn`；单个 `Transform::Matrix` 与任意 `Transform::List` 只应用一次 `T(origin) ∘ M ∘ T(-origin)`；只有单个 `Transform::Translate` 保留直接平移等价路径；祖先传播保持 `local_to_final = parent ∘ own`。
- 单矩阵及任意 `Transform::List`（含程序化单元素列表）的旧字段 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 全部回退 `(0, 0)`、`(1, 1)`、`0.0`、`0.0`、`0.0`；单个旧四函数保持原投影。有效 transform、原子层叠上下文与包含块候选只由原始 `Style.transform.is_some()` 决定，不从矩阵分量或行列式推断；`transform-origin` 单独声明不构成有效 transform。
- 奇异、近奇异、映射溢出或列表/祖先组合后不可逆时统一依赖既有 `Affine2D::inverse() == None`：公开几何有限、确定、无 panic，节点 `visible = false`、无显示命令且不可命中；不新增 AABB 回退、矩阵专用几何路径或另一套奇异阈值。
- 显示列表继续携带局部几何与单一最终 `Affine2D`，圆角与描边继续走局部 SDF；CPU/GPU 保持既有容差一致，GPU scissor 仅作保守优化；不改变 GPU uniform/storage 布局、`UNIFORM_SIZE` 或 shader 矩阵分支。
- 文档统一升至 `1.19`，保留 `1.18` 历史基线说明与真实旧验证记录；不得继续把受限二维 `matrix` 列为未支持非目标，但 `matrix3d`、三维/透视、百分比、`calc()`、`clip-path`、动画、完整 CSS transform、grid、文本测量、增量布局、运行期 CSS/几何解析、新依赖、`unsafe`、JIT 与 tracing GC 仍为非目标。

## 任务与规格映射

| `tasks.md` | 本计划任务 |
|---|---|
| `1.1`, `1.2`, `4.1` | Task 1：公开矩阵模型、共享归一与列表容量/兼容 |
| `1.3`, `1.4` | Task 2：编译期 `matrix` 六参数语法、展开与夹具 |
| `2.1`, `2.2`, `2.3`, `2.4` | Task 3：仿射映射、列表顺序、单一原点、祖先传播、元数据、包含块与布局隔离 |
| `3.1`, `3.2`, `3.3` | Task 4：精确几何、奇异降级、显示跳过与逆仿射命中 |
| `3.4`, `4.3` | Task 5：显示契约、CPU/GPU、无窗口运行时与垂直切面 |
| `4.1`, `4.2`, `4.3`, `4.4` | Task 6：数值边界、组合奇异与 1.18 全量回归 |
| `5.1` | Task 7：1.19 文档、成熟库评估、夹具迁移与文档守卫 |
| `5.2`, `5.3`, `5.4`, `5.5` | Task 8：ECC 审查、全量验证、真实证据、一致性复核与门禁 |

## Task 1：公开矩阵模型、共享归一与穷尽匹配迁移

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`（仅在需要重导出新符号时同步）
- Modify: `rgui-lang/src/layout.rs`（先补齐新增枚举变体的最小穷尽映射，完整布局契约由 Task 3 验证）
- Modify: workspace 内所有因新增变体而不穷尽的匹配与测试辅助函数，至少包括 `rgui-lang/tests/style_transform_list_api.rs`、`rgui-lang/tests/layout_transform_list_affine.rs`、`rgui-lang/tests/layout_transform_list_geometry.rs`
- Create: `rgui-lang/tests/style_transform_matrix_api.rs`
- Read before first Rust edit: ECC `rust-patterns`、`rust-testing`

**Interfaces:**
- Consumes: 现有 `rgui_lang::{Transform, TransformFunction, TransformList, TransformListError, MAX_TRANSFORM_FUNCTIONS}`、`Style.transform: Option<Transform>` 与既有归一函数。
- Produces: 两个公开 `Matrix` 变体、共享 `pub(crate) fn normalize_transform_matrix_component(value: f32, fallback: f32) -> f32`、矩阵列表项归一与 workspace 全量穷尽匹配迁移。

```rust
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
    Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 },
    List(TransformList),
}

pub enum TransformFunction {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
    Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 },
}
```

- [x] **Step 1: 写公开矩阵 API 的失败测试**

  创建 `rgui-lang/tests/style_transform_matrix_api.rs`，先写入以下可直接编译的断言，覆盖两个公开变体、字段顺序、派生、1/2/8/9 项边界、显式单位/零矩阵、非有限回退、极端钳制、负零归正零与旧四函数兼容：

```rust
use rgui_lang::{
    Transform, TransformFunction, TransformList, TransformListError, MAX_TRANSFORM_FUNCTIONS,
};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn matrix(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> TransformFunction {
    TransformFunction::Matrix { a, b, c, d, tx, ty }
}

#[test]
fn matrix_api_preserves_order_normalizes_and_limits_capacity() {
    assert_transform_traits::<Transform>();
    assert_transform_traits::<TransformFunction>();
    assert_transform_traits::<TransformList>();
    assert_eq!(MAX_TRANSFORM_FUNCTIONS, 8);

    let max_signed = f32::MAX / 4.0;
    let one = TransformList::new(&[matrix(
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -0.0,
        f32::MAX,
    )])
    .expect("single matrix list");
    assert_eq!(
        one.as_slice()[0],
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, max_signed)
    );

    let unit = matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    let zero = matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let eight = TransformList::new(&[
        unit,
        zero,
        matrix(2.0, -0.0, 0.5, 3.0, -0.0, -0.0),
        matrix(1.0, 0.0, 0.0, 1.0, 4.0, -5.0),
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(0.0, 1.0, -1.0, 0.0, 10.0, 20.0),
        matrix(-1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(1.0, 0.0, 0.0, 1.0, -0.0, 0.0),
    ])
    .expect("eight matrix list items");
    assert_eq!(eight.len(), 8);
    assert_eq!(eight.as_slice()[0], unit);
    assert_eq!(eight.as_slice()[1], zero);
    assert!(eight.as_slice()[2..].iter().all(|item| match item {
        TransformFunction::Matrix {
            a,
            b,
            c,
            d,
            tx,
            ty,
        } => [*a, *b, *c, *d, *tx, *ty]
            .iter()
            .all(|component| component.is_sign_positive()),
        _ => false,
    }));

    assert_eq!(TransformList::new(&[]), Err(TransformListError::Empty));
    let nine = [unit; 9];
    assert_eq!(TransformList::new(&nine), Err(TransformListError::TooMany));

    let single = Transform::Matrix {
        a: 2.0,
        b: 0.5,
        c: -0.25,
        d: 3.0,
        tx: 10.0,
        ty: -4.5,
    };
    let copied = single;
    assert_eq!(copied, single);
}
```

Run: `cargo test -p rgui-lang --test style_transform_matrix_api`

Expected: FAIL，编译器报告 `Transform::Matrix` 或 `TransformFunction::Matrix` 以及矩阵列表项尚不存在。

- [x] **Step 2: 最小实现公开变体、共享归一与穷尽匹配**

  在 `rgui-lang/src/style.rs` 新增两个 `Matrix` 变体与 `normalize_transform_matrix_component`：先处理非有限回退，再以 `±(f32::MAX / 4.0)` 钳制，最终将负零归为 `+0.0`。在 `normalize_transform_function` 的矩阵分支按 `a`/`d` 回退 `1.0`、`b`/`c`/`tx`/`ty` 回退 `0.0` 调用共享 helper，并由 `TransformList::new` 保存归一后的矩阵项且保持原顺序、长度与显式单位/零项。在 `rgui-lang/src/layout.rs` 先补矩阵到 `Affine2D { a, b, c, d, tx, ty }` 的最小穷尽映射；同步迁移测试辅助穷尽匹配。旧四函数、`Transform::List` 与 `TransformListError` 不变。

Run: `cargo test -p rgui-lang --test style_transform_matrix_api --test style_transform_list_api`

Expected: PASS，矩阵 API、归一、容量、显式单位/零项、旧列表与穷尽匹配迁移全部通过。

Run: `cargo check --workspace --all-targets --all-features`

Expected: PASS，workspace 无遗漏穷尽匹配或构造错误。

- [x] **Step 3: 复核共享归一无重复实现与无新增依赖**

  Read: `rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`、`rgui-lang/Cargo.toml`、`Cargo.toml`。

  确认 `TransformList::new` 与布局阶段复用同一分量归一 helper，旧四函数归一不变，未引入新 crate、运行期解析器或 `unsafe`。若矩阵归一在两处出现分叉，先在 `style_transform_matrix_api.rs` 增加边界断言，再统一到共享纯函数。

## Task 2：编译期 `matrix(a, b, c, d, tx, ty)` 语法与宏展开

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_matrix_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_matrix_single.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_matrix_list.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_matrix_eight.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_empty_arguments.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_one_argument.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_five_arguments.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_seven_arguments.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_empty_argument.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_trailing_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_double_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_missing_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_unit.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_percent.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_calc.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_nested_parens.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_unclosed.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_extra_token.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_exponent.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_nan.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_infinity.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_uppercase.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_matrix_3d.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_matrix_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_matrix_no_whitespace.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_matrix_ninth.rs` 及 `.stderr`

**Interfaces:**
- Consumes: 现有 `parse_transform_list`、`parse_transform`、`parse_plain_decimal`、现有单函数参数解析器和 1–8 项 ASCII 空白列表规则。
- Produces: `TransformSpec::Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 }`、严格六参数 `matrix` parser、单矩阵发射 `Transform::Matrix`、列表矩阵项发射 `TransformFunction::Matrix`；所有拒绝都在过程宏编译期产生含 `transform` 与 `matrix` 或列表分隔语境的 `syn::Error`。

```rust
enum TransformSpec {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
    Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 },
}
```

- [x] **Step 1: 写合法宏断言与完整编译期拒绝夹具**

  在 `style_transform_matrix_macro.rs` 写入运行时断言：单矩阵为 `Transform::Matrix`；矩阵位于混合列表首、中、尾时为 `Transform::List` 且矩阵项为 `TransformFunction::Matrix`；1 项/2 项/8 项边界、不同 ASCII 空白、参数外围空白、可选符号、小数、显式单位/零矩阵、负零归正零与重复 `transform` 声明（最后一次整体替换）均符合规格。

```rust
use rgui_lang::{style, Transform, TransformFunction, TransformList};

#[test]
fn matrix_macro_expands_single_and_list_items_in_order() {
    let sheet = style! { "
        .single { transform: matrix(1, 0, 0, 1, 10, -4.5); }
        .mixed { transform: translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) rotate(30deg); }
        .zero { transform: matrix(-0, +0.0, 0, 1, -0.0, 0.0); }
        .repeat { transform: matrix(1, 0, 0, 1, 1, 2); transform: matrix(2, 0, 0, 2, 3, 4); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Matrix { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 10.0, ty: -4.5 })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Translate { x: 10.0, y: 0.0 },
                TransformFunction::Matrix { a: 1.0, b: 2.0, c: 3.0, d: 4.0, tx: 5.0, ty: 6.0 },
                TransformFunction::Rotate { degrees: 30.0 },
            ])
            .expect("mixed matrix list")
        ))
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Matrix { a: 2.0, b: 0.0, c: 0.0, d: 2.0, tx: 3.0, ty: 4.0 })
    );
}
```

  同时创建三份 pass 夹具：`style_transform_matrix_single.rs` 断言单矩阵，`style_transform_matrix_list.rs` 断言矩阵位于列表首/中/尾与重复声明，`style_transform_matrix_eight.rs` 断言 8 项含矩阵混合列表。创建上述 22 份 fail 夹具，每份只放一个非法 `style!` 表达式；核心示例：

```rust
// style_transform_matrix_five_arguments.rs
fn main() {
    let _ = rgui_lang::style! {
        ".bad { transform: matrix(1, 0, 0, 1, 10); }"
    };
}

// style_transform_list_matrix_no_whitespace.rs
fn main() {
    let _ = rgui_lang::style! {
        ".bad { transform: matrix(1, 0, 0, 1, 0, 0)translate(10px, 0px); }"
    };
}
```

  `.stderr` 必须由实际 `trybuild` 输出生成并核对：错误定位在 `transform` 值的调用 span，消息含 `transform`，并按类别含 `matrix`、六参数数量、参数语法、括号、函数大小写、`matrix3d` 或列表 ASCII 空白分隔语境；不得接受任何降级值。

Run: `cargo test -p rgui-lang --test style_transform_matrix_macro --test compile_fail`

Expected: FAIL，当前宏不识别 `matrix`，合法单矩阵/列表测试编译失败，新增 fail 夹具的诊断与旧“未知函数”路径不一致。

- [x] **Step 2: 最小实现编译期矩阵 parser 与两种展开**

  在 `rgui-macros/src/css.rs` 为 `TransformSpec` 增加 `Matrix`，将 `matrix` 加入严格小写函数名分派；复用 `parse_plain_decimal` 处理恰好 6 个逗号分隔参数，每个参数先去外围 ASCII 空白，拒绝空项、单位、百分比、`calc()`、指数、非有限值、嵌套或错误括号和额外 token。列表扫描仍要求函数项间至少一个 ASCII 空白且总数 1..=8，矩阵与旧四函数按原位置收入同一有序片段。单矩阵发射 `Transform::Matrix { ... }`；2–8 项列表将矩阵项发射为 `TransformFunction::Matrix { ... }`，其余项仍发射旧 `TransformFunction` 变体，并通过既有 `TransformList::new(&[...]).unwrap_or_else(...)` 展开。更新允许函数名、列表数量与单函数上下文诊断，保留所有旧四函数规则。

Run: `cargo test -p rgui-lang --test style_transform_matrix_macro --test style_transform_macro --test style_transform_rotate_macro --test style_transform_scale_macro --test style_transform_skew_macro`

Expected: PASS，单矩阵与含矩阵列表展开为强类型值，旧四函数和旧列表行为不回归。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，全部新增 pass/fail 夹具与 `.stderr` 精确匹配，所有非法 `matrix` 语法在编译期被拒绝且诊断保留所需语境。

- [x] **Step 3: 核对宏产物不含运行期字符串解析**

  Read: `rgui-macros/src/css.rs`、`rgui-lang/tests/style_transform_matrix_macro.rs`、`tools/rgui-workspace-checks/tests/runtime_dependencies.rs`。

  确认参数仅在过程宏编译期解析，展开结果只包含枚举、字面量、固定数组与 `TransformList::new` 无堆分配构造；不新增运行期解析函数、降级矩阵、`unsafe` 或依赖。若发现 `matrix` 字符串进入生成代码，先在 `style_transform_matrix_macro.rs` 增加失败断言，再回到编译期展开修正。

## Task 3：矩阵仿射、列表顺序、单一原点、祖先传播与布局元数据

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_transform_list_affine.rs`（补充矩阵组合与穷尽匹配回归）
- Modify: `rgui-lang/tests/layout_transform_list_geometry.rs`（仅迁移辅助函数并保持 1.18 用例）
- Create: `rgui-lang/tests/layout_transform_matrix_affine.rs`
- Create: `rgui-lang/tests/layout_transform_matrix_metadata.rs`
- Create: `rgui-lang/tests/layout_transform_matrix_containment.rs`
- Create: `rgui-lang/tests/layout_transform_matrix_isolation.rs`

**Interfaces:**
- Consumes: 已归一 `TransformFunction::Matrix`、`Affine2D::{IDENTITY, translation, after}`、`resolve_transform_origin`、`LayoutNode` 局部几何与父仿射传播。
- Produces: `transform_function_affine` 的矩阵臂 `Affine2D { a, b, c, d, tx, ty }`；`normalized_transform_list` 对单矩阵生成单元素 `TransformList`；`own_visual_affine` 对单矩阵及所有 `Transform::List` 只应用一次 `T(origin) ∘ M ∘ T(-origin)`；仅单个 `Transform::Translate` 直接平移；元数据与旧字段投影符合规格。

```rust
// 内部契约：名称与现有布局辅助保持一致。
fn transform_function_affine(function: TransformFunction) -> Affine2D {
    match function {
        TransformFunction::Translate { x, y } => Affine2D::translation(x, y),
        TransformFunction::Scale { x, y } => Affine2D::scaling(x, y),
        TransformFunction::Rotate { degrees } => Affine2D::rotation_degrees(degrees),
        TransformFunction::Skew { x_degrees, y_degrees } => {
            Affine2D::skew_degrees(x_degrees, y_degrees)
        }
        TransformFunction::Matrix { a, b, c, d, tx, ty } => {
            Affine2D { a, b, c, d, tx, ty }
        }
    }
}

fn own_visual_affine(transform: Option<Transform>, origin: Point) -> Affine2D {
    match transform {
        None => Affine2D::IDENTITY,
        Some(Transform::Translate { x, y }) => Affine2D::translation(x, y),
        Some(transform) => normalized_transform_list(transform).map_or(Affine2D::IDENTITY, |list| {
            Affine2D::translation(origin.x, origin.y)
                .after(transform_list_affine(list))
                .after(Affine2D::translation(-origin.x, -origin.y))
        }),
    }
}
```

- [x] **Step 1: 写矩阵映射、顺序、单一原点与祖先传播失败测试**

  在 `layout_transform_matrix_affine.rs` 写入可执行断言：
  - `matrix_mapping_matches_public_field_formula`：矩阵 `{ a: 2.0, b: 4.0, c: -1.0, d: 0.5, tx: 10.0, ty: -6.0 }` 将 `(2, 3)` 映射为 `(11, 3.5)`，并断言 `local_to_final` 六字段等于输入归一值、`f64` 中间精度无提前 `f32` 舍入漂移。
  - `translate_and_matrix_order_is_non_commutative`：`[Translate(10, 0), Matrix(2, 0, 0, 3, 0, 0)]` 对 `(1, 1)` 得 `(12, 3)`，反向顺序得 `(22, 3)`；矩阵位于列表首/中/尾及旧四函数混合均按 `acc.after(function)` 左折叠。
  - `single_matrix_and_every_list_conjugate_origin_once`：对 `100x60` 节点分别用单矩阵、单项列表、混合列表验证缺省原点 `(50, 30)` 与显式 origin，逐点等于 `T(origin) ∘ M_list ∘ T(-origin)`，并与逐项应用原点的错误结果区分。
  - `ancestor_matrix_propagation_is_parent_after_own`：父节点使用含缩放/旋转/矩阵的列表，子节点使用反射矩阵与 `matrix`/`translate` 混合列表，断言 `local_to_final == parent.local_to_final.after(own)`、映射点与多边形一致。

```rust
let value = Affine2D { a: 2.0, b: 4.0, c: -1.0, d: 0.5, tx: 10.0, ty: -6.0 };
assert_eq!(value.map_point(Point::new(2.0, 3.0)), Some(Point::new(11.0, 3.5)));
```

Run: `cargo test -p rgui-lang --test layout_transform_matrix_affine`

Expected: FAIL，单矩阵与含矩阵列表尚未正确进入布局原点路径或矩阵字段尚未按公式映射。

- [x] **Step 2: 写元数据、存在性、包含块与布局隔离失败测试**

  在 `layout_transform_matrix_metadata.rs` 覆盖：
  - 无 transform 与仅 `transform-origin` 的 `transform_list == None`。
  - 单个 `matrix(...)` 为单元素 `Some(TransformList[Matrix])`，旧标量字段全部回退默认值；单矩阵即使为单位/零矩阵也保持 `Some`。
  - 含矩阵 2–8 项列表精确保留输入顺序、重复项、显式单位/零矩阵；旧字段全部回退 `(0,0)`、`(1,1)`、`0`、`0`、`0`。
  - 程序化 `Transform::List` 单元素列表同样回退旧字段，不因只有一项而投影；祖先 `transform_list` 不累计到后代。
  - 单个旧 `Translate`/`Scale`/`Rotate`/`Skew` 的旧字段投影与 1.18 完全一致。

  在 `layout_transform_matrix_containment.rs` 覆盖：显式单位矩阵、零矩阵与含矩阵列表均因原始 `Style.transform.is_some()` 建立原子层叠上下文并成为绝对/固定包含块候选；仅 `transform-origin` 不建立；混合祖先的未缩放 `content_box` 作为包含块，最终阶段才应用完整矩阵仿射与精确裁剪；无有效 transform 祖先时固定节点继续回退目标视口并重置滚动/位移/裁剪；内部 `z-index` 后代不逃逸原子上下文。

  在 `layout_transform_matrix_isolation.rs` 构造同时含 flex、固定/绝对/相对/粘性、滚动容器、内外边距、`order`、`overflow` 与子树的布局快照；仅添加、移除、重排矩阵，切换单位/奇异矩阵或改 `transform-origin`，断言尺寸、正常流位置、子顺序、`source_path`、滚动范围/偏移、粘性输入、相对偏移与未缩放包含块快照逐项不变，只有最终仿射、多边形、裁剪、可见、显示和命中变化。

Run: `cargo test -p rgui-lang --test layout_transform_matrix_metadata --test layout_transform_matrix_containment --test layout_transform_matrix_isolation`

Expected: 初始 FAIL（若矩阵尚未接入正常化/元数据回退）；元数据与布局隔离契约建立后 PASS。若测试因旧字段投影误读取矩阵而失败，先修投影根因，不得在测试中放宽默认值断言。

- [x] **Step 3: 最小实现布局矩阵接入并复跑焦点与 1.18 布局回归**

  在 `rgui-lang/src/layout.rs` 把 `Transform::Matrix` 与 `TransformFunction::Matrix` 接入现有归一化、函数仿射、列表折叠、自身原点共轭与旧字段投影：单矩阵转单元素列表并走一般原点路径；`Transform::List` 保持所有列表项顺序且无论长度都只做一次原点变换；仅原始单个 `Transform::Translate` 保留直接平移路径；有效 transform、原子上下文、包含块与布局求解继续只读既有样式存在性，不读取矩阵值或最终仿射。

Run: `cargo test -p rgui-lang --test layout_transform_matrix_affine --test layout_transform_matrix_metadata --test layout_transform_matrix_containment --test layout_transform_matrix_isolation`

Expected: PASS，矩阵映射、顺序、单一原点、祖先传播、元数据回退、存在性、包含块与布局隔离全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_list_affine --test layout_transform_list_metadata --test layout_transform_list_isolation --test layout_transform_list_containment --test layout_transform_translate --test layout_transform_scale --test layout_transform_rotate_display --test layout_transform_skew_containment`

Expected: PASS，1.18 单函数、列表、原点、包含块与布局隔离基线不回归。

## Task 4：精确几何、奇异降级、显示跳过与逆仿射命中

**Files:**
- Modify: `rgui-lang/src/layout.rs`（仅当共享最终几何、可见性、显示或命中门控存在矩阵缺口时）
- Create: `rgui-lang/tests/layout_transform_matrix_geometry.rs`
- Create: `rgui-lang/tests/layout_transform_matrix_singular.rs`
- Create: `rgui-lang/tests/layout_transform_matrix_hit.rs`

**Interfaces:**
- Consumes: Task 3 产生的单一最终 `Affine2D`、既有 `ConvexPolygon::{from_rect, transformed, intersection, contains}`、`LayoutNode::{local_border_box, border_polygon, content_polygon, clip_polygon, clip_rect, border_box, visible}`、`LayoutTree::{display_list, hit_test}` 与 `Affine2D::inverse`。
- Produces: 非奇异矩阵复用精确凸几何与逆仿射命中；任何奇异/近奇异/溢出/组合后不可逆节点统一不可见、无命令、不可命中且公开几何有限确定；不新增矩阵专用几何分支。

- [x] **Step 1: 写精确多边形、裁剪、AABB 与边距失败测试**

  在 `layout_transform_matrix_geometry.rs`：
  - 对含旋转、切变、非均匀缩放、反射的矩阵，以及含矩阵混合列表和矩阵祖先，断言 `border_polygon`/`content_polygon` 逐顶点等于本地矩形经 `local_to_final` 映射的凸多边形；`clip_polygon` 等于视口与有效祖先精确凸交；`border_box`/`clip_rect` 仅等于保守 AABB。
  - 对带 `overflow-clip-margin` 的矩阵节点，断言边距先在本地边框盒外扩，再随完整矩阵/祖先仿射变换，不能先变换再做屏幕轴对齐外扩。
  - 断言正面积精确交集、正本地尺寸与非奇异最终仿射共同决定 `visible`；仅 AABB 与视口相交但精确 `clip_polygon` 空时 `visible == false`。

```rust
let expected_border = ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final);
assert_eq!(node.border_polygon, expected_border);
assert_ne!(node.border_polygon, ConvexPolygon::from_rect(node.border_polygon.bounds()));
```

Run: `cargo test -p rgui-lang --test layout_transform_matrix_geometry`

Expected: 若共享几何已完全复用则 PASS，否则 FAIL 于精确多边形、边距本地扩展或可见性使用 AABB；失败时修共享几何根因，不新增矩阵特判。

- [x] **Step 2: 写奇异、近奇异、溢出与组合不可逆失败测试**

  在 `layout_transform_matrix_singular.rs` 分别构造：
  - 零行列式矩阵 `matrix(1, 2, 2, 4, 0, 0)`、`matrix(0, 0, 0, 1, 0, 0)` 与全零矩阵；
  - 行列式落入现有相对奇异阈值的近奇异矩阵，以及六分量有限但映射可导致溢出/非有限的极端矩阵；
  - 列表中含奇异矩阵、两个非奇异矩阵组合后奇异、矩阵与旧函数组合后奇异但直接矩阵非奇异；
  - 节点本身非奇异但与奇异矩阵祖先组合后最终仿射不可逆；零视口或退化裁剪。

  对每种情况断言：`node.local_to_final.inverse().is_none()`；公开 `border_box`/`local_border_box`/`border_polygon`/`content_polygon`/`clip_rect`/`clip_polygon` 所有坐标有限、宽高非负、负零已归正零；`node.visible == false`；`tree.display_list()` 不含该节点颜色/`source_path` 的 `FillRect`/`StrokeRect` 命令；与可见下方节点重叠时 `hit_test` 返回下方节点或 `None` 而非该节点；连续两次 `compute_layout` 的公开结果与命中原语逐项相等且无 panic。

Run: `cargo test -p rgui-lang --test layout_transform_matrix_singular`

Expected: FAIL，若任何矩阵路径产生非有限几何、保留可见/命令/命中，或组合不可逆未走 `inverse() == None` 降级；修复后 PASS。

- [x] **Step 3: 写逆仿射命中与 `stacking_order` 测试**

  在 `layout_transform_matrix_hit.rs` 构造矩阵反射、切变、非均匀缩放、含矩阵列表、矩阵祖先裁剪与重叠兄弟节点，断言 `hit_test` 严格按 `stacking_order` 逆序执行“精确 `clip_polygon` → `local_to_final.inverse()` → 本地边框盒”：精确裁剪内且逆映射落入本地边框盒的点命中；裁剪边界内、逆映射本地盒外的点不命中；AABB 内但精确多边形/裁剪外及裁剪内但边框外均不命中；矩阵边界上的点按现有 `ConvexPolygon::contains` 精确边界语义一致；上层奇异/不可逆节点不遮挡下层可见节点；连续查询结果一致。

Run: `cargo test -p rgui-lang --test layout_transform_matrix_hit --test layout_transform_list_hit --test layout_transform_rotate_display --test layout_transform_skew_display`

Expected: PASS，矩阵精确裁剪/逆仿射命中与 1.18 命中基线一致；若失败先检查共享 `hit_test` 是否误读原始矩阵或 AABB，再修根因。

- [x] **Step 4: 核对显示与几何没有矩阵专用分支**

  Read: `rgui-lang/src/layout.rs` 中 `own_visual_affine`、`visible`/多边形/裁剪求解、显示命令生成与 `hit_test` 段。

  确认矩阵只出现在 `transform_function_affine` 与归一/投影边界，后续几何、显示和命中只消费 `Affine2D`；显示命令仍保存局部 `local_border_box`、单一 `local_to_final`、局部圆角/描边与精确 `Clip.polygon`。若发现按 `Transform::Matrix` 另写几何或命中路径，先在 Task 4 测试补失败断言，再合并回共享最终几何。

## Task 5：显示契约、CPU/GPU、无窗口运行时与垂直切面

**Files:**
- Create: `rgui-graphics-cpu/tests/transform_matrix.rs`
- Create: `rgui-graphics-gpu/tests/transform_matrix.rs`
- Modify: `tools/rgui-workspace-checks/tests/render_consistency.rs`（加入同一矩阵场景的 CPU/GPU 一致性断言）
- Create: `rgui-runtime/tests/transform_matrix.rs`
- Create: `apps/rgui-vertical-slice/tests/transform_matrix_render.rs`
- Read: `rgui-graphics-gpu/src/lib.rs`、`rgui-graphics-gpu/src/shader.wgsl`、`rgui-graphics-core/src/lib.rs`

**Interfaces:**
- Consumes: `LayoutTree::display_list()` 产出的同一 `DisplayList`、`FillRect`/`StrokeRect` 局部几何与单一最终 `affine`、局部 `corner_radius`/`stroke_width` 与精确 `Clip`；`InteractionRuntime` 的无窗口事件与 `ReplaySnapshot`。
- Produces: 矩阵反射/切变/缩放、含矩阵有序列表、精确裁剪、圆角/描边、奇异跳过在 CPU/GPU 既有像素容差内一致的证据；无窗口命中/指针/滚轮/事件重放只消费最终几何；GPU 环境不可用时输出明确 `SKIP` 而不伪造通过；确认无新 GPU uniform/storage 字段或 shader 分支。

- [x] **Step 1: 写 CPU 与 GPU 矩阵渲染、裁剪和局部 SDF 测试**

  在 `rgui-graphics-cpu/tests/transform_matrix.rs` 与 `rgui-graphics-gpu/tests/transform_matrix.rs` 使用同一 `DisplayList` 构造：含矩阵反射与非均匀缩放的填充/描边、含 `matrix` 与 `translate` 顺序不同的列表、矩阵祖先精确凸裁剪、局部圆角与描边宽度、零行列式/溢出/奇异组合命令。断言命令保留局部 `rect`、`corner_radius`、`stroke_width`、单一最终 `affine` 与 `Clip.polygon`；奇异命令不产生像素；精确裁剪外但 AABB 内的像素透明；圆角外像素透明；描边随矩阵在局部 SDF 中变形；CPU 与 GPU 在既有通道容差内一致且 GPU scissor 未截断精确裁剪。

```rust
match GpuRenderer::new() {
    Ok(mut renderer) => {
        let gpu = renderer.render(&list).expect("GPU render");
        let max_diff = cpu.rgba8.iter().zip(&gpu.rgba8)
            .map(|(left, right)| left.abs_diff(*right))
            .max()
            .unwrap_or(0);
        assert!(max_diff <= 3, "matrix CPU/GPU diff was {max_diff}");
    }
    Err(RenderError::GpuUnavailable(reason)) => {
        assert!(!reason.trim().is_empty());
        eprintln!("SKIP GPU transform matrix: explicit GpuUnavailable: {reason}");
    }
    Err(other) => panic!("unexpected GPU error: {other}"),
}
```

  在 `render_consistency.rs` 增加矩阵场景并沿用现有 CPU/GPU 比较与 `GpuUnavailable` 显式 `SKIP` 模式；不得把不可用设备改写为 PASS。

Run: `cargo test -p rgui-graphics-cpu --test transform_matrix`

Expected: PASS 或 FAIL 于共享显示/SDF/裁剪契约缺口；CPU 无设备跳过路径，必须真实渲染并断言。

Run: `cargo test -p rgui-graphics-gpu --test transform_matrix`

Expected: PASS；若环境输出 `GpuUnavailable`，测试显式打印 `SKIP GPU transform matrix` 与真实原因并以非伪装通过状态结束该设备用例。

- [x] **Step 2: 写无窗口运行时交互与事件重放测试**

  在 `rgui-runtime/tests/transform_matrix.rs` 构造含矩阵反射、切变、精确裁剪祖先、显式单位/零矩阵、奇异矩阵节点与重叠兄弟的 `ViewNode<TestEvent>`，通过 `InteractionRuntime::new` 执行指针移动、按下/释放、滚轮与焦点切换。断言运行时与 `LayoutTree::hit_test` 共享同一 `stacking_order`、精确 `clip_polygon` 与逆仿射本地边框盒；AABB 角外与奇异/组合不可逆节点不命中也不消费事件；事件重放比较 messages、focus、layout、display list、scroll offsets 与 hits，逐项一致且不重读原始 `Style`、不重解析矩阵字符串、不重建另一套仿射链。

Run: `cargo test -p rgui-runtime --test transform_matrix`

Expected: PASS；若失败，修共享最终几何/命中输入，不在运行时增加矩阵解析或后端分支。

- [x] **Step 3: 写垂直切面双后端矩阵场景**

  在 `apps/rgui-vertical-slice/tests/transform_matrix_render.rs` 建立含矩阵祖先裁剪、矩阵混合列表圆角块、描边环与奇异隐藏节点的 `LayoutTree`，断言显示命令局部字段与布局节点一致，CPU 渲染预期精确裁剪/圆角/描边/透明采样，并在 GPU 可用时比较双后端既有容差；GPU 不可用时保持与现有 `transform_list_render.rs` 相同的显式 `SKIP` 语义。

Run: `cargo test -p rgui-vertical-slice --test transform_matrix_render`

Expected: PASS；GPU 可用时双后端一致，不可用时只对 GPU 子断言记录真实 `GpuUnavailable`，布局与 CPU 断言仍执行。

- [x] **Step 4: 核对后端零专用字段与零矩阵分支**

  Read: `rgui-graphics-gpu/src/lib.rs`、`rgui-graphics-gpu/src/shader.wgsl`、`rgui-graphics-core/src/lib.rs`、`rgui-graphics-cpu/src/lib.rs`。

  确认 `UNIFORM_SIZE`、uniform/storage 字段与 shader 布局未变；GPU/CPU 不出现 `Transform::Matrix`、`TransformFunction::Matrix` 或矩阵上传分支；两端继续使用局部矩形、单一最终 `Affine2D`、逆仿射局部 SDF 与精确凸半平面。若发现专用分支，先增加失败渲染断言并删除分支、回归共享契约。

## Task 6：数值边界、组合奇异与 1.18 全量回归

**Files:**
- Create: `rgui-lang/tests/layout_transform_matrix_numeric.rs`
- Modify: matrix 与 list 测试中发现的穷尽匹配或数值断言缺口（仅限本变更相关）
- Read: `rgui-lang/tests/ui/fail/clip_not_copy.rs`、`docs/layout-geometry.md` 中 1.18 基线段

**Interfaces:**
- Consumes: `Transform::Matrix` 直接程序化构造值、含非有限/极端/负零分量的 `TransformList`、`Affine2D` 有限钳制与相对奇异阈值、`Clip` 仅 `Clone` 与 `Clip::new(rect)` 旧契约。
- Produces: 1.19 数值安全回归矩阵与 1.18 无变换、单函数、列表、`Clip`、GPU uniform/storage 兼容基线证据。

- [x] **Step 1: 写直接 `Transform::Matrix` 归一、极端与重复布局测试**

  在 `layout_transform_matrix_numeric.rs` 通过 `Style { transform: Some(Transform::Matrix { ... }), ..Style::default() }` 绕过 `TransformList::new` 直接构造矩阵，覆盖：
  - `a`/`d` 为 `NaN`/`±inf` 回退 `1.0`，`b`/`c`/`tx`/`ty` 非有限回退 `0.0`；有限极大/极小钳制 `±(f32::MAX / 4.0)`；所有 `-0.0` 归 `+0.0`，断言归一结果保留显式 `transform_list` 单矩阵项。
  - 有限极端分量导致映射/裁剪溢出时所有公开几何有限、宽高非负、确定且不 panic；重复 `compute_layout` 的节点几何/可见/显示命令/命中原语逐项一致。
  - 列表含 1/2/8 个矩阵及旧函数混合、显式单位/零矩阵、组合后奇异与与祖先组合后奇异均走同一 `inverse() == None` 降级。

```rust
let sheet = StyleSheet::new(vec![class_rule(
    "direct",
    Style {
        transform: Some(Transform::Matrix {
            a: f32::NAN,
            b: f32::INFINITY,
            c: -0.0,
            d: f32::MAX,
            tx: f32::NEG_INFINITY,
            ty: f32::MAX,
        }),
        ..Style::default()
    },
)]);
```

Run: `cargo test -p rgui-lang --test layout_transform_matrix_numeric`

Expected: PASS；任何非有限坐标、负零残留、重复布局差异或 panic 均为 FAIL 并修归一/共享有限输出根因。

- [x] **Step 2: 运行 1.18 变换、列表、裁剪与 API 全量焦点回归**

Run: `cargo test -p rgui-lang --test style_model --test style_transform --test style_transform_macro --test style_transform_rotate_macro --test style_transform_scale_macro --test style_transform_skew_macro --test style_transform_list_api --test style_transform_list_macro --test style_transform_matrix_api --test style_transform_matrix_macro`

Expected: PASS，旧单函数/列表语法、矩阵公开 API 与宏展开全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_translate --test layout_transform_scale --test layout_transform_rotate_display --test layout_transform_rotate_numeric --test layout_transform_skew_display --test layout_transform_skew_numeric --test layout_transform_skew_containment --test layout_transform_list_affine --test layout_transform_list_metadata --test layout_transform_list_isolation --test layout_transform_list_containment --test layout_transform_list_geometry --test layout_transform_list_clipping --test layout_transform_list_singular --test layout_transform_list_hit --test layout_transform_list_numeric --test layout_transform_matrix_affine --test layout_transform_matrix_metadata --test layout_transform_matrix_containment --test layout_transform_matrix_isolation --test layout_transform_matrix_geometry --test layout_transform_matrix_singular --test layout_transform_matrix_hit --test layout_transform_matrix_numeric`

Expected: PASS，1.18 全部变换/列表语义与 1.19 矩阵语义通过。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，`clip_not_copy.rs` 仍拒绝 `Clip: Copy`、旧全部 pass/fail 夹具保持、新增矩阵语法夹具全部符合预期。

- [x] **Step 3: 运行 CPU/GPU/运行时 1.18 基线焦点回归**

Run: `cargo test -p rgui-graphics-core --test render_contract --test display_list`

Expected: PASS，1.18 `Clip::new(rect)`、显示契约与 `UNIFORM_SIZE` 相关核心契约不回归。

Run: `cargo test -p rgui-graphics-cpu --test transform_list --test transform_matrix`

Expected: PASS，CPU 旧列表与矩阵渲染均通过。

Run: `cargo test -p rgui-graphics-gpu --test transform_list --test transform_matrix`

Expected: PASS；若设备不可用，逐场景输出明确 `GpuUnavailable` 原因，不把不可用改写为通过。

Run: `cargo test -p rgui-runtime --test transform_list --test transform_matrix`

Expected: PASS，1.18 无窗口交互与 1.19 矩阵交互均通过。

## Task 7：`1.19` 文档、成熟库评估、夹具迁移与文档守卫

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `tools/rgui-workspace-checks/tests/transform_list_docs.rs`
- Create: `tools/rgui-workspace-checks/tests/transform_matrix_docs.rs`
- Review/Migrate only if stale: `tools/rgui-workspace-checks/tests/transform_rotate_docs.rs`、`transform_skew_docs.rs`、`runtime_dependencies.rs`、`dependency_policy.rs`
- Modify in Task 8 after real results: `docs/verification.md`

**Interfaces:**
- Consumes: 已批准 `design.md` 的成熟库评估、公开 `Matrix` 模型、六参数语法、归一化、映射公式、列表顺序/单一原点、元数据回退、奇异不变量、后端无变化与 1.18 历史基线。
- Produces: 版本 `1.19` 一致文档与自动守卫；保留 1.18 基线记录，不再把受限二维 `matrix` 描述为未实现，同时明确 `matrix3d` 等剩余非目标；`docs/verification.md` 的 1.19 真实结果仅在 Task 8 全部命令执行后写入。

- [x] **Step 1: 更新四份主文档至 1.19**

  在 `docs/language-subset.md` 记录 `matrix(a, b, c, d, tx, ty)` 严格六参数十进制语法、参数外围 ASCII 空白规则、单位/百分比/`calc()`/指数/非有限值/大小写/`matrix3d`/额外 token/第 9 项拒绝、单矩阵 `Transform::Matrix` 与列表矩阵项 `TransformFunction::Matrix` 展开、显式单位/零矩阵保留。保留 `1.18` 列表语法/迁移历史和全部旧四函数规则。

  在 `docs/layout-geometry.md` 记录字段公式 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`、有限钳制 `±(f32::MAX / 4.0)` 与 `a`/`d` 非有限归 `1.0`、其余归 `0.0`、负零归正零；记录 `F1 ∘ ... ∘ Fn`、`acc.after(function)`、单矩阵与所有 `Transform::List` 只应用一次 `T(origin) ∘ M ∘ T(-origin)`、单 `Translate` 直接路径、`parent ∘ own`、单矩阵/列表旧字段默认投影、原始 `Style.transform.is_some()` 存在性/原子上下文/包含块、精确凸几何、边距本地扩展、奇异不可见/无命令/不可命中、逆仿射命中与局部 SDF。将原“`matrix`/`matrix3d` 未支持”更新为 `matrix3d` 仍未支持，保留 `1.18 已覆盖单节点 1–8 项受限静态列表` 并新增 `1.19 已覆盖...matrix` 说明。

  在 `docs/architecture.md` 记录 `TransformSpec::Matrix` 的编译期解析层、公开固定内联列表矩阵项、布局单一 `Affine2D` 管线、显示/CPU/GPU/runtime 共享最终真值，以及无运行期 CSS 解析器、无 GPU 专用矩阵分支、无新增依赖/`unsafe`。在 `docs/framework-blueprint.md` 的 6.1/6.4 与成熟度/版本表新增 `| 1.19 | 2027-01-01 |` 行，记录受限静态二维 `matrix` 已支持并从剩余非目标移除二维 `matrix`、保留 `matrix3d`/三维/透视/百分比/`calc()`/`clip-path`/动画/完整 CSS transform/grid/文本测量/增量布局/运行期 CSS/几何解析。

- [x] **Step 2: 记录成熟库评估与夹具迁移结论**

  依据已批准 `design.md`，在语言/几何文档记录候选 `euclid`（MPL-2.0）、`kurbo`（Apache-2.0 OR MIT）、`glam`（MIT OR Apache-2.0 OR Zlib）、`nalgebra`（Apache-2.0）、`cssparser`（MPL-2.0）的维护/使用面、许可证与契约契合度，并明确结论：现有 `Affine2D`、精确凸裁剪与过程宏已覆盖需求；通用库不匹配 `f64` 中间精度、相对奇异阈值、有限钳制、编译期展开和无运行期 CSS 解析红线，引入成本高于在现有组合层自研。

  记录夹具迁移：保留 1.18 旧四函数与列表 pass/fail 夹具及其基线；新增 `style_transform_matrix_*` pass/fail 与列表矩阵首/中/尾/第 9 项夹具，不把旧 `skewX`/`skewY`、大写函数、错误列表分隔拒绝夹具删除或放宽；同时把文档守卫中“`matrix` 不支持”的旧断言迁移为仅 `matrix3d` 不支持，并保留历史 `matrix` 列为 1.18 非目标的验证记录。

- [x] **Step 3: 迁移旧文档守卫并新增矩阵文档守卫**

  修改 `transform_list_docs.rs`：保留 1.18 基线断言与 `## 31. 2027-01-01` 历史验证检查；把 `GEOMETRY.contains("`matrix`/`matrix3d`")` 迁移为检查 `matrix3d` 仍为非目标且 `matrix` 不再被归为未支持，并增加 `1.19` 与矩阵支持断言。核对 `transform_rotate_docs.rs`、`transform_skew_docs.rs` 的历史版本断言仍真实，不在文档中删除 1.16/1.17 基线以绕过守卫。

  创建 `tools/rgui-workspace-checks/tests/transform_matrix_docs.rs`，至少断言：

```rust
#[test]
fn version_1_19_documents_matrix_contract_and_migration() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.19"));
        assert!(document.contains("Transform::Matrix"));
        assert!(document.contains("TransformFunction::Matrix"));
        assert!(document.contains("matrix(a, b, c, d, tx, ty)"));
        assert!(document.contains("matrix3d"));
    }
    assert!(GEOMETRY.contains("x' = a*x + c*y + tx"));
    assert!(GEOMETRY.contains("y' = b*x + d*y + ty"));
    assert!(GEOMETRY.contains("T(origin) ∘ M ∘ T(-origin)"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(GEOMETRY.contains("f32::MAX / 4.0"));
    assert!(LANGUAGE.contains("显式单位/零矩阵"));
    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(!GEOMETRY.contains("`matrix`/`matrix3d`"));
    assert!(!LANGUAGE.contains("`matrix` 尚未实现"));
}
```

  同一测试可拆成多个 `#[test]`，但必须覆盖公开模型、六参数语法、归一化、公式、顺序/原点、元数据回退、奇异不变量、成熟库评估、夹具迁移、1.18 基线保留与完整剩余非目标。`docs/verification.md` 的 1.19 段落与 `## 32. 2027-01-01` 断言在 Task 8 写入真实结果后加入并复跑，不得提前填入预期输出。

Run: `cargo test -p rgui-workspace-checks --test transform_matrix_docs --test transform_list_docs --test transform_rotate_docs --test transform_skew_docs`

Expected: PASS（文档契约部分）；若旧断言仍把 `matrix` 列为不支持或四主文档缺少任一关键语义，修正文档与守卫迁移，不删除覆盖来降级。

- [x] **Step 4: 复核依赖与运行时依赖守卫未放宽**

  Read: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`、`tools/rgui-workspace-checks/tests/dependency_policy.rs`、`Cargo.toml`、`rgui-macros/Cargo.toml`、`rgui-lang/Cargo.toml`。

  确认 `rgui-macros` 仍是唯一声明编译期解析依赖的 manifest，`rgui-runtime` 直接依赖仍为 `rgui-lang` 与 `rgui-graphics-core`，运行时闭合无动态引擎/JIT/GC/CSS 解析器，workspace 内部依赖图无环且无新 crate。必要时只更新文档断言，不放宽禁止列表。

## Task 8：ECC 审查、全量验证、真实证据、一致性复核与门禁

**Files:**
- Read: ECC `rust-patterns`、`rust-testing`、`security-review`
- Create after real review: `docs/superpowers/reviews/2027-01-01-layout-transform-matrix-foundation-review.md`
- Create after real consistency audit: `docs/superpowers/reviews/2027-01-01-layout-transform-matrix-foundation-consistency.md`
- Modify after real command results: `docs/verification.md`（新增 `## 32. 2027-01-01` 真实结果段）
- Modify after verified completion: `openspec/changes/layout-transform-matrix-foundation/tasks.md`
- Modify after verified completion: 本计划复选框与顶部执行状态
- Read/record via Delivery Conductor scripts: `.codex/delivery-state.json` 与对应证据文件

**Interfaces:**
- Consumes: Task 1–7 的源码、测试、夹具、文档与真实命令输出；Delivery Conductor `record.py`、`gate.py`、`approve.py`、`verify_evidence.py`、`host_trust.py`。
- Produces: ECC Rust/安全审查闭环、全量真实验证证据、1.19 文档验证段、一致性审计、更新后的任务/计划状态；到达 `delivery_approved` 时停止并等待用户明确批准，不提前归档或宣称最终交付完成。

- [x] **Step 1: 执行 ECC Rust 代码审查与安全审查**

  完整读取 ECC `rust-patterns`、`rust-testing`、`security-review` 并对照本变更审查。重点核查：两个公开枚举新增 `Matrix` 后所有匹配穷尽且旧变体/字段/派生不变；共享矩�阵归一是否先非有限回退再钳制并统一负零，`TransformList::new` 定长数组是否永不越界、未用槽位不泄漏、空/第 9 项拒绝；宏是否全部在编译期严格解析六参数并拒绝单位/百分比/`calc()`/指数/非有限/括号/大小写/`matrix3d`/错误分隔/第 9 项；列表折叠方向是否为 `acc.after(function)`、矩阵是否无特殊重排；单矩阵与所有 `Transform::List` 是否只应用一次原点、仅单 `Translate` 直接路径；旧字段投影是否不从矩阵反推且程序化单元素列表回退默认；有效 transform/原子上下文/包含块是否只读原始 `Some`；精确几何/裁剪/可见/命中是否无 AABB 回退且奇异统一走 `inverse() == None`；显示/CPU/GPU/runtime 是否无矩阵专用分支、无新字段、无运行期解析、无新增依赖/`unsafe`/JIT/GC。每条发现先转成最小失败测试并确认红灯，再修根因、复跑并记录；零发现也记录审查范围、实际命令与结果。创建审查报告。

- [x] **Step 2: 运行完整格式、lint、测试、OpenSpec、垂直切面与元数据验证**

Run: `openspec validate layout-transform-matrix-foundation --strict --no-interactive`

Expected: PASS，退出码 0，9 份 delta specs 与变更结构严格有效。

Run: `cargo fmt --all -- --check`

Expected: PASS，退出码 0，无格式差异。

Run: `cargo clippy --workspace --all-targets --all-features -- -D warnings`

Expected: PASS，退出码 0，无 warning。

Run: `cargo test --workspace --all-features`

Expected: PASS，退出码 0；若 GPU 设备不可用，逐项记录真实 `GpuUnavailable` 与显式 `SKIP`，其余测试必须真实通过，不能把设备不可用写成 GPU 渲染通过。

Run: `cargo test -p rgui-workspace-checks`

Expected: PASS，退出码 0，文档、依赖、渲染一致性、运行时依赖与全部 workspace 守卫通过。

Run: `cargo run -p rgui-vertical-slice -- --backend both`

Expected: 退出码 0；记录 CPU/GPU 实际状态，若当前环境无可用 GPU，记录真实 `GpuUnavailable` 原因与已有显式跳过行为，不宣称 GPU 实机通过。

Run: `cargo metadata --no-deps --format-version 1`

Expected: PASS，退出码 0，workspace 元数据与依赖图可解析且无新增外部依赖。

Run: `git diff --check`

Expected: PASS，退出码 0，无空白错误或冲突标记。

  任一命令失败时先定位根因、增加或修正失败测试复现并修复，再从受影响的最早门禁重跑；不得只重跑单项后声称全量通过。所有真实输出与退出状态在完成后写入验证记录，不提前填写。

- [x] **Step 3: 检查 `target/` 5 GB 硬限制**

Run: `scripts/check-target-size.sh`

Expected: 返回 0，`target/` 不超过 `5,000,000,000` 字节。若返回非零，执行 `cargo clean`，确认 `target/` 满足限制，重新运行受影响构建/测试并再次执行本脚本；脚本返回 0 前不得声称完成或测试通过。

- [x] **Step 4: 写入真实验证记录、更新任务与执行一致性复核**

  仅在全部必需命令真实通过（GPU unavailable 必须逐项记录为环境性显式跳过且 CPU/垂直切面按项目契约完成）后，向 `docs/verification.md` 追加 `## 32. 2027-01-01：受限静态二维 matrix 仿射矩阵基础迭代`，逐项记录实际命令、真实结果、GPU 状态、target 大小、夹具迁移与 1.18 回归结果；随后在 `transform_matrix_docs.rs` 增加 `VERIFICATION.contains("## 32. 2027-01-01")` 与 `1.19` 真实记录断言并复跑 `cargo test -p rgui-workspace-checks --test transform_matrix_docs --test transform_list_docs`。

  更新 `openspec/changes/layout-transform-matrix-foundation/tasks.md` 的 `1.1` 至 `5.5` 为真实完成状态并引用验证证据；只在本计划所有步骤真实完成后勾选本计划复选框并更新顶部执行状态。对照 9 份 delta specs 逐条审计实现、测试断言、文档、成熟库评估、夹具迁移与剩余非目标，创建 `docs/superpowers/reviews/2027-01-01-layout-transform-matrix-foundation-consistency.md`，记录零缺口结论；若有缺口，回到对应 Task 增加失败测试、修复并重跑验证与目标体积检查。

- [x] **Step 5: 记录证据、请求 `delivery_approved` 并停止**

  使用 Delivery Conductor 记录审查报告、真实验证结果、`tasks_updated` 与一致性证据，运行 `python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json` 与 `python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py`，确认一致性审计通过且 hooks 受信。随后运行 `approve.py --gate delivery_approved --request` 生成交互审批请求，向用户展示变更文件、真实验证结果、最终阶段与风险，并给出精确一行审批令牌后立即停止：收到用户明确批准前不归档、不宣称最终交付完成；获批后才按后续门禁完成规格同步、归档与交付收尾。

## Risks / Trade-offs

- **矩阵字段与变换方向混淆**：所有测试直接断言 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`，并同时断言 `local_to_final` 六字段与手算点，不引入转置或列主序歧义。
- **矩阵被误当纯平移而跳过原点**：仅 `Transform::Translate` 保留直接平移路径；单矩阵、程序化单项列表与多函数列表统一走 `T(origin) ∘ M ∘ T(-origin)`，用显式原点与非交换顺序区分。
- **非有限分量造成 `NaN` 传播**：`TransformList::new` 与布局直接构造归一共享 helper；用直接 `Transform::Matrix` 的 `NaN`/`inf`/极大值/负零测试锁定 `a`/`d` 归 `1.0`、其余归 `0.0` 与有限钳制。
- **奇异/近奇异/溢出路径 panic 或误可见**：统一依赖现有 `Affine2D::inverse()` 与共享有限钳制，不增加另一套阈值或几何分支；测试覆盖自身、列表组合、祖先组合、零视口与重复布局确定性。
- **宏放宽语法或漏拒绝**：六参数 parser 复用严格十进制规则，pass/fail 夹具逐项覆盖全部非法形态；`.stderr` 必须包含 `transform` 与 `matrix`/列表分隔语境，不只测试未知函数错误。
- **后端新增矩阵路径导致漂移**：矩阵布局阶段即折叠为单一 `Affine2D`；CPU/GPU/runtime/垂直切面测试共享同一 `DisplayList`，审查明确禁止新增 uniform/storage 字段、shader 分支或矩阵上传格式。
- **文档守卫继续把矩阵列为非目标**：迁移 `transform_list_docs.rs` 的旧断言而非删除守卫，新增 `transform_matrix_docs.rs`，保留 1.18 历史记录并锁定 `matrix3d` 与其余完整非目标。

## Self-Review Checklist

- **Spec coverage:** Task 1–8 覆盖 `tasks.md` 的 `1.1`–`5.5` 与 9 份 delta specs；公开模型、共享归一、严格编译期语法、映射/顺序/单次原点/祖先传播、元数据与布局隔离、精确几何、奇异降级、显示/命中、CPU/GPU/runtime、数值边界、1.18 回归、1.19 文档与交付门禁均有可执行步骤。
- **TDD and evidence:** 每项新契约先声明失败测试或失败夹具与预期失败；对复用共享管线的场景明确要求记录真实 PASS，或在红灯后修根因再复跑。验证结果仅来自后续真实执行。
- **Concrete file and interface coverage:** 新测试文件、pass/fail 夹具、修改路径、公开枚举、共享归一 helper、宏 `TransformSpec::Matrix`、布局映射与文档守卫均明确；无待选方案或未定义接口。
- **Type and naming consistency:** 统一使用 `Transform::Matrix`、`TransformFunction::Matrix`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformList::{new, len, is_empty, as_slice}`、`TransformListError::{Empty, TooMany}`、`LayoutNode.transform_list`、`transform_function_affine`、`transform_list_affine`、`own_visual_affine`、`x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`、`T(origin) ∘ M ∘ T(-origin)` 与 `parent ∘ own`。
- **Gate discipline:** 所有复选框保持 `- [ ]`；不修改已批准规格，不提前实现、提交、推送、归档；本阶段只推进并等待 `plan_approved`，实现完成后只推进到 `delivery_approved` 并等待用户明确批准。
