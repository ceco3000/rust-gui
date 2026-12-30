# 逐轴 Overflow 与确定性逐轴滚动基础一致性复核报告

- 日期：2026-12-31（实现与验证记录日期为 2026-12-30）
- Reviewer：`Superpowers consistency audit`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：已批准规格、Superpowers 计划、OpenSpec 任务清单、实现与测试、公开文档、验证证据和交付门禁状态
- 批准产物口径：`12` 个文件，即 `proposal.md`、`design.md`、`tasks.md` 与 `9` 份实际 `specs/**/spec.md`；`9` 份规格合计 `96 Requirements / 379 Scenarios`

活动变更与规格文件：`openspec/changes/layout-per-axis-overflow-foundation/`

- `specs/headless-interaction-runtime/spec.md`（`11 Requirements / 45 Scenarios`）
- `specs/layout-absolute-positioning/spec.md`（`12 / 60`）
- `specs/layout-fixed-positioning/spec.md`（`12 / 46`）
- `specs/layout-overflow-clipping/spec.md`（`8 / 36`）
- `specs/layout-per-axis-overflow/spec.md`（`11 / 19`）
- `specs/layout-relative-positioning/spec.md`（`11 / 42`）
- `specs/layout-scroll-container/spec.md`（`12 / 39`）
- `specs/layout-sticky-positioning/spec.md`（`10 / 31`）
- `specs/layout-tree-foundation/spec.md`（`9 / 61`）

## 1. `layout-per-axis-overflow`（11 Requirements / 19 Scenarios）

- **`Style`/`LayoutNode` 公开逐轴字段与单条 `Style` 解析优先级（2）**：`rgui-lang/src/style.rs` 公开 `overflow_x`/`overflow_y`，缺省均为 `None`；`NormalizedStyle::from_style` 每轴按轴字段 → `overflow` 简写 → `Overflow::Visible` 解析。`style_model.rs` `17 passed`，`layout_per_axis_overflow.rs` 的 `layout_nodes_preserve_axes_and_expose_conservative_projection` 与 `single_style_axis_fields_override_shorthand_during_normalization` 覆盖公开字段、保守投影和单样式优先级。
- **跨规则级联与 `style!` 编译期折叠（2）**：`Style::apply_over` 在后规则出现简写时覆盖两轴，否则逐轴覆盖；`rgui-macros/src/css.rs` 以 `StyleSpec` 保存逐轴状态，对 `overflow`、`overflow-x`、`overflow-y` 精确解析四个小写关键字并按源码顺序折叠。`style_model.rs` 覆盖简写复位、轴长属性和无跨轴泄漏，`style_macro.rs` `20 passed` 覆盖相反声明顺序、重复声明和混合轴，trybuild `98` 个夹具（`5 pass / 93 fail`）覆盖非法值、大小写、额外 token 与带单位输入。
- **四种策略按轴独立生效、滚动范围/归一化/嵌套累计（2）**：`rgui-lang/src/layout.rs` 的 `compute_scroll_metrics`、`normalize_scroll_axis`、`compute_applied_scroll_offsets` 和 `compute_scrolled_base_borders` 均逐轴读取权威字段；`layout_per_axis_overflow.rs` 的 `per_axis_ranges_clamp_only_scrollable_axes`、`nested_axes_accumulate_independently_and_fixed_escapes_ancestor_scroll` 与 `layout_scroll_container.rs` 回归共同覆盖 `Visible`/`Hidden`/`Scroll`/`Auto`、独立范围、数值安全、嵌套累计和固定隔离。
- **逐轴裁剪合成单个 `clip_rect`、滚轮逐轴路由（2）**：`ClipInterval`/`ClipAxes` 与 `apply_visual_geometry` 分别求交两轴，空交集归一化为确定空矩形；`layout_per_axis_clipping.rs` `2 passed` 覆盖单轴裁剪保留另一轴、不同祖先逐轴求交、显示列表/命中一致与空交集归一化。`rgui-runtime/src/runtime.rs` 的 `scroll_ancestor_at` 与 `Wheel` 分支按 x/y 分量分别查找最近同轴可滚动祖先；`wheel_per_axis.rs` `2 passed` 覆盖两轴命中不同容器、非有限分量整体无效、焦点/按下保持和空消息输出。
- **`sync` 任一轴保留与清理（1）**：`InteractionRuntime::sync` 先以空偏移计算基础布局，仅保留节点仍存在且任一轴仍为 `Scroll`/`Auto` 的 `source_path`，再按新布局逐轴重新钳制并移除不可滚动轴偏移。`wheel_per_axis.rs` 与 `wheel_scroll.rs`（`12 passed`）覆盖保留、钳制、归零和清理。
- **数值安全、兼容性与双后端一致（1）**：中间计算使用 `f64` 并受 `MAX_LAYOUT_EXTENT` 钳制，`compute_layout` 与零偏移显式入口一致；`apps/rgui-vertical-slice/tests/per_axis_overflow.rs` `1 passed`，CPU/GPU 最大通道差为 `0` 且未触发 `GpuUnavailable`。
- **文档与验证证据（1）**：`docs/language-subset.md`、`docs/layout-geometry.md` 第 `4.16` 节、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md` 版本 `1.11` 与 `docs/verification.md` 第 `24` 节同步记录能力、保守投影和未实现边界。
- 结论：全部要求与场景均能映射到实现、测试和文档，无遗漏分支。

## 2. `layout-overflow-clipping`（8 Requirements / 36 Scenarios）

- **`Overflow`/样式级联与 `style!` 关键字（2）**：`style.rs` 继续公开四变体和逐字段级联，`css.rs` 对三种 overflow 属性做编译期静态解析；`style_model.rs`、`style_macro.rs` 与 `compile_fail` 夹具覆盖四值、优先级、错误大小写、`clip`、空值和额外 token。
- **隐藏只裁剪后代、嵌套交集、边框盒近似且不改变布局（3）**：`layout.rs` 的 `ClipInterval`、`ClipAxes::clipped_by` 与 `apply_visual_geometry` 仅把祖先裁剪作用于后代，并按轴求交；`layout_overflow_clipping.rs` `11 passed` 覆盖隐藏容器自身绘制/命中、后代几何保留、逐层交集、零面积、视口交集、边框盒近似和布局不变量。
- **显示列表与命中共享有效裁剪、缺省兼容与跨后端一致（2）**：`apply_visual_geometry` 统一写入最终 `clip_rect`/`visible`，`display_list` 与 `hit_test` 同源消费；`layout_per_axis_clipping.rs` 校验可见节点绘制裁剪与节点裁剪一致，既有溢剪回归和 `per_axis_overflow.rs` 双后端测试确认零偏移/可见默认兼容与跨后端一致。
- **文档与验证证据（1）**：公开文档保留 `overflow: clip`、`clip-path`、遮罩、圆角和完整滚动系统等真实未实现边界；第 `24` 节记录本轮逐轴扩展后的真实命令结果。
- 结论：单轴与嵌套裁剪行为、显示/命中查询和文档边界一致。

## 3. `layout-scroll-container`（12 Requirements / 39 Scenarios）

- **四值 `Overflow`、`style!` 与 `ScrollOffset` 公开类型（3）**：`style.rs` 保留四变体、`ScrollOffset` 与 `apply_over`；`css.rs` 继续只展开静态字面量；`style_model.rs`、`style_macro.rs` 与 trybuild 回归确认公开 API、默认值和编译期诊断未回归。
- **`compute_layout` 兼容、显式入口与滚动范围/归一化（3）**：`compute_layout` 委托空映射，`compute_layout_with_scroll_offsets` 按 `BTreeMap` 稳定路径读取；`compute_scroll_metrics`、`normalize_scroll_axis` 和 `compute_applied_scroll_offsets` 保证零偏移等价、正常流范围、零视口、`NaN`/无穷/负值/极值钳制及未知键忽略。`layout_scroll_container.rs` `12 passed` 与 `layout_per_axis_overflow.rs` `4 passed` 共同覆盖。
- **滚动不变量、嵌套累计、固定隔离、滚动感知粘性与统一最终几何（4）**：滚动只进入最终视觉阶段，保持正常流布局、树关系、ID、`source_path` 和源顺序；`compute_scrolled_base_borders` 逐轴累计并在固定边界清零，`nearest_scroll_ancestor_for_axis` 按物理轴选择同轴滚动祖先，`apply_visual_geometry` 统一驱动裁剪、显示和命中。`layout_scroll_container.rs`、`layout_per_axis_positioning.rs`、`layout_sticky_positioning.rs` 和 `hit_testing.rs` 回归覆盖。
- **有限确定、双后端一致与架构红线（1）**：`MAX_LAYOUT_EXTENT` 与 `f64` 中间计算保持结果有限确定；`rgui-workspace-checks` `9 passed` 验证依赖方向、运行期约束与禁止 `unsafe`；`per_axis_overflow.rs` 的 CPU/GPU 通道差为 `0`。
- **运行时 `Wheel` 更新与跨 `sync` 保持（1）**：`InteractionRuntime` 的 `Wheel` 与 `sync` 使用同一 `source_path -> ScrollOffset` 状态形状并保持焦点/按下规则；`wheel_scroll.rs` `12 passed`、`wheel_per_axis.rs` `2 passed` 覆盖最近容器、钳制、固定隔离、有限值矩阵、确定性重放和同步清理。
- **文档与验证证据（1）**：公开文档与 `docs/verification.md` 第 `24` 节记录逐轴滚动基础，同时明确未实现滚动条、惯性/平滑/吸附、滚动事件协议、完整 CSS 滚动包含块与滚动条/平台映射。
- 结论：原单值滚动契约在逐轴扩展后保持兼容，所有滚动路径均读取逐轴权威字段。

## 4. `layout-sticky-positioning`（10 Requirements / 31 Scenarios）

- **`Position::Sticky` 公开、级联与 `style!` 解析（2）**：`style.rs` 与 `css.rs` 保持五值定位和四边 inset 静态语法；`style_model.rs`、`style_macro.rs` 与 `compile_fail` 验证公开 API、缺省兼容和错误输入诊断。
- **正常流参与、源树关系与逐轴求解（2）**：`layout.rs` 在正常流/flex 分配后基于未移位快照求解粘性位移，`nearest_scroll_ancestor_for_axis` 在 x/y 分别寻找最近同轴可滚动祖先，未命中轴回退相应视口约束并遵守父内容盒。`layout_sticky_positioning.rs` 与 `layout_per_axis_positioning.rs::sticky_selects_x_and_y_scroll_ancestors_independently` 覆盖不同滚动祖先、正常流身份、源树关系和固定边界。
- **视觉位移传播、未移位包含块、最终边框盒裁剪、固定逃逸与层叠独立（4）**：`apply_visual_geometry` 在视觉阶段累计位移并传播至允许的正常流/相对/绝对后代，粘性节点的未移位 `content_box` 继续作为绝对包含块；其自身裁剪使用最终 `border_box`，固定后代仍能重置两轴基准逃逸。既有粘性测试、`layout_per_axis_positioning.rs` 与 `per_axis_overflow.rs` 覆盖组合行为；显式 `z-index` 仍独立决定层叠顺序。
- **有限确定、双后端一致与架构红线（1）**：极端/非有限 inset 与滚动累计经归一化和 `MAX_LAYOUT_EXTENT` 钳制，重复布局一致；workspace 全量测试、`rgui-workspace-checks` 与 CPU/GPU 混合轴场景提供证据。
- **文档与蓝图（1）**：`docs/layout-geometry.md` 第 `4.15`/`4.16` 节、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` `1.11` 与第 `24` 节同步更新，保留完整 CSS sticky、transform/filter/contain 等未实现边界。
- 结论：粘性定位逐轴祖先选择、传播、裁剪、包含块和层叠规则均与规格一致。

## 5. `layout-fixed-positioning`（12 Requirements / 46 Scenarios）

- **`Position::Fixed` 公开、级联与 `style!` 解析（2）**：`style.rs`、`css.rs`、`style_model.rs`、`style_macro.rs` 和 trybuild 回归验证固定值可作为五值定位的一部分覆盖且保留既有 inset 级联与错误诊断。
- **目标视口包含块、脱离正常流、源树关系与单轴 inset 求解（4）**：`layout.rs` 固定求解始终以目标视口为包含块，复用确定性轴约束、锚定、`margin`、`box-sizing` 与 `min/max` 求解，同时保留父级 `children`、`source_path`、节点 ID 和源顺序。`layout_fixed_positioning.rs` 与 `layout_absolute_positioning.rs` 的绝对/固定回归覆盖。
- **后代布局、嵌套固定、双轴重置、裁剪与既有定位祖先（3）**：`compute_scrolled_base_borders` 与 `apply_visual_geometry` 在 `Position::Fixed` 边界同时清零祖先两轴相对/滚动/粘性累计并重置裁剪基准，嵌套固定重新锚定视口；固定节点求解后的内容盒继续作为后代绝对包含块。`layout_fixed_positioning.rs`、`layout_per_axis_overflow.rs::nested_axes_accumulate_independently_and_fixed_escapes_ancestor_scroll` 与 `layout_per_axis_positioning.rs::fixed_resets_both_axes_and_relative_absolute_descendants_consume_axis_clips` 覆盖。
- **最终几何统一驱动裁剪/可见/显示/命中、层叠独立与数值安全（2）**：`apply_visual_geometry` 最终几何由显示列表与 `hit_test` 共享；固定节点不自动创建层叠上下文，显式 `z-index` 独立组合；非有限/极端 inset 通过归一化和钳制保持有限确定。`layout_fixed_positioning.rs`、`hit_testing.rs` 与 `per_axis_overflow.rs` 覆盖。
- **缺省兼容、双后端一致、架构红线与文档（1）**：既有垂直切片场景、workspace 测试、`rgui-workspace-checks` 和混合轴 CPU/GPU 场景均通过；公开文档与蓝图 `1.11` 记录固定两轴隔离和未实现完整 CSS 固定包含块条件。
- 结论：固定定位对两轴滚动、裁剪和偏移的隔离完整，未遗漏单轴分支。

## 6. `layout-relative-positioning`（11 Requirements / 42 Scenarios）

- **`Position`/`Inset` 公开级联与静态 `style!` 语法（2）**：`style.rs` 与 `css.rs` 保持 `Static`/`Relative`/`Absolute`/`Fixed`/`Sticky` 与四边有符号 inset 的静态解析；`style_model.rs`、`style_macro.rs` 和 trybuild 验证公开类型、覆盖语义与非法输入。
- **相对偏移求解、正常流不变与最终视觉几何（4）**：`layout.rs` 按方向、同轴优先级、`Auto` 回退和包含块解析本地相对偏移，并只进入最终视觉阶段；`layout_relative_positioning.rs` 全量回归覆盖正负偏移、百分比、零包含块、非有限输入和正常流结构不变量。
- **最终几何驱动裁剪/可见/显示/命中与层叠独立（2）**：`apply_visual_geometry` 在最终阶段累计祖先相对偏移和逐轴滚动/裁剪；`layout_per_axis_positioning.rs::fixed_resets_both_axes_and_relative_absolute_descendants_consume_axis_clips` 验证相对/绝对后代只消费对应滚动轴和裁剪轴，既有 `hit_testing.rs`/`layout_stacking_contexts.rs` 验证显示、命中和 `z-index` 独立。
- **数值安全、缺省兼容、双后端一致、架构红线与文档（3）**：非有限/极端 inset 与累计通过 `f64`/`MAX_LAYOUT_EXTENT` 保持有限且重复一致；workspace 全量测试、`rgui-workspace-checks` 与垂直切片双后端场景通过；公开文档和蓝图 `1.11` 明确相对定位基础子集及完整包含块/transform/RTL/grid 等边界。
- 结论：相对定位保持视觉平移和正常流分离，逐轴扩展未改变既有契约。

## 7. `layout-absolute-positioning`（12 Requirements / 60 Scenarios）

- **`Position::Absolute` 公开级联与 `style!` 编译期解析（2）**：`style.rs`、`css.rs`、`style_model.rs`、`style_macro.rs` 和 trybuild 回归确认公开 API、级联覆盖、静态解析和错误诊断。
- **最近定位祖先/视口包含块、脱离正常流、尺寸与原点求解、后代布局分离（5）**：`layout.rs` 向根回溯 `Relative`/`Absolute`/`Fixed`/`Sticky` 祖先并以正常流内容盒为包含块，`Sticky` 使用未移位内容盒；绝对节点脱离 flex 正常流但保留源树关系，并复用轴约束、锚定、自动拉伸、`margin`、`box-sizing`、`min/max` 求解尺寸与原点的逻辑，其内容盒驱动后代百分比/gap/inset 且不重复累计父相对偏移。`layout_absolute_positioning.rs` 全量回归覆盖。
- **最终几何驱动裁剪/可见/显示/命中、层叠独立与数值安全（3）**：`apply_visual_geometry` 统一产生最终几何与逐轴裁剪，`display_list`/`hit_test` 同源消费；绝对定位不自动建立层叠上下文，显式 `z-index` 独立组合；非有限 inset、极端几何与零视口经 `f64` 和 `MAX_LAYOUT_EXTENT` 保持有限确定。`layout_absolute_positioning.rs`、`layout_per_axis_positioning.rs` 和 `hit_testing.rs` 覆盖。
- **缺省兼容、双后端一致、架构红线与文档（2）**：既有绝对定位场景、workspace 全量测试、`rgui-workspace-checks` 与垂直切片双后端测试通过；公开文档和蓝图 `1.11` 记录绝对定位基础与完整 CSS 包含块等边界。
- 结论：绝对定位与逐轴滚动/裁剪/固定组合一致，无遗漏定位路径。

## 8. `layout-tree-foundation`（9 Requirements / 61 Scenarios）

- **计算/显示列表分层与完整基础几何/关系/稳定标识（2）**：`rgui-lang/src/layout.rs` 的 `compute_layout*` 产出独立 `LayoutTree`，`LayoutNode` 保留 `border_box`/`content_box`/`clip_rect`/`visible`/`source_path`/`source_id`/父子关系/层叠顺序/定位与逐轴溢出字段，`display_list` 由最终树生成；`layout_tree.rs`、`layout_pipeline.rs` 与全量 workspace 测试覆盖确定性和稳定路径。
- **盒模型、有效裁剪/可见性/层叠统一表达、几何查询安全与命中（4）**：`layout.rs` 的盒模型/裁剪区间/层叠排序逻辑与 `apply_visual_geometry` 统一表达最终状态；几何查询和 `hit_test` 对非有限输入、半开边界、裁剪后区域、不可见节点和源先序/Z 序均给出一致结果。`layout_tree.rs`、`hit_testing.rs`、`layout_overflow_clipping.rs`、`layout_per_axis_clipping.rs` 与 `per_axis_overflow.rs` 覆盖。
- **非法/极端数值安全、既有渲染兼容与架构约束（2）**：非有限/负值/极端长度和滚动值经归一化/钳制保持树几何有限、宽高非负；`compute_layout` 和显示列表/渲染契约不变；`rgui-workspace-checks` `9 passed`、workspace 全量测试与 CPU/GPU 通道差 `0` 提供证据。
- **可执行文档与蓝图证据（1）**：`docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md` `1.11` 和 `docs/verification.md` 第 `24` 节同步记录。
- 结论：布局树作为最终几何事实源，逐轴扩展没有破坏基础查询、排序或渲染契约。

## 9. `headless-interaction-runtime`（11 Requirements / 45 Scenarios）

- **独立后端无关边界、有限输入、事件绑定与修订同源、指针命中/冒泡、点击/焦点/键盘/消息/重放（8）**：`rgui-runtime/src/runtime.rs` 保持公开状态类与事件处理形状；`Wheel` 复用 `hit_test` 与当前布局，非有限坐标整体无效；既有点击、焦点、Enter/Space、消息输出和确定性重放测试保持通过。workspace 全量测试及 `rgui-runtime` 各集成测试验证未回归。
- **滚轮逐轴更新、`sync` 保留/清理与垂直切片集成（2）**：`scroll_ancestor_at` 按 `ScrollAxis` 读取 `node.overflow_x`/`overflow_y`，x/y 可命中不同容器，只重算一次布局且始终返回空消息、不点击、不改变焦点或按下；`sync` 保留任一轴仍可滚动的路径并逐轴重新钳制。`wheel_scroll.rs` `12 passed`、`wheel_per_axis.rs` `2 passed`、`per_axis_overflow.rs` `1 passed` 与 `apps/rgui-vertical-slice/tests/interaction_session.rs` 回归覆盖。
- **兼容性、安全治理与文档证据（1）**：`unsafe_code = "deny"` 与依赖方向检查通过，无新增运行期解析器、脚本引擎、JIT、tracing GC 或外部 VM；`docs/interaction-runtime.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 `24` 节记录逐轴滚轮规则和平台/滚动条/惯性/事件等未实现边界。
- 结论：运行时状态与布局按轴语义同步，无跨轴污染或遗漏的用户可见分支。

## 10. 计划、任务、文档与验证证据复核

- **任务清单**：`openspec/changes/layout-per-axis-overflow-foundation/tasks.md` 全部 `23/23` 项已勾选、`0` 项未完成（`rg '^- \[ \]'` 无匹配）。
- **Superpowers 计划**：`docs/superpowers/plans/2026-12-30-layout-per-axis-overflow-foundation.md` 全部 `65/65` 个步骤已勾选、`0` 项未完成，执行状态为“已完成，待交付审批。”；未修改计划的实质内容。
- **规格计数与批准口径**：实际活动变更包含 `9` 份 `specs/**/spec.md`，合计 `96 Requirements / 379 Scenarios`；`proposal.md`、`design.md`、`tasks.md` 加九份规格共 `12` 个批准产物。计划正文中的“12 份规格”按批准产物口径解释，未修改已批准计划正文。当前 `gate.py` 的 `spec_approved` 与 `plan_approved` 检查通过，批准摘要仍有效，说明提案、设计、规格与计划实质内容未被改动。
- **逐轴权威字段与聚合投影**：`LayoutNode.overflow_x`/`overflow_y` 是内部布局、裁剪、滚动、粘性、固定与运行时的唯一权威来源；`LayoutNode.overflow` 仅由 `aggregate_overflow` 按 `Visible < Hidden < Auto < Scroll` 生成兼容投影。源码检索确认内部逻辑只读取 `norm`/`NodeVisualMeta`/节点的 `overflow_x`/`overflow_y`，不读取 `LayoutNode.overflow` 反推轴行为，因此无隐藏的单轴简化路径。
- **公开文档与旧声明清理**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md` 与 `docs/framework-blueprint.md` `1.11` 已同步逐轴能力、保守投影、运行时规则与未实现边界。当前门禁审计的四个旧声明检查均为 `absent`：旧活动变更路径、旧 overflow-x/overflow-y 不支持声明、旧分轴滚动隔离未实现声明和旧分轴 overflow 不支持声明；历史版本 `docs/framework-blueprint.md` 的 `1.10` 行、历史验证章节和旧归档审查报告按历史时点保留，不视为当前公开能力声明。
- **验证证据一致**：`docs/verification.md` 第 `24` 节所列 `12` 条命令与 `/tmp/rgui-per-axis-verify-XbumEB/` 真实日志一致，全部退出码 `0`：
  - `cargo fmt --all -- --check`：无格式差异；
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`：无 workspace lint 警告，仅既有第三方 `block v0.1.6` future-incompatibility 提示；
  - `cargo test --workspace --all-features`：`69` 组，`387 passed / 0 failed / 0 ignored`；
  - `cargo test -p rgui-workspace-checks`：`9 passed / 0 failed`；
  - 语言定向命令：`45 passed / 0 failed`（`style_model` `17`、`style_macro` `20`、`layout_per_axis_overflow` `4`、`layout_per_axis_clipping` `2`、`layout_per_axis_positioning` `2`）；
  - `compile_fail`：驱动 `1 passed`，trybuild `5 pass / 93 fail`（`98` 个夹具）；
  - runtime 滚轮命令：`14 passed / 0 failed`（`wheel_scroll` `12`、`wheel_per_axis` `2`）；
  - `per_axis_overflow`：`1 passed / 0 failed`，`per-axis scene max channel difference: 0`，无 `GpuUnavailable`；
  - `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`；
  - `cargo metadata --no-deps --format-version 1`：`11` packages / `11` workspace members；
  - `openspec validate layout-per-axis-overflow-foundation --strict --no-interactive`：`Change 'layout-per-axis-overflow-foundation' is valid`；
  - `git diff --check`：无空白错误。
- **计划 Task 7 示例偏差**：已批准计划写 `sync` 后 `outer = (0, 40)`、`inner = (0, 9)`；真实 `rgui-runtime/tests/wheel_per_axis.rs` 在初始 `Wheel(7, 9)` 后为 `outer = (7, 0)`、`inner = (0, 9)`，`sync` 为仅 y 可滚动后为 `outer = (0, 0)`、`inner = (0, 9)`，原因是 `sync` 前 outer 的 y 偏移实际为 `0`。该偏差已记录于 ECC 审查报告与 `docs/verification.md` 第 `24` 节，以真实测试和实现为准，未改写已批准计划正文。
- **范围与流程边界**：本轮只交付逐轴 `Overflow` 与确定性逐轴滚动基础子集，未实现滚动条、惯性/平滑/吸附、滚动事件协议、`overflow: clip`、完整 CSS 滚动/固定/sticky 包含块、`transform`/`translate`、grid、增量布局、原生窗口/IME/pointer capture 或完整无障碍。当前仍为活动变更，尚未执行 `openspec-sync-specs`、归档、创建分支、提交或推送，符合 `delivery_approved` 前的流程边界。

## 11. 结论

九份规格、计划、任务清单、实现、测试、公开文档与验证日志逐项一致；任务 `23/23` 与计划 `65/65` 全部完成且无未勾选条目；实际规格计数 `96 Requirements / 379 Scenarios` 与文件一致；`LayoutNode.overflow` 仅作为保守兼容投影，不驱动内部布局，未发现遗漏的逐轴代码路径或当前公开文档中的过期声明；计划 Task 7 示例偏差已如实记录。未发现未解决一致性发现。

open_findings = 0
findings_resolved = true
