# 绝对定位与最近定位祖先包含块基础一致性复核报告

- 日期：2026-12-30
- Reviewer：`Superpowers consistency audit`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：已批准规格、Superpowers 计划、OpenSpec 任务清单、实现与测试、文档与验证证据
- 规格文件：
  - `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/specs/layout-absolute-positioning/spec.md`（`12 Requirements / 30 Scenarios`）
  - `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/specs/layout-relative-positioning/spec.md`（`5 Requirements / 11 Scenarios`）
  - `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/specs/layout-tree-foundation/spec.md`（`3 Requirements / 17 Scenarios`）

## 1. `layout-absolute-positioning` 逐条映射（12 Requirements / 30 Scenarios）

- **Position::Absolute 公开并保持样式级联（2）**：`absolute_position_is_public_reexported_and_matches_all_variants` 与 `apply_over_absolute_and_none_preserve_independent_inset_fields` 覆盖根重导出、三变体穷举、默认 `None`、显式 `Absolute` 覆盖与 `None` 保留；`layout_absolute_positioning.rs` 的 `absolute_position_api_defaults_and_five_field_cascade_are_public` 补充布局侧验证。
- **style! 编译期接受 position: absolute（2）**：`style_macro_expands_absolute_and_last_position_wins`、`style_valid.rs` 的合法绝对声明/重复声明样例覆盖展开与最后生效；trybuild 的 `style_invalid_position_absolute_case`、`style_invalid_position_absolute_extra_token` 及既有 `fixed`/`sticky`/空值/错误大小写/额外 token 失败样例覆盖非法输入。
- **最近定位祖先或视口定义绝对定位包含块（3）**：`nearest_relative_or_absolute_ancestor_content_box_defines_containing_block`、`static_ancestors_and_static_root_do_not_capture_absolute_containing_block`、`hidden_offscreen_and_zero_content_ancestors_keep_containing_block_identity` 覆盖相对/绝对祖先、静态祖先跳过、根/视口回退、隐藏/视口外/零内容盒祖先；布局单元测试 `descendant_containing_block_tracks_positioned_content_boxes` 补充直接断言。
- **绝对节点脱离父级正常流并保留源树关系（3）**：`absolute_children_leave_flex_wrap_grow_shrink_gap_and_cursor_unchanged`、`absolute_children_do_not_contribute_to_parent_or_own_intrinsic_size`、`absolute_nodes_preserve_parent_children_source_paths_ids_and_order` 及 `making_last_flex_child_absolute_preserves_unaffected_flow_and_tree_identity` 覆盖行分组、gap/grow/shrink、游标、父/固有尺寸、`children`/`source_path`/ID/源先序和重复布局确定性。
- **绝对定位尺寸按包含块约束求解（2）**：`absolute_stretch_solves_origin_25_30_and_size_160_70` 与 `absolute_axis_constraints_box_sizing_and_zero_containing_block` 覆盖两侧自动拉伸、零下限、`min/max`、`box-sizing`、零尺寸包含块及不受 padding 二次加宽；`resolve_absolute_axis_handles_stretch_origin_and_box_constraints` 补充轴求解断言。
- **绝对定位原点按锚定侧与 margin 求解（2）**：`absolute_origin_end_anchor_default_auto_fallback_and_signed_percent_insets`、`absolute_root_defaults_to_intrinsic_size_while_end_insets_anchor_to_viewport` 及前述布局单元测试覆盖明确尺寸起始侧优先、单侧/无侧、`Auto` 回退、正负 px/百分比、margin 与绝对根。
- **绝对节点后代布局与相对偏移累计分离（3）**：`nested_absolute_uses_solved_content_box_and_relative_ancestor_offset_once`、`absolute_content_box_drives_descendant_percentages_gap_and_relative_insets` 等断言绝对节点 `relative_offset == (0,0)`、后代使用求解后内容盒、嵌套绝对与相对祖先仅在最终视觉阶段累计一次。
- **最终几何统一驱动裁剪、可见性、显示与命中（3）**：`absolute_visual_geometry_drives_clip_visibility_display_and_hit_test` 验证隐藏祖先裁剪、越界保留几何但不可见、移回恢复及显示列表/命中共享最终几何；`layout_overflow_clipping` `11` 项与 `hit_testing` `12` 项回归通过。
- **绝对定位独立组合 z-index 层叠规则（2）**：`absolute_nodes_follow_z_index_groups_and_source_preorder` 验证绝对定位不改变层叠元数据、正负/正常分组、同值源先序与裁剪/可见性；`layout_stacking_contexts` `16` 项回归通过。
- **非有限 inset 与极端绝对几何保持有限确定（3）**：`non_finite_absolute_insets_stay_specified_zero_and_extremes_remain_finite`、`complex_absolute_scene_repeats_identically_with_stacking_clipping_and_nonfinite_insets`、`assert_geometry_safe` 与布局单元测试 `non_finite_insets_normalize_to_specified_zero` 覆盖非有限已指定零、极值钳制、非负尺寸、`content_box` 不越出 `border_box` 和重复布局一致。
- **缺省兼容、双后端一致与架构红线（3）**：全量 `295 passed` 覆盖基线；`vertical_slice` 的 `6` 项及新增 `absolute_positioning_renders_consistently_on_cpu_and_gpu` 覆盖 CPU/GPU 一致；`rgui-workspace-checks` `9` 项与 `cargo metadata` 的 `11` packages/members 覆盖依赖与运行期红线；7 组 PNG 哈希与上一迭代一致。
- **文档与蓝图记录绝对定位迭代边界（2）**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（含 `1.7` 版本）与 `docs/verification.md` 第 20 节已更新；后者记录全部真实命令、退出码、测试数量、GPU 最大通道差与未实现边界，未把未运行项写为通过。

## 2. `layout-relative-positioning` 逐条映射（5 Requirements / 11 Scenarios）

- **Position 与 Inset 类型公开并逐字段级联（2）**：`style_model.rs` 现有类型/级联断言与新增 `absolute_position_is_public_reexported_and_matches_all_variants`、`apply_over_absolute_and_none_preserve_independent_inset_fields` 覆盖根重导出、`Debug + Clone + Copy + PartialEq + Eq`、默认 `None`、显式值覆盖、`None` 保留与非定位字段不变。
- **style! 编译期接受静态 position 与有符号 inset（2）**：`style_macro_parses_position_and_signed_insets_into_typed_literals`、`style_macro_expands_absolute_and_last_position_wins` 与 `style_valid.rs` 覆盖静态/相对/绝对及 inset 合法展开；trybuild `3` 个通过样例与 `83` 个失败样例覆盖非法定位与 inset 诊断。
- **相对偏移按方向、同轴优先级与包含块解析（3）**：`layout_relative_positioning.rs` 的 `16` 项回归覆盖四方向正负、同轴优先级与 `Auto` 回退、父内容盒/根视口百分比、零包含块及非有限归一化；绝对节点在对应测试中保持相对偏移为零，不误走相对偏移路径。
- **LayoutNode 公开归一化定位元数据与最终视觉几何（3）**：`layout_relative_positioning.rs` 的 `ancestor_offsets_accumulate_in_final_geometry_but_not_local_metadata`、`static_intermediate_inherits_ancestor_offset_and_root_offset_moves_whole_tree` 等覆盖本地偏移、静态/无 inset 元数据与最终累计；`layout_absolute_positioning.rs` 断言 `position == Position::Absolute`、`relative_offset == (0,0)` 以及最终 `border_box`/`content_box`。
- **文档与蓝图记录相对定位迭代边界（1）**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 20 节明确相对定位与绝对定位职责、当前简化包含块/求解边界及真实验证结果，并明确固定/粘性、完整包含块、自动对齐、完整 shrink-to-fit、BFC、滚动、transform、RTL、grid、文本/图片、增量布局、输入路由/焦点与无障碍几何桥接尚未实现。

## 3. `layout-tree-foundation` 逐条映射（3 Requirements / 17 Scenarios）

- **当前像素盒模型产生可查询的边框盒与内容盒（6）**：`layout_box_model` `16` 项、`layout_spacing` `14` 项、`layout_tree` `12` 项与 `layout_relative_positioning` `16` 项回归覆盖既有嵌套坐标、padding 内缩、百分比/间距、过量 padding 不越界和相对偏移只改最终几何；`layout_absolute_positioning` `18` 项覆盖绝对与相对偏移分别作用、拉伸/明确尺寸、`ContentBox` 与内容盒内缩。
- **有效裁剪、可见性与层叠顺序由布局树统一表达（8）**：`layout_overflow_clipping` `11` 项、`hit_testing` `12` 项、`layout_stacking_contexts` `16` 项、`layout_relative_positioning` `16` 项与 `layout_absolute_positioning` `18` 项共同覆盖视口外不可见、部分越界裁剪、隐藏祖先不裁剪自身、嵌套隐藏交集/空裁剪、相对与绝对定位更新裁剪但不改变层叠、重叠节点顺序确定及整数 `z-index` 保留裁剪/可见性。
- **非法或极端数值不会污染布局树与查询结果（3）**：`layout_absolute_positioning` 的非有限/极端数值与重复布局测试、`layout_relative_positioning` 的 `non_finite_insets_normalize_to_zero_without_becoming_auto`/`extreme_offsets_remain_finite_and_deterministic`、`layout_tree` 的非有限/极大/负尺寸归一化和 `hit_testing` 的非有限查询点返回 `None` 覆盖全部场景；`assert_geometry_safe` 检查所有最终矩形有限、宽高非负且 `content_box` 不越出 `border_box`。

## 4. 规格笔误、交付状态与一致性结论

- 已批准规格 `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/specs/layout-absolute-positioning/spec.md` 的“两侧锚定与自动尺寸拉伸”场景正文写位置为 `(30, 30)`，但同场景的包含块与 inset/margin 公式给出正确边框盒 `Rect::new(25.0, 30.0, 160.0, 70.0)`。实现与 `absolute_stretch_solves_origin_25_30_and_size_160_70` 按正确公式验证；未修改已批准规格原文，已在 `docs/verification.md` 第 20 节与 ECC 审查报告中登记该已知笔误，不作为开放实现缺陷。
- OpenSpec 变更已按归档流程移至 `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/`，主规格已同步：`layout-absolute-positioning` 新增 `12` 条需求，`layout-relative-positioning` 修改 `5` 条需求，`layout-tree-foundation` 修改 `3` 条需求；已批准规格文本保持未修改。归档后 `openspec validate --archived --strict --no-interactive` 退出码 `0`（`Totals: 11 passed, 0 failed (11 items)`）；`layout-absolute-positioning` 与 `layout-relative-positioning` 主规格严格校验退出码 `0`；`layout-tree-foundation` 主规格严格校验退出码 `1`，仅因已批准增量同步后的 `requirements[2]`、`requirements[3]` 超过 `500` 字符警告，未修改批准正文，登记为剩余非阻塞 lint 风险。
- 归档后的任务清单 `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/tasks.md` 为 `29/29` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-30-layout-absolute-positioning-foundation.md` 的 `73` 个步骤均已勾选并更新为“已完成实现、验证与归档。”；实现、测试、文档、蓝图、验证记录和两份审查报告范围一致。
- 本报告在实现审查与归档后复核阶段均保持一致；归档后已重新记录一致性审计与归档证据，并按门禁重新请求交付审批。后续门禁证据、最终 `phase` 与 `next_gate` 以 `.codex/delivery-state.json` 的显式记录为准。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
