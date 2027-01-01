# 受限静态二维 transform 列表基础实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. 必须按任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实验证结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不模拟批准、不改写已批准规格、不跳过人工门禁。

> **执行状态：实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。**

**Goal:** 在版本 `1.17` 的受限单函数二维变换、精确凸裁剪与双后端渲染基础上，交付版本 `1.18` 的静态二维 `transform` 列表闭环：公开 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError` 与 `Transform::List`；`style!` 在编译期接受 1 至 8 个 ASCII 空白分隔的 `translate`、`scale`、`rotate`、`skew`；按 `F1 ∘ F2 ∘ ... ∘ Fn` 顺序计算单一自身仿射，对整个列表只应用一次 `transform-origin`，公开仅记录自身规范化列表的 `LayoutNode.transform_list`，并让布局隔离、精确凸几何、奇异降级、逆仿射命中、局部 SDF、CPU/GPU 和无窗口交互继续共享同一最终真值。

**Architecture:** `rgui-lang/src/style.rs` 拥有固定容量 `TransformList`、共享归一化规则和 `Transform` 公开模型；`rgui-lang/src/layout.rs` 只把规范化列表折叠为单一 `Affine2D`，随后围绕一次原点组合为自身视觉仿射，并沿用 `parent ∘ own`、精确多边形、保守 AABB、精确裁剪、显示列表与命中管线。`rgui-macros/src/css.rs` 只做编译期顶层列表扫描并复用现有单函数参数解析器，单函数继续展开旧变体，多函数展开 `Transform::List`。CPU、GPU 与无窗口运行时继续消费同一 `DisplayList` 和最终几何，不增加列表专用后端分支、GPU 字段或运行期解析器。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-graphics-core`、`rgui-lang`、`rgui-macros`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-vertical-slice`、`rgui-workspace-checks`；单元/集成测试、`trybuild` 编译期正反夹具、CPU/GPU 渲染测试、无窗口交互测试与文档检查。零新增 crate、第三方依赖、`unsafe`、运行期 CSS/几何解析器、JIT 或 tracing GC。

**Spec:** `openspec/changes/layout-transform-list-foundation/proposal.md`、`design.md`、`tasks.md`，以及 8 份 delta specs：`layout-transform-list-foundation`、`compile-time-language`、`layout-transform-translate`、`layout-transform-scale-origin`、`layout-transform-rotate-affine`、`layout-transform-containment`、`layout-tree-foundation`、`layout-transform-skew-foundation`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在 `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；本计划所有复选框保持 `- [ ]`。在 `delivery_approved` 前不得提交、推送、归档或宣称最终交付完成；计划步骤不包含任何自动提交操作。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若发现规格冲突，停止并向用户说明，不得静默改写契约。
- 首次修改任何 Rust 源码前完整加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载 ECC `security-review` 并执行 ECC Rust 代码审查。发现问题先用失败测试复现，再修复、复跑并记录。
- 公开 API 精确为 `MAX_TRANSFORM_FUNCTIONS: usize = 8`、四变体 `TransformFunction`、固定数组内联 `TransformList`、`TransformListError::{Empty, TooMany}`、`TransformList::{new, len, is_empty, as_slice}`、`Transform::List(TransformList)`；`Transform`、`TransformFunction`、`TransformList` 保持 `Debug + Clone + Copy + PartialEq`，`TransformListError` 保持 `Debug + Clone + Copy + PartialEq + Eq`。
- `TransformList::new` 拒绝空切片与超过 8 项；合法项保序且不折叠、不去重、不删除显式零或单位项；复用 1.17 归一规则：Translate 非有限分量归 `0.0`，Scale 非有限分量归 `1.0`，Rotate 非有限角归 `0.0` 并规范到 `(-180, 180]`，Skew 非有限角归 `0.0`，有限极端值钳制，负零归 `+0.0`。
- `style!` 仅接受大小写敏感的 `translate`、`scale`、`rotate`、`skew` 调用，1 至 8 项，以至少一个 ASCII 空白分隔；函数名与 `(` 间无空白；禁止逗号、相邻括号、空项、尾随/双逗号、百分比、`calc()`、嵌套/畸形括号、科学计数法、非有限值、错误参数或单位、`skewX`/`skewY` 与第 9 项。单函数展开旧变体，2 至 8 项展开 `Transform::List`；诊断必须包含 `transform` 与对应函数/列表语境。
- 列表自身矩阵固定为 `M_list = F1 ∘ F2 ∘ ... ∘ Fn`，从 `Affine2D::IDENTITY` 开始按顺序执行 `acc = acc.after(function)`，最右侧函数先作用于点。整个列表只应用一次 `transform-origin`：`M_own = T(origin) ∘ M_list ∘ T(-origin)`；缺省原点是本地未缩放边框盒中心，最终链保持 `parent ∘ own`。
- `LayoutNode.transform_list: Option<TransformList>` 只记录节点自身规范化列表，不累计祖先。`Style.transform = None` 时字段为 `None`；单函数成为单元素 `Some`；恰一项时旧标量字段沿用 1.17 规则；2 至 8 项时 `translate=(0.0, 0.0)`、`scale=(1.0, 1.0)`、`rotate=0.0`、`skew_x_degrees=0.0`、`skew_y_degrees=0.0`。
- 有效 transform、原子层叠上下文和绝对/固定包含块候选严格由原始 `Style.transform.is_some()` 判定，覆盖 `Transform::List` 与显式单位/全零列表；仅 `transform-origin` 不建立上下文或候选。列表、原点或祖先仿射不得写回正常流、flex、尺寸、margin/padding、`order`、兄弟分配、滚动范围/偏移、粘性、相对偏移或未缩放包含块。
- 非奇异列表输出有限精确的 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB；`overflow-clip-margin` 先在本地空间扩展再随完整列表变换；`visible` 只接受正本地尺寸、非奇异最终仿射及精确正面积交集，不得使用变形后 AABB。
- 命中严格按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”。任一列表项、组合或祖先传播后奇异/近奇异/溢出/退化时，公开几何有限确定、`inverse() == None`、`visible == false`、无显示命令、不可命中且重复布局一致；不得追加 AABB 回退。
- 显示命令继续携带局部矩形与单一最终仿射；局部圆角/描边 SDF 随列表变形。CPU/GPU 复用逆仿射局部 SDF、全部凸半平面与保守 scissor；不得新增后端特定列表分支、GPU uniform/storage 字段或 shader 布局变化。
- 零新增依赖；保持 `unsafe_code = "deny"`、`Clip` 仅 `Clone`、`Clip::new(rect)`、`DisplayList::fill_rect`/`stroke_rect` 旧签名、既有 `UNIFORM_SIZE` 与只读半平面 storage buffer 兼容。剩余非目标继续包括 `skewX`/`skewY`、百分比/`calc()`、三维、`perspective`、`matrix`/`matrix3d`、`clip-path`、动画、过渡、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe`、JIT 与 tracing GC。

## Coverage Map

| `tasks.md` | 计划任务 |
|---|---|
| `1.1`, `1.2`, `4.1` | Task 1：公开列表模型、归一化与 `Transform::List` 兼容 |
| `1.3`, `1.4` | Task 2：编译期列表语法、诊断与夹具迁移 |
| `2.1`, `2.2`, `2.3`, `2.4`, `4.2` | Task 3：有序仿射、单一原点、元数据、存在性与布局隔离 |
| `3.1`, `3.2`, `3.3`, `4.3`, `4.4` | Task 4：精确实例几何、奇异降级、裁剪、命中与回归 |
| `3.4`, `4.3`, `4.4` | Task 5：显示契约、CPU/GPU、运行时交互与 1.17 基线 |
| `5.1` | Task 6 与 Task 7：1.18 文档、文档守卫与真实验证记录 |
| `5.2`, `5.3`, `5.4`, `5.5` | Task 7：ECC 审查、全量验证、证据、一致性复核与门禁 |

## Task 1：公开列表模型、归一化与 `Transform::List` 兼容

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-lang/src/layout.rs`（仅同步新增枚举变体导致的穷尽匹配，完整布局接入在 Task 3）
- Modify: workspace 内所有穷尽匹配 `Transform` 的源码与测试构造点（以编译器报错清单为准）
- Create: `rgui-lang/tests/style_transform_list_api.rs`
- Read before first Rust edit: ECC `rust-patterns` 与 `rust-testing`

**Interfaces:**
- Consumes: `rgui_lang::{Affine2D, Point}`、现有 `Transform` 四变体与 `Style.transform: Option<Transform>`。
- Produces: `MAX_TRANSFORM_FUNCTIONS`、`TransformFunction`、`TransformList`、`TransformListError`、`Transform::List`；`rgui-lang` 顶层重导出全部新类型与常量；共享的 `pub(crate)` transform 分量归一函数，供列表构造与布局复用。

```rust
pub const MAX_TRANSFORM_FUNCTIONS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransformFunction {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformList {
    functions: [TransformFunction; MAX_TRANSFORM_FUNCTIONS],
    len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformListError {
    Empty,
    TooMany,
}

impl TransformList {
    pub fn new(functions: &[TransformFunction]) -> Result<Self, TransformListError>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[TransformFunction];
}
```

- [x] **Step 1: 写公开 API 的失败测试**

  在 `rgui-lang/tests/style_transform_list_api.rs` 写入以下独立测试：
  - `new_rejects_empty_and_ninth_function`：空切片返回 `Err(TransformListError::Empty)`，9 项返回 `Err(TransformListError::TooMany)`，并断言错误类型可复制比较。
  - `new_preserves_one_two_and_eight_functions`：分别构造 1、2、8 项四函数混合列表，断言 `len`、`!is_empty()`、`as_slice()` 逐项等于输入顺序，复制后与原值 `PartialEq`，未使用槽位不泄漏。
  - `new_normalizes_every_function_without_collapsing`：注入 `NaN`、`±inf`、负零、极大值和旋转超周期值，断言 Translate 非有限归 `(0, 0)`、Scale 非有限归 `(1, 1)`、Rotate 非有限归 `0` 且 `(-180, 180]` 规范化、Skew 非有限归 `0`、有限极端值钳制、负零全归正零；输入 `[Scale(1), Rotate(0), Translate(0)]` 保持三项且顺序不变。
  - `single_variants_and_programmatic_singleton_remain_compatible`：原四变体字段可构造、复制和比较；`TransformList::new(&[Translate { x: 0.0, y: 0.0 }])` 合法且 `Transform::List` 保持 `Copy + PartialEq`。

Run: `cargo test -p rgui-lang --test style_transform_list_api`

Expected: FAIL，编译器报告 `MAX_TRANSFORM_FUNCTIONS`、`TransformFunction`、`TransformList`、`TransformListError` 与 `Transform::List` 尚不存在。

- [x] **Step 2: 最小实现公开类型、归一化与穷尽匹配迁移**

  在 `rgui-lang/src/style.rs` 定义常量、`TransformFunction`、`TransformList`、`TransformListError` 和 `Transform::List`；使用 `[TransformFunction; MAX_TRANSFORM_FUNCTIONS]` 与私有占位值，固定数组无堆分配。将 transform 分量归一逻辑抽成 `pub(crate)` 纯函数并在 `TransformList::new` 中按输入顺序映射，确保 `len`、`as_slice` 与 `PartialEq` 只观察有效前缀。由 `rgui-lang/src/lib.rs` 重导出新 API，并按编译器报错迁移 workspace 内的穷尽匹配与构造点，不改动旧变体名称或字段。

Run: `cargo test -p rgui-lang --test style_transform_list_api`

Expected: PASS，全部公开 API、容量、顺序、复制比较和归一断言通过。

- [x] **Step 3: 验证旧单函数模型与 workspace 编译**

Run: `cargo test -p rgui-lang --test style_model --test style_transform --test style_transform_macro`

Expected: PASS，既有单函数模型、宏和样式回归不因新增变体改变。

Run: `cargo check --workspace --all-targets --all-features`

Expected: PASS，所有 workspace 穷尽匹配与构造点已迁移，无遗漏编译错误。

## Task 2：编译期列表语法、诊断与夹具迁移

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_transform_macro.rs`
- Modify: `rgui-lang/tests/style_transform_rotate_macro.rs`
- Modify: `rgui-lang/tests/style_transform_scale_macro.rs`
- Modify: `rgui-lang/tests/style_transform_skew_macro.rs`
- Create: `rgui-lang/tests/style_transform_list_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_list_two.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_list_eight.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_list_units.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_empty.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_nine.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_no_whitespace.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_trailing_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_double_comma.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_calc.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_malformed_brackets.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_extra_token.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_invalid_function.rs` 及 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_transform_list_invalid_arguments.rs` 及 `.stderr`
- Migrate: `rgui-lang/tests/ui/fail/style_transform_list.rs` 与 `.stderr`
- Migrate: `rgui-lang/tests/ui/fail/style_transform_rotate_multi_function.rs` 与 `.stderr`
- Migrate: `rgui-lang/tests/ui/fail/style_transform_skew_multi_function.rs` 与 `.stderr`

**Interfaces:**
- Consumes: 现有 `parse_transform` 与各单函数参数解析器、`rgui_lang::Transform`、`TransformFunction`、`TransformList`、`MAX_TRANSFORM_FUNCTIONS` 语义。
- Produces: `rgui-macros` 私有顶层列表解析器，返回有序 `Vec<TransformFunctionLiteral>` 并保留函数上下文诊断；1 项发射旧 `Transform::{Translate, Scale, Rotate, Skew}`，2 至 8 项发射 `Transform::List(TransformList::new(&[...]).unwrap_or_else(...))`；参数与数值只走既有编译期解析函数，不新增任何运行期字符串解析路径。

- [x] **Step 1: 写失败宏测试与编译期矩阵**

  在 `style_transform_list_macro.rs` 写入运行时断言：`translate(12px, -4.5px)` 与四个单函数仍为旧变体；`scale(1.5) rotate(45deg) skew(20deg, -10deg)` 为三项有序 `Transform::List`；8 项四函数混合列表、不同数量 ASCII 空白、`translate(0, 0) rotate(0deg)`、`scale(1) skew(0deg, 0deg)`、负零、超周期旋转与同规则重复声明均符合规格，重复声明只保留最后整体值。

  将三份旧“多函数即拒绝”夹具迁移拆分，不得删除覆盖：`style_transform_list.rs` 的合法二函场景迁入 pass；`style_transform_rotate_multi_function.rs` 的合法 rotate 组合迁入 pass；`style_transform_skew_multi_function.rs` 的合法含 skew 组合迁入 pass；对应的非法分隔、逗号、参数、括号和超限场景分别落入新的具体 fail 夹具。所有 `.stderr` 必须断言诊断包含 `transform`，并按出错类别包含 `translate`、`scale`、`rotate`、`skew` 或列表分隔/数量语境。

Run: `cargo test -p rgui-lang --test style_transform_list_macro --test compile_fail`

Expected: FAIL，合法多函数列表当前被旧单函数解析器拒绝，旧 multi-function fail 夹具的预期错误也不再符合新契约。

- [x] **Step 2: 最小实现编译期顶层列表扫描器**

  在 `rgui-macros/src/css.rs` 将 `transform` 解析改为先裁去首尾 ASCII 空白，再从左到右扫描 1..=8 个调用。每个调用先读取严格小写函数名，要求紧跟 `(` 且名称与括号间无空白；按名称分派到既有单函数参数解析器，校验闭合 `)` 后返回一个 `TransformFunction` token 片段。调用之间必须至少有一个 ASCII 空白且不得出现逗号、分号或额外 token；扫描到结尾时若已越过上限，返回包含 `transform` 与列表数量的诊断。空输入、9 项、相邻括号、尾随/双逗号、`calc()`/嵌套括号、错误大小写、`skewX`/`skewY`、错误参数/单位/数值均在宏展开期返回 `syn::Error`，不得发射部分样式。单函数 token 保持旧变体；多函数 token 发射有序 `TransformFunction` 数组并构造 `Transform::List`。

Run: `cargo test -p rgui-lang --test style_transform_list_macro --test style_transform_macro --test style_transform_rotate_macro --test style_transform_scale_macro --test style_transform_skew_macro`

Expected: PASS，合法单函数、1/2/8 项列表、重复声明、空白变体和显式单位列表全部展开为预期强类型值。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，所有迁移后的 pass/fail 夹具与 `.stderr` 诊断匹配，且 `style_transform_list.rs` 不再以“多函数不支持”为由失败。

- [x] **Step 3: 检查生成路径不含运行期解析**

  Read: `rgui-macros/src/css.rs`、`rgui-lang/tests/style_transform_list_macro.rs`、`tools/rgui-workspace-checks/tests/runtime_dependencies.rs`。

  确认宏展开只包含普通 Rust 枚举/数组/结构体构造，参数字符串仅在过程宏编译期读取；无 `unsafe`、无新增依赖、无运行期 CSS 解析或降级值。若发现任何字符串分支留在运行期，先在 `style_transform_list_macro.rs` 增加断言并回到最小实现修正。

## Task 3：有序仿射、单一原点、元数据、存在性与布局隔离

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/src/style.rs`（仅 `pub(crate)` 归一函数所需的可见性/复用）
- Create: `rgui-lang/tests/layout_transform_list_affine.rs`
- Create: `rgui-lang/tests/layout_transform_list_metadata.rs`
- Create: `rgui-lang/tests/layout_transform_list_isolation.rs`
- Create: `rgui-lang/tests/layout_transform_list_containment.rs`

**Interfaces:**
- Consumes: `TransformList` 的规范化项、`Affine2D::{IDENTITY, translation, scaling, rotation_degrees, skew_degrees, after}`、现有 `resolve_transform_origin`、`LayoutNode` 局部几何与父仿射传播字段。
- Produces: 单一列表仿射函数 `fn transform_list_affine(list: TransformList) -> Affine2D`；`fn own_visual_affine(list: Option<TransformList>, origin: Point) -> Affine2D`；`LayoutNode.transform_list: Option<TransformList>`；旧标量变换字段按“恰一项沿用 1.17，多项回退默认值”投影。

```rust
fn transform_function_affine(function: TransformFunction) -> Affine2D {
    match function {
        TransformFunction::Translate { x, y } => Affine2D::translation(x, y),
        TransformFunction::Scale { x, y } => Affine2D::scaling(x, y),
        TransformFunction::Rotate { degrees } => Affine2D::rotation_degrees(degrees),
        TransformFunction::Skew { x_degrees, y_degrees } => {
            Affine2D::skew_degrees(x_degrees, y_degrees)
        }
    }
}

fn transform_list_affine(list: TransformList) -> Affine2D {
    list.as_slice()
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |acc, function| {
            acc.after(transform_function_affine(function))
        })
}
```

- [x] **Step 1: 写失败仿射、原点与祖先传播测试**

  在 `layout_transform_list_affine.rs` 创建以下测试，全部先依赖新 `Transform::List` 布局结果：
  - `translate_rotate_order_differs_and_matches_outer_after_inner`：尺寸 `(100, 60)` 节点分别使用 `translate(10px, 0px) rotate(90deg)` 与 `rotate(90deg) translate(10px, 0px)`；断言两者 `local_to_final` 与 `border_polygon` 不同，且逐点等于手工 `outer.after(inner)` 的最右先作用结果。
  - `mixed_four_function_list_affine_is_left_fold`：断言 `[Translate, Scale, Rotate, Skew]` 的最终矩阵等于从 `IDENTITY` 顺序 `after` 的乘积，且四角映射精确、AABB 只包围不替代精确多边形。
  - `origin_is_applied_once_to_whole_list`：对 `translate(10px, 0px) rotate(90deg) skew(20deg)` 分别测试缺省 `(50, 30)` 与显式 origin；断言 `T(origin) ∘ M_list ∘ T(-origin)` 与公开矩阵一致，不能等于逐函数应用原点的结果。
  - `ancestor_list_chain_is_parent_after_own`：祖先使用 `scale(2, 0.5) rotate(30deg)` 或 `translate rotate` 列表，后代使用反向顺序及单函数；断言 `local_to_final == parent ∘ own`，多边形与逆映射一致。
  - `single_translate_and_singleton_list_preserve_translation_semantics`：单函数 translate 与程序化单元素 Translate 列表均忽略原点得到相同平移；负缩放、负角度与显式单位列表保持有限精确矩阵。

Run: `cargo test -p rgui-lang --test layout_transform_list_affine`

Expected: FAIL，`Transform::List` 尚未进入布局归一/自身仿射路径，相关测试无法得到列表结果或编译失败。

- [x] **Step 2: 写失败元数据、存在性与布局隔离测试**

  在 `layout_transform_list_metadata.rs` 覆盖：缺省与仅 `transform-origin` 的 `transform_list == None`；四类单函数为单元素 `Some` 且旧字段沿用 1.17；2 至 8 项保留顺序/重复/单位项且旧字段精确回退 `(0,0)`、`(1,1)`、`0`、`0`、`0`；显式 `translate(0, 0) rotate(0deg)` 与 `scale(1) skew(0deg, 0deg)` 仍为 `Some` 且自身矩阵为单位；祖先列表不累计到子节点 `transform_list`；重复布局字段逐项一致。

  在 `layout_transform_list_containment.rs` 覆盖：列表 transform（含显式单位/全零）建立原子层叠上下文与绝对/固定包含块候选；仅原点不建立；混合列表祖先的未缩放 `content_box` 作为绝对/固定包含块，最终阶段才应用祖先完整列表仿射与精确裁剪；无有效 transform 祖先时固定节点回退目标视口并重置滚动/位移/裁剪；内部 `z-index` 后代不逃逸原子上下文，显示与命中共享 `stacking_order`。

  在 `layout_transform_list_isolation.rs` 构造同时含 flex、固定/绝对/相对/粘性、滚动容器、内外边距、`order`、不同 `overflow` 与子树的快照；同一几何仅添加、移除、重排列表函数或改变 `transform-origin`，断言尺寸、正常流位置、子顺序、`source_path`、滚动范围/偏移、粘性输入、相对偏移与未缩放包含块快照逐项不变，只有最终仿射、多边形、裁剪、可见、显示和命中变化。

Run: `cargo test -p rgui-lang --test layout_transform_list_metadata --test layout_transform_list_containment --test layout_transform_list_isolation`

Expected: FAIL，`LayoutNode` 尚无 `transform_list`，上下文/包含块与隔离快照测试无法编译或未覆盖新列表存在性。

- [x] **Step 3: 最小实现统一列表仿射、元数据和上下文**

  在 `rgui-lang/src/layout.rs` 以 `Option<TransformList>` 替代或包装旧 `NormalizedTransform`：将单函数转换为单元素规范化列表，将 `Transform::List` 原样保留，`None` 保持 `None`。用 `transform_list_affine` 的 `fold` 生成单一 `M_list`；无 transform 返回 `IDENTITY`；恰一项为 Translate 时保留直接 `translation(x, y)` 的 1.17 等价路径；其余非空列表统一生成 `Affine2D::translation(origin.x, origin.y).after(transform_list_affine(list)).after(Affine2D::translation(-origin.x, -origin.y))`。保持 `apply_visual_geometry` 中最终链为 `parent_affine ∘ base_translation ∘ own_affine`，不读取列表求解任何布局输入。

  在 `LayoutNode` 新增 `pub transform_list: Option<TransformList>`，其值只来自自身原始 transform。由有效列表唯一项投影既有 translate/scale/rotate/skew 标量字段，2 至 8 项投影规格默认值；`has_transform`、层叠上下文、包含块候选与固定边界继续只看原始 `Style.transform.is_some()`，不得查看 `transform_list` 长度或最终矩阵。同步所有 `LayoutNode` 构造与测试字面量。

Run: `cargo test -p rgui-lang --test layout_transform_list_affine --test layout_transform_list_metadata --test layout_transform_list_containment --test layout_transform_list_isolation`

Expected: PASS，顺序、单次原点、祖先链、元数据投影、存在性、原子上下文、包含块与布局隔离断言全部通过。

- [x] **Step 4: 回归 1.17 变换、布局与包含块契约**

Run: `cargo test -p rgui-lang --test layout_transform_translate --test layout_transform_scale --test layout_transform_rotate_affine --test layout_transform_skew_affine --test layout_transform_containment --test layout_transform_clipping`

Expected: PASS，既有单函数、原点、传播、包含块与裁剪无回归；任何失败先补失败断言修根因，不得放宽旧断言。

## Task 4：精确凸几何、奇异降级、裁剪、可见性与命中

**Files:**
- Modify: `rgui-lang/src/layout.rs`（仅在共享几何、裁剪、可见性或命中测试暴露缺陷时做最小修正）
- Create: `rgui-lang/tests/layout_transform_list_geometry.rs`
- Create: `rgui-lang/tests/layout_transform_list_clipping.rs`
- Create: `rgui-lang/tests/layout_transform_list_singular.rs`
- Create: `rgui-lang/tests/layout_transform_list_hit.rs`
- Create: `rgui-lang/tests/layout_transform_list_numeric.rs`

**Interfaces:**
- Consumes: Task 3 输出的单一 `local_to_final`、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 `border_box`/`content_box`/`clip_rect`、`visible`、`stacking_order`、`LayoutTree::display_list` 与 `hit_test`。
- Produces: 覆盖任意非奇异组合和全部奇异/退化降级的列表几何证据；不新增第二套 AABB 命中/可见路径，不改变 `Clip`/`ConvexPolygon` 公共语义。

- [x] **Step 1: 写精确几何、裁剪边距与可见性测试**

  在 `layout_transform_list_geometry.rs` 覆盖：`translate rotate scale skew` 混合列表的 `border_polygon`/`content_polygon` 四角逐点等于本地盒四角经 `local_to_final` 映射；`border_box`/`content_box` 是包含该精确多边形的保守 AABB，翻转/负缩放仍保持非负宽高；祖先混合列表与后代列表的多边形和子节点 `local_to_final` 自洽；重复布局多边形逐项一致且无负零。

  在 `layout_transform_list_clipping.rs` 覆盖：旋转、skew、非均匀缩放和混合列表裁剪祖先的精确凸交集；`overflow-clip-margin` 先在本地边界扩展，再随完整列表和祖先链变换并入精确交集；`clip_rect` 只做保守 AABB；后代位于变形 AABB 角外但位于精确多边形内/外的相反点；`visible` 要求正本地宽高、可逆最终仿射与精确边框/裁剪正面积交集，禁止用变形 AABB 判定。

Run: `cargo test -p rgui-lang --test layout_transform_list_geometry --test layout_transform_list_clipping`

Expected: 若共享管线存在列表路径缺口，先在新增断言上得到 FAIL 再修最小根因；若 1.17 的精确凸管线已完全满足，则记录为真实 PASS 的回归特性测试，不伪造红灯。

- [x] **Step 2: 写奇异、近奇异、极端与确定性测试**

  在 `layout_transform_list_singular.rs` 与 `layout_transform_list_numeric.rs` 覆盖：
  - 列表含 `scale(0)`、两轴零缩放、`skew(45deg, 45deg)`、`skew(30deg, 60deg)`、接近相对奇异阈值的 skew，以及单项都非奇异但组合后奇异的列表。
  - 列表非奇异但与旋转/非均匀/负缩放/极端祖先组合后落入相对奇异阈值、映射溢出或凸多边形退化的场景。
  - 对每类断言公开 `local_to_final` 与所有多边形/AABB/裁剪分量有限、负零归正、`local_to_final.inverse().is_none()`、`visible == false`、`display_list` 不含该节点命令、命中不会返回该节点，重叠普通节点仍可命中下方可见节点或返回空；连续布局与命中两次逐项一致且无 panic。
  - 对合法列表注入非有限/极端函数、极端原点、零视口与多层嵌套裁剪，断言归一边界、宽高非负、公开几何有限且可重复。

Run: `cargo test -p rgui-lang --test layout_transform_list_singular --test layout_transform_list_numeric`

Expected: FAIL 于任何仍将奇异列表视为可见、保留命令、落入 AABB 判定或输出非有限几何的断言；否则记录为共享奇异管线的 PASS 回归证据。

- [x] **Step 3: 写精确命中顺序与边界测试**

  在 `layout_transform_list_hit.rs` 覆盖：重叠节点按 `stacking_order` 逆序命中；每一步严格先查精确 `clip_polygon`，再 `local_to_final.inverse()`，再本地边框盒；覆盖混合四函数顺序、反向顺序、负缩放、非均匀缩放、祖先裁剪、AABB 角外点、精确多边形/裁剪边界内外点、局部边框边界点与奇异节点；断言 `translate(10px, 0px) rotate(90deg)` 与反向列表命中区域不同且各自映射回正确本地框；显式单位列表按最终单位矩阵命中；零尺寸、奇异或不可逆节点不可命中。

Run: `cargo test -p rgui-lang --test layout_transform_list_hit`

Expected: 若列表接入后命中路径有遗漏则新增断言 FAIL；否则 PASS，并确认没有新增 AABB 命中回退路径。

- [x] **Step 4: 复跑既有精确几何、命中和奇异基线**

Run: `cargo test -p rgui-lang --test layout_transform_rotate_affine --test layout_transform_rotate_clipping --test layout_transform_rotate_numeric --test layout_transform_skew_affine --test layout_transform_skew_clipping --test layout_transform_skew_hit --test layout_transform_skew_numeric --test hit_testing`

Expected: PASS，1.17 单函数的精确多边形、裁剪、奇异降级、命中顺序与边界不回归。

## Task 5：显示契约、CPU/GPU、运行时交互与完整回归矩阵

**Files:**
- Read/verify only unless a real list-specific defect is reproduced: `rgui-graphics-core/src/geometry.rs`、`rgui-graphics-cpu/src/lib.rs`、`rgui-graphics-cpu/src/raster.rs`、`rgui-graphics-gpu/src/lib.rs`、`rgui-graphics-gpu/src/shader.wgsl`
- Create: `rgui-graphics-cpu/tests/transform_list.rs`
- Create: `rgui-graphics-gpu/tests/transform_list.rs`
- Create: `rgui-runtime/tests/transform_list.rs`
- Create: `apps/rgui-vertical-slice/tests/transform_list_render.rs`
- Modify: `rgui-runtime/src/input.rs` 与 `rgui-runtime/src/runtime.rs` 仅在测试复现真实共享几何消费缺陷时最小修正
- Read/verify no architectural drift: `tools/rgui-workspace-checks/tests/render_consistency.rs`、`tools/rgui-workspace-checks/tests/runtime_dependencies.rs`

**Interfaces:**
- Consumes: `LayoutTree::display_list()` 生成的 `DisplayList`，每条 `FillRect`/`StrokeRect` 的局部几何、单一 `affine`、`radius`、`stroke_width` 与精确 `Clip`。
- Produces: 不新增后端列表分支、GPU uniform/storage 字段或 shader 布局变化的证据；CPU/GPU 在既有像素容差内一致；无窗口指针、滚轮和事件重放只消费最终几何、`visible`、`stacking_order` 与 `Clip`。

- [x] **Step 1: 写显示列表与双后端失败/特性测试**

  在 `rgui-graphics-cpu/tests/transform_list.rs` 与 `rgui-graphics-gpu/tests/transform_list.rs` 构造同一个含单函数、顺序相关混合列表、负缩放/反射、非均匀缩放、旋转/skew 祖先精确裁剪、局部圆角与描边宽度的 `DisplayList`，并额外加入零缩放、单项奇异 skew 与组合奇异命令以验证跳过。断言命令携带的局部矩形、最终 `affine` 与 `Clip` 字段与布局输出完全一致；映射角点等于 `border_polygon` 而非 AABB；奇异/不可逆命令不渲染；GPU 测试若因环境输出 `GpuUnavailable`，必须显式记录真实原因并保持同一断言集可由可用设备执行，不得伪造 GPU 通过。

  在 `apps/rgui-vertical-slice/tests/transform_list_render.rs` 添加双后端可运行的列表场景，比较 CPU 与 GPU 像素输出在项目既有容差内一致，并检查精确裁剪边缘、圆角、描边与透明区域形状。

Run: `cargo test -p rgui-graphics-cpu --test transform_list`

Expected: 若列表显示或精确裁剪消费有缺口则 FAIL；若共享契约直接成立则 PASS 并保留为双后端回归测试。

Run: `cargo test -p rgui-graphics-gpu --test transform_list`

Expected: PASS；或测试输出明确的 `GpuUnavailable` 状态及真实原因，禁止将其改写为 PASS。

- [x] **Step 2: 写运行时交互与事件重放测试**

  在 `rgui-runtime/tests/transform_list.rs` 使用含顺序相关列表、显式单位列表、负缩放、旋转/非均匀祖先裁剪与重叠兄弟的布局，执行无窗口命中、指针路由、滚轮目标与事件重放。断言运行时与 `hit_test` 共享同一 `stacking_order`、精确 `clip_polygon` 和逆仿射本地边框盒结果；AABB 角外不可命中；奇异/组合不可逆节点不可命中且不消费事件；事件重放不重读原始 `Style`、不重新解析/排序列表、不重建仿射链。

Run: `cargo test -p rgui-runtime --test transform_list`

Expected: PASS；若失败，确认缺陷位于共享最终几何消费而非增加运行时列表解析或后端分支。

- [x] **Step 3: 校验 GPU 布局与无后端专用分支红线**

  Read: `rgui-graphics-gpu/src/lib.rs`、`rgui-graphics-gpu/src/shader.wgsl`、`rgui-lang/src/layout.rs` 的显示命令生成段。

  确认 GPU 继续使用既有 `UNIFORM_SIZE`、局部矩形、单一最终 `Affine2D`、逆仿射局部 SDF、精确 `Clip.polygon` 全部凸半平面与保守 scissor；没有 `TransformList` 上传格式、后端专用列表匹配、额外 uniform/storage 字段或 shader 布局变化。若出现任一情况，先在 CPU/GPU/runtime 测试中增加失败断言并移回共享最终几何实现。

- [x] **Step 4: 运行 1.17 全量焦点回归与 API 回归**

Run: `cargo test -p rgui-lang --test style_transform_list_api --test layout_transform_list_affine --test layout_transform_list_metadata --test layout_transform_list_isolation --test layout_transform_list_containment --test layout_transform_list_geometry --test layout_transform_list_clipping --test layout_transform_list_singular --test layout_transform_list_hit --test layout_transform_list_numeric`

Expected: PASS，1.18 新增列表 API、语法结果、仿射、元数据、隔离、精确几何、奇异与命中矩阵全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_translate --test layout_transform_scale --test layout_transform_rotate_display --test layout_transform_rotate_numeric --test layout_transform_skew_display --test layout_transform_skew_numeric --test layout_transform_skew_containment --test style_skew_api --test style_rotate_affine_api --test style_scale_origin`

Expected: PASS，1.17 无变换/单函数、`Clip`、局部 SDF、精确裁剪、GPU 兼容与旧字段基线不回归。

## Task 6：1.18 文档、成熟度表与文档守卫

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`（6.1/6.4 节及成熟度/版本表）
- Create: `tools/rgui-workspace-checks/tests/transform_list_docs.rs`
- Read for consistency: `openspec/changes/layout-transform-list-foundation/design.md` 的成熟库评估与测试迁移策略

**Interfaces:**
- Consumes: Task 1–5 实际实现的公开 API、语法、矩阵顺序、元数据、奇异/裁剪/命中/双后端契约与夹具迁移清单。
- Produces: 版本 `1.18` 一致文档和自动文档守卫；`docs/verification.md` 的真实结果段落在 Task 7 命令全部执行后追加，不得提前填写预期输出。

- [x] **Step 1: 更新语言、几何、架构与蓝图至 1.18**

  在 `docs/language-subset.md` 记录 1 至 8 项空白分隔语法、函数名/括号规则、允许的四函数及其严格参数规则、空列表/第 9 项/逗号/相邻括号/`calc()`/大小写/`skewX`/`skewY` 拒绝、单函数旧变体与多函数 `Transform::List` 展开、显式单位保留和全量剩余非目标。在 `docs/layout-geometry.md` 记录 `F1 ∘ ... ∘ Fn`、`acc.after(Fi)`、整个列表单次 `transform-origin`、`parent ∘ own`、`transform_list` 与旧字段投影、精确凸多边形/保守 AABB、边距本地扩展、精确可见性、逆仿射命中、奇异降级与 CPU/GPU 共享管线。

  在 `docs/architecture.md` 记录固定内联 `TransformList`、宏编译期解析层、布局单一最终仿射与显示/命中/双后端数据流，确认无运行期解析和新增依赖。在 `docs/framework-blueprint.md` 更新 6.1/6.4 节与成熟度/版本表至 `1.18`，记录受限列表已支持，并从剩余非目标移除受众多函数列表；保留其余非目标。

- [x] **Step 2: 记录成熟库评估与夹具迁移**

  依据已批准 `design.md`，在对应语言/架构文档简明记录候选 `euclid`、`kurbo`、`glam`、`nalgebra`、`cssparser` 的许可证、维护、使用面和与固定内联/编译期/无运行期解析红线的契合度，以及选择在现有 `Affine2D` 与过程宏上自研组合层的原因；记录旧 `style_transform_list`、`style_transform_rotate_multi_function`、`style_transform_skew_multi_function` 拒绝夹具的迁移拆分方式，不得表述为直接删除。

- [x] **Step 3: 添加文档守卫并运行**

  创建 `tools/rgui-workspace-checks/tests/transform_list_docs.rs`，断言上述四份文档包含 `1.18`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformList`/`Transform::List`/`transform_list`、空白分隔上限、顺序与单次原点、奇异/精确裁剪/局部 SDF/CPU-GPU 兼容、成熟库评估、夹具迁移与完整剩余非目标；断言不再把受限多函数列表描述为未实现。验证记录相关断言在 Task 7 添加真实验证段后补齐并复跑。

Run: `cargo test -p rgui-workspace-checks --test transform_list_docs`

Expected: PASS（Task 6 范围）；若仍断言存在已过时“多函数列表不支持”表述，修正文档而不是降低守卫要求。

## Task 7：ECC 审查、全量验证、真实证据、一致性复核与门禁

**Files:**
- Read: ECC `security-review` 与 Rust 审查技能
- Create after real results: `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-review.md`
- Create after real consistency audit: `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-consistency.md`
- Modify after real command results: `docs/verification.md`（新增下一编号章节，记录 1.18 真实命令与结果）
- Modify after completion: `openspec/changes/layout-transform-list-foundation/tasks.md`
- Modify after completion: 本计划复选框与顶部执行状态
- Read/record via Delivery Conductor scripts: `.codex/delivery-state.json` 与证据文件

**Interfaces:**
- Consumes: Task 1–6 的源码、测试、夹具、文档和真实输出；Delivery Conductor `record.py`、`gate.py`、`approve.py`、`verify_evidence.py`、`host_trust.py`。
- Produces: ECC Rust/安全审查闭环、全量验证真实证据、一致性审计、更新后的任务/计划状态；到达 `delivery_approved` 时停止等待用户批准，不提前归档或宣称最终交付完成。

- [x] **Step 1: 执行 ECC Rust 代码审查与安全审查**

  完整读取 ECC `rust-patterns`、`rust-testing`、`security-review` 相应技能说明并对照变更执行审查。重点核查：`TransformList` 私有定长数组是否可能越界、未使用槽位是否泄漏、空/超限与归一是否覆盖负零/非有限/极端值；`Transform` 新增变体后所有匹配是否穷尽；宏对 ASCII 空白/逗号/相邻括号/嵌套括号/科学计数法/大小写/`skewX`/`skewY`/9 项是否全部在编译期拒绝且诊断可定位；`acc.after` 折叠方向和单次原点是否无重排；`transform_list` 是否只记录自身；布局隔离是否没有写回；精确裁剪/可见/命中是否没有 AABB 回退；奇异/近奇异/溢出是否统一降级；显示、CPU、GPU、runtime 是否无列表专用分支、无新增字段、无运行期解析、无新增依赖/unsafe。

  将每条审查发现先转成最小失败测试并确认红灯，再修复根因、复跑对应焦点测试；零发现也要在审查报告记录检查范围、命令与结果。创建 `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-review.md` 记录真实发现/修复/复跑证据。

- [x] **Step 2: 运行全部格式、静态分析、测试与双后端验证**

  依次执行并保存真实结果，不跳项、不合并输出伪造通过：

```bash
openspec validate layout-transform-list-foundation --strict --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
```

Expected: OpenSpec strict 校验通过；`fmt` 与 `clippy -D warnings` 零错误零告警；整个 workspace 全部测试 PASS；workspace checks（含新 `transform_list_docs`）PASS；垂直切面双后端实际执行通过，若 GPU 输出显式 `GpuUnavailable` 则原样记录真实状态与原因；metadata 与 diff check 返回 0。任一命令失败时先定位根因、用测试复现并修复，再从头复跑受影响门禁。

- [x] **Step 3: 检查 `target/` 5 GB 硬限制**

Run: `scripts/check-target-size.sh`

Expected: 返回 0。若返回非零（超过 `5,000,000,000` 字节），执行 `cargo clean`，重新确认 `target/` 满足限制，再按需要重跑受影响构建/验证并再次执行脚本；在脚本返回 0 前不得声称完成或测试通过。

- [x] **Step 4: 写入真实验证记录、更新任务与一致性复核**

  仅在所有必需命令真实通过（或明确记录环境性 GPU unavailable 且 CPU/垂直切面按项目契约完成）后，向 `docs/verification.md` 追加下一编号的 `2027-01-01：受限静态二维 transform 列表基础迭代` 段落，逐条记录实际命令、真实结果、GPU 状态与 target 大小。更新 `openspec/changes/layout-transform-list-foundation/tasks.md` 的 `1.1` 至 `5.5` 为真实完成状态并引用证据；更新本计划已完成步骤与顶部状态。不得把未执行命令或预期输出写成结果。

  对照 8 份 delta specs 逐条审计实现、测试断言、文档、夹具迁移与非目标，创建 `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-consistency.md`，记录零缺口结论；若有缺口，回到对应 Task 增加失败测试、修复并重跑 Step 2–3。

- [x] **Step 5: 记录证据、请求 `delivery_approved` 并停止**

  使用 Delivery Conductor 记录审查报告、真实验证输出、`tasks_updated` 与 consistency 证据，运行 `verify_evidence.py --state .codex/delivery-state.json` 与 `host_trust.py`，确认一致性审计通过且 hooks 受信。随后运行 `approve.py --gate delivery_approved --request` 生成交互审批请求。向用户展示变更文件、真实验证结果、最终阶段与风险，并给出精确一行审批令牌后立即停止：收到用户明确批准前不归档、不宣称最终交付完成；获批后才按门禁同步规格、归档并完成交付收尾。

## Risks / Trade-offs

- **列表折叠方向易混淆**：统一通过 `fold(IDENTITY, |acc, f| acc.after(f))` 和 `translate rotate` / 反向顺序精确点测试锁定 `F1 ∘ ... ∘ Fn`，避免视觉描述与实际相乘顺序漂移。
- **原点可能被逐函数应用**：只保留一个 `T(origin) ∘ M_list ∘ T(-origin)` 公式，并用含平移与线性函数的混合列表断言区分单次原点与逐项原点。
- **新增 `Transform::List` 破坏下游穷尽匹配**：Task 1 立即用 `cargo check --workspace --all-targets` 暴露并迁移全部构造/匹配，旧变体与字段保持不变。
- **多函数旧标量字段可能误导上下文判定**：上下文、包含块与固定边界只读原始 `Style.transform.is_some()`，`transform_list` 只作公开规范化元数据，多函数旧字段严格回退默认值。
- **组合后奇异/近奇异可能导致非有限或 AABB 误判**：全部走既有 `Affine2D` 相对奇异阈值、精确凸交集与有限钳制，新增列表专项奇异/极端/重复布局测试；不引入 AABB 回退。
- **后端出现列表分支导致语义漂移**：布局只输出一个最终 `Affine2D`；CPU/GPU/runtime 继续消费同一显示契约，审查明确禁止新增 GPU 字段、storage 格式与 shader 列表分支。
- **文档或夹具被“简化删除”**：旧 multi-function 拒绝夹具迁移为合法 pass 与具体非法 fail 矩阵，文档守卫 + consistency 审计防止丢失语法拒绝覆盖或把已支持列表继续列为非目标。

## Self-Review Checklist

- **Spec coverage:** Task 1–7 覆盖 `tasks.md` 的 `1.1`–`5.5` 与 8 份 delta specs；公开模型、语法矩阵、顺序/单次原点、元数据、存在性/包含块/布局隔离、精确凸几何、奇异降级、裁剪/可见/命中、显示/CPU/GPU/runtime、1.17 回归、文档迁移与门禁均有明确步骤与验证命令。
- **TDD and evidence:** 每项新契约先声明失败测试/夹具与预期失败；对复用既有共享管线的场景明确要求真实记录 PASS 或先修根因，不伪造失败/通过；验证结果只来自后续真实执行。
- **Placeholder scan:** 计划不保留待定 API、未定义类型、待替换测试骨架或“以后补”实现；新文件、测试主题、接口、命令与预期结果均明确。
- **Type and naming consistency:** 统一使用 `MAX_TRANSFORM_FUNCTIONS`、`TransformFunction::{Translate, Scale, Rotate, Skew}`、`TransformList::{new, len, is_empty, as_slice}`、`TransformListError::{Empty, TooMany}`、`Transform::List`、`LayoutNode.transform_list`、`transform_list_affine` 与 `own_visual_affine`；没有第二套列表模型、字段或运行期解析路径。
- **Gate discipline:** 所有复选框保持 `- [ ]`，不修改已批准规格，不提前提交/推送/归档；实现完成后仅推进到 `delivery_approved` 并等待用户明确批准。
