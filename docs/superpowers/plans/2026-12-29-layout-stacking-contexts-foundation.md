# z-index 与层叠上下文基础实现计划

> **执行状态：已完成实现、验证与归档。**

> **For agentic workers:** 按本计划逐任务执行 TDD：先写失败测试，再做最小实现，复跑后记录真实结果。未获用户明确要求时不得执行 `git commit`、创建分支、推送、同步规格或归档。

**Goal / 目标：** 在现有静态样式、布局树、裁剪、显示列表与命中测试上交付蓝图第 6.4 节的下一组独立能力：公开 `ZIndex::{Auto, Integer(i32)}`、`Style.z_index` 级联、`style!` 编译期 `z-index` 子集、根与显式整数节点的层叠上下文、负/正常/正三组稳定排序、显式子上下文原子化与不逃逸，以及显示列表和命中测试共享最终 `stacking_order`。缺省无 `z-index` 时，既有几何、裁剪、顺序、命中、组件与 CPU/GPU 像素基线必须保持不变。

**Architecture / 架构：** 公开样式类型位于 `rgui-lang/src/style.rs`，由 `rgui-lang/src/lib.rs` 重导出。`rgui-macros/src/css.rs` 只做编译期白名单解析并展开为公开枚举字面量，不引入运行期解析。`rgui-lang/src/layout.rs` 在归一化样式中保存 `z_index`，在建树后基于原树先序计算根/显式整数上下文与最终 `stacking_order`；`LayoutTree::display_list` 与 `hit_test` 继续只消费布局树字段，不重新计算样式或层叠。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；沿用 `trybuild`、集成测试与 CPU/GPU 离屏渲染验证。不新增 crate、第三方依赖、`unsafe`、运行期 CSS/HTML/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-stacking-contexts-foundation/proposal.md`
- `openspec/changes/layout-stacking-contexts-foundation/design.md`
- `openspec/changes/layout-stacking-contexts-foundation/specs/layout-stacking-contexts/spec.md`
- `openspec/changes/layout-stacking-contexts-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-stacking-contexts-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-stacking-contexts-foundation` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏、`Cargo.toml` 或项目文档。首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`；若实现中发现规格冲突，停止并走规格重新审批，不用代码静默覆盖规格。
- `ZIndex` 必须实现 `Debug + Clone + Copy + PartialEq + Eq`，由 `rgui_lang` 根模块重导出；`Style` 保持 `Default + Clone + PartialEq`，新增 `pub z_index: Option<ZIndex>` 且缺省为 `None`。
- `Style::apply_over` 使用 `self.z_index = other.z_index.or(self.z_index)`：`Some(Auto)` 覆盖旧整数，`Some(Integer(_))` 覆盖旧 `Auto`，`None` 保留旧值，且不影响其他字段。
- `style!` 接受精确小写 `auto`，或可选 `+`/`-` 加一个以上 ASCII 十进制数字并完整落入 `i32` 的整数；允许 `+0`、`-0` 与前导零，并按数值归一化。空值、内部空白、小数、指数、百分数、单位、十六进制、下划线、`+ 1`、错误大小写、CSS 全局关键字与溢出整数必须编译失败，诊断包含 `z-index` 语义。同规则重复声明以最后一次为准。
- 根节点始终创建根层叠上下文，其 `z-index` 只保留为节点元数据，不参与父级排序或逃逸。非根节点当且仅当 `z_index == ZIndex::Integer(_)`（含负数、`0`、正数）创建上下文；`ZIndex::Auto` 不创建。
- 每个层叠上下文固定先输出上下文节点自身，再输出成员：负整数子上下文按 `z-index` 升序；正常流（`Auto` 非上下文节点与 `Integer(0)` 上下文）按原树先序；正整数子上下文按 `z-index` 升序；同 `z-index` 一律按原树先序决胜。
- 显式整数子上下文是原子层，其内部所有节点连续输出，内部 `z-index` 不得越出该上下文与外部成员交错。`Auto` 不阻断外层排序，其显式整数后代归属最近祖先层叠上下文。`Integer(0)` 在正常流组中仍作为原子上下文处理。
- 最终 `stacking_order` 必须唯一、确定并填满 `0..node_count` 的递增序列；没有任何显式整数 `z-index` 时，必须与改动前根为 `0`、其余按建树先序递增的结果逐项相同。
- `z-index` 不得改变 `border_box`、`content_box`、`clip_rect`、`visible`、父子关系、节点 ID、`source_id`、`source_path`、`children`、flex 定位或 flex `order` 结果；裁剪上下文与层叠上下文相互独立。
- `LayoutTree::display_list` 只为 `visible = true` 节点生成命令，按最终 `stacking_order` 升序且保持背景先于边框；`hit_test` 忽略非有限点与不可见节点，按最终顺序降序检查，同时验证 `clip_rect` 与 `border_box`，透明节点仍可命中。两者不得重新读取样式或祖先。
- 明确不纳入本轮：绝对/固定/粘性定位、滚动偏移与滚动条、分轴 `overflow`、完整 CSS 绘制阶段、`isolation`、`opacity` 分组、`transform`/`filter`/`mix-blend-mode`、伪元素、grid、文本与图片固有尺寸、增量布局、稳定节点身份、输入路由与焦点系统。
- 保持 `unsafe_code = "deny"`、现有 crate DAG 与依赖集合；按用户既定决定忽略第三方依赖链 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 的 `block v0.1.6` 提示，不修改依赖链。
- 验证以真实命令结果为准；未运行不得写“已通过”。`tasks.md` 与计划状态仅在对应实现和验证均有证据后更新。

## Task 1：公开 `ZIndex`、样式级联与 `style!` 静态语法

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_model.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Add: `rgui-lang/tests/ui/fail/style_invalid_z_index_*.rs` + 对应 `.stderr`

**Interfaces:**

- Consumes：现有 `Style`、`Style::apply_over`、`StyleSpec`、`CssParser::apply_declaration`、`parse_order` 与 `expand_optional` 模式。
- Produces：根模块可导入的 `rgui_lang::ZIndex::{Auto, Integer(i32)}`；`Style.z_index: Option<ZIndex>`；`style!` 对 `z-index: auto|<signed i32>` 的编译期展开和带 `z-index` 语义的失败诊断。

### Step 1：先写失败的样式模型与宏测试

在 `rgui-lang/tests/style_model.rs` 增加：

- 从 `rgui_lang` 根模块导入 `ZIndex`，验证 `Debug`、`Clone`、`Copy`、`PartialEq`、`Eq` 与 `Auto`、`Integer(-1)`、`Integer(0)`、`Integer(1)`、`i32::MIN`、`i32::MAX` 的构造和匹配。
- 断言 `Style::default().z_index == None`，并验证 `Style::apply_over` 的完整矩阵：`None` 保留、`Auto` 覆盖 `Integer`、`Integer` 覆盖 `Auto`、显式整数值覆盖、其他字段不受影响。

在 `rgui-lang/tests/style_macro.rs` 增加：

- 合法声明 `z-index: auto`、负/零/正整数、`+10`、`+0`、`-0`、`007`、`-2147483648`、`2147483647`，断言展开结果与数值归一化。
- 同规则多次声明 `z-index` 时以最后一次为准，且不影响宽度、颜色等字段。

在 `rgui-lang/tests/ui/pass/style_valid.rs` 增加对应的合法 `z-index` 规则。为每类非法输入新增独立编译失败夹具及 `.stderr` 快照，至少覆盖：

- 空值/缺少值：`style_invalid_z_index_empty.rs`
- 小数、指数、单位、百分数、十六进制、下划线：`style_invalid_z_index_decimal.rs`、`style_invalid_z_index_exponent.rs`、`style_invalid_z_index_unit.rs`、`style_invalid_z_index_percent.rs`、`style_invalid_z_index_hex.rs`、`style_invalid_z_index_underscore.rs`
- 空白/符号语法：`style_invalid_z_index_space.rs`（如 `+ 1`）
- 错误大小写与全局关键字：`style_invalid_z_index_uppercase.rs`、`style_invalid_z_index_none.rs`、`style_invalid_z_index_initial.rs`、`style_invalid_z_index_inherit.rs`、`style_invalid_z_index_unset.rs`
- `i32` 溢出：`style_invalid_z_index_positive_overflow.rs`、`style_invalid_z_index_negative_overflow.rs`
- 非法属性名仍走未知属性诊断：`style_invalid_z_index_underscore_property.rs`（`z_index`）

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

预期失败：`ZIndex` 尚未公开、`Style` 缺少 `z_index`、`style!` 尚不认识 `z-index`，且新增失败夹具缺少对应诊断快照。不得在此阶段伪造或批量接受无关 `.stderr` 差异。

### Step 3：最小实现

- 在 `rgui-lang/src/style.rs` 新增 `ZIndex` 枚举及要求的 derive，在 `Style` 中新增 `pub z_index: Option<ZIndex>`，在 `apply_over` 中仅增加 `self.z_index = other.z_index.or(self.z_index);`。
- 在 `rgui-lang/src/lib.rs` 的 `pub use style::{...}` 列表加入 `ZIndex`。
- 在 `rgui-macros/src/css.rs` 新增本地 `ZIndexSpec::{Auto, Integer(i32)}`，在 `StyleSpec` 中增加 `z_index` 字段，在属性分派中精确匹配小写 `"z-index"`。
- 实现严格静态解析：先匹配 `auto`；否则检查字符串非空，可选消费一个 `+` 或 `-`，余下字符必须全部为 `is_ascii_digit()`，再调用 `parse::<i32>()` 并在失败时返回包含原值与 `z-index` 语境的编译错误。禁止通过 `trim`、宽松数值解析或运行期辅助函数接受规格外语法。
- 在 `expand_style` 中直接生成 `Some(rgui_lang::ZIndex::Auto)` 或 `Some(rgui_lang::ZIndex::Integer(<字面量>))`，缺省生成 `None`；不保留源字符串，不引入运行期解析。
- 只在确认编译诊断确实来自新夹具后写入对应的 `.stderr`；诊断必须包含 `z-index`，不得出现无关编译器错误。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo check --workspace --all-targets
```

**检查点：** `ZIndex` 可从根模块导入并满足全部 derive；`Style::default().z_index == None`；级联矩阵精确；`style!` 合法值全部通过、每类非法值均在编译期给出 `z-index` 语境诊断；其他属性名仍由现有未知属性路径处理。

## Task 2：归一化布局元数据并判定层叠上下文

**Files:**

- Modify: `rgui-lang/src/layout.rs`

**Interfaces:**

- Consumes：Task 1 的 `ZIndex`、`Style.z_index`、`NormalizedStyle`、`LayoutBuilder::append_node` 与现有建树流程。
- Produces：`NormalizedStyle.z_index: ZIndex`；`LayoutNode` 公开字段 `pub z_index: ZIndex` 与 `pub stacking_context: bool`；根节点与显式整数节点的上下文判定。

### Step 1：先写上下文资格与元数据失败测试

新增 `rgui-lang/tests/layout_stacking_contexts.rs`，先加入以下测试（实现前应编译失败，因为新字段尚不存在）：

- 根节点分别使用缺省、`z-index: auto`、`z-index: -10` 与 `z-index: 10`，断言根始终 `stacking_context == true`，`z_index` 保留对应归一化值，且所有子节点顺序不变。
- 根节点下并列节点分别使用缺省、`auto`、`-1`、`0`、`1`，断言前两者 `stacking_context == false` 且 `z_index == ZIndex::Auto`，后三者 `stacking_context == true` 且值正确。
- 程序化样式设置 `i32::MIN`、`i32::MAX` 并将节点放在隐藏祖先裁剪之外，断言不 panic、元数据确定保留，且因 `visible == false` 不进入显示列表和命中。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_stacking_contexts
```

预期失败：`LayoutNode` 尚无 `z_index` 与 `stacking_context` 公开字段。

### Step 3：最小实现

- 在 `NormalizedStyle` 中增加 `z_index: ZIndex`，以 `style.z_index.unwrap_or(ZIndex::Auto)` 归一化。
- 在 `LayoutNode` 中增加公开字段 `pub z_index: ZIndex` 和 `pub stacking_context: bool`，其他公开字段与既有私有绘制字段保持不变。
- 在 `LayoutBuilder::append_node` 写入归一化 `z_index`；上下资格按根/非根判定：`parent.is_none()` 时为根上下文，否则 `matches!(z_index, ZIndex::Integer(_))`。
- 不修改尺寸、坐标、裁剪、可见性、父子关系、来源字段或 flex 求解路径。
- 更新 `rgui-lang/src/layout.rs` 内部 `synthetic_node`，为新增字段补齐确定的测试默认值。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test hit_testing
cargo check --workspace --all-targets
```

**检查点：** `LayoutNode` 公开元数据符合规格；根始终是上下文；非根仅显式整数是上下文；极值与不可见节点不 panic；既有几何与命中测试语义不变。

## Task 3：按层叠上下文计算最终 `stacking_order`

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_stacking_contexts.rs`

**Interfaces:**

- Consumes：Task 2 的 `LayoutNode.z_index`、`LayoutNode.stacking_context`、`children`、`parent`、`root` 与 `LayoutBuilder.nodes`。
- Produces：建树后一次性计算并写回的最终 `stacking_order`；层叠上下文成员分组、同值先序决胜、原子子上下文与根不逃逸的完整行为。

### Step 1：先写失败的排序与原子性测试

在 `rgui-lang/tests/layout_stacking_contexts.rs` 增加可用节点 ID 查询顺序和完整顺序列表的测试辅助函数，并覆盖：

- 根上下文直接包含负、正常、正节点时，最终顺序固定为根自身、负组、正常流组、正组。
- 负组内 `Integer(-10)` 位于 `Integer(-1)` 前；正组内 `Integer(1)` 位于 `Integer(10)` 前；同值按原树先序。
- `Auto` 与 `Integer(0)` 在正常流组中统一按原树先序排列；上下文自身始终先于其负整数后代。
- 一个 `Integer(10)` 显式上下文内部含 `Integer(-100)`、正常与 `Integer(100)` 后代时，整个上下文作为原子层连续输出，内部节点不与外部层的正常/负/正节点交错，且内部极大值不越过外层兄弟。
- `Integer(0)` 上下文作为原子层位于正常流位置；其内部正 `z-index` 不越过后续正常流兄弟。
- 非上下文 `Auto` 祖先下的显式整数后代归属最近祖先上下文，并按该上下文的负/正常/正规则排序；负后代可越过 `Auto` 祖先，但不得越过最近的显式整数祖先上下文。
- 根节点自身设置 `Integer(i32::MIN/MAX)` 时只改变根元数据，不改变子节点排序。
- 全部节点缺省或显式为 `Auto` 时，`stacking_order` 与改动前建树先序逐项一致；根单独设置整数时子节点仍保持先序。
- 对含嵌套上下文、同值 `z-index` 与 flex `order` 的同一视图连续计算两次，断言 `z_index`、`stacking_context`、`stacking_order` 与全部既有结构字段逐项相同。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_stacking_contexts
```

预期失败：当前 `stacking_order` 仍固定等于建树先序，负/正分组、原子性与不逃逸断言不成立。

### Step 3：最小实现

- 在 `layout.rs` 内新增私有的建树后排序阶段，由 `compute_layout` 在完整建树完成后、返回 `LayoutTree` 前调用；不改变 `compute_layout` 或 `LayoutTree` 的公开签名。
- 在覆写 `stacking_order` 前，按根与 `children` 的现有源顺序生成原树先序索引表，作为稳定决胜依据；禁止按 flex 定位结果或当前 `stacking_order` 重排先序。
- 为每个节点确定其归属的最近严格祖先层叠上下文。上下文节点自身作为父上下文的原子成员；非上下文节点作为最近祖先上下文的普通成员；根不作为任何上下文成员。
- 对每个上下文收集其成员，并保持以下固定输出：
  1. 上下文节点自身，先于所有成员。
  2. 负整数上下文成员：按 `z-index` 升序，同值按原树先序。
  3. 正常流成员：`Auto` 非上下文节点与 `Integer(0)` 上下文成员，统一按原树先序。
  4. 正整数上下文成员：按 `z-index` 升序，同值按原树先序。
- 按上述组顺序遍历：遇到非上下文 `Auto` 成员只输出该节点，其成员后代已由最近祖先上下文直接收集；遇到显式整数子上下文则递归输出该上下文自身和全部内部内容后再继续外层。由此保证子上下文原子化且内部值不逃逸。
- 从 0 开始写回连续递增且唯一的最终 `stacking_order`；确保每个节点恰好输出一次，根最先输出。所有缺省 `Auto` 场景自然得到原树先序，不添加破坏兼容的特判。
- 排序阶段不得读取或改写几何、裁剪、可见性、父子关系、来源字段、ID 或 flex 结果；避免非有限数、索引越界与递归环，且不引入无界递归假设（沿用当前树结构不变量，并让构建阶段保持该不变量）。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test layout_pipeline
cargo test -p rgui-lang --test layout_flex_wrap
cargo test -p rgui-lang --test layout_overflow_clipping
```

**检查点：** 三组顺序、稳定决胜、根不逃逸、显式上下文原子性、`Auto` 归属最近祖先上下文与 `Integer(0)` 原子性全部符合规格；缺省场景逐项保持原建树先序；几何、裁剪与可见性无变化。

## Task 4：显示列表、命中测试、不变量与 CPU/GPU 回归

**Files:**

- Modify: `rgui-lang/tests/hit_testing.rs`
- Modify: `rgui-lang/tests/layout_stacking_contexts.rs`
- Modify: `apps/rgui-vertical-slice/tests/vertical_slice.rs`

**Interfaces:**

- Consumes：Task 3 的最终 `stacking_order`、既有 `LayoutTree::display_list`、`LayoutTree::hit_test` 与 CPU/GPU 渲染器。
- Produces：显示/命中顺序一致性、透明与隐藏/裁剪边界、几何与 flex 不变量、缺省等价及 CPU/GPU 像素一致性证据。

### Step 1：先写显示、命中与不变量失败测试

在 `rgui-lang/tests/hit_testing.rs` 增加：

- 根下重叠的负、正常、正节点：`display_list` 命令顺序按最终 `stacking_order` 升序，重叠点命中按同一顺序降序返回最上层可见节点。
- 同值 `z-index` 兄弟按原树先序；正常组内 `Auto` 与 `Integer(0)` 按先序决胜。
- 无背景、无边框但可见且正 `z-index` 更高的节点覆盖带背景正常流节点时，不产生可见矩形绘制命令，但命中测试返回该透明高 `z-index` 节点。
- 重叠点同时位于低层可见节点与高层 `visible = false` 节点内时，前者生成命令且被命中。
- 高 `z-index` 节点被隐藏祖先或视口裁剪后不可见、不绘制且不命中；裁剪上下文与层叠上下文互不替代。

在 `rgui-lang/tests/layout_stacking_contexts.rs` 增加：

- 同一视图仅改变 `z-index` 时，按稳定节点 ID 比较全部 `border_box`、`content_box`、`clip_rect`、`visible`、`parent`、`children`、`source_id`、`source_path` 与节点数量均不变。
- 同一视图仅改变 `z-index` 时，flex 子节点的最终坐标与 `flex order` 布局结果不变；`flex order` 不改变同值层叠先序。
- 缺省 `None` 与逐节点显式 `Some(ZIndex::Auto)` 的完整 `LayoutTree`、`display_list`、若干视口内/边界点命中结果逐项相同。
- 高 `z-index` 节点仍受隐藏祖先与视口裁剪，低 `z-index` 可见节点在未被覆盖处保持可绘制、可命中。

### Step 2：写 CPU/GPU 重叠层叠测试

在 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 追加一个含负、正常、正与嵌套层叠上下文的重叠场景：

- 用不同纯色矩形形成可明确判定的重叠像素，至少覆盖负节点在下、正常节点居中、正节点在上，以及嵌套上下文整体原子覆盖外层成员。
- CPU 断言关键像素为最终上层节点颜色并验证未被重叠覆盖的底层像素仍正确。
- GPU 初始化遵循现有 `GpuRenderer::new()` 与 `RenderError::GpuUnavailable(reason)` 显式跳过模式；GPU 可用时断言目标尺寸一致、命令列表一致，现有容差内像素一致。
- 保留现有 `320 x 200` 垂直切片、溢出裁剪与 CPU/GPU 基线测试不变，作为缺省兼容回归。

### Step 3：运行测试确认并复跑

```bash
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-vertical-slice --test vertical_slice
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
```

**检查点：** 显示列表与命中测试只用最终 `stacking_order` 并互为逆序；透明、隐藏和高 `z-index` 裁剪边界正确；几何/关系/来源/flex 不变量成立；缺省基线与 CPU/GPU 一致性均通过。

## Task 5：文档、ECC 审查、完整验证与门禁收尾

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Add: `docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-review.md`
- Add: `docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-consistency.md`
- Modify: `openspec/changes/layout-stacking-contexts-foundation/tasks.md`

**Interfaces:**

- Consumes：Task 1-4 的实现、测试与真实运行结果。
- Produces：能力/限制一致的文档、ECC Rust 与安全审查记录、一致性复核、验证记录及仅按真实证据勾选的任务清单。

### Step 1：更新能力、架构与蓝图文档

- `docs/language-subset.md`：补充 `ZIndex::{Auto, Integer(i32)}`、根模块重导出、`Style.z_index: Option<ZIndex>` 缺省 `None` 与 `apply_over` 规则；记录 `style!` 的有符号十进制整数与 `auto` 白名单、归一化与拒绝项，明确无运行期解析。
- `docs/layout-geometry.md`：把“`stacking_order` 始终等于建树先序”的旧描述更新为缺省保持先序、显式整数按层叠上下文分组；准确记录根/显式整数上下文、`Auto` 不建上下文、三组排序、同值先序、原子性与不逃逸、`LayoutNode.z_index`/`stacking_context` 及显示/命中共享顺序；明确裁剪与层叠独立。
- `docs/architecture.md`：说明 `rgui-lang` 在建树后一次性派生最终层叠顺序，`LayoutTree` 仍是绘制与命中的唯一事实源，CPU/GPU 继续消费同一 `DisplayList`，并保持无环 DAG 与无运行期解析约束。
- `docs/framework-blueprint.md` 第 6.1、6.4 节：将静态 `z-index` 与层叠上下文基础标记为已实现子集，同时保留绝对/固定/粘性定位、滚动、分轴溢出、完整 CSS 绘制阶段、`opacity`/`transform`/`isolation` 上下文、grid、文本、增量布局等后续差距，不夸大为完整 CSS 层叠。
- `docs/verification.md`：只写入实际执行过的命令、退出状态与关键结果，不提前填写未运行证据。

### Step 2：执行 ECC Rust 与安全审查

实现完成后，依据 `rust-patterns`、`rust-testing` 与 `security-review` 检查并记录：

1. 公开 API：`ZIndex` derive、根模块重导出、`Style` 保持兼容 trait；新增公开无副作用方法如有则带 `#[must_use]`。
2. 宏安全：`z-index` 白名单严格，仅 ASCII 十进制数字与受控符号，使用完整 `i32` 解析并返回编译期诊断；无运行期解析、宏注入、宽松接受或 panic 路径。
3. 布局安全：排序阶段基于树不变量无越界/环风险、无非有限数参与、无非确定性容器迭代顺序；每节点恰好输出一次，`stacking_order` 唯一连续；不修改几何/裁剪/可见性。
4. 单一事实源：`display_list` 与 `hit_test` 不读取样式、不重算层叠；透明与不可见语义不回归。
5. 架构红线：无新 crate/依赖/反向边/循环；无 `unsafe`；不修改第三方 `block v0.1.6` 依赖链提示。

将范围、发现与处理结果写入 `docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-review.md`；任何阻塞发现必须修复、复跑相关验证并更新记录后再继续。

### Step 3：运行完整质量门禁

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
cargo metadata --no-deps --format-version 1
openspec validate layout-stacking-contexts-foundation --strict --no-interactive
git diff --check
```

将每条命令的真实退出状态与关键输出摘要写入 `docs/verification.md`。若格式检查发现问题，最多迭代三次修复后复跑；不得忽略 workspace 源码错误、Clippy 警告或测试失败。第三方 `block v0.1.6` 提示按已批准约束忽略，不修改依赖链。

### Step 4：一致性复核与任务清单

在 `docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-consistency.md` 逐项核对：

- 批准规格中的每条 Requirement/Scenario 都能映射到实现与具体测试名称/结果。
- `proposal.md`、`design.md`、`specs/*/spec.md` 未被实现阶段修改，能力边界与非目标一致。
- `ZIndex`、`Style.z_index`、`LayoutNode` 字段、`style!` 合法/非法语义与公开签名一致。
- 层叠上下文资格、三组顺序、稳定先序、原子性、不逃逸、根不逃逸与 `Integer(0)`/`Auto` 区分全部有测试证据。
- 缺省 `320 x 200`、盒模型、flex、溢出裁剪、命中与 CPU/GPU 像素基线无回归；`docs/verification.md` 中每条命令与结果均真实可复现。
- 文档、蓝图、任务清单与实现准确区分已交付的层叠基础与尚未实现的定位、滚动、完整 CSS 层叠、grid、文本和增量布局。

确认以上全部真实通过后，再更新 `openspec/changes/layout-stacking-contexts-foundation/tasks.md`，仅勾选已经完成并有证据的条目；随后按 delivery-conductor 流程准备评审与验证证据并申请最终交付批准。未经 `delivery_approved` 或用户明确指令，不执行规格同步、归档、提交、创建分支或推送。

**检查点：** 格式、Clippy、workspace 测试、workspace 检查工具、垂直切片双后端、视口示例、OpenSpec 严格校验、依赖元数据与差异检查均有真实结果；ECC/安全审查与一致性复核无未解决阻塞项；文档只用已验证数字；`tasks.md` 只勾选有证据的条目。
