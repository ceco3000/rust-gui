# 布局约束与单行 Flex 基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 必须在 `plan_approved` 通过后，使用 `superpowers:subagent-driven-development`（推荐）或 `superpowers:executing-plans` 按任务逐步实施。步骤使用复选框（`- [ ]`）跟踪。每个任务先写失败测试，再写最小实现并复跑验证；本仓库未获用户明确要求时不得执行 `git commit`、创建分支或推送。

**Goal / 目标：** 在现有像素布局与布局树基础上增加统一四边 `margin`、`min/max` 尺寸约束、`flex-grow`/`flex-shrink`/`flex-basis`、`justify-content` 与 `align-items`，形成确定性的单行 flex 子集；缺省新属性时旧布局坐标、显示列表、命中、组件与 CPU/GPU 渲染结果保持不变。

**Architecture / 架构：** 样式模型扩展位于 `rgui-lang/src/style.rs` 并由 `rgui-lang/src/lib.rs` 重导出三个公开枚举；编译期解析位于 `rgui-macros/src/css.rs`，只接受静态子集并拒绝非法声明，不生成运行期解析器。布局求解位于 `rgui-lang/src/layout.rs`，在不改变公开 API 的前提下，引入内部归一化约束、子项度量与两个纯函数阶段：主轴基准/自由空间/grow-shrink 冻结迭代求解，以及交叉轴 stretch 与 `align-items` 定位。最终 `border_box` 仍交给现有递归建树链路，`LayoutTree` 仍是绘制与命中共享的唯一几何真值。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`/`rgui-macros`/`rgui-graphics-core` 与 CPU/GPU 离屏渲染验证；不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-constraints-flex-foundation/proposal.md`
- `openspec/changes/layout-constraints-flex-foundation/design.md`
- `openspec/changes/layout-constraints-flex-foundation/specs/layout-constraints-flex/spec.md`
- `openspec/changes/layout-constraints-flex-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-constraints-flex` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏或 `Cargo.toml`。
- **规格算术勘误（按正确公式实施）：** 已批准 `spec.md` 中“多子项使用 space-between 与 space-evenly”场景存在笔误。容器内容宽 `300px`、三个外框宽各 `50px`、`gap: 10px` 时，初始自由空间为 `300 - 150 - 20 = 130px`；正确结果应为 `space-between` 每对相邻外框额外间距 `130 / (3 - 1) = 65px`，`space-evenly` 均分额外间距 `130 / (3 + 1) = 32.5px`，基础 `gap: 10px` 始终保留。计划、实现与测试按 `65px` / `32.5px` 执行；不得静默修改已批准 OpenSpec 文件（否则 `spec_approved` 摘要失效），如确需修订规格必须重新走审批流程。
- `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`；程序化样式中 `NaN`、正负无穷、负值归一化为 `0.0`，极大有限值钳制到 `MAX_LAYOUT_EXTENT`；显式非法 `max-*` 归一化为 `0.0`，不得静默当作无上限。
- 缺省语义：`margin`/`min-width`/`min-height` 为 `0px`；`max-width`/`max-height` 无上限；`flex-grow = 0`；`flex-shrink = 0`（兼容裁决，不同于 CSS 默认 `1`）；`flex-basis = auto`；`justify-content = flex-start`；`align-items = stretch`。
- `min/max` 为闭区间，`max < min` 时 `min` 优先；`outer_size = border_size + 2 * margin`；`gap` 位于相邻子项外框之间；`margin` 不进入 `content_box`，也不参与 grow/shrink 权重。
- 根节点 `margin = m`：边框原点为 `(m, m)`；未显式尺寸时自动尺寸为 `max(0, target_axis - 2 * m)` 后再应用 min/max；显式尺寸直接应用 min/max，不再扣减 margin；`clip_rect` 保持完整视口。
- 主轴基础值优先级：`flex-basis: Px` > 显式主轴尺寸 > 递归固有主轴尺寸 > 应用主轴 min/max。自由空间 = `container_content_main - gap * (child_count - 1) - sum(child_outer_main)`。
- 正自由空间按 `flex-grow` 分配；负自由空间仅对 `flex-shrink > 0` 项按 `flex-shrink * 初始假设主轴边框尺寸` 加权收缩；命中 min/max 后冻结，剩余空间继续分配给未冻结项；迭代上限为子项数量；权重全为 0 时保留尺寸与溢出。
- `justify-content` 支持六种模式；非正自由空间按 `flex-start`/`flex-end`/`center` 回退；`space-between` 单子项等价 `flex-start`；`space-around`/`space-evenly` 单子项等价居中；相邻项始终保留基础 `gap`。
- `align-items` 仅 `Stretch` 且子项无显式交叉尺寸时拉伸：`max(0, container_content_cross - 2 * margin)` 后再应用交叉轴 min/max；被 `max` 钳小的 stretch 项保持交叉轴起点对齐；显式交叉尺寸不拉伸；非 stretch 按外框定位；允许有限负坐标，不产生负宽高，不新增父容器裁剪。
- 不实现：百分比、`em`/`rem`/`calc()`、`auto` 外边距/约束、`flex-wrap`、`grid`、定位、`order`、`align-self`、`align-content`、基线对齐、`box-sizing`、容器溢出裁剪、滚动、RTL、文本/图片固有尺寸、DPI/亚像素取整、增量布局、新布局 crate。
- 保持 `unsafe_code = "deny"`；不引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。
- 第一次修改 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后执行 ECC Rust 审查与 `security-review`，关闭全部发现并记录中文审查报告。
- 所有新增公开构造方法与无副作用查询方法必须带 `#[must_use]`。
- 所有文档、计划、审查与验证记录使用简体中文；API 名称、命令、路径、错误原文与 JSON 键保持原样。
- 当前项目无网页、无原生窗口，只有离屏 CPU/GPU 渲染器；UI 证据以真实 CPU/GPU 渲染器生成的桌面与移动目标尺寸 PNG 为准，不伪造浏览器截图，未来新增原生窗口/Web 预览后再切 Chrome CDP。本轮 `design_change = false`，不新增视觉设计。
- 不手工编辑 `.codex/delivery-state.json`，不自行记录、伪造或模拟用户批准；审批只通过 Delivery Conductor 的交互式审批脚本完成。交付门禁 `delivery_approved` 通过前不得归档 OpenSpec；未经用户另行明确要求不得提交、推送、创建分支或发布。

## File Structure

| 路径 | 责任 |
|---|---|
| `rgui-lang/src/style.rs` | 新增 `JustifyContent`、`AlignItems`、`FlexBasis` 与 `Style` 十个字段；扩展 `Style::apply_over` |
| `rgui-lang/src/lib.rs` | 重导出三个新增枚举与现有 `Style` |
| `rgui-macros/src/css.rs` | 扩展 `StyleSpec`、声明分派、枚举/长度/权重解析与 `expand_style` |
| `rgui-lang/src/layout.rs` | 归一化约束、`margin`、根规则、固有尺寸、单行 flex 求解、`justify-content` 与 `align-items`、建树接入 |
| `rgui-lang/tests/style_macro.rs` | `style!` 合法声明、重复声明后者覆盖、缺省值测试 |
| `rgui-lang/tests/ui/pass/style_valid.rs` | 合法新增声明编译通过样例 |
| `rgui-lang/tests/ui/fail/*.rs` + `*.stderr` | 非法新增声明的编译失败诊断样例与预期输出 |
| `rgui-lang/tests/layout.rs` | 基础布局、margin、根规则、固有尺寸与回归测试 |
| `rgui-lang/tests/layout_pipeline.rs` | 约束求解、单行 flex 增长/收缩、对齐与绘制/命中一致性 |
| `rgui-lang/tests/layout_tree.rs` | 布局树几何、内容盒、`clip_rect`、节点顺序与可见性断言 |
| `rgui-lang/tests/hit_testing.rs` | 约束/对齐后的命中语义与视口裁剪 |
| `docs/language-subset.md` | 新增声明、静态值域、缺省值与 `flex-shrink = 0` 兼容差异 |
| `docs/layout-geometry.md` | 约束求解、主轴分配、对齐、溢出、有限值归一化与非目标 |
| `docs/architecture.md` | 布局层数据流与求解阶段 |
| `docs/framework-blueprint.md` | 仅按真实结果更新第 6.1、6.4 节成熟度、已覆盖子集与剩余差距 |
| `docs/verification.md` | 追加本轮实际验证命令、测试数量、CPU/GPU 产物路径/尺寸/字节数/SHA-256 与视口证据 |
| `artifacts/renders/*.png` | 本轮真实 CPU/GPU 渲染的桌面与移动视口证据文件 |
| `docs/superpowers/reviews/2026-12-29-layout-constraints-flex-review.md` | ECC Rust 与安全审查记录 |
| `docs/superpowers/reviews/2026-12-29-layout-constraints-flex-consistency.md` | 交付前与归档后的规格、代码、文档、证据一致性审计 |
| `openspec/changes/layout-constraints-flex-foundation/tasks.md` | 仅在对应验证通过后勾选完成项 |

## Public Interfaces

本计划实施后必须形成以下公开契约（不新增公开布局函数；布局入口保持 `compute_layout`、`build_display_list` 与 `LayoutTree` 原有签名）：

```rust
// rgui-lang/src/style.rs，并由 rgui-lang/src/lib.rs 重导出
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlexBasis {
    Auto,
    Px(f32),
}

// Style 保持 #[derive(Debug, Clone, Default, PartialEq)]，原有字段不变，并新增：
pub struct Style {
    pub margin: Option<f32>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub flex_grow: Option<f32>,
    pub flex_shrink: Option<f32>,
    pub flex_basis: Option<FlexBasis>,
    pub justify_content: Option<JustifyContent>,
    pub align_items: Option<AlignItems>,
    // 既有字段保持原样
}
```

```rust
// rgui-lang/src/layout.rs 内部私有类型示意（不对外公开）
struct NormalizedStyle {
    margin: f32,
    min: AxisPair<f32>,
    max: AxisPair<Option<f32>>,
    flex_grow: f32,
    flex_shrink: f32,
    flex_basis: FlexBasis,
    justify_content: JustifyContent,
    align_items: AlignItems,
    // 并复用既有字段的归一化值
}

struct AxisPair<T> {
    width: T,
    height: T,
}

struct FlexItem {
    main_border: f32,
    main_outer: f32,
    cross_border: f32,
    cross_outer: f32,
    main_min: f32,
    main_max: f32,
    cross_min: f32,
    cross_max: f32,
    main_frozen: bool,
}

#[must_use]
fn normalize_length(value: f32) -> f32; // 现有函数保留/扩展
#[must_use]
fn normalize_weight(value: Option<f32>) -> f32;
#[must_use]
fn clamp_axis(value: f32, min: f32, max: f32) -> f32; // max 有效时 max = max(max, min)
```

`style!` 编译期语法契约：

| 声明 | 接受值 | 缺省语义 |
|---|---|---|
| `margin` | 非负有限像素长度，可带 `px` | `0px` |
| `min-width` / `min-height` | 非负有限像素长度 | `0px` |
| `max-width` / `max-height` | 非负有限像素长度 | 无上限 |
| `flex-grow` / `flex-shrink` | 非负有限数字，无单位 | `0` |
| `flex-basis` | `auto` 或非负有限像素长度 | `auto` |
| `justify-content` | `flex-start` / `flex-end` / `center` / `space-between` / `space-around` / `space-evenly` | `flex-start` |
| `align-items` | `stretch` / `flex-start` / `flex-end` / `center` | `stretch` |

同一规则重复声明以最后声明为准；编译期拒绝负数、百分比、`calc()`、非法单位、非法关键字、未知属性、缺少值、额外 token 与非有限字面量。

## 核心状态与语义设计

- **样式级联：** `Style::apply_over` 逐字段 `other.field.or(self.field)`；`Some(FlexBasis::Auto)` 可覆盖先前的 `Some(FlexBasis::Px(_))`；未声明字段沿用基础值。
- **根尺寸：** `compute_layout` 先求归一化根样式；`margin = m`；显式 `width`/`height` 归一化后直接应用 min/max；未显式时自动尺寸为 `max(0, target_axis - 2m)` 再应用 min/max；根边框原点 `(m, m)`，视口与 `clip_rect` 保持 `(0, 0, target_width, target_height)`。
- **固有尺寸：** 保留现有递归形状与 `gap` 加法规则；子项贡献为“经约束的边框尺寸 + 2 * margin”；主轴优先 `flex-basis: Px`，其次显式主轴尺寸，否则递归固有值；交叉轴取显式交叉尺寸或递归固有值并忽略 flex-basis 与 stretch；节点自身尺寸仍应用 min/max。
- **主轴基准：** 子项 `main_base` 按 `flex-basis: Px`（归一化）→ 显式主轴尺寸 → 递归固有尺寸求值，再应用主轴 min/max；外层尺寸 `main_outer = main_base + 2 * margin`。
- **自由空间：** `free = container_content_main - gap * (count - 1) - sum(main_outer)`，使用 `f64` 中间量。
- **grow：** 仅当 `free > 0` 且存在未冻结 `flex-grow > 0` 项；按 `flex_grow` 比例分配 `free`；候选值经 `clamp_axis`；触及 max 或候选变化量不再增加时冻结；最多 `child_count` 轮；剩余自由空间传给 `justify-content`。
- **shrink：** 仅当 `free < 0` 且存在未冻结 `flex-shrink > 0` 且初始假设主轴边框尺寸 `> 0` 的项；每轮权重 `flex_shrink * initial_main_border`；按比例扣除负自由空间；候选值经 `clamp_axis`；触及 min 冻结；零权重不收缩；最多 `child_count` 轮；仍为负时保留溢出。
- **justify-content：** `free > 0` 时：
  - `flex-start` 起始偏移 `0`；
  - `flex-end` 起始偏移 `free`；
  - `center` 起始偏移 `free / 2`；
  - `space-between`：`n <= 1` 按 `flex-start`；否则相邻额外间距 `free / (n - 1)`；
  - `space-around`：`n == 0` 不适用；每项两侧槽位余量 `free / n`，首端半槽位、项间整槽位、末端半槽位；
  - `space-evenly`：`n == 0` 不适用；额外间隙 `free / (n + 1)`，首端、项间、末端均等；
  - `free <= 0` 时：`flex-start` 偏移 `0`；`flex-end` 偏移 `free`；`center` 偏移 `free / 2`；`space-between` 回退 `flex-start`；`space-around`/`space-evenly` 回退 `center`；相邻基础 `gap` 永不消失。
- **align-items：** 交叉轴容器尺寸 `container_content_cross`；若 `Stretch` 且子项无显式交叉尺寸：`cross_border = clamp_axis(max(0, container_content_cross - 2m), cross_min, cross_max)`，交叉轴位置为内容起点加 `margin`（被 max 钳小仍起点对齐）；否则按外框尺寸定位：`flex-start` 交叉起点 `content_start`；`flex-end` 为 `content_end - cross_outer`；`center` 为 `content_start + (container_content_cross - cross_outer) / 2`；边框起点再加 `margin`。所有结果有限，宽高非负，允许有限负坐标。
- **建树兼容：** 求解后的边框盒交给现有 `build_node` 递归；`content_box` 仍由 `clamped_content_box(border_box, padding)` 得到；`visible`、`clip_rect`、`stacking_order`、`source_path`、节点顺序与 `LayoutNodeId` 语义不变；`display_list` 与 `hit_test` 继续读取同一 `LayoutTree::border_box`，不新增父容器裁剪。

## Test Strategy

| 验收域 | 自动化测试 |
|---|---|
| `Style` 新字段、枚举重导出、`apply_over` 级联与 `FlexBasis::Auto` 覆盖 | `rgui-lang/tests/style_macro.rs` 或新增 `style_model` 测试 |
| `style!` 全部合法声明、重复覆盖、缺省值 | `rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/style_valid.rs` |
| `style!` 非法值/单位/关键字/额外 token 编译失败 | `rgui-lang/tests/compile_fail.rs` + `rgui-lang/tests/ui/fail/*.rs` + `*.stderr` |
| 归一化、`min > max`、`MAX_LAYOUT_EXTENT`、非有限值 | `rgui-lang/tests/layout.rs` |
| margin、根规则、`content_box`、固有尺寸 | `rgui-lang/tests/layout.rs`、`rgui-lang/tests/layout_tree.rs` |
| basis 优先级、自由空间、grow/shrink 冻结迭代、零权重、溢出 | `rgui-lang/tests/layout_pipeline.rs` |
| 六种 `justify-content` 正/零/负自由空间、零/单/多子项 | `rgui-lang/tests/layout_pipeline.rs` |
| 四种 `align-items`、stretch 与 max 钳制、显式交叉尺寸、margin、溢出 | `rgui-lang/tests/layout_pipeline.rs` |
| 布局树、显示列表、命中与视口裁剪一致 | `rgui-lang/tests/layout_tree.rs`、`rgui-lang/tests/hit_testing.rs` |
| 旧 `320 x 200` 布局、显示列表、命中、组件、运行期、依赖策略与 CPU/GPU 基线 | 既有测试 + `cargo test -p rgui-workspace-checks` + `vertical-slice --backend both` |
| 桌面/移动视口渲染证据 | `artifacts/renders/` 下真实 CPU/GPU PNG 与 `docs/verification.md` 记录 |
| 规格、代码、文档、证据一致性 | Task 8 一致性审计与 Delivery Conductor 门禁 |

## Task 1：样式模型、重导出与级联

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-lang/tests/style_macro.rs`（或新增样式级联测试文件）

**Interfaces:**

- 产出 `JustifyContent`、`AlignItems`、`FlexBasis` 与 `Style` 十个新字段，并在 `rgui-lang/src/lib.rs` 重导出。
- `Style::apply_over` 对全部新字段逐字段合并，`FlexBasis::Auto` 可覆盖先前的 `Px`。

### Step 1：先写失败的样式模型测试

在 `rgui-lang/tests/style_macro.rs` 或新建测试中添加：

```rust
use rgui_lang::{AlignItems, FlexBasis, JustifyContent, Style};

#[test]
fn style_defaults_keep_existing_compatibility() {
    let style = Style::default();
    assert_eq!(style.margin, None);
    assert_eq!(style.flex_grow, None);
    assert_eq!(style.flex_shrink, None);
    assert_eq!(style.flex_basis, None);
    assert_eq!(style.justify_content, None);
    assert_eq!(style.align_items, None);
    assert_eq!(JustifyContent::FlexStart, JustifyContent::FlexStart);
    assert_eq!(AlignItems::Stretch, AlignItems::Stretch);
    assert_eq!(FlexBasis::Auto, FlexBasis::Auto);
    assert_eq!(FlexBasis::Px(12.0), FlexBasis::Px(12.0));
}

#[test]
fn apply_over_cascades_new_fields_and_auto_overrides_px() {
    // 通过公开 StyleSheet 规则解析验证：基础规则设置 Px(120.0) 与 Center，
    // 覆盖规则设置 Auto 且不声明 justify-content，结果应为 Auto + Center。
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
```

预期因 `AlignItems`/`FlexBasis`/`JustifyContent` 未导出与 `Style` 缺少字段而编译失败。

### Step 3：最小实现

- 在 `rgui-lang/src/style.rs` 定义三个派生 `Debug, Clone, Copy, PartialEq, Eq` 的枚举（`FlexBasis` 仅派生 `Debug, Clone, Copy, PartialEq`）。
- 为 `Style` 增加十个 `Option<...>` 公开字段，保持既有派生与字段顺序兼容。
- 在 `Style::apply_over` 中逐字段追加 `other.field.or(self.field)` 赋值。
- 在 `rgui-lang/src/lib.rs` 的公开 `pub use` 中重导出三个枚举。
- 搜索全部 `Style { ... }` 字面量（`rgui-macros/src/css.rs`、`rgui-lang/tests/layout_tree.rs`、`layout_pipeline.rs`、`hit_testing.rs` 等），为不依赖 `..Style::default()` 的结构体字面量补齐新字段或改为 `..Style::default()`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_macro
cargo fmt --all -- --check
```

预期通过；若 `--check` 失败，先运行 `cargo fmt --all` 再复跑。

### Step 5：检查点

- 新枚举可从 `rgui_lang` 直接使用；`Style` 旧字段与派生无破坏；级联测试覆盖 `FlexBasis::Auto` 覆盖 `Px` 与未声明字段保留。

## Task 2：`style!` 编译期解析、展开与编译失败样例

**Files:**

- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Modify: `rgui-lang/tests/compile_fail.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_flex_value.rs` 等失败样例与对应 `.stderr`

**Interfaces:**

- `StyleSpec` 新增与 `Style` 一一对应的字段；`apply_declaration` 增加属性分派；`expand_style` 构造完整 `rgui_lang::Style { ... }` 字面量。
- `parse_length` 沿用并核对非负有限 ASCII 十进制像素解析（可带或不带 `px`，拒绝负数/百分比/非法单位/非有限字面量）。
- 新增权重解析（非负有限数字，不接受单位）、`flex-basis`（`auto` 或像素长度）、对齐枚举关键字解析。

### Step 1：先写失败测试与通过样例

- 在 `rgui-lang/tests/ui/pass/style_valid.rs` 增加所有合法声明：五个长度属性、`flex-grow`、`flex-shrink`、`flex-basis: auto` 与像素值、六种 `justify-content`、四种 `align-items`；同一规则重复声明后者覆盖。
- 在 `rgui-lang/tests/style_macro.rs` 断言展开后的每个新字段与枚举值，以及 `Style::default()` 缺省行为。
- 为每类非法输入添加编译失败样例（至少覆盖）：`margin: -1px`、`margin: 10%`、`margin: calc(1px)`、`flex-grow: 1px`、`flex-shrink: -1`、`flex-basis: 50%`、`justify-content: calc(1px)`、`justify-content: bogus`、`align-items: baseline`、未知属性、缺少值、额外 token。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

预期合法样例因未识别属性而失败，非法样例因未产生预期编译诊断而失败。

### Step 3：最小实现

- 扩展 `StyleSpec` 与 `expand_style` 的 `rgui_lang::Style` 字面量（使用 `rgui_lang::JustifyContent` 等完整路径或宏内导入）。
- 在 `apply_declaration` 中按属性名分派：长度类复用 `parse_length`；权重类解析非负有限数字并拒绝单位/符号；`flex-basis` 先匹配 `auto` 否则解析长度；对齐类精确匹配关键字，非法关键字返回带属性名的 `syn::Error`。
- 确保重复声明覆盖前值，缺失值与额外 token 走既有统一错误路径。
- 运行 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 生成新增 `.stderr`（仅用于新增失败样例，不覆盖既有无关样例），随后人工审阅诊断信息清晰且包含属性/值上下文。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo fmt --all -- --check
```

### Step 5：检查点

- 所有合法声明编译通过且展开值正确；所有非法声明编译失败并匹配 `.stderr`；无运行期 CSS 解析路径。

## Task 3：归一化、约束、margin、根节点与固有尺寸

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout.rs`
- Modify: `rgui-lang/tests/layout_tree.rs`

**Interfaces:**

- 内部引入 `NormalizedStyle`、`AxisPair<T>`、`normalize_weight`、`clamp_axis` 等私有辅助函数。
- `compute_layout` 应用根 margin、自动/显式尺寸与 min/max，保持 `target`、`viewport`/`clip_rect` 与既有根几何。
- `intrinsic_size` 纳入子项 margin、`flex-basis`、显式尺寸与各轴 min/max。

### Step 1：先写失败测试

在 `rgui-lang/tests/layout.rs` 与 `layout_tree.rs` 增加：

- 非法程序化值：`margin`/`min`/`max`/尺寸传 `NaN`、`INFINITY`、`NEG_INFINITY`、负数 → 归一化为 `0.0`；极大有限值钳制到 `MAX_LAYOUT_EXTENT`；显式非法 `max-*` 不变成无上限。
- `min-width: 80px` + `max-width: 20px` 在自动与显式宽度下均得到 `80px`；`min-height` 类似；极小 `max` 合法钳制。
- 行容器两子项各 `margin: 8px`、`gap: 12px` 时边框间距离 `28px`；子项 `content_box` 只按自身 padding 收缩，不吞 margin；背景/边框不覆盖 margin。
- 根节点 `margin: 16px`：自动宽度 `288px`、显式宽度不被扣减、原点 `(16, 16)`、`clip_rect` 仍为完整视口。
- 固有尺寸：子项 `flex-basis`、`margin`、`min/max` 增大父固有尺寸；无新属性时结果与旧实现一致。
- 缺省样式 `320 x 200` 旧坐标仍为 Root `(0, 0, 320, 200)`、Panel `(16, 16, 288, 168)`、Label `(32, 32, 256, 24)`、Button `(32, 68, 180, 44)`。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout
cargo test -p rgui-lang --test layout_tree
```

### Step 3：最小实现

- 在 `layout.rs` 建立 `NormalizedStyle`：逐字段归一化 `margin`/min/max/`flex_grow`/`flex_shrink`/`flex_basis`/`justify_content`/`align_items`；`max` 为 `Option<f32>`，`None` 保留为无上限，`Some` 非法值归一化为 `Some(0.0)`。
- `clamp_axis(value, min, max)`：`max_eff = max.map_or(MAX_LAYOUT_EXTENT, |m| m.max(min))`；先与 `min` 取大再与 `max_eff` 取小，使用 `f64` 中间量并保证结果有限。
- `compute_layout`：按根 `margin` 计算原点与自动/显式尺寸并应用 min/max；传入 `build_node` 时保持边框盒与既有 `viewport`/`clip_rect`。
- `intrinsic_size`：保留现有递归形状与父级自身 padding、`gap` 规则；子项贡献按 `flex-basis: Px` → 显式主轴尺寸 → 递归固有值计算并应用主轴 min/max，再加 `2 * margin`；交叉轴按显式交叉尺寸或递归固有值（忽略 flex-basis/stretch）应用交叉 min/max 再加 `2 * margin`；节点自身结果应用 min/max。
- 既有 `normalize_length`/`length_or`/`clamped_add`/`clamped_mul`/`clamped_content_box` 保持有限值与兼容行为。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout
cargo test -p rgui-lang --test layout_tree
cargo fmt --all -- --check
cargo clippy -p rgui-lang --all-targets --all-features -- -D warnings
```

### Step 5：检查点

- 非法/极端输入不 panic、不产生 `NaN`/无穷/负宽高；`min` 优先；margin 不进入 `content_box`；根规则与固有尺寸测试通过；旧基线坐标不变。

## Task 4：单行 Flex 主轴分配（basis、自由空间、grow/shrink、冻结迭代）

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_pipeline.rs`

**Interfaces:**

- 私有结构 `FlexItem` 与纯函数求解器：输入容器内容主轴尺寸、方向、`gap`、子项归一化样式与初始度量，输出每项最终主轴边框尺寸与剩余自由空间。
- `build_node` 根据方向（`Row` 取宽为主轴、`Column` 取高为主轴）调用求解器；缺省新属性时保持游标顺序与旧结果。

### Step 1：先写失败测试

在 `rgui-lang/tests/layout_pipeline.rs` 增加：

- basis 优先级：行子项 `width: 100px` + `flex-basis: 60px` → 主轴基准 `60px`，交叉轴仍读高度/固有高度；`flex-basis: auto` 回退显式宽度；无显式宽度回退递归固有宽度。
- 自由空间算例：内容宽 `300px`、两子项边框宽 `80px`、margin `10px`、`gap: 20px` → 初始自由空间 `300 - 20 - 2*(80+20) = 80px`。
- grow 权重分配与冻结：两子项等权 `flex-grow: 1`，第一项 `max-width` 只能再增长 `20px` → 第一项到 max 后冻结，剩余空间给第二项且不突破约束；含比例权重（如 1:2）。
- shrink 权重与冻结：容器不足，两个初始宽 `120px`/`80px`、`flex-shrink > 0`、第一项 `min-width: 100px` → 第一项最低到 `100px` 后冻结，剩余负空间由第二项承担；未启用收缩项保持原尺寸并溢出；默认 `flex-shrink = 0` 不收缩。
- 零子项、单子项、全零权重、全部冻结后仍负自由空间：确定性结束、允许溢出、宽高非负。
- 极端值与非有限权重：`NaN`/无穷/负权重归一化为 0；极大尺寸不溢出为 `INFINITY`/`NaN`；迭代轮数不超过子项数量（通过可观测结果与终止性断言）。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_pipeline
```

### Step 3：最小实现

- 实现 `FlexItem` 初始度量：`initial_main_border`（basis 优先级 + 主轴 min/max）、`main_outer = main_border + 2 * margin`、交叉轴初始边框/外框（显式或固有 + 交叉 min/max）。
- 实现自由空间：`free = container_content_main - gap * (count - 1) - sum(main_outer)`，全用 `f64` 计算并转有限 `f32`。
- 实现 grow 迭代：维护 `frozen` 标志；每轮仅考虑未冻结且 `flex_grow > 0` 项；按权重比例分配剩余正空间；候选值经主轴 min/max；若命中 max 或增长量几乎为零则冻结；循环上限 `child_count`；最终把未分配正空间作为剩余自由空间返回。
- 实现 shrink 迭代：仅当 `free < 0`；每轮权重 `flex_shrink * initial_main_border`（初始边框尺寸为 0 权重为 0）；按比例缩减排他；候选值经主轴 min/max；命中 min 冻结；上限 `child_count`；仍为负时保留溢出自由空间。
- 将求解结果接回 `build_node` 主轴位置计算：相邻项之间另加基础 `gap`，margin 位于外框内缩；缺省属性时退化为旧顺序与旧尺寸。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_pipeline
cargo fmt --all -- --check
cargo clippy -p rgui-lang --all-targets --all-features -- -D warnings
```

### Step 5：检查点

- basis 优先级、权重、约束冻结与再分配、默认溢出、零权重和极端输入全部通过；求解终止且确定。

## Task 5：`justify-content` 与 `align-items`

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_pipeline.rs`

**Interfaces:**

- 私有纯函数计算主轴起始偏移与相邻额外间距（按 `JustifyContent` 与自由空间）。
- 私有纯函数计算交叉轴边框尺寸（stretch 或显式/固有）与交叉轴边框起点（按 `AlignItems` 与 margin）。

### Step 1：先写失败测试

在 `rgui-lang/tests/layout_pipeline.rs` 增加：

- `justify-content` 六种模式在正自由空间下的精确坐标：`flex-start`、`flex-end`、`center`；`space-between`（含笔误修正算例：宽 `300px`、三子项各 `50px`、`gap: 10px` → 每对额外 `65px`）；`space-around`（两侧半槽位）；`space-evenly`（额外 `32.5px`）；所有模式基础 `gap` 保留。
- 非正自由空间回退：`flex-start` 偏移 0、`flex-end` 负自由空间、`center` 一半负自由空间（内容宽 `100px`、两子项总宽 `140px` → 首项起点减 `20px`）；`space-between` 回退 `flex-start`；`space-around`/`space-evenly` 回退 `center`；零/单子项：`space-between` 单子项等价 `flex-start`，`space-around`/`space-evenly` 单子项等价居中。
- `align-items` 四模式：`stretch` 对未设显式交叉尺寸项拉伸为 `max(0, content_cross - 2m)` 后应用 min/max；被 `max-height: 60px` 钳小的 stretch 项仍交叉轴起点对齐（`margin: 10px` 时边框起点 = 内容起点 + 10）；显式交叉尺寸不被拉伸；`flex-start`/`flex-end`/`center` 按外框定位并加 margin；超尺寸子项 `center` 产生有限负坐标（内容宽 `100px`、子项宽 `160px`、margin 0 → 起点减 `30px`）且不裁剪、不产生负宽高。
- 列方向对称场景：`Column` 下主轴为高、交叉轴为宽，验证 margin/对齐不串轴。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_pipeline
```

### Step 3：最小实现

- `justify-content`：实现 `free > 0` 时的起始偏移与额外间距；实现 `free <= 0` 的回退映射；对 `count == 0` 直接返回；对单子项按规格退化；相邻项基础 `gap` 始终单独保留。
- `align-items`：先判定是否 `Stretch` 且子项无显式交叉尺寸；计算最终交叉边框尺寸并应用交叉 min/max；再按四项模式计算交叉起点并加 margin；`flex-end` 使用外框终点贴合内容终点；`center` 使用外框差值一半；所有坐标用有限钳制。
- 与 Task 4 的主轴结果组合成最终 `border_box`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_pipeline
cargo fmt --all -- --check
cargo clippy -p rgui-lang --all-targets --all-features -- -D warnings
```

### Step 5：检查点

- 六种主轴分布（含正确 `65px`/`32.5px` 算例）与四种交叉对齐、stretch 约束、margin、溢出全部通过。

## Task 6：布局树、绘制、命中与旧基线回归

**Files:**

- Modify: `rgui-lang/src/layout.rs`（如需）
- Modify: `rgui-lang/tests/layout_tree.rs`
- Modify: `rgui-lang/tests/layout_pipeline.rs`
- Modify: `rgui-lang/tests/hit_testing.rs`

**Interfaces:**

- 最终 `border_box` 接入现有递归建树；`content_box`、`visible`、`clip_rect`、`stacking_order`、`source_path`、节点顺序不变。
- `display_list` 与 `hit_test` 共用 `LayoutTree::border_box`，不新增父容器裁剪。

### Step 1：先写失败测试

- 新属性场景下 `compute_layout` 后由同一 `LayoutTree` 生成显示列表：每条绘制命令矩形等于对应节点 `border_box`，裁剪区域等于有效 `clip_rect`。
- 对含 margin、flex 增长和交叉轴对齐的子项中心点调用 `hit_test`，返回该子项；命中坐标与其 `border_box` 一致。
- 溢出子项（有限负坐标或超出父内容盒）仍可被视口内命中，不被父容器裁剪；`clip_rect` 仍为目标视口。
- 断言节点顺序、`source_path`、`LayoutNodeId::index()`、`visible` 与 `stacking_order` 语义未变。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test hit_testing
```

### Step 3：最小实现

- 确认 `build_node` 只替换几何来源为 Task 4/5 的求解结果；`append_node`、`clamped_content_box`、绘制列表排序与命中逻辑不改语义。
- 若发现求解结果导致 `content_box` 越界或宽高为负，回到私有钳制函数修复，而不是改测试期望。

### Step 4：运行旧基线与跨层回归

```bash
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
```

- 核对旧 `320 x 200` 布局坐标、显示列表、命中、组件、运行期与依赖策略全部无回归。
- 核对 CPU/GPU 垂直切片基线：尺寸 `320 x 200`、PNG 文件大小 `4902` 字节、SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`；任何差异先判定为回归并修复，不得改基线掩盖。

### Step 5：检查点

- 新几何在布局树、绘制、命中三处一致；旧基线与依赖策略无变化。

## Task 7：文档更新与桌面/移动视口渲染证据

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Create: `artifacts/renders/` 桌面/移动目标尺寸 PNG

**Interfaces:**

- 记录全部新增声明、静态值域、缺省值、`flex-shrink = 0` 兼容差异、求解语义、溢出与有限值归一化、非目标、剩余差距。
- 桌面/移动视口证据来自真实 CPU/GPU 渲染器，不伪造浏览器截图。

### Step 1：更新文档

- `docs/language-subset.md`：新增长度/权重/基值/对齐声明、重复声明后者覆盖、静态拒绝规则、缺省值表，醒目说明 `flex-shrink = 0` 不同于 CSS `1`。
- `docs/layout-geometry.md`：记录 `MAX_LAYOUT_EXTENT`、归一化、`min` 优先、margin/外框/`gap`、根规则、固有尺寸兼容形状、basis/free/grow/shrink 冻结迭代、`justify-content` 六模式与回退、`align-items` 与 stretch 规则、负坐标溢出、非目标。写入正确的 `space-between`/`space-evenly` 算例（`65px`/`32.5px`）并注明规格原场景笔误。
- `docs/architecture.md`：说明布局求解阶段（归一化 → 固有/主轴分配 → 交叉对齐 → 建树）与 `LayoutTree` 单一几何真值。
- `docs/framework-blueprint.md`：仅按实际实现与验证更新第 6.1 与 6.4 节的成熟度、已覆盖子集与剩余差距，不宣称完整 flex/grid/滚动/增量布局。

### Step 2：生成真实桌面与移动视口渲染证据

- 使用现有离屏 CPU/GPU 渲染器按桌面与移动目标尺寸分别渲染（例如 `320x200` 与 `720x1280` 或项目已有可控目标尺寸入口；若 CLI 固定尺寸，则在测试/示例中以真实 `RenderTarget` 渲染并写出 PNG 到 `artifacts/renders/`，不得修改用户要求的旧 CLI 契约）。
- 对每个产物记录：路径、视口类型（desktop/mobile）、像素尺寸、文件字节数、SHA-256。
- 明确本轮无结构性视觉设计变化（`design_change = false`），无需 UI UX Pro Max 或 Chrome CDP；未来新增原生窗口/Web 预览后再切换。

### Step 3：更新 `docs/verification.md`

- 追加本轮真实执行的命令、退出码、测试数量、`trybuild` 样例数量、CPU/GPU 产物路径/尺寸/字节数/SHA-256 与视口证据说明。
- 未实际运行的结论不得记入。

### Step 4：检查点

- 文档、蓝图、验证记录与代码/测试实际能力一致；无夸大或未验证声明。

## Task 8：ECC 审查、安全审查、质量门禁与 OpenSpec 准备

**Files:**

- Create/Modify: `docs/superpowers/reviews/2026-12-29-layout-constraints-flex-review.md`
- Create/Modify: `docs/superpowers/reviews/2026-12-29-layout-constraints-flex-consistency.md`
- Modify: `openspec/changes/layout-constraints-flex-foundation/tasks.md`
- Modify: `docs/verification.md`（追加审查与门禁结果）

**Interfaces:**

- 审查报告记录 Rust 专项审查、安全审查与全部发现及关闭状态。
- 一致性报告核对规格、实现、测试、文档、证据与 `tasks.md` 勾选状态。

### Step 1：加载并执行 ECC 专项审查

- 修改 Rust 源码前已加载 ECC `rust-patterns` 与 `rust-testing`；如未加载，先加载再继续。
- 完成实现后执行 Rust 代码审查与 `security-review`，重点检查：无 `unsafe`、无新依赖、无运行期解析器、指数/死循环与迭代上限、`NaN`/无穷/负尺寸、整数/浮点溢出、索引 panic、公开 API 与 `#[must_use]`。
- 关闭全部发现；若存在必须修复的问题，先修复并复跑受影响测试，再更新报告。

### Step 2：执行全量质量门禁

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
openspec validate layout-constraints-flex-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

- 若 Tuna `trybuild`/registry 返回 403，按 `docs/verification.md` 保留原始失败并使用项目 rsproxy 配置复跑，不得伪报通过。
- 记录每条命令退出码、测试数量与关键输出到 `docs/verification.md`。

### Step 3：准备 OpenSpec 同步/归档材料（不提前归档）

- 仅在对应验证通过后勾选 `tasks.md` 条目；不得在未验证时勾选。
- 更新一致性审计报告，检查规格场景（含正确算例）、`tasks.md`、实现、测试、文档、蓝图、验证记录、UI 证据一致。
- 完成规格同步/归档准备与证据整理；在 `delivery_approved` 通过前不得执行 OpenSpec 归档、`git commit`、推送或发布。
- 通过 Delivery Conductor 脚本记录审查/验证/一致性证据并推进至相应门禁，等待用户审批；不得手动编辑 `.codex/delivery-state.json`。

### Step 4：检查点

- 所有质量命令通过（或有如实记录的环境降级与复跑证据）；审查发现全部关闭；文档、证据与实现一致；等待交付审批。
