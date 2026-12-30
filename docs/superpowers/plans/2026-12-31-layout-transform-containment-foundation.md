# 有效 transform 包含块与层叠上下文基础实现计划

> **执行状态：已完成实现、验证与一致性复核。**

> **For agentic workers:** 必须按本计划逐任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不得模拟批准、不得改写已批准规格，也不得跳过任何人工门禁。

**Goal:** 在版本 `1.13` 已交付的受限静态 2D `transform: translate(...)` 基础上，交付版本 `1.14` 的有效 `transform` 包含块与层叠上下文闭环：严格以 `Style.transform.is_some()` 判定有效 `transform`，包括显式 `Transform::Translate { x: 0.0, y: 0.0 }`；让有效 `transform` 触发原子层叠上下文，让绝对与固定定位选择最近有效 `transform` 祖先的 `content_box`，并仅在不存在有效 `transform` 祖先时保留固定节点的视口隔离；同步完成最终几何、裁剪、可见性、显示列表、命中测试、交互运行时、数值安全、CPU/GPU 一致性与版本文档。

**Architecture:** `rgui-lang/src/style.rs` 已公开 `Transform::Translate { x, y }` 与 `Style.transform: Option<Transform>`，本轮不新增样式语法或公开布局入口。`rgui-lang/src/layout.rs` 在原始样式归一化时把 `Style.transform.is_some()` 保存为内部布尔事实，并在遍历上下文和视觉元数据中向子树传递“最近有效 `transform` 祖先的 `content_box`”；当前节点自身只更新传给后代的上下文，因此节点不会成为自己的包含块，而根节点、固定节点或其他祖先都可成为其后代候选。层叠上下文按根节点、显式整数 `z-index` 或有效 `transform` 建立；`apply_stacking_order` 将所有 `stacking_context == true` 的节点视为原子边界，使 `ZIndex::Auto` 的 `transform` 上下文留在正常流组而不让后代逃逸。固定节点的滚动基底与最终视觉/裁剪重置只在不存在有效 `transform` 祖先时发生。最终结果仍只通过 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_context` 与 `stacking_order` 传递给 `display_list`、`hit_test`、交互运行时和 CPU/GPU 后端。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-runtime`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；使用单元测试、集成测试、交互运行时事件/重放测试和 CPU/GPU 离屏渲染。不新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT、动态解释器或 tracing GC。

**Spec:** `openspec/changes/layout-transform-containment-foundation/proposal.md`、`design.md`、`tasks.md`、`specs/layout-transform-containment/spec.md` 及该变更下全部 delta specs；对应 OpenSpec 变更 `layout-transform-containment-foundation`。

**Route:** `T2 | OpenSpec + Superpowers + ECC`

## Global Constraints

- `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、测试、宏、`Cargo.toml`、实现文档、审查报告或 `.codex/`。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若与已批准规格冲突，立即停止并走规格重新确认，不得用代码静默覆盖契约。
- 首次编辑任一 Rust 源文件前，必须先加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载 ECC `security-review` 并完成代码与安全审查。
- 有效 `transform` 的唯一判据必须是原始 `Style.transform.is_some()`，包括 `Transform::Translate { x: 0.0, y: 0.0 }`；不得通过 `LayoutNode.translate == (0.0, 0.0)` 推断缺省，也不得把显式零平移归一化为 `None`。
- `rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs`、`rgui-macros/src/css.rs`、`rgui-runtime/src/**` 的现有公开 API 与职责保持不变；本轮不新增 `Transform` 变体、不新增布局入口签名、不改变五变体 `Position`/`Overflow`、不迁移到 padding box。
- 根节点始终建立层叠上下文；非根节点仅在归一化 `z_index == ZIndex::Integer(_)` 或有效 `Style.transform` 时建立上下文。`Position::Fixed`、`Position::Sticky`、相对定位和 `overflow` 本身不建立上下文。
- 有效 `transform` 且 `z_index == ZIndex::Auto` 的上下文必须留在正常流组并作为原子成员排序，内部负整数、正常流与正整数后代不得逃逸到外层上下文重新排序。
- 绝对包含块取最近满足 `Position != Position::Static` 或有效 `Style.transform` 的祖先的 `content_box`；固定包含块取最近有效 `Style.transform` 祖先的 `content_box`，不存在时回退目标视口。候选节点自身不因自己的 `transform` 成为自己的包含块；根节点与节点自身有效 `transform` 对后代生效。
- 固定节点仅在不存在有效 `transform` 祖先时执行视口隔离重置；存在有效 `transform` 祖先时，固定节点按路径累计祖先滚动、相对/粘性位移、继承 `translate` 与祖先裁剪，不再无条件重置。
- 有效 `transform` 不得改变正常流、尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。
- `display_list` 与 `hit_test` 只消费布局树最终字段，不重新读取样式或重算层叠、包含块、裁剪与平移；CPU 与 GPU 继续消费同一 `DisplayList`。
- 数值累计使用既有 `f64` 中间精度、归一化与 `MAX_LAYOUT_EXTENT` 钳制；公开几何有限、负零归零、宽高非负且无 panic；重复布局逐项确定。显式非有限 `Translate` 仍属于有效 `Style.transform`，其分量按既有规则归一化为零。
- 所有受影响文档与能力规格保持一致并统一标注版本 `1.14`；保留旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc`、三维变换、grid、文本测量、增量布局、`clip-path` 等非目标。
- 最终验证不得只凭代码推断；所有完成声明必须以实际命令输出与证据为准，验证通过后才能勾选任务/计划并归档。

## File Map

### 实现文件

- Modify `rgui-lang/src/layout.rs`: 在 `NormalizedStyle`、`NodeVisualMeta` 与 `TraversalContext` 中记录并传播有效 `transform` 事实与最近有效 `transform` 祖先的 `content_box`；更新层叠上下文判定、`apply_stacking_order` 原子边界、绝对/固定包含块选择、固定滚动基底与最终视觉/裁剪的条件重置。不得改变公开 `LayoutNode` 字段或布局入口签名。

### 测试文件

- Create `rgui-lang/tests/layout_transform_containment.rs`: 覆盖有效零平移与缺省差异、`Auto` 原子上下文、绝对/固定 `content_box` 候选、根/自身候选、条件固定隔离、裁剪/可见性/显示/命中、正常流/树/滚动/粘性不变量及确定性的核心集成测试。
- Modify `rgui-lang/tests/layout_stacking_contexts.rs`: 增加显式零平移、非零有效 `transform`、`Auto` 原子化、整数 `z-index` 组合，以及固定/粘性/相对定位/`overflow` 不单独建上下文的测试。
- Modify `rgui-lang/tests/layout_transform_translate.rs`: 更新 `nested_translate_propagates_and_records_only_own_translate` 的层叠断言；修正固定边界测试为“有有效 `transform` 祖先时继续累计”的新语义，并增加“无有效 `transform` 祖先时仍视口隔离”的回归测试。
- Modify `rgui-lang/tests/layout_transform_clipping.rs`: 修正带 `transform` 裁剪祖先对固定子树的裁剪预期，并保留无 `transform` 裁剪祖先下固定子树逃逸的回归测试。
- Modify `rgui-lang/tests/layout_transform_numeric.rs`: 增加有效 `transform` 在非有限/极值/零视口/零尺寸包含块/重复布局下的有限确定性测试。
- Modify `rgui-runtime/tests/transform_translate.rs`: 增加 `Auto` 原子的指针/滚轮目标、条件固定裁剪命中与相同事件脚本确定重放测试。
- Create `apps/rgui-vertical-slice/tests/transform_containment.rs`: 增加同一 `DisplayList` 的 CPU/GPU 一致性、条件固定裁剪像素与无 `transform` 固定基线回归场景。

### 文档与审查

- Modify `docs/language-subset.md`
- Modify `docs/layout-geometry.md`
- Modify `docs/architecture.md`
- Modify `docs/framework-blueprint.md`（第 6.1、6.4、6.8 节与成熟度/版本表）
- Modify `docs/verification.md`
- Create `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-review.md`
- Create `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-consistency.md`

---

## Task 1：有效 transform 元数据、层叠上下文与 Auto 原子排序

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_stacking_contexts.rs`
- Modify: `rgui-lang/tests/layout_transform_translate.rs`

**Interfaces:**
- Consumes: `Style.transform: Option<Transform>`、既有 `NormalizedStyle`、`LayoutNode.translate`、`LayoutNode.stacking_context`、`LayoutNode.z_index` 与 `apply_stacking_order`。
- Produces: `NormalizedStyle.has_transform: bool`（由原始 `Style.transform.is_some()` 赋值，包含显式 `Translate { x: 0.0, y: 0.0 }`）；根节点/整数 `z-index`/有效 `transform` 的上下文判定；`apply_stacking_order` 对所有 `stacking_context == true` 节点采用原子边界。

- [x] **Step 0: 加载必需的语言技能**

在首次编辑任何 Rust 源文件之前，加载 ECC `rust-patterns` 与 `rust-testing`，按其中的所有权、借用、错误处理、测试组织与命名约束执行本任务。不得在未加载前写入 Rust 代码。

- [x] **Step 1: 先写层叠上下文与原子排序失败测试**

在 `rgui-lang/tests/layout_stacking_contexts.rs` 增加以下测试：

1. `explicit_zero_translate_creates_auto_stacking_context_while_none_does_not`
   - 用同一视图与其余样式构造两个布局：一个节点的 `Style.transform` 为 `None`，另一个为 `Some(Transform::Translate { x: 0.0, y: 0.0 })`，两者 `z_index` 都为 `Some(ZIndex::Auto)`。
   - 断言两个节点的 `LayoutNode.translate` 都是 `(0.0, 0.0)`，`z_index` 都为 `ZIndex::Auto`，正常流几何相同。
   - 断言缺省 `transform` 节点 `stacking_context == false`，显式零平移节点 `stacking_context == true`。

2. `auto_transform_context_is_atomic_and_keeps_descendants_contiguous`
   - 构造根节点下按源树顺序包含 `outside_neg`（`z-index: -1`）、`ctx`（`z-index: auto` 且 `transform: translate(0px, 0px)`）、`outside_pos`（`z-index: 3`）的视图；`ctx` 内按源树顺序包含 `ctx_neg`（`z-index: -2`）、`ctx_normal`（缺省 `z-index`）、`ctx_pos`（`z-index: 2`）。
   - 断言 `ctx.stacking_context == true`，`ctx_neg.stacking_order < ctx_normal.stacking_order < ctx_pos.stacking_order`。
   - 断言 `outside_neg.stacking_order` 早于 `ctx` 及其全部后代，`outside_pos.stacking_order` 晚于 `ctx` 及其全部后代。
   - 断言没有任何外层节点的 `stacking_order` 落在 `ctx` 子树的最小与最大 `stacking_order` 之间；`stacking_order` 仍为从 `0` 到节点数减一的稠密序列且根节点为 `0`。

3. `valid_transform_and_integer_z_index_preserve_integer_group_order`
   - 两个同源顺序兄弟都使用相同整数 `z-index`，其中一个额外带有效 `transform`。
   - 断言二者都 `stacking_context == true`，仍处于相同整数分组，同值按源树先序决胜；另加一个更大正整数兄弟，保证负/正常/正三组顺序不变。

4. `fixed_sticky_relative_and_overflow_without_transform_do_not_create_context`
   - 四个非根节点分别只声明 `position: fixed`、`position: sticky`、`position: relative`、`overflow: hidden`（并覆盖 `overflow: clip`），均无整数 `z-index` 与 `transform`。
   - 断言四者 `stacking_context == false`，`z_index == ZIndex::Auto`。

在 `rgui-lang/tests/layout_transform_translate.rs` 修改 `nested_translate_propagates_and_records_only_own_translate`：

- 保留节点 ID、父子关系、`children`、`source_path`、`z_index`、正常流尺寸与最终平移几何断言。
- 去掉“带 `transform` 前后 `stacking_context`/`stacking_order` 完全相等”的旧断言；改为断言根节点 `stacking_context == true`，`a`、`b`、`c` 因有效 `transform` 且 `z_index == Auto` 均为 `true`，未声明 `transform` 的 `sibling` 为 `false`。

- [x] **Step 2: 运行测试确认按预期失败**

Run: `cargo test -p rgui-lang --test layout_stacking_contexts`

Expected: FAIL；显式零平移节点仍为 `stacking_context == false`，`Auto` 上下文内的负/正后代逃逸到外层，`nested_translate_propagates_and_records_only_own_translate` 因旧实现未让带 `transform` 的节点建立上下文而失败。

- [x] **Step 3: 做最小实现**

在 `rgui-lang/src/layout.rs`：

1. 在 `NormalizedStyle` 中新增内部字段 `has_transform: bool`，在样式归一化入口从原始 `Style.transform.is_some()` 赋值；不得从归一化后的 `translate: Point` 反推。保留 `translate: Point` 作为节点自身平移贡献。
2. 在布局节点元数据构造处计算 `stacking_context = is_root || matches!(z_index, ZIndex::Integer(_)) || normalized.has_transform`，并写入既有公开 `LayoutNode.stacking_context`；`z_index` 保持原归一化值，根节点 `z-index` 仍不参与父级排序。
3. 修改 `apply_stacking_order` 的收集与递归逻辑：收集某个层叠上下文的后代时，只要遇到 `node.stacking_context == true`，就把该节点作为当前上下文的单个原子成员收集，不把其内部后代收集到外层；在所属上下文内继续递归排序该子上下文。`ZIndex::Auto` 且由有效 `transform` 建立的上下文留在正常流组，源树先序作为正常组成员顺序，内部再按负、正常、正三组稳定排序。保留显式整数上下文的负/正常/正分组、同值源树先序与稠密 `u32` 输出。
4. 不修改 `display_list`、`hit_test` 或公开字段类型；它们继续消费最终 `stacking_order`。

- [x] **Step 4: 复跑层叠与 translate 测试确认通过**

Run: `cargo test -p rgui-lang --test layout_stacking_contexts`

Expected: PASS，所有新增 `Auto` 原子上下文、零平移差异、整数组合和定位不建上下文断言通过。

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: PASS；`nested_translate_propagates_and_records_only_own_translate` 已按 1.14 上下文语义更新并保持正常流、尺寸与最终平移几何不变。

---

## Task 2：绝对与固定包含块选择及根/自身候选

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_containment.rs`

**Interfaces:**
- Consumes: Task 1 的 `NormalizedStyle.has_transform`、既有 `TraversalContext`、`absolute_containing_block`、`viewport_rect`、`NodeVisualMeta` 与布局求解入口。
- Produces: `TraversalContext.nearest_transform_block: Option<Rect>` 与 `NodeVisualMeta.nearest_transform_block: Option<Rect>`（均表示当前节点的最近有效 `transform` 祖先的 `content_box`，不包含当前节点自身）；绝对包含块同时考虑 `Position != Position::Static` 与 `has_transform`；固定包含块使用 `nearest_transform_block.unwrap_or(viewport_rect)`；当前节点若 `has_transform`，仅把自身 `content_box` 写入传给后代的上下文。

- [x] **Step 1: 先写包含块选择失败测试**

创建 `rgui-lang/tests/layout_transform_containment.rs`，提供节点查询、几何近似断言与显示/命中辅助函数，并加入以下测试：

1. `absolute_uses_nearest_static_transform_ancestor_content_box`
   - 根下有一个 `Position::Static`、带 `padding: 10px`、宽度/高度明确的祖先，设置 `transform: translate(0px, 0px)`；其内部有更外层的定位祖先与更近的静态 `transform` 祖先时，绝对节点必须选取更近的静态 `transform` 祖先。
   - 绝对节点使用百分比 `left`/`top` 与百分比宽高；断言其 `content_box` 是候选祖先的 `content_box`，而不是 border box 或 padding box，求解结果与精确容差断言一致。

2. `absolute_chooses_nearest_positioned_or_transform_ancestor_by_path_order`
   - 构造两个深度顺序相反的场景：`Position::Relative` 祖先比带有效 `transform` 的 `Position::Static` 祖先更近，以及静态 `transform` 祖先更近。
   - 断言系统选择路径上距离节点最近的满足 `Position != Static || has_transform` 的祖先，不固定优先定位或 `transform` 类型。

3. `absolute_self_transform_is_not_own_containing_block_while_root_transform_is_candidate`
   - 绝对节点自身带有效 `transform`，其父链无其他候选，但根节点带有效 `transform` 且 `content_box` 已知；断言绝对节点仍以根节点 `content_box` 为包含块，自身 `transform` 不成为自身包含块。
   - 另一场景中根节点无有效 `transform`、无定位祖先，断言绝对节点回退目标视口；对同一节点移除自身 `transform` 后，其自身求解包含块不变。

4. `fixed_uses_nearest_transform_ancestor_content_box`
   - 固定节点路径上有多个有效 `transform` 祖先，最近祖先带非零 `padding`、明确 `content_box`；固定节点使用百分比 `left`/`top` 与百分比宽高。
   - 断言固定节点以最近祖先的 `content_box` 求解，不跳过最近候选回退视口，不使用 padding box；最近 `transform` 祖先为 `Position::Static` 时同样命中。

5. `fixed_without_transform_ancestor_uses_viewport`
   - 固定节点路径仅有 `Static`、`Relative`、`Absolute`、`Sticky` 祖先，均无有效 `transform`；断言固定节点继续以目标视口为包含块，百分比 inset/尺寸按视口求解。

6. `fixed_root_and_fixed_self_transform_are_descendant_candidates`
   - 根节点设置有效 `transform` 时，固定后代以根节点 `content_box` 为包含块；固定节点自身设置有效 `transform` 时，其内部绝对与固定后代以该固定节点 `content_box` 为最近候选。
   - 断言固定节点自身不作为自己的包含块，内部嵌套固定按最近候选继续解析，不泄漏外层平移。

7. `zero_size_transform_containing_block_does_not_fall_back`
   - 最近有效 `transform` 祖先的 `content_box` 宽高为零，路径更外层存在更大定位候选且目标视口有面积；断言绝对/固定节点使用该零尺寸候选得到有限确定结果，不跳过零尺寸候选。

- [x] **Step 2: 运行测试确认按预期失败**

Run: `cargo test -p rgui-lang --test layout_transform_containment`

Expected: FAIL；绝对节点仍跳过静态 `transform` 祖先，固定节点仍无条件使用视口包含块，根/自身候选与零尺寸候选断言未满足。

- [x] **Step 3: 做最小包含块实现**

在 `rgui-lang/src/layout.rs`：

1. 在 `TraversalContext` 增加 `nearest_transform_block: Option<Rect>`，初始根上下文为 `None`；遍历节点时把当前 `nearest_transform_block` 作为当前节点自身求解使用的“祖先 transform 候选”。节点自身布局完成并得到 `content_box` 后，若 `NormalizedStyle.has_transform == true`，才把传给子节点的 `nearest_transform_block` 更新为 `Some(current_content_box)`。当前节点自身不可见自己的新值。
2. 将同一继承结果记录到 `NodeVisualMeta.nearest_transform_block`，供后续滚动基底与最终视觉/裁剪阶段使用；当前节点自身 `has_transform` 仅影响子节点。
3. 更新 `descendant_absolute_containing_block` 以及遍历中 `absolute_containing_block` 的更新条件：候选祖先为 `Position != Position::Static || normalized.has_transform`，最近候选的 `content_box` 作为包含块；根节点和任何带 `transform` 的静态、相对、绝对、固定、粘性祖先都可成为后代候选，而当前节点不使用自己的 `content_box` 作为自己的包含块。
4. 固定定位求解的包含块改为 `context.nearest_transform_block.unwrap_or(context.viewport_rect)`；无候选祖先保持目标视口，存在候选时使用候选 `content_box`，所有 inset/百分比/自动尺寸继续复用既有单轴求解公式。
5. 不修改正常流求解、节点 ID、父子关系、`children`、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入；不把包含块迁移到 padding box。

- [x] **Step 4: 复跑包含块与既有定位测试确认通过**

Run: `cargo test -p rgui-lang --test layout_transform_containment`

Expected: PASS，所有绝对/固定包含块、根/自身候选、零尺寸候选与视口回退测试通过。

Run: `cargo test -p rgui-lang --test layout_absolute_positioning`

Expected: PASS，无有效 `transform` 的既有绝对定位缺省路径不回归。

Run: `cargo test -p rgui-lang --test layout_fixed_positioning`

Expected: PASS，无有效 `transform` 的既有固定定位视口路径不回归。

---

## Task 3：固定条件隔离、最终几何/裁剪/显示/命中、数值与双后端闭环

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_transform_containment.rs`
- Modify: `rgui-lang/tests/layout_transform_translate.rs`
- Modify: `rgui-lang/tests/layout_transform_clipping.rs`
- Modify: `rgui-lang/tests/layout_transform_numeric.rs`
- Modify: `rgui-runtime/tests/transform_translate.rs`
- Create: `apps/rgui-vertical-slice/tests/transform_containment.rs`

**Interfaces:**
- Consumes: Task 1 的上下文判定与原子排序、Task 2 的 `NodeVisualMeta.nearest_transform_block`、既有 `compute_scrolled_base_borders`、`apply_visual_geometry`、`display_list`、`hit_test`、交互运行时和渲染后端。
- Produces: 固定节点仅在 `Position::Fixed && nearest_transform_block.is_none()` 时重置祖先滚动/视觉累计与裁剪；存在有效 `transform` 祖先时按普通路径累计滚动、相对/粘性位移、继承 `translate` 与祖先裁剪；最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order` 一致驱动显示、命中、运行时与 CPU/GPU；所有数值与重复布局保持有限确定。

- [x] **Step 1: 先写条件隔离与最终消费失败测试**

1. 修改 `rgui-lang/tests/layout_transform_translate.rs`：
   - 将旧固定边界测试更新为 `fixed_under_transform_ancestor_accumulates_ancestor_visual_geometry_and_clip`：祖先具有非零 `position: relative` 偏移、有效 `transform`、滚动/非零 `translate`，固定节点自身也有有效 `transform`；断言固定节点按祖先 `content_box` 求解并继续累计祖先相对/滚动/`translate` 与自身 `translate`，不再按视口重置。
   - 新增 `fixed_without_transform_ancestor_isolates_ancestor_translate_and_nested_fixed`：移除祖先及固定节点路径上的所有有效 `transform`，保留相对定位、滚动和嵌套固定；断言固定节点及嵌套固定仍执行 1.13 的视口隔离，祖先 `translate`/滚动不进入固定几何，且树、正常流和 `translate` 自身值不变。

2. 修改 `rgui-lang/tests/layout_transform_clipping.rs`：
   - 将 `translated_clip_ancestor_clips_flow_but_not_fixed_subtree_and_order_is_unchanged` 更新为 `transform_clip_ancestor_clips_fixed_subtree_and_preserves_order`：带有效 `transform` 的裁剪祖先必须同时裁剪普通流与固定子树，更新固定节点 `border_box`、`clip_rect`、`visible`、显示命令与命中断言；外部正整数兄弟仍在该祖先排序之后。
   - 新增 `untransformed_clip_ancestor_does_not_clip_fixed_subtree`：裁剪祖先无有效 `transform` 时，固定子树仍逃逸祖先裁剪，以视口为包含块并保持 1.13 的显示、命中与几何结果。

3. 在 `rgui-lang/tests/layout_transform_containment.rs` 增加：
   - `auto_transform_context_display_and_hit_follow_final_stacking_and_clip`：`Auto` 有效 `transform` 上下文包含重叠的负/正常/正 `z-index` 后代、被裁剪不可见后代，外部存在重叠兄弟；断言显示命令顺序与 `stacking_order` 一致，不可见后代不生成命令且不可命中，外部兄弟不能抢占原子上下文内部排序。
   - `transform_containment_preserves_flow_tree_scroll_and_sticky_inputs`：对比无 `transform` 基线与添加显式零平移/非零 `transform` 的布局，断言节点数量、ID、父子关系、`children`、`source_path`、`z_index`、正常流宽高与位置、滚动范围、应用滚动偏移、粘性求解输入逐项一致；仅允许包含块/最终视觉/裁剪/层叠字段按规格变化。
   - `fixed_under_transform_ancestor_keeps_ancestor_scroll_and_clip_accumulation`：祖先同时具有滚动、相对偏移、有效 `transform` 与 `overflow: clip`，固定节点位于裁剪区外与移入裁剪区两种状态；断言有 `transform` 祖先时 `clip_rect`、`visible`、显示命令与命中均按普通路径累计，无 `transform` 路径保持视口逃逸。

4. 在 `rgui-lang/tests/layout_transform_numeric.rs` 增加：
   - `non_finite_translate_still_counts_as_effective_transform_and_is_finite_repeatable`：包含 `NaN`/`INFINITY`/`NEG_INFINITY`/`-0.0` 的程序化 `Transform::Translate` 节点仍视为有效 `transform`（建立上下文并作为包含块候选），其平移按既有规则归一化为零，连续两次布局逐项相等且所有公开几何有限。
   - `zero_viewport_and_extreme_transform_containment_are_deterministic`：组合零视口、`f32::MAX`/`f32::MIN` 平移、零尺寸有效 `transform` 候选、嵌套固定、`Auto` 原子上下文和裁剪空交集，断言重复布局相等、无 panic、宽高非负、负零归零。

5. 在 `rgui-runtime/tests/transform_translate.rs` 增加：
   - `auto_transform_context_selects_pointer_and_wheel_target_from_final_stacking_order`：显式零平移且 `z-index: auto` 的原子上下文与外部重叠节点同时覆盖查询点，分别派发点击与滚轮，断言运行时使用布局树最终 `stacking_order` 与裁剪结果，命中与滚动目标不在运行时重排。
   - `fixed_under_transform_ancestor_respects_ancestor_clip_in_pointer_routing`：结构相同的固定按钮分别处于有、无有效 `transform` 祖先的滚动裁剪路径；有候选且位于裁剪区外时不命中，移入有效裁剪区后恢复点击，无候选时仍按视口隔离可命中。
   - `zero_translate_and_conditional_fixed_scripts_replay_identically`：两个独立 `InteractionRuntime` 重放同一包含缺省 `transform`、显式零平移、有效 `transform` 祖先、固定条件裁剪、滚动与同步边界的事件脚本，断言每一步消息、焦点、滚动偏移、布局、最终几何、`clip_rect`、`visible`、`stacking_order`、显示列表与命中目标逐项一致。

6. 创建 `apps/rgui-vertical-slice/tests/transform_containment.rs`：
   - 构造一个包含 `Auto` 有效 `transform` 原子上下文、重叠整数兄弟、有效 `transform` 裁剪祖先、固定子树、滚动与粘性的场景，只生成一个 `DisplayList` 并分别交给 `CpuRenderer` 与 `GpuRenderer`；断言 `DisplayList` 引用/内容相同、几何与裁剪一致、关键像素颜色一致、最大通道差不超过既有容差 `3`。
   - 构造无 `transform` 的固定隔离基线场景，断言 CPU/GPU 结果与版本 `1.13` 固定基线一致；`GpuRenderer::new()` 返回 `GpuUnavailable` 时打印包含场景名的明确 `SKIP` 原因并保留全部 CPU 断言，不得把跳过写成 GPU 实测通过。

- [x] **Step 2: 运行测试确认按预期失败**

Run: `cargo test -p rgui-lang --test layout_transform_containment`

Expected: FAIL；有有效 `transform` 祖先的固定节点仍无条件重置视觉累计与裁剪，裁剪祖先与固定子树、显示/命中及不变量断言失败。

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: FAIL；固定边界旧预期与 1.14 条件隔离不符，新的“无 transform 祖先”回归断言在旧实现下也未完整区分。

Run: `cargo test -p rgui-lang --test layout_transform_clipping`

Expected: FAIL；带有效 `transform` 的裁剪祖先尚未裁剪固定子树。

Run: `cargo test -p rgui-lang --test layout_transform_numeric`

Expected: FAIL；极端/零尺寸包含块与有效零平移组合尚未覆盖条件隔离和原子边界。

Run: `cargo test -p rgui-runtime --test transform_translate`

Expected: FAIL；运行时消费的布局最终几何/裁剪尚未体现条件固定隔离。

Run: `cargo test -p rgui-vertical-slice --test transform_containment`

Expected: FAIL；场景中的固定子树几何/裁剪尚未按 1.14 路径输出，CPU/GPU 像素与几何断言未满足。

- [x] **Step 3: 做最小条件隔离与最终视觉实现**

在 `rgui-lang/src/layout.rs`：

1. 在 `compute_scrolled_base_borders` 中，把无条件 `Position::Fixed` 滚动基底重置改为仅在 `nearest_transform_block.is_none()` 时执行；存在有效 `transform` 祖先时，固定节点沿用普通后代的祖先滚动累计和相对/粘性/继承 `translate` 路径。无候选时保持 1.13 的固定重置结果。
2. 在 `apply_visual_geometry` 中，把无条件 `Position::Fixed` 视觉累计与裁剪重置改为仅在 `nearest_transform_block.is_none()` 时执行；存在有效 `transform` 祖先时，按普通路径累计祖先滚动、相对/粘性位移、祖先与自身 `translate`，并应用路径上的有效 `clip_rect` 交叠；累加使用既有 `f64` 中间精度、归一化、钳制与负零归零。
3. 确保当前节点自身 `has_transform` 只在其 `content_box` 生成后写入子节点上下文；固定节点自身不因自己的 `transform` 重置自身祖先判定，但其后代可以把该固定节点的 `content_box` 作为最近候选。嵌套固定节点重复使用其各自 `nearest_transform_block` 判定。
4. 保持 `display_list` 与 `hit_test` 不读取样式、不重新计算包含块/上下文/裁剪/平移；只调整布局树写出的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`。`rgui-runtime/src/**` 不新增第二套几何计算；若运行时测试失败，只能修复消费最终字段的路径，不得复制布局语义。
5. 不新增公开字段或布局入口参数；不改变五变体 `Position`/`Overflow`、单 `clip_rect` 或既有数值归一化 helper 的公开契约。

- [x] **Step 4: 复跑全部受影响测试确认通过**

Run: `cargo test -p rgui-lang --test layout_transform_containment`

Expected: PASS，条件固定隔离、绝对/固定包含块、`Auto` 原子显示/命中、不变量与确定性全部通过。

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Run: `cargo test -p rgui-lang --test layout_transform_clipping`

Run: `cargo test -p rgui-lang --test layout_transform_numeric`

Expected: 三个测试目标均 PASS；旧 1.13 固定基线语义只在无有效 `transform` 祖先路径保持，1.14 条件路径按新规格通过。

Run: `cargo test -p rgui-lang --test layout_stacking_contexts`

Expected: PASS，层叠上下文与原子排序无回归。

Run: `cargo test -p rgui-lang --test layout_absolute_positioning`

Run: `cargo test -p rgui-lang --test layout_fixed_positioning`

Run: `cargo test -p rgui-lang --test layout_scroll_container`

Run: `cargo test -p rgui-lang --test layout_sticky_positioning`

Expected: 全部 PASS，无 `transform` 既有路径及滚动/粘性/定位回归通过。

Run: `cargo test -p rgui-runtime --test transform_translate`

Expected: PASS；指针、滚轮、焦点/裁剪与重放均消费布局树最终字段，相同脚本结果逐项一致。

Run: `cargo test -p rgui-vertical-slice --test transform_containment`

Expected: PASS；CPU/GPU 消费同一 `DisplayList` 并在既有容差内一致；GPU 不可用时仅允许明确 `GpuUnavailable` 原因下的 `SKIP`，所有 CPU 断言仍须通过。

---

## Task 4：将语言、几何、架构、蓝图与验证文档更新到 1.14

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`

**Interfaces:**
- Consumes: Task 1–3 已实际通过的实现、测试、运行时与 CPU/GPU 结果。
- Produces: 五份文档一致的版本 `1.14` 说明、有效 `transform` 判定、`Auto` 原子上下文、绝对/固定包含块 `content_box` 候选、固定条件隔离、最终消费与双后端证据，以及准确的剩余非目标。

- [x] **Step 1: 更新语言、几何与架构说明**

在 `docs/language-subset.md` 记录：合法 `style!` 语法不变；有效 `transform` 严格为 `Style.transform.is_some()`；显式 `translate(0, 0)` 与缺省 `transform: None` 在正常流几何相同但层叠上下文与包含块候选语义不同；`rotate`、`scale`、`skew`、`transform-origin`、多函数列表、百分比/`calc`、三维变换仍不在子集。

在 `docs/layout-geometry.md` 记录：根节点始终为层叠上下文；非根节点在显式整数 `z-index` 或有效 `transform` 时建立上下文；`Auto` `transform` 上下文为正常流原子成员；绝对包含块候选为最近 `Position != Static || has_transform` 祖先的 `content_box`；固定包含块为最近有效 `transform` 祖先的 `content_box`，否则视口；根/自身候选边界；固定隔离仅在无有效 `transform` 祖先时发生；最终 `border_box`/`content_box`/`clip_rect`/`visible`/`stacking_order` 统一驱动显示与命中。

在 `docs/architecture.md` 记录：原始 `Style.transform.is_some()` 事实由 `rgui-lang` 内部遍历传播，`LayoutNode.translate` 只表示自身归一化平移；`apply_stacking_order` 原子边界修复在布局层完成；交互运行时与 CPU/GPU 只消费最终 `DisplayList`/`LayoutTree`，不存在运行期 transform 解析器或第二套层叠/包含块引擎。

- [x] **Step 2: 更新蓝图章节、成熟度表与验证记录**

在 `docs/framework-blueprint.md` 更新第 6.1、6.4、6.8 节与成熟度/版本表：版本升至 `1.14`，记录有效 `transform` 层叠上下文、`Auto` 原子排序、绝对/固定包含块候选、固定条件隔离、最终显示/命中/运行时消费与剩余非目标；移除“`transform` 不创建包含块或层叠上下文”“固定始终以视口为包含块”“固定子树始终逃逸祖先裁剪”“零平移与缺省完全一致”等过期表述。

在 `docs/verification.md` 记录本轮实际运行的测试与质量命令、日期、退出码、关键测试结果、CPU/GPU 实际可用性、`GpuUnavailable` 的明确跳过原因（如有）、最大通道差与 `openspec validate --all --no-interactive` 结果；不得预填未执行结果或虚构数字。OpenSpec 长文本 warning 如仍存在须如实记录，结构校验结果以实际命令输出为准，不把既有 warning 误写为结构失败或测试通过。

- [x] **Step 3: 校验文档一致性与规格结构**

Run: `openspec validate --all --no-interactive`

Expected: PASS；所有变更规格结构有效。若存在已知长文本 warning，记录真实 warning 文本与数量，不修改已批准需求语义规避 warning。

Run: `git diff --check`

Expected: PASS，无空白错误或冲突标记。

---

## Task 5：ECC 审查、完整质量门禁、一致性审计与交付审批

**Files:**
- Create: `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-review.md`
- Create: `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-consistency.md`
- Modify: `openspec/changes/layout-transform-containment-foundation/tasks.md`（仅在实际完成后勾选）
- Modify: `docs/superpowers/plans/2026-12-31-layout-transform-containment-foundation.md`（仅在实际全部验证后更新复选框与执行状态）

**Interfaces:**
- Consumes: Task 1–4 的实现、测试、文档、OpenSpec 任务、ECC 代码/安全审查与完整质量命令。
- Produces: 零未解决发现的 ECC 审查报告、真实可复现验证证据、任务/计划一致性审计、`reviewed`/`verified`/`consistency_verified` 门禁通过及 `delivery_approved` 人工审批请求。

- [x] **Step 1: 加载 ECC 安全审查并完成代码审查**

实现完成后加载 ECC `security-review`，并审查以下重点：

- 原始 `Style.transform.is_some()` 传递、显式零平移与 `None` 区分、不得从 `LayoutNode.translate == (0, 0)` 反推。
- 根/非根层叠上下文条件、`Auto` 原子边界、负/正常/正分组与同值源树先序、稠密 `stacking_order`。
- 绝对/固定 `content_box` 候选、当前节点不自包含、根/自身后代候选、无候选视口回退、零尺寸候选不跳过。
- 固定隔离仅在无有效 `transform` 祖先时触发；有候选时累计滚动、相对/粘性、`translate` 与裁剪；嵌套固定最近候选。
- `display_list`/`hit_test`/运行时只消费最终字段；CPU/GPU 单一 `DisplayList`；无 `unsafe`、无新增依赖/反向依赖、无运行期解析器/JIT/动态引擎/tracing GC。
- 数值有限性、负零归零、`f64` 中间累计、极端/非有限/零视口/重复布局确定性。

把审查范围、发现、修复与零开放项写入 `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-review.md`。任何发现必须先修复并重跑相关测试，再继续最终门禁。

- [x] **Step 2: 运行完整质量门禁并记录真实证据**

依次执行并记录真实退出码与关键输出：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate --all --no-interactive
git diff --check
```

对每条实际执行且通过的命令使用 `record.py --kind command` 登记命令、结果与退出码；任一命令失败必须修复本轮引入的问题并重跑，不得将未执行或失败的命令写成通过。若 GPU 不可用，保留真实 `GpuUnavailable` 诊断与 CPU 路径结果，并在审查报告和 `docs/verification.md` 中明确说明，不宣称 GPU 实测通过。

- [x] **Step 3: 更新任务与计划状态并编写一致性审计**

仅在 Task 1–4 的实现、测试、文档与 Step 2 完整门禁全部实际通过后，勾选 `openspec/changes/layout-transform-containment-foundation/tasks.md` 与本计划的全部复选框，并把本计划最终执行状态更新为完成。不得在验证前提前勾选。

创建 `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-consistency.md`，逐项核对：

- 已批准 `proposal.md`、`design.md`、`tasks.md`、`specs/**/spec.md` 与实现、测试、五份文档完全一致。
- 有效 `transform` 判定、零平移差异、`Auto` 原子上下文、绝对/固定 `content_box` 候选、根/自身候选、固定条件隔离、最终几何/裁剪/显示/命中/运行时、数值确定性与 CPU/GPU 单一 `DisplayList` 均有真实测试或命令证据。
- `openspec validate --all --no-interactive`、格式、Clippy、workspace 测试、`rgui-workspace-checks`、双后端演示、元数据、`git diff --check` 的真实结果与文档记录一致。
- 版本统一为 `1.14`，过期 1.13 声明已移除，剩余非目标准确，`open_findings = 0`。

- [x] **Step 4: 登记审查与一致性证据，运行交付前门禁**

在审查报告与一致性报告真实满足后登记：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":true,"open_findings":0,"report":"docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --data '{"report":"docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-consistency.md","findings_resolved":true,"open_findings":0,"checks":[]}'
```

随后运行交付总控的 `gate.py` 检查，确认 `reviewed`、`verified`、`consistency_verified` 均通过且下一门禁为 `delivery_approved`；不得在此之前归档、同步规格、提交或宣称最终完成。

- [x] **Step 5: 创建最终交付审批请求并停下等待**

运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

向用户输出三段式汇报、`Route: T2 | OpenSpec + Superpowers + ECC`、实际变更文件、每条验证命令真实结果、最终 phase/gate 状态与剩余风险，并单独输出 `批准 <实际 token>` 后停止等待；不得自行发送批准行、模拟用户批准或提前归档。

> **执行状态：已完成实现、验证与一致性复核。**
