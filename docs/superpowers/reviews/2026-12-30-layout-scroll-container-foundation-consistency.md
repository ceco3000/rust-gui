# 滚动容器与确定性滚动偏移一致性复核报告

- 日期：2026-12-30
- Reviewer：`Superpowers consistency audit`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：已批准规格、Superpowers 计划、OpenSpec 任务清单、实现与测试、公开文档、验证证据与交付门禁状态
- 规格文件（活动变更 `openspec/changes/layout-scroll-container-foundation/`，实际 `8` 份，合计 `85 Requirements / 276 Scenarios`）：
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-scroll-container/spec.md`（`12 Requirements / 27 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/headless-interaction-runtime/spec.md`（`11 Requirements / 33 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-tree-foundation/spec.md`（`9 Requirements / 53 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-overflow-clipping/spec.md`（`8 Requirements / 27 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-relative-positioning/spec.md`（`11 Requirements / 29 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-absolute-positioning/spec.md`（`12 Requirements / 46 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-fixed-positioning/spec.md`（`12 Requirements / 34 Scenarios`）
  - `openspec/changes/layout-scroll-container-foundation/specs/layout-sticky-positioning/spec.md`（`10 Requirements / 27 Scenarios`）

## 1. `layout-scroll-container` 逐项映射（12 Requirements / 27 Scenarios）

- **Overflow 扩展为四变体并保持样式级联（2）**：`rgui-lang/src/style.rs` 扩展 `Overflow::{Visible, Hidden, Scroll, Auto}`，`rgui-lang/src/lib.rs` 根模块重导出，`style_model.rs` 的 `overflow_and_scroll_offset_are_public_typed_values` 覆盖公开构造、trait 与四变体穷举匹配；级联用例验证显式四值覆盖与 `None` 保留旧值。
- **`style!` 编译期接受 `overflow` 四个关键字（2）**：`rgui-macros/src/css.rs` 的 `parse_overflow` 精确小写匹配四个关键字并展开枚举字面量；`style_macro_expands_scroll_and_auto_overflows` 覆盖 `scroll`/`auto` 与重复声明最后生效；trybuild 覆盖大小写、额外 token、分轴属性、空值与未知关键字失败诊断。
- **`ScrollOffset` 公开类型与确定性归一化（2）**：`ScrollOffset` 公开 `x`/`y` 与 `Debug + Clone + Copy + PartialEq + Default`；`explicit_scroll_offsets_are_clamped_to_normal_flow_range`、`auto_scroll_uses_the_same_clamped_range`、`non_finite_negative_extreme_and_zero_range_offsets_are_normalized` 覆盖默认、常规、负值、`NaN`/无穷、极大值和零范围归一化，`f64` 中间精度与安全钳制一致。
- **`compute_layout` 兼容且滚动偏移使用确定性显式入口（2）**：`compute_layout` 委托空映射；`compute_layout_with_scroll_offsets` 按稳定 `source_path` 读取只读 `BTreeMap`；`compute_layout_matches_explicit_zero_scroll_layout` 与 `explicit_scroll_offsets_are_clamped_to_normal_flow_range` 覆盖零偏移等价、路径匹配及未知键忽略。
- **`Hidden`、`Scroll` 与 `Auto` 的滚动容器语义和范围（3）**：`hidden_and_visible_ignore_scroll_offsets` 验证 `Visible`/`Hidden` 忽略偏移；`explicit_scroll_offsets_are_clamped_to_normal_flow_range`、`auto_scroll_uses_the_same_clamped_range`、`zero_target_viewport_forces_zero_offsets_even_when_content_overflows` 与 `scroll_range_excludes_absolute_fixed_and_visual_offsets` 覆盖正常流范围、空范围、零视口及排除规则。
- **滚动偏移仅进入最终几何并保持布局不变量（2）**：`scrolling_preserves_structural_identity_and_normal_flow_layout` 验证滚动不写回正常流排布、节点身份、`source_path`、直接父子关系与源先序；`nested_scroll_offsets_accumulate_and_fixed_subtrees_escape` 验证嵌套累计且容器自身不移动。
- **滚动容器内粘性定位按滚动后几何求解（3）**：`layout_sticky_positioning.rs` 的 `sticky_scroll_container_uses_scrolled_base_geometry_and_clips_to_container`、`sticky_inside_fixed_subtree_ignores_external_scroll_viewport` 与滚动容器测试/双后端粘性场景验证滚动后视口、父内容盒约束、容器裁剪及无滚动祖先时静态粘性基线不回归。
- **固定节点及固定子树隔离祖先滚动（2）**：`nested_scroll_offsets_accumulate_and_fixed_subtrees_escape`、`fixed_descendants_escape_outer_scroll_and_internal_scroll_stays_local` 验证固定节点不受外层滚动影响，固定子树内部自有 `Scroll`/`Auto` 独立生效且不污染外层。
- **调度最终几何统一驱动滚动后的裁剪、显示与命中（2）**：`apply_visual_geometry` 统一生成最终 `border_box`/`content_box`/`clip_rect`/`visible`，`display_list` 与 `hit_test` 同源消费；`scroll_clipping_visibility_and_hit_testing_share_final_geometry_boundaries` 与切片场景覆盖部分/完全滚出及命中边界一致。
- **滚动布局保持有限确定、双后端一致与架构红线（2）**：`extreme_nested_scroll_scene_is_finite_and_repeatable` 验证极端嵌套输入有限且可重复；`cargo test -p rgui-vertical-slice --test vertical_slice -- --nocapture` 的滚动/嵌套/粘性/固定逃逸场景最大通道差均为 `0`；`rgui-workspace-checks` 的 `9` 项依赖/运行期策略测试通过，无新增依赖或 `unsafe`。
- **交互运行时滚轮事件按 `source_path` 更新滚动并跨同步保持（3）**：`rgui-runtime/src/input.rs` 新增 `InputEvent::Wheel`，`InteractionRuntime` 以 `source_path` 保存偏移；`wheel_scroll.rs` 的 12 项测试覆盖最近容器查找、双轴累加钳制、固定边界、非有限矩阵、pressed/focus 保留、`sync` 保留/重钳制/清理及确定性重放。
- **文档与验证证据记录滚动容器迭代边界（3）**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md`（版本 `1.10`）与 `docs/verification.md` 第 23 节已同步真实能力、命令证据和剩余边界，未将本轮夸大为完整滚动系统。

## 2. `headless-interaction-runtime` 逐项映射（11 Requirements / 33 Scenarios）

- **独立且后端无关的交互运行时边界**：`rgui-runtime/src/runtime.rs` 不依赖 GPU 后端；`wheel_scroll.rs` 在无窗口测试中驱动 `InteractionRuntime`，验证滚轮重算与查询均通过纯布局数据完成。
- **规范化输入事件与有限值边界**：`InputEvent::Wheel { position, delta }` 与既有事件同属类型化枚举；`wheel_finite_component_matrix_only_updates_for_all_finite_inputs`、`nonfinite_wheel_and_non_scroll_targets_leave_state_unchanged` 验证非有限坐标或增量的安全拒绝。
- **事件绑定与布局修订保持同源**：运行时保留 `view` 与 `sheet` 并在 `sync` 后从新布局重新解析事件绑定/焦点；`sync_preserves_reclamps_and_clears_scroll_paths` 验证布局与滚动状态同步。
- **指针命中与目标到根的确定冒泡**：`wheel_scrolls_nearest_container_and_clamps_within_range` 与 `wheel_hits_container_itself_and_descendants` 通过最终 `hit_test` 命中最上层节点并沿父链确定查找最近滚动祖先；既有指针冒泡测试继续通过。
- **按下与释放的点击判定状态机**：既有交互测试保持通过；`wheel_preserves_pressed_and_focus_without_emitting_clicks` 验证滚轮不误产生点击、不破坏按下/释放状态机。
- **可见 Button 焦点模型与确定性遍历**：既有 `Tab`/`Shift+Tab`、可见性与焦点遍历测试继续通过；滚轮测试验证焦点保持。
- **焦点转移、重新布局复核与作用域**：`sync` 保留原焦点复核路径并根据新布局更新滚动偏移；既有焦点转移与清除测试继续通过，新增滚轮回归不改变焦点作用域。
- **Enter 与 Space 键盘激活**：既有键盘激活回归与垂直切片测试继续通过；`wheel_scrolls_nearest_container_and_clamps_within_range` 保持滚轮空消息输出语义。
- **类型化消息输出与确定性事件重放**：`identical_wheel_scripts_on_independent_runtimes_are_deterministic` 验证含滚轮、非有限输入、越界命中与 `sync` 的完整脚本快照一致；`wheel` 分支稳定返回空消息。
- **垂直切片集成与状态更新**：`vertical_slice.rs` 扩展滚动、嵌套滚动、粘性滚动及固定逃逸场景，`13` 项测试全部通过，CPU/GPU 最大通道差均为 `0`。
- **兼容性、安全治理与文档证据**：既有全部运行时测试、工作区 `9` 项架构检查、Clippy、OpenSpec 校验和 `docs/verification.md` 第 23 节证据一致；无新增依赖、`unsafe` 或运行期脚本路径。

## 3. `layout-tree-foundation` 逐项映射（9 Requirements / 53 Scenarios）

- **布局计算与显示列表生成分层**：`compute_layout`/`compute_layout_with_scroll_offsets` 生成唯一 `LayoutTree`，`display_list` 只消费最终节点几何/裁剪/可见性/顺序，无独立几何真值。
- **布局树提供完整的基础几何、关系与稳定标识**：`LayoutNode` 新增归一化 `overflow`，保留 `id`、`parent`、`children`、`source_path`、`source_id`、`position`、`relative_offset`、`border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order`、`z_index`、`stacking_context`；滚动不改变源树身份。
- **当前像素盒模型产生可查询的边框盒与内容盒**：`content_box` 仍由最终 `border_box` 按 `padding` 内缩且不越界；`asset_geometry_safe` 与既有盒模型测试覆盖滚动后不变量。
- **有效裁剪、可见性与层叠顺序由布局树统一表达**：`apply_visual_geometry` 统一计算滚动后的 `clip_rect`/`visible`，`apply_stacking_order` 保持既有层叠规则，滚动不创建层叠上下文。
- **基础几何类型提供一致、安全的包含与相交查询**：`Rect`/`Clip` 查询保持不变，滚动最终坐标、宽高与裁剪均有限；布局测试辅助断言逐节点检查几何安全。
- **命中测试返回最上层可见节点**：`hit_test` 过滤最终 `visible`，按逆 `stacking_order` 检查 `clip_rect` 与 `border_box`；`scroll_clipping_visibility_and_hit_testing_share_final_geometry_boundaries` 与 `hit_testing.rs` 新增滚轮/滚动命中回归覆盖。
- **非法或极端数值不会污染布局树与查询结果**：滚动偏移归一化、范围扫描、嵌套累计与滚轮累加均经有限性检查和钳制；`extreme_nested_scroll_scene_is_finite_and_repeatable`、`wheel_finite_component_matrix_only_updates_for_all_finite_inputs` 覆盖。
- **布局与命中改造保持现有渲染与架构兼容**：全量 `374` 项测试通过，切片 `13` 项测试最大通道差 `0`，`rgui-workspace-checks` `9` 项通过，无新增依赖或反向边。
- **布局真值与限制具备可执行文档和蓝图证据**：`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 版本 `1.10` 与验证第 23 节已同步滚动基础、依赖方向与真实边界。

## 4. `layout-overflow-clipping` 逐项映射（8 Requirements / 27 Scenarios）

- **`Overflow` 类型与 `Style` 字段公开并逐字段级联**：`Overflow` 扩展四值并由根模块导出；`style_model.rs` 覆盖公开值、trait、显式覆盖与 `None` 保留；`Style::apply_over` 逻辑未破坏。
- **`style!` 编译期接受 `overflow` 可见与隐藏关键字**：原 `visible`/`hidden` 行为保持，并新增 `scroll`/`auto` 精确白名单；trybuild 移除旧的“scroll/auto 非法”夹具并新增完整非法矩阵，`style_macro.rs` 19 项通过。
- **`overflow: hidden` 只裁剪后代而不裁剪自身**：`apply_visual_geometry` 的 `child_clip` 仍以最终边框盒与继承裁剪求交后传给子级，节点自身使用继承裁剪；`hidden_and_visible_ignore_scroll_offsets` 与既有裁剪测试通过。
- **嵌套隐藏祖先的有效裁剪区逐层求交**：`clip_rect` 沿祖先链逐层 `intersect_or_empty`，`Hidden`/`Scroll`/`Auto` 均参与，固定节点重置裁剪基准；嵌套滚动裁剪场景通过。
- **隐藏裁剪盒采用边框盒近似且不改变布局**：裁剪仍基于最终 `border_box` 近似，不写回正常流几何；滚动后偏移只改变视觉基准，`scroll_range_excludes_absolute_fixed_and_visual_offsets` 验证不污染范围。
- **显示列表与命中测试共享有效裁剪几何**：`display_list` 与 `hit_test` 均消费 `node.clip_rect`、`node.visible` 与最终几何；`assert_commands_use_final_node_clips` 与 `scroll_clipping_visibility_and_hit_testing_share_final_geometry_boundaries` 覆盖。
- **缺省可见保持兼容且新裁剪场景跨后端一致**：缺省 `Visible` 不裁剪；滚动裁剪场景纳入 `vertical_slice`，13 项测试与 11 条场景通道差 `0`。
- **文档与验证证据记录溢出裁剪迭代边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 23 节记录四值语义、滚动裁剪与未实现项。

## 5. `layout-relative-positioning` 逐项映射（11 Requirements / 29 Scenarios）

- **`Position` 与 `Inset` 类型公开并逐字段级联**：公开枚举、trait 与逐字段 `apply_over` 保持；`style_model.rs` 的 `overflow_and_scroll_offset_are_public_typed_values` 与既有定位模型测试通过。
- **`style!` 编译期接受静态 `position` 与有符号 `inset`**：`css.rs` 的 `position`/inset 解析未回退；`style_macro.rs` 19 项与 trybuild 98 个夹具通过。
- **相对偏移按方向、同轴优先级与包含块解析**：`relative_offset` 求解逻辑保持，`layout_relative_positioning.rs` 既有方向/优先级/百分比测试通过。
- **相对定位只做视觉平移并保持正常流不变**：`apply_visual_geometry` 保持相对偏移仅视觉累计；`relative_offset_adds_to_ancestor_scroll_without_changing_layout_references` 验证与祖先滚动分离且不改变布局参照。
- **`LayoutNode` 公开归一化定位元数据与最终视觉几何**：`relative_offset`、`position`、最终 `border_box`/`content_box` 保持公开；滚动后 `relative_offset` 字段未被改写，最终几何叠加滚动累计。
- **最终视觉几何驱动固定视口裁剪与可见性**：`apply_visual_geometry` 继续以最终几何计算 `visible` 与 `clip_rect`；滚动/固定/粘性回归测试通过。
- **显示列表与命中统一消费最终视觉几何**：`display_list`/`hit_test` 只读最终节点数据；`scroll_clipping_visibility_and_hit_testing_share_final_geometry_boundaries` 覆盖滚动后的边界命中。
- **相对定位与 `z-index` 层叠规则独立组合**：`apply_stacking_order` 不变，`relative_positioning_renders_consistently_on_cpu_and_gpu` 等切片测试通过。
- **非有限与极端偏移保持有限确定性**：`normalize_scroll_axis` 与既有坐标钳制保持有限；`extreme_nested_scroll_scene_is_finite_and_repeatable` 与 `layout_relative_positioning.rs` 极端测试通过。
- **缺省兼容、双后端一致与架构红线**：全量 `374` 项、workspace checks `9` 项、切片 `13` 项通过，无新增依赖/`unsafe`。
- **文档与蓝图记录相对定位迭代边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/framework-blueprint.md` 版本 `1.10` 与验证第 23 节记录相对/滚动叠加及未实现边界。

## 6. `layout-absolute-positioning` 逐项映射（12 Requirements / 46 Scenarios）

- **`Position::Absolute` 公开并保持样式级联**：公开枚举、trait、覆盖顺序与 `style_model.rs` 回归通过。
- **`style!` 编译期接受 `position: absolute`**：宏白名单与诊断保持不变，`style_macro.rs` 19 项和 trybuild 98 个夹具通过。
- **最近定位祖先或视口定义绝对定位包含块**：`descendant_absolute_containing_block`/`absolute_containing_block` 保持未滚动正常流包含块；`ancestor_scroll_translates_absolute_visual_geometry_without_changing_containing_block` 验证滚动只平移最终几何、不改变包含块。
- **绝对节点脱离父级正常流并保留源树关系**：正常流建树与源路径保持；`scroll_range_excludes_absolute_fixed_and_visual_offsets` 验证绝对/固定子树不参与滚动范围且源树仍保留。
- **绝对定位尺寸按包含块约束求解**：`resolve_absolute_axis` 逻辑保持，`layout_absolute_positioning.rs` 尺寸/约束测试通过。
- **绝对定位原点按锚定侧与 `margin` 求解**：轴原点/inset/margin 求解保持不变；既有绝对定位测试通过。
- **绝对节点后代布局与相对偏移累计分离**：最终视觉阶段分别累计父级相对偏移、滚动和粘性位移，绝对节点不重复累计；`ancestor_scroll_translates_absolute_visual_geometry_without_changing_containing_block` 与既有测试通过。
- **最终几何统一驱动裁剪、可见性、显示与命中**：`apply_visual_geometry`、`display_list`、`hit_test` 统一消费最终数据；绝对定位/固定逃逸裁剪回归通过。
- **绝对定位独立组合 `z-index` 层叠规则**：`apply_stacking_order` 与 `absolute_positioning_renders_consistently_on_cpu_and_gpu` 等通过。
- **非有限 `inset` 与极端绝对几何保持有限确定**：`MAX_LAYOUT_EXTENT` 与坐标钳制保持，既有极端绝对定位测试通过。
- **缺省兼容、双后端一致与架构红线**：全量 `374` 项、workspace checks `9` 项、切片 `13` 项通过，无新增依赖/`unsafe`。
- **文档与蓝图记录绝对定位迭代边界**：`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 版本 `1.10` 与验证第 23 节保持边界说明。

## 7. `layout-fixed-positioning` 逐项映射（12 Requirements / 34 Scenarios）

- **`Position::Fixed` 公开并保持样式级联**：公开值、trait、覆盖与 `style_model.rs` 回归通过。
- **`style!` 编译期接受 `position: fixed`**：宏白名单、重复覆盖与错误诊断保持，`style_macro.rs` 19 项与 trybuild 98 个夹具通过。
- **固定定位始终以目标视口为包含块**：`absolute_containing_block = viewport` 逻辑保持；`fixed_descendants_escape_outer_scroll_and_internal_scroll_stays_local` 验证外层滚动不影响固定定位。
- **固定节点脱离父级正常流并保留源树关系**：正常流排除 `Fixed`、源树身份仍保留；`scroll_range_excludes_absolute_fixed_and_visual_offsets` 覆盖范围排除。
- **固定节点复用确定性单轴 `inset` 求解**：固定轴 inset 求解逻辑不变，既有固定定位测试通过。
- **固定节点后代布局、相对偏移隔离与嵌套固定定位**：`compute_scrolled_base_borders` 与 `apply_visual_geometry` 在 `Fixed` 处重置继承滚动/偏移累计，嵌套固定重新以目标视口锚定；固定子树内部自有滚动独立工作。
- **固定子树隔离祖先隐藏裁剪但自身仍裁剪内部**：`apply_visual_geometry` 在固定节点重置 `clip_base`，同时继续对固定节点自身 `Hidden`/`Scroll`/`Auto` 后代应用最终边框盒裁剪；`fixed_descendants_escape_outer_scroll_and_internal_scroll_stays_local` 与既有固定裁剪测试通过。
- **最终几何统一驱动裁剪、可见性、显示与命中**：`display_list` 与 `hit_test` 共享最终节点数据；`fixed_escape_and_z_index_scroll_scene_renders_consistently_on_cpu_and_gpu` 与 `scrolling_hit_testing_uses_final_clipped_geometry_and_fixed_escapes` 通过。
- **固定定位独立组合 `z-index` 层叠规则**：固定定位的层叠上下文/顺序逻辑保持，切片与既有层叠测试通过。
- **非有限 `inset` 与极端固定几何保持有限确定**：坐标/尺寸钳制与 `assert_geometry_safe` 回归通过。
- **缺省兼容、双后端一致与架构红线**：全量 `374` 项、workspace checks `9` 项、切片 `13` 项通过，无新增依赖/`unsafe`。
- **文档与蓝图记录固定定位迭代边界**：`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 版本 `1.10` 与验证第 23 节更新固定子树滚动隔离说明。

## 8. `layout-sticky-positioning` 逐项映射（10 Requirements / 27 Scenarios）

- **`Position::Sticky` 公开并保持样式级联**：公开值、trait、覆盖与 `style_model.rs` 回归通过。
- **`style!` 编译期接受 `position: sticky`**：宏白名单与诊断保持，`style_macro.rs` 19 项与 trybuild 98 个夹具通过。
- **粘性节点保持完整正常流参与与源树关系**：粘性节点继续参与正常流/flex 分配；`sticky_scroll_container_uses_scrolled_base_geometry_and_clips_to_container` 与既有粘性正常流测试通过。
- **粘性位移按轴、视口、父内容盒与同轴优先级确定求解**：`precompute_sticky_displacements` 现在在滚动后基础几何上以最近滚动容器滚动后视口（无滚动祖先回退目标视口）、滚动后节点边框和父内容盒求解；`sticky_scroll_container_uses_scrolled_base_geometry_and_clips_to_container`、`sticky_inside_fixed_subtree_ignores_external_scroll_viewport` 与既有静态粘性测试通过。
- **粘性视觉位移仅进入最终视觉几何并向允许的后代传播**：`apply_visual_geometry` 分离累计祖先滚动、`Relative` 偏移与粘性位移；滚动容器粘性场景与既有 `sticky_displacement_propagates_*` 通过。
- **粘性节点作为最近定位祖先但包含块保持未移位正常流几何**：绝对包含块仍取未移位正常流内容盒，滚动只进入视觉阶段；`ancestor_scroll_translates_absolute_visual_geometry_without_changing_containing_block` 与既有包含块测试通过。
- **粘性位移遵循隐藏裁剪且粘性容器自身使用最终边框盒裁剪后代**：`Hidden`/`Scroll`/`Auto` 最终边框盒裁剪与固定重置保持；`sticky_scroll_container_uses_scrolled_base_geometry_and_clips_to_container`、`sticky_inside_fixed_subtree_ignores_external_scroll_viewport` 与既有裁剪测试通过。
- **粘性定位不自动创建层叠上下文并与 `z-index` 独立组合**：`apply_stacking_order` 未给粘性自动创建上下文；既有粘性层叠测试与 `fixed_escape_and_z_index_scroll_scene_renders_consistently_on_cpu_and_gpu` 通过。
- **粘性边界保持有限确定、双后端一致与架构红线**：极端场景、`assert_geometry_safe` 与切片 `sticky_scroll_scene` 最大通道差 `0` 通过；无新增依赖/`unsafe`。
- **文档与蓝图记录粘性定位迭代边界**：`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 版本 `1.10` 与验证第 23 节明确滚动感知粘性与完整 CSS sticky 的边界。

## 9. 计划、任务、文档与验证证据复核

- **计划计数口径说明**：`docs/superpowers/plans/2026-12-30-layout-scroll-container-foundation.md` 正文中“11 个规格文件”为笔误；活动变更目录实际且完整包含上述 `8` 份 `specs/**/spec.md`，无额外或缺失规格文件。为避免破坏已批准计划的摘要，不改写计划正文，以本报告逐项核对实际 8 份规格。
- **任务清单**：`openspec/changes/layout-scroll-container-foundation/tasks.md` 全部 `30/30` 项已勾选、`0` 项未完成（`rg '^- \[ \]'` 无匹配）。
- **Superpowers 计划**：`docs/superpowers/plans/2026-12-30-layout-scroll-container-foundation.md` 全部 `40/40` 个步骤已勾选、`0` 项未完成，执行状态为“实现已完成、审查与验证完成，等待最终交付审批。”，计划实质内容未修改。
- **规格计数一致**：八份规格 `85 Requirements / 276 Scenarios` 与实际文件统计逐项一致：`layout-scroll-container` `12/27`、`headless-interaction-runtime` `11/33`、`layout-tree-foundation` `9/53`、`layout-overflow-clipping` `8/27`、`layout-relative-positioning` `11/29`、`layout-absolute-positioning` `12/46`、`layout-fixed-positioning` `12/34`、`layout-sticky-positioning` `10/27`。
- **已批准材料未修改**：`proposal.md`、`design.md` 与全部八份 `specs/**/spec.md` 保持批准内容；当前仍为活动变更，尚未执行 `openspec-sync-specs`、尚未归档、尚未创建分支、尚未提交或推送，符合 `delivery_approved` 前禁止同步/归档/提交的边界。
- **公开文档一致**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md`（版本 `1.10`）已同步四值 `Overflow`、`ScrollOffset`、`compute_layout_with_scroll_offsets`、滚动范围/归一化、嵌套累计、固定隔离、滚动感知粘性、裁剪/显示/命中、`Wheel` 与 `sync` 规则；`docs/layout-geometry.md` 中“滚动容器与完整 CSS sticky”的未实现边界指完整 CSS sticky，不与本轮静态滚动感知粘性基础冲突；文档没有将滚动基础夸大为完整滚动系统。
- **验证证据一致**：`docs/verification.md` 第 23 节所列 14 条命令与 `/tmp/rgui-scroll-verify-20261230-220136/` 真实日志一致，全部退出码 `0`：
  - `cargo fmt --all -- --check` 无输出；
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings` 仅既有 `block v0.1.6` future-incompatibility 提示；
  - `cargo test --workspace --all-features` `64` 组、`374 passed / 0 failed / 0 ignored`；
  - `cargo test -p rgui-workspace-checks` `9 passed`；
  - `cargo test -p rgui-lang --test layout_scroll_container` `12 passed`；
  - `cargo test -p rgui-runtime --test wheel_scroll` `12 passed`；
  - `cargo test -p rgui-lang --test style_model` `16 passed`；
  - `cargo test -p rgui-lang --test style_macro` `19 passed`；
  - `cargo test -p rgui-lang --test compile_fail -- --nocapture` 驱动 `1 passed`，trybuild `5 pass / 93 fail`；
  - `cargo test -p rgui-vertical-slice --test vertical_slice -- --nocapture` `13 passed`，`11` 条场景最大通道差均为 `0`，无 `GpuUnavailable`；
  - `cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`；
  - `cargo metadata --no-deps --format-version 1` `11` packages / `11` workspace members；
  - `openspec validate layout-scroll-container-foundation --strict --no-interactive` 输出 `Change 'layout-scroll-container-foundation' is valid`；
  - `git diff --check` 无空白错误。
- **无范围外能力**：本轮仅实现已批准规格中的静态滚动基础：四值 `Overflow`、`ScrollOffset`、显式滚动布局入口、正常流范围与归一化、嵌套累计、固定子树隔离、滚动感知粘性、统一最终裁剪/显示/命中、`Wheel` 最近容器更新与 `sync` 滚动键维护；未新增 crate/第三方依赖，未实现滚动条、惯性/平滑/吸附、滚动事件协议、分轴 overflow、完整 CSS 滚动包含块、完整 CSS sticky、`transform`/`translate`、grid 或增量布局。
- **审查与一致性状态**：ECC 审查报告记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；`ui = false`、`design_change = false`，按路由跳过 UI UX Pro Max、Chrome CDP 截图、移动端截图与无障碍检查。

## 10. 结论

八份规格、计划、任务清单、实现、测试、公开文档与验证证据逐项一致，任务 `30/30` 与计划 `40/40` 全部完成且无未勾选条目，实际规格计数 `85 Requirements / 276 Scenarios` 与文件一致，计划中“11 个规格文件”为已记录的笔误且未改动计划正文，真实日志与文档命令结果一致，未发现未解决一致性发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
