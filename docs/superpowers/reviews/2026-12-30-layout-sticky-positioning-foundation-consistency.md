# 粘性定位与静态视觉基础一致性复核报告

- 日期：2026-12-30
- Reviewer：`Superpowers consistency audit`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：已批准规格、Superpowers 计划、OpenSpec 任务清单、实现与测试、公开文档、验证证据与交付门禁状态
- 规格文件（活动变更 `openspec/changes/layout-sticky-positioning-foundation/`，合计 `66 Requirements / 213 Scenarios`）：
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-sticky-positioning/spec.md`（`10 Requirements / 26 Scenarios`）
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-relative-positioning/spec.md`（`5 Requirements / 14 Scenarios`）
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-absolute-positioning/spec.md`（`12 Requirements / 45 Scenarios`）
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-fixed-positioning/spec.md`（`12 Requirements / 33 Scenarios`）
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-overflow-clipping/spec.md`（`8 Requirements / 22 Scenarios`）
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-stacking-contexts/spec.md`（`10 Requirements / 28 Scenarios`）
  - `openspec/changes/layout-sticky-positioning-foundation/specs/layout-tree-foundation/spec.md`（`9 Requirements / 45 Scenarios`）

## 1. `layout-sticky-positioning` 逐条映射（10 Requirements / 26 Scenarios）

- **Position::Sticky 公开并保持样式级联（2）**：`rgui-lang/src/style.rs` 扩展五值 `Position` 并由根模块重导出；`rgui-lang/tests/style_model.rs` 的 `position_sticky_is_public_copyable_and_matchable` 覆盖 trait、公开构造与五变体穷举匹配，`sticky_overrides_position_without_disturbing_other_insets` 覆盖显式 `Sticky` 覆盖与 `None` 保留其他 inset。
- **style! 编译期接受 position: sticky（2）**：`rgui-macros/src/css.rs` 的 `PositionSpec::Sticky` 仅匹配精确小写 `sticky` 并展开为 `rgui_lang::Position::Sticky`；`style_macro_expands_sticky_and_last_position_wins` 覆盖合法展开、重复声明最后生效与四边有符号 inset 保持；trybuild 通过夹具 `style_position_sticky.rs` 与失败夹具 `style_invalid_position_sticky_case`、`style_invalid_position_sticky_title_case`、`style_invalid_position_sticky_extra_token`、`style_invalid_position_stickyx`、`style_invalid_position_sticky_custom`、`style_invalid_position_unknown` 覆盖全部非法情形与 `position` 语境诊断。
- **粘性节点保持完整正常流参与与源树关系（3）**：`rgui-lang/src/layout.rs` 让 `Sticky` 与 `Static` 等价参与正常流；`sticky_matches_static_normal_flow_for_flex_sizing_order_and_gap`、`sticky_column_gap_grow_shrink_stretch_and_intrinsic_sizes_match_static`、`sticky_retains_node_ids_source_paths_direct_children_and_source_order` 覆盖 flex 行/列分组、`order`、`grow`/`shrink`、拉伸、`gap`、父尺寸、固有尺寸、`children`、`source_path`、节点 ID 与源先序。
- **粘性位移按轴、视口、父内容盒与同轴优先级确定求解（4）**：`precompute_sticky_displacements` 与 `solve_sticky_axis` 在未移位正常流快照上求解；`sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically` 覆盖同轴起始侧优先、百分比、零视口与非有限 inset 保留已指定语义；`sticky_parent_content_box_and_root_viewport_constrain_displacement` 覆盖父内容盒约束、根视口约束与空区间零位移；`sticky_negative_insets_auto_and_same_axis_fallback_are_deterministic` 覆盖负值、缺省与回退；`nested_sticky_thresholds_use_unshifted_normal_flow_geometry` 覆盖嵌套粘性不依赖祖先位移。
- **粘性视觉位移仅进入最终视觉几何并向允许的后代传播（3）**：`apply_visual_geometry` 在最终几何累计 `parent + relative_offset + sticky`，正常流阶段不写回；`sticky_displacement_propagates_to_flow_relative_and_absolute_descendants` 覆盖正常流、相对与绝对后代传播，`nested_sticky_thresholds_use_unshifted_normal_flow_geometry` 覆盖嵌套传播不反馈子级求解，`fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves` 覆盖固定节点与固定子树隔离祖先粘性位移且内部粘性继续移动。
- **粘性节点作为最近定位祖先但包含块保持未移位正常流几何（2）**：`descendant_absolute_containing_block` 将 `Sticky` 纳入最近定位祖先；`sticky_ancestor_absolute_containing_block_uses_unshifted_content_box` 覆盖绝对后代使用未移位粘性内容盒求解、最终视觉阶段跟随粘性位移，并覆盖静态祖先被跳过而粘性祖先被选中的选择规则。
- **粘性位移遵循隐藏裁剪且粘性容器自身使用最终边框盒裁剪后代（3）**：`sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport` 覆盖祖先隐藏裁剪持续生效、不重置裁剪基准及视口边界变化驱动可见性；`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box` 覆盖粘性隐藏容器自身移动并按最终边框盒与祖先裁剪交集裁剪后代；`sticky_overflow_hidden_final_border_clips_flow_but_fixed_child_escapes` 覆盖后续固定后代逃逸粘性隐藏容器裁剪。
- **粘性定位不自动创建层叠上下文并与 z-index 独立组合（2）**：`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 覆盖层叠元数据不改变、不自动成为上下文、源先序保持，以及正负显式 `z-index` 重叠时显示列表与命中一致；`sticky_clipping_and_stacking_preserve_final_geometry_contract` 补充裁剪、层叠与最终几何契约。
- **粘性边界保持有限确定、双后端一致与架构红线（4）**：`extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic` 与 `assert_geometry_safe` 覆盖极端 inset、百分比、父内容盒不足、零视口、多祖先累计、嵌套粘性与重复布局；`hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry` 覆盖非有限查询点与最终命中；`sticky_vertical_slice` 的 `sticky_scene_displays_expected_final_geometry_and_is_cpu_gpu_consistent` 覆盖 CPU/GPU 像素一致，`sticky_scene_ports_derive_from_target_dimensions` 覆盖端口派生；`rgui-workspace-checks` 的 `9` 项通过覆盖依赖方向、无 `unsafe` 与运行期红线。
- **文档与蓝图记录粘性定位迭代边界（1）**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（版本 `1.9`）与 `docs/verification.md` 第 22 节记录真实能力、命令证据与未实现边界，未表述为完整 CSS sticky 或完整布局系统。

## 2. `layout-relative-positioning` 逐条映射（5 Requirements / 14 Scenarios）

- **Position 与 Inset 类型公开并逐字段级联（2）**：`Position` 扩展为五值且保持 `Debug + Clone + Copy + PartialEq + Eq` 与重导出；`style_model.rs` 的 `position_and_inset_are_public_reexported_and_default_to_none`、`apply_over_cascades_position_and_all_four_insets_independently`、`apply_over_explicit_auto_overrides_inset_while_none_keeps_each_edge` 与新增 `position_sticky_is_public_copyable_and_matchable`、`sticky_overrides_position_without_disturbing_other_insets` 通过。
- **style! 编译期接受静态 position 与有符号 inset（2）**：既有 `style_macro_parses_position_and_signed_insets_into_typed_literals` 保持通过；`style_macro_expands_sticky_and_last_position_wins` 覆盖 `sticky` 与有符号 inset 共存；trybuild 通过夹具 `style_position_sticky.rs` 与失败夹具覆盖合法/畸形声明。
- **相对偏移按方向、同轴优先级与包含块解析（3）**：`relative_offset` 仍仅由 `Position::Relative` 产生，`Sticky` 本地偏移为零；既有相对定位测试全部通过；`nested_sticky_thresholds_use_unshifted_normal_flow_geometry`、`sticky_displacement_propagates_to_flow_relative_and_absolute_descendants` 覆盖相对偏移与粘性位移分离累计、粘性不重复计入相对偏移。
- **LayoutNode 公开归一化定位元数据与最终视觉几何（6）**：`VisualMeta` 记录五值定位与四边 inset，`LayoutNode::relative_offset` 语义不变；`sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically`、`sticky_parent_content_box_and_root_viewport_constrain_displacement`、`sticky_clipping_and_stacking_preserve_final_geometry_contract` 覆盖粘性节点元数据、最终视觉位移、未移位正常流几何与最终裁剪/可见性；既有元数据测试与 `layout_sticky_positioning.rs` 的 `assert_geometry_safe` 共同覆盖。
- **文档与蓝图记录相对定位迭代边界（1）**：`docs/layout-geometry.md`、`docs/architecture.md`、`docs/language-subset.md` 与 `docs/framework-blueprint.md` 已同步五值 `Position`、`relative_offset` 仅服务 `Relative` 与粘性视觉位移分离累计，未残留旧四值枚举声明。

## 3. `layout-absolute-positioning` 逐条映射（12 Requirements / 45 Scenarios）

- **Position::Absolute 公开并保持样式级联（2）**：`style_model.rs` 更新穷举匹配包含 `Position::Sticky`，`absolute_position_is_public_reexported_and_matches_all_variants` 与 `apply_over_absolute_and_none_preserve_independent_inset_fields` 保持通过。
- **style! 编译期接受 position: absolute（4）**：`style_macro_expands_absolute_and_last_position_wins` 保持通过；trybuild 的 `style_position_sticky.rs` 通过夹具与全部失败夹具均通过，既有 absolute/fixed/sticky 语法互不影响。
- **最近定位祖先或视口定义绝对定位包含块（5）**：`descendant_absolute_containing_block` 将 `Sticky` 纳入最近定位祖先；`sticky_ancestor_absolute_containing_block_uses_unshifted_content_box` 覆盖粘性祖先被选中、包含块保持未移位正常流 `content_box`、静态祖先被跳过，既有相对/绝对/固定祖先与视口回退测试全部通过。
- **绝对节点脱离父级正常流并保留源树关系（3）**：既有 `absolute_children_leave_flex_wrap_grow_shrink_gap_and_cursor_unchanged`、`absolute_children_do_not_contribute_to_parent_or_own_intrinsic_size`、`absolute_nodes_preserve_parent_children_source_paths_ids_and_order` 保持通过，未被本轮修改破坏。
- **绝对定位尺寸按包含块约束求解（2）**：既有 `absolute_stretch_solves_origin_25_30_and_size_160_70`、`absolute_axis_constraints_box_sizing_and_zero_containing_block` 保持通过；粘性包含块使用未移位内容盒由 `sticky_ancestor_absolute_containing_block_uses_unshifted_content_box` 覆盖。
- **绝对定位原点按锚定侧与 margin 求解（2）**：既有 `absolute_origin_end_anchor_default_auto_fallback_and_signed_percent_insets`、`absolute_root_defaults_to_intrinsic_size_while_end_insets_anchor_to_viewport` 保持通过。
- **绝对节点后代布局与相对偏移累计分离（6）**：既有 `nested_absolute_uses_solved_content_box_and_relative_ancestor_offset_once`、`absolute_content_box_drives_descendant_percentages_gap_and_relative_insets` 保持通过；`sticky_ancestor_absolute_containing_block_uses_unshifted_content_box` 与 `sticky_displacement_propagates_to_flow_relative_and_absolute_descendants` 覆盖粘性祖先绝对后代求解与最终视觉继承。
- **最终几何统一驱动裁剪、可见性、显示与命中（6）**：既有 `absolute_visual_geometry_drives_clip_visibility_display_and_hit_test`、`layout_overflow_clipping` 与 `hit_testing` 回归通过；`sticky_displacement_propagates_to_flow_relative_and_absolute_descendants`、`sticky_clipping_and_stacking_preserve_final_geometry_contract` 覆盖粘性视觉位移更新绝对后代最终显示与命中几何。
- **绝对定位独立组合 z-index 层叠规则（5）**：既有 `absolute_nodes_follow_z_index_groups_and_source_preorder` 保持通过；`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 覆盖粘性定位不改变层叠元数据并与正负 `z-index` 组合，`layout_stacking_contexts.rs` 全量回归通过。
- **非有限 inset 与极端绝对几何保持有限确定（5）**：既有 `non_finite_absolute_insets_stay_specified_zero_and_extremes_remain_finite`、`complex_absolute_scene_repeats_identically_with_stacking_clipping_and_nonfinite_insets` 保持通过；`extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic` 覆盖粘性侧极端输入与重复确定性。
- **缺省兼容、双后端一致与架构红线（3）**：`cargo test --workspace --all-features` 的 `337 passed`、`rgui-workspace-checks` 的 `9 passed` 与双后端垂直切片回归覆盖缺省兼容、CPU/GPU 基线与依赖安全红线。
- **文档与蓝图记录绝对定位迭代边界（2）**：`docs/architecture.md`、`docs/layout-geometry.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 22 节同步“粘性祖先作为最近定位祖先、包含块未移位、视觉阶段随动”的边界，未残留旧四值枚举声明。

## 4. `layout-fixed-positioning` 逐条映射（12 Requirements / 33 Scenarios）

- **Position::Fixed 公开并保持样式级联（2）**：`style_model.rs` 穷举匹配扩展 `Position::Sticky`，`fixed_position_is_public_reexported_and_cascades_independently` 保持通过。
- **style! 编译期接受 position: fixed（2）**：`style_macro_expands_fixed_and_last_position_wins` 与 trybuild `style_position_fixed.rs` 保持通过；新增 `sticky` 正反夹具均通过。
- **固定定位始终以目标视口为包含块（2）**：既有 `fixed_node_always_uses_viewport_for_every_ancestor_position`、`fixed_root_and_zero_viewport_percentages_stay_finite`、`single_axis_zero_viewport_preserves_non_zero_axis_for_fixed_percentages` 保持通过。
- **固定节点脱离父级正常流并保留源树关系（3）**：既有固定 flex 行/列与自动父尺寸测试保持通过；`fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves` 覆盖固定节点在粘性祖先下仍保持源树身份与正常流规则。
- **固定节点复用确定性单轴 inset 求解（4）**：既有固定单轴求解、`min/max` 按视口轴与零视口测试保持通过。
- **固定节点后代布局、相对偏移隔离与嵌套固定定位（4）**：`fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves` 覆盖固定节点隔离其上的祖先粘性位移、固定子树内部相对偏移继续累计、内部粘性仍移动到自身父内容盒与视口约束；既有 `fixed_content_box_is_absolute_containing_block_for_descendants` 与嵌套固定测试保持通过。
- **固定子树隔离祖先隐藏裁剪但自身仍裁剪内部（4）**：`sticky_overflow_hidden_final_border_clips_flow_but_fixed_child_escapes` 覆盖粘性隐藏容器不裁剪后续固定后代；`fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves` 与既有固定裁剪测试覆盖隐藏祖先不裁剪固定子树、固定容器自身按最终边框盒裁剪普通/绝对后代且不裁剪嵌套固定。
- **最终几何统一驱动裁剪、可见性、显示与命中（3）**：既有固定显示/命中测试与 `sticky_clipping_and_stacking_preserve_final_geometry_contract`、`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 共同覆盖最终几何、裁剪、可见性与顺序。
- **固定定位独立组合 z-index 层叠规则（2）**：既有固定层叠测试与 `sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 保持通过。
- **非有限 inset 与极端固定几何保持有限确定（3）**：既有固定非有限/零视口/重复布局测试保持通过；`extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic` 覆盖粘性侧极端输入。
- **缺省兼容、双后端一致与架构红线（3）**：全量 `337 passed`、`rgui-workspace-checks` 的 `9 passed`、既有 `vertical_slice` 与新增 `sticky_vertical_slice` 双后端测试共同覆盖。
- **文档与蓝图记录固定定位迭代边界（1）**：`docs/architecture.md`、`docs/layout-geometry.md` 与 `docs/framework-blueprint.md` 版本 `1.9` 记录固定节点忽略其上的祖先相对与粘性视觉位移、固定子树内部规则不变，版本 `1.8` 历史记录保留。

## 5. `layout-overflow-clipping` 逐条映射（8 Requirements / 22 Scenarios）

- **Overflow 类型与 Style 字段公开并逐字段级联（2）**：`style_model.rs` 的 overflow 公开与级联测试保持通过。
- **style! 编译期接受 overflow 可见与隐藏关键字（2）**：`style_macro_parses_overflow_keywords_and_last_declaration_wins` 与 trybuild 保持通过。
- **overflow hidden 只裁剪后代而不裁剪自身（5）**：`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box` 覆盖粘性隐藏容器按最终视觉边框盒裁剪自身后代而不裁剪自身；既有 `layout_overflow_clipping.rs` 全量回归通过。
- **嵌套隐藏祖先的有效裁剪区逐层求交（6）**：`sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport` 覆盖粘性节点不重置裁剪基准、多层祖先与视口逐层交集及移动视口边界驱动可见性；`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box` 覆盖粘性隐藏容器保留祖先裁剪并追加自身最终边框盒；既有嵌套隐藏与固定重置测试通过。
- **隐藏裁剪盒采用边框盒近似且不改变布局（2）**：`sticky_clipping_and_stacking_preserve_final_geometry_contract` 覆盖裁剪与层叠共享最终几何且不写回正常流；既有 overflow 不改变布局测试通过。
- **显示列表与命中测试共享有效裁剪几何（3）**：`sticky_clipping_and_stacking_preserve_final_geometry_contract` 与既有 overflow/命中测试覆盖命令裁剪、有效裁剪、显示与命中逐项一致。
- **缺省可见保持兼容且新裁剪场景跨后端一致（1）**：全量 `337 passed` 与 `sticky_vertical_slice` 的 CPU/GPU 真实一致输出覆盖缺省可见与含隐藏裁剪粘性场景的双后端一致。
- **文档与验证证据记录溢出裁剪迭代边界（1）**：`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 22 节记录粘性隐藏容器的最终边框盒裁剪语义，未夸大完整 CSS overflow。

## 6. `layout-stacking-contexts` 逐条映射（10 Requirements / 28 Scenarios）

- **ZIndex 类型与 Style 字段公开并逐字段级联（2）**：`style_model.rs` 的 z-index 公开与级联测试保持通过。
- **style! 编译期接受 z-index auto 与有符号整数（2）**：`style_macro_parses_z_index_keywords_and_integers` 与 trybuild 保持通过。
- **根节点与显式整数节点建立层叠上下文（5）**：`layout_stacking_contexts.rs` 全量回归通过；`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 验证粘性节点不自动建立上下文且显式整数 `z-index` 可独立参与。
- **层叠上下文内部按负、正常、正三组稳定排序（3）**：既有层叠分组与稳定排序测试及 `sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 通过。
- **子层叠上下文原子化且非上下文节点不阻断外层排序（3）**：既有原子化、`Auto` 祖先不阻断与 `Integer(0)` 测试保持通过；粘性不自动成为上下文，不引入新的阻断语义。
- **z-index 不改变布局几何、裁剪、可见性、树关系与 flex order（4）**：`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 覆盖显式 `z-index` 不改变粘性最终视觉几何、裁剪与可见性、树关系；`sticky_clipping_and_stacking_preserve_final_geometry_contract` 补充几何与顺序契约；既有测试覆盖 flex order 与树字段不变。
- **显示列表与命中测试共享最终 stacking_order（3）**：`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 覆盖正负 `z-index` 重叠粘性节点显示与命中一致，并跳过隐藏最高层节点、透明高 `z-index` 节点仍优先命中由既有回归覆盖。
- **缺省与显式 Auto 保持既有先序和渲染基线（3）**：全量 `337 passed` 与 `sticky_vertical_slice` 的 CPU/GPU `0` 差异输出覆盖先序与双后端基线。
- **层叠排序保持 CPU/GPU 一致与架构红线（2）**：`sticky_scene_displays_expected_final_geometry_and_is_cpu_gpu_consistent`（含正负 `z-index` 重叠）与 `rgui-workspace-checks` 的 `9 passed` 覆盖。
- **文档与蓝图记录层叠上下文迭代边界（1）**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 版本 `1.9` 与 `docs/verification.md` 第 22 节明确粘性定位不自动创建层叠上下文及与 `z-index` 的独立组合。

## 7. `layout-tree-foundation` 逐条映射（9 Requirements / 45 Scenarios）

- **布局计算与显示列表生成分层（2）**：`rgui-lang/src/layout.rs` 保持正常流构建、视觉几何与 `display_list` 分层；`sticky_positioning_display_list` 与 `sticky_positioning_layout(...).display_list()` 一致性由既有树测试与 `sticky_clipping_and_stacking_preserve_final_geometry_contract` 覆盖。
- **布局树提供完整的基础几何、关系与稳定标识（3）**：`sticky_retains_node_ids_source_paths_direct_children_and_source_order` 覆盖 `children`、`parent`、`source_path`、节点 ID、源先序与重复布局确定性；既有 `layout_tree.rs` 回归通过。
- **当前像素盒模型产生可查询的边框盒与内容盒（11）**：`sticky_clipping_and_stacking_preserve_final_geometry_contract`、`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box` 与 `assert_geometry_safe` 覆盖最终 `border_box` 驱动 `content_box`、padding 内缩不越界、空交集归一化为确定空矩形；既有 `layout_box_model.rs` 回归通过。
- **有效裁剪、可见性与层叠顺序由布局树统一表达（11）**：`sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport`、`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box`、`sticky_overflow_hidden_final_border_clips_flow_but_fixed_child_escapes`、`sticky_clipping_and_stacking_preserve_final_geometry_contract`、`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 覆盖粘性节点最终裁剪、可见性、层叠与固定逃逸；既有裁剪与层叠回归通过。
- **基础几何类型提供一致、安全的包含与相交查询（3）**：`assert_point`、`assert_rect`、`assert_geometry_safe` 与既有几何/命中测试覆盖半开边界、交集、空矩形与有限值检查。
- **命中测试返回最上层可见节点（4）**：`hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry` 与 `sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 覆盖非有限点安全拒绝、最终粘性几何命中、隐藏最高层跳过与透明高层优先命中；既有 `hit_testing.rs` 回归通过。
- **非法或极端数值不会污染布局树与查询结果（6）**：`extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic`、`hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry`、`sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically` 与 `assert_geometry_safe` 覆盖极端粘性输入、零视口、非有限 inset、极端百分比、多祖先累计、嵌套粘性与重复布局；既有 `layout_tree`/`hit_testing` 非有限与负尺寸回归通过。
- **布局与命中改造保持现有渲染与架构兼容（3）**：全量 `337 passed / 0 failed`、`rgui-workspace-checks` 的 `9 passed` 与 `sticky_vertical_slice` 的 `2 passed`（`sticky scene max channel difference: 0`）覆盖既有渲染回归、双后端一致与依赖安全红线。
- **布局真值与限制具备可执行文档和蓝图证据（2）**：`docs/layout-geometry.md` 第 9 节、`docs/framework-blueprint.md` 第 6.4 节与版本 `1.9`、`docs/language-subset.md`、`docs/architecture.md` 与 `docs/verification.md` 第 22 节记录真实能力、验证命令与未实现边界。

## 8. 计划、任务、文档、验证证据与范围一致性

- **任务清单**：`openspec/changes/layout-sticky-positioning-foundation/tasks.md` 全部 `28/28` 项已勾选、`0` 项未完成（正则 `^- \[ \]` 匹配为空）。
- **Superpowers 计划**：`docs/superpowers/plans/2026-12-30-layout-sticky-positioning-foundation.md` 全部 `50/50` 个步骤已勾选、`0` 项未完成，执行状态为“实现已完成、审查与验证完成，等待最终交付审批。”，计划实质内容未修改。
- **规格计数一致**：七份规格 `66 Requirements / 213 Scenarios` 与实际文件统计逐项一致：`layout-sticky-positioning` `10/26`、`layout-relative-positioning` `5/14`、`layout-absolute-positioning` `12/45`、`layout-fixed-positioning` `12/33`、`layout-overflow-clipping` `8/22`、`layout-stacking-contexts` `10/28`、`layout-tree-foundation` `9/45`。
- **公开文档无过期声明**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 已同步五值 `Position`、`style!` 的 `sticky`、正常流参与、未移位快照求解、传播、固定隔离、绝对包含块、裁剪、层叠与真实边界；检查确认 `docs/architecture.md` 与 `docs/framework-blueprint.md` 不存在旧四值枚举 `Position::{Static, Relative, Absolute, Fixed}`，`docs/layout-geometry.md` 与 `docs/framework-blueprint.md` 不存在“`grid`、`sticky` 定位”未实现声明。保留的“完整 CSS sticky”“滚动容器与完整 CSS sticky”是真实未实现边界。`docs/framework-blueprint.md` 第 415 行版本 `1.8` 历史记录中的“`style!` 四值定位语法”描述的是当时版本事实，不是当前能力声明；`docs/verification.md` 第 21.5 节“仍明确未实现：`sticky` 定位”属于历史时点，第 22.5 节已更新当前边界。
- **验证证据一致**：`docs/verification.md` 第 22 节所列 13 条命令与 `/tmp/rgui-sticky-verify/` 中真实日志一致——`cargo fmt --all -- --check` 退出码 `0`；`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码 `0`（仅既有 `block v0.1.6` future-incompatibility 提示）；`cargo test --workspace --all-features` 退出码 `0`（`62` 个 test-result 分组、`337 passed / 0 failed / 0 ignored`）；`cargo test -p rgui-workspace-checks` 退出码 `0`（`9 passed`）；`cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`；`cargo metadata --no-deps --format-version 1` 退出码 `0`（`11` packages / `11` workspace members）；`openspec validate layout-sticky-positioning-foundation --strict --no-interactive` 退出码 `0`（`Change 'layout-sticky-positioning-foundation' is valid`）；`git diff --check` 退出码 `0`；`cargo test -p rgui-lang --test layout_sticky_positioning` 退出码 `0`（`17 passed`）；`cargo test -p rgui-vertical-slice --test sticky_vertical_slice -- --nocapture` 退出码 `0`（`2 passed`，真实输出 `sticky scene max channel difference: 0`，无 `GpuUnavailable`）；`cargo test -p rgui-lang --test style_model` 退出码 `0`（`15 passed`）；`cargo test -p rgui-lang --test style_macro` 退出码 `0`（`18 passed`）；`cargo test -p rgui-lang --test compile_fail -- --nocapture` 退出码 `0`（trybuild `5 pass / 90 fail / 95 total`）。
- **GPU 证据未夸大**：GPU 像素一致性结论只取自 `sticky_vertical_slice` 带 `--nocapture` 的真实输出，未从 `cargo run -p rgui-vertical-slice -- --backend both` 泛化；该命令仅作为双后端入口可运行证据记录。
- **无范围外功能**：本轮实现仅覆盖已批准规格的静态粘性定位基础子集（`Position::Sticky`、`style!` `position: sticky`、正常流参与、未移位快照逐轴求解、父内容盒与视口约束、视觉传播、固定子树隔离、未移位粘性绝对包含块、裁剪与可见性一致、不自动创建层叠上下文、数值安全与 CPU/GPU 回归），未新增 crate/第三方依赖、未实现滚动偏移、滚动容器、滚动驱动粘性生命周期、完整 CSS sticky、`transform`/`translate`、grid、增量布局或其他超范围能力。
- **未修改已批准材料**：`proposal.md`、`design.md` 与七份 `specs/**/spec.md` 保持已批准内容；当前变更仍为活动变更，未执行 `openspec-sync-specs`、`openspec-archive-change`，未创建分支、提交或推送，符合 `delivery_approved` 前禁止归档/提交的边界。

## 9. 结论

规格、计划、任务清单、实现、测试、公开文档与验证证据逐项一致，任务 `28/28` 与计划 `50/50` 全部完成且无未勾选条目，规格计数 `66 Requirements / 213 Scenarios` 与实际文件一致，GPU 结果来自真实粘性场景测试且未泛化，无过期四值枚举或“`sticky` 未实现”声明，无超出批准规格的功能与依赖变化。未发现未解决一致性发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
