# 固定定位与视口包含块基础一致性复核报告

- 日期：2026-12-30
- Reviewer：`Superpowers consistency audit`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：已批准规格、Superpowers 计划、OpenSpec 任务清单、实现与测试、公开文档、验证证据与交付门禁状态
- 规格文件（活动变更 `openspec/changes/layout-fixed-positioning-foundation/`，合计 `36 Requirements / 126 Scenarios`）：
  - `openspec/changes/layout-fixed-positioning-foundation/specs/layout-fixed-positioning/spec.md`（`11 Requirements / 32 Scenarios`）
  - `openspec/changes/layout-fixed-positioning-foundation/specs/layout-absolute-positioning/spec.md`（`8 Requirements / 30 Scenarios`）
  - `openspec/changes/layout-fixed-positioning-foundation/specs/layout-relative-positioning/spec.md`（`5 Requirements / 13 Scenarios`）
  - `openspec/changes/layout-fixed-positioning-foundation/specs/layout-overflow-clipping/spec.md`（`4 Requirements / 14 Scenarios`）
  - `openspec/changes/layout-fixed-positioning-foundation/specs/layout-stacking-contexts/spec.md`（`4 Requirements / 12 Scenarios`）
  - `openspec/changes/layout-fixed-positioning-foundation/specs/layout-tree-foundation/spec.md`（`4 Requirements / 25 Scenarios`）

## 1. `layout-fixed-positioning` 逐条映射（11 Requirements / 32 Scenarios）

- **Position::Fixed 公开并保持样式级联（2）**：`rgui-lang/tests/style_model.rs` 的 `fixed_position_is_public_reexported_and_cascades_independently` 与穷举匹配覆盖根模块重导出、`Debug + Clone + Copy + PartialEq + Eq`、四变体、`Style` 五字段缺省 `None`、显式 `Fixed` 覆盖与 `None` 保留旧值；`layout_fixed_positioning.rs` 的 `fixed_layout_with_ancestor` 补充布局侧 `Position::Fixed` 解析。
- **style! 编译期接受 position: fixed（2）**：`rgui-lang/tests/style_macro.rs` 的 `style_macro_expands_fixed_and_last_position_wins` 覆盖 `position: fixed` 展开、重复声明最后生效与四边有符号 inset；trybuild 新增通过夹具 `style_position_fixed.rs`（合法展开）与失败夹具 `style_invalid_position_fixed_case`（`FIXED`）、`style_invalid_position_fixed_extra_token`（`fixed extra`）、`style_invalid_position_fixedx`（`fixedx`），并保留 `style_invalid_position_sticky` 覆盖 `sticky` 失败诊断。
- **固定定位始终以目标视口为包含块（2）**：`fixed_node_always_uses_viewport_for_every_ancestor_position` 遍历 `Static`/`Relative`/`Absolute`/`Fixed` 祖先验证固定节点始终以视口为包含块；`fixed_root_and_zero_viewport_percentages_stay_finite` 覆盖根节点固定、零视口百分比为零与像素 inset 保持；`single_axis_zero_viewport_preserves_non_zero_axis_for_fixed_percentages` 补充单轴零视口边界。
- **固定节点脱离父级正常流并保留源树关系（3）**：`fixed_children_leave_flex_flow_and_keep_source_identity`、`fixed_children_leave_column_flex_flow_without_affecting_grow_or_gap`、`fixed_only_auto_parent_keeps_padding_and_ignores_fixed_children` 覆盖行/列 flex 行分组、`grow`/`gap`、游标、父容器 padding 与尺寸、固有尺寸、`children`/`source_path`/ID/源先序与重复布局确定性。
- **固定节点复用确定性单轴 inset 求解（4）**：`fixed_axis_solver_reuses_absolute_constraints_and_viewport_percentages` 与 `fixed_percentage_min_max_constraints_reference_viewport_axes` 覆盖自动拉伸、双指定起始侧优先、单侧/无侧锚定、`Auto` 回退、正负 px/百分比、`margin`、`min/max` 按视口物理轴解析、`box-sizing` 与零视口；`fixed_root_and_zero_viewport_percentages_stay_finite` 覆盖零视口明确尺寸与百分比。
- **固定节点后代布局、相对偏移隔离与嵌套固定定位（4）**：`fixed_subtree_isolates_ancestor_relative_offset_and_nested_fixed_reanchors_viewport`、`fixed_content_box_is_absolute_containing_block_for_descendants` 及 `fixed_node_always_uses_viewport_for_every_ancestor_position` 中的元数据断言覆盖固定节点 `relative_offset == (0, 0)`、固定子树内部相对偏移累计、祖先偏移隔离、嵌套固定重锚定视口、后代绝对定位以固定节点内容盒为包含块。
- **固定子树隔离祖先隐藏裁剪但自身仍裁剪内部（4）**：`hidden_ancestors_skip_fixed_subtrees_while_fixed_overflow_clips_only_non_fixed_descendants` 覆盖隐藏祖先不裁剪固定节点/固定子树、固定节点自身 `overflow: hidden` 裁剪正常流与绝对后代但不裁剪后续固定后代、嵌套固定重复逃逸中间隐藏祖先。
- **最终几何统一驱动裁剪、可见性、显示与命中（3）**：`fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order` 覆盖固定节点移出与移回视口、部分越界仍使用视口裁剪、显示列表与命中共享最终几何/裁剪/可见性；`layout_overflow_clipping` `11` 项与 `hit_testing` `12` 项回归通过。
- **固定定位独立组合 z-index 层叠规则（2）**：`fixed_position_does_not_create_stacking_context_and_preserves_z_order` 验证固定定位不创建层叠上下文、不改变 `z_index`/`stacking_context`/`stacking_order`，负整数/正常流/正整数分组与同值源先序确定；`layout_stacking_contexts` `16` 项回归通过。
- **非有限 inset 与极端固定几何保持有限确定（3）**：`non_finite_fixed_insets_remain_specified_zero_values_during_axis_solving` 验证非有限 inset 归一化为数值零但保留已指定语义；`extreme_fixed_geometry_and_zero_viewport_are_finite_clamped_and_deterministic` 与 `assert_geometry_safe` 验证零视口、极端 inset/偏移/祖先累计有限钳制、宽高非负、`content_box` 不越出 `border_box` 与连续两次布局逐项一致。
- **缺省兼容、双后端一致与架构红线（3）**：`cargo test --workspace --all-features` 全量 `315 passed / 0 failed / 0 ignored`（`layout_absolute_positioning` `18`、`layout_relative_positioning` `16`、`layout_stacking_contexts` `16`、`layout_box_model` `16`、`layout_flex_wrap` `17`、`layout_spacing` `14`、`layout_tree` `12`、`hit_testing` `12`、`layout_overflow_clipping` `11`、`layout_pipeline` `21` 全部通过）；`cargo test -p rgui-vertical-slice --test vertical_slice fixed_ -- --nocapture` `3 passed / 0 failed` 且三次输出 `fixed scene max channel difference: 0`；`cargo test -p rgui-workspace-checks` `9 passed`、`cargo metadata --no-deps --format-version 1` 仍为 `11` packages / `11` workspace members、无新增 `unsafe` 与运行期解释器/JIT/GC。

## 2. `layout-absolute-positioning` 逐条映射（8 Requirements / 30 Scenarios）

- **Position::Absolute 公开并保持样式级联（2）**：`style_model.rs` 穷举匹配仍覆盖全部定位变体，固定定位不破坏 `Position::Absolute` 公开 API、五字段级联与非定位字段；`layout_absolute_positioning.rs` 全量 `18` 项通过。
- **style! 编译期接受 position: absolute（3）**：`style_invalid_position_absolute_case`、`style_invalid_position_absolute_extra_token` 与 `style_valid.rs` 回归覆盖绝对定位合法/非法展开；新增 `style_position_fixed.rs` 及固定失败夹具确保四值定位白名单与诊断语境一致，`style_macro.rs` `17` 项通过。
- **最近定位祖先或视口定义绝对定位包含块（4）**：`layout_absolute_positioning.rs` 的静态祖先跳过、相对/绝对祖先内容包括块、隐藏祖先与零尺寸包含块测试回归通过；`fixed_content_box_is_absolute_containing_block_for_descendants` 新增覆盖固定节点内容盒成为绝对后代最近定位祖先包含块。
- **绝对节点后代布局与相对偏移累计分离（5）**：绝对定位既有测试继续断言绝对节点 `relative_offset == (0, 0)`、后代使用解析后内容盒；`fixed_subtree_isolates_ancestor_relative_offset_and_nested_fixed_reanchors_viewport` 新增覆盖固定节点本地偏移恒零、固定子树偏移隔离与后代使用固定节点内容盒。
- **最终几何统一驱动裁剪、可见性、显示与命中（5）**：绝对定位既有显示/裁剪/命中回归通过；`hidden_ancestors_skip_fixed_subtrees_while_fixed_overflow_clips_only_non_fixed_descendants` 与 `fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order` 覆盖固定节点逃逸隐藏祖先裁剪、移出与移回视口、显示列表与命中共享最终几何。
- **绝对定位独立组合 z-index 层叠规则（4）**：绝对定位既有层叠测试通过；`fixed_position_does_not_create_stacking_context_and_preserves_z_order` 与垂直切片 `fixed_z_index_layers_render_consistently_on_cpu_and_gpu` 覆盖固定节点层叠元数据不变与正负/同值 `z-index` 重叠顺序。
- **非有限 inset 与极端绝对几何保持有限确定（5）**：绝对定位既有非有限/极端/重复布局测试通过；`non_finite_fixed_insets_remain_specified_zero_values_during_axis_solving`、`extreme_fixed_geometry_and_zero_viewport_are_finite_clamped_and_deterministic` 覆盖固定非有限已指定零、零视口与极端几何、复杂固定场景重复布局一致。
- **文档与蓝图记录绝对定位迭代边界（2）**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 21 节已同步本轮固定定位基础与真实验证结果，同时保留绝对定位真实边界；未修改已批准的绝对定位规格文本。

## 3. `layout-relative-positioning` 逐条映射（5 Requirements / 13 Scenarios）

- **Position 与 Inset 类型公开并逐字段级联（2）**：`style_model.rs` `13` 项通过，固定定位扩展保持 `Position`/`Inset` 公开 API、逐字段 `apply_over` 与既有相对定位级联；`fixed_position_is_public_reexported_and_cascades_independently` 验证 `None` 保留旧值与显式覆盖。
- **style! 编译期接受静态 position 与有符号 inset（2）**：`style_macro.rs` `17` 项通过，`style_macro_expands_fixed_and_last_position_wins` 同步验证四边有符号 inset 仍按既有规则展开，固定失败夹具与 `sticky` 失败断言保持诊断。
- **相对偏移按方向、同轴优先级与包含块解析（3）**：`layout_relative_positioning.rs` 全量 `16` 项通过，四方向正负、同轴优先级、`Auto` 回退、父内容盒/根视口百分比、零包含块与非有限归一化回归不变；固定节点在相关测试中保持 `relative_offset == (0, 0)`，未误走相对偏移路径。
- **LayoutNode 公开归一化定位元数据与最终视觉几何（5）**：`layout_relative_positioning.rs` 与 `layout_absolute_positioning.rs` 继续验证本地偏移、静态/无 inset 元数据与最终累计；`fixed_subtree_isolates_ancestor_relative_offset_and_nested_fixed_reanchors_viewport` 与 `fixed_node_always_uses_viewport_for_every_ancestor_position` 新增固定节点 `position == Position::Fixed`、`relative_offset == (0, 0)` 与最终 `border_box`/`content_box` 验证。
- **文档与蓝图记录相对定位迭代边界（1）**：四份公开文档与 `docs/verification.md` 第 21 节同步固定定位迭代边界，并保留相对定位/绝对定位/粘性定位、完整包含块、自动对齐、完整 shrink-to-fit、BFC、滚动、`transform`、RTL、grid、增量布局、输入路由/焦点与无障碍几何桥接等真实未实现边界。

## 4. `layout-overflow-clipping` 逐条映射（4 Requirements / 14 Scenarios）

- **overflow hidden 只裁剪后代而不裁剪自身（5）**：`layout_overflow_clipping.rs` `11` 项回归通过（隐藏容器自身仍绘制/命中、子孙裁剪但保留几何、完全越界不可见不可命中）；`hidden_ancestors_skip_fixed_subtrees_while_fixed_overflow_clips_only_non_fixed_descendants` 新增固定节点逃逸祖先裁剪、固定节点自身隐藏裁剪仅约束正常/绝对后代而不约束后续固定后代。
- **嵌套隐藏祖先的有效裁剪区逐层求交（5）**：既有嵌套交集与空裁剪回归通过；`hidden_ancestors_skip_fixed_subtrees_while_fixed_overflow_clips_only_non_fixed_descendants` 与 `fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order` 覆盖固定节点重置多层祖先裁剪基准、固定子树内部隐藏祖先继续逐层求交。
- **显示列表与命中测试共享有效裁剪几何（3）**：`layout_overflow_clipping.rs` `11` 项、`hit_testing.rs` `12` 项与 `fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order` 覆盖命令裁剪与节点有效裁剪一致、裁剪区外不可命中、固定节点逃逸祖先裁剪后显示与命中一致。
- **文档与验证证据记录溢出裁剪迭代边界（1）**：`docs/layout-geometry.md`、`docs/language-subset.md` 与 `docs/verification.md` 第 21 节明确固定节点重置裁剪基准与真实未实现边界（滚动、分轴溢出、`auto`/`scroll`/`clip`、`clip-path`、遮罩/圆角裁剪等）。

## 5. `layout-stacking-contexts` 逐条映射（4 Requirements / 12 Scenarios）

- **根节点与显式整数节点建立层叠上下文（4）**：`layout_stacking_contexts.rs` `16` 项回归通过；`fixed_position_does_not_create_stacking_context_and_preserves_z_order` 与垂直切片 `fixed_z_index_layers_render_consistently_on_cpu_and_gpu` 验证固定定位不自动建立层叠上下文、根始终为上下文与极值整数/不可见节点元数据不变。
- **z-index 不改变布局几何、裁剪、可见性、树关系与 flex order（4）**：既有 `16` 项回归通过；`fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order` 与垂直切片固定层叠场景验证高 `z-index` 固定节点逃逸普通隐藏祖先但受视口约束、最终 `stacking_order` 与源先序决胜不变。
- **缺省与显式 Auto 保持既有先序和渲染基线（3）**：`layout_stacking_contexts.rs` `16` 项与 `vertical_slice.rs` `9` 项全量通过；`fixed_position_does_not_create_stacking_context_and_preserves_z_order` 覆盖固定节点在 `Auto` 下保持源先序与重复计算确定。
- **文档与蓝图记录层叠上下文迭代边界（1）**：`docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 21 节明确固定定位与 `z-index` 独立组合及完整 CSS 绘制阶段层叠/`opacity`/`transform`/`isolation` 仍属未实现边界。

## 6. `layout-tree-foundation` 逐条映射（4 Requirements / 25 Scenarios）

- **当前像素盒模型产生可查询的边框盒与内容盒（8）**：`layout_box_model.rs` `16` 项、`layout_spacing.rs` `14` 项、`layout_tree.rs` `12` 项、`layout_flex_wrap.rs` `17` 项、`layout_relative_positioning.rs` `16` 项与 `layout_absolute_positioning.rs` `18` 项回归通过；`layout_fixed_positioning.rs` `15` 项新增固定节点始终按视口求解、脱离正常流、内容盒隔离祖先偏移并作为绝对后代包含块。
- **有效裁剪、可见性与层叠顺序由布局树统一表达（10）**：`layout_overflow_clipping.rs` `11`、`hit_testing.rs` `12`、`layout_stacking_contexts.rs` `16`、`layout_pipeline.rs` `21` 与 `vertical_slice.rs` `9` 共同覆盖视口外不可见、部分越界裁剪、隐藏祖先不裁剪自身、嵌套交集/空裁剪、相对/绝对/固定定位更新裁剪但不改变层叠、重叠节点顺序确定、固定节点逃逸祖先裁剪并保持视口约束；`fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order` 验证显示与命中共享最终几何。
- **非法或极端数值不会污染布局树与查询结果（5）**：`non_finite_fixed_insets_remain_specified_zero_values_during_axis_solving`、`extreme_fixed_geometry_and_zero_viewport_are_finite_clamped_and_deterministic`、`single_axis_zero_viewport_preserves_non_zero_axis_for_fixed_percentages`、`assert_geometry_safe` 及既有 `layout_tree`/`hit_testing` 非有限/负尺寸/极大尺寸/非法查询点测试覆盖全部场景，检查最终矩形有限、宽高非负、`content_box` 不越出 `border_box`。
- **布局真值与限制具备可执行文档和蓝图证据（2）**：`docs/layout-geometry.md` 第 9 节、`docs/framework-blueprint.md` 第 6.4 节、`docs/language-subset.md`、`docs/architecture.md` 与 `docs/verification.md` 第 21 节记录真实能力、验证命令与未实现边界，未将本轮表述为完整 CSS 定位或完整布局系统。

## 7. 计划、任务、文档、验证证据与范围一致性

- **任务清单**：`openspec/changes/layout-fixed-positioning-foundation/tasks.md` 全部 `30/30` 项已勾选、`0` 项未完成（正则 `^- \[ \]` 匹配为空）。
- **Superpowers 计划**：`docs/superpowers/plans/2026-12-30-layout-fixed-positioning-foundation.md` 全部 `48/48` 个步骤已勾选、`0` 项未完成，执行状态为“已完成（待交付审批与归档）”。
- **公开文档无过期声明**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 均已记录 `Position::Fixed`、`style!` `position: fixed`、视口包含块、脱离正常流、固定子树裁剪/偏移隔离与真实边界；复检未发现“`fixed` 未实现/不支持”类过期声明，合法保留的仅为 `sticky` 定位、完整 CSS 固定包含块条件（`transform`/`filter`/`contain`/滚动容器）等真实未实现边界。`docs/verification.md` 第 20 节“固定/粘性定位仍未实现”属于历史时点，已在第 21.4 节明确标注。
- **验证证据一致**：`docs/verification.md` 第 21 节所列 10 条命令与 `/tmp/rgui-fixed-verify/` 中真实日志一致——`cargo fmt --all -- --check` 退出码 `0`；`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码 `0`（仅既有 `block v0.1.6` future-incompatibility 提示）；`cargo test --workspace --all-features` 退出码 `0`（`60` 个 test-result 分组、`315 passed / 0 failed / 0 ignored`）；`cargo test -p rgui-workspace-checks` 退出码 `0`（`9 passed`）；`cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`；`cargo metadata --no-deps --format-version 1` 退出码 `0`（`11` packages / `11` workspace members）；`openspec validate layout-fixed-positioning-foundation --strict --no-interactive` 退出码 `0`（`Change 'layout-fixed-positioning-foundation' is valid`）；`git diff --check` 退出码 `0`；`cargo test -p rgui-lang --test layout_fixed_positioning` 退出码 `0`（`15 passed`）；`cargo test -p rgui-vertical-slice --test vertical_slice fixed_ -- --nocapture` 退出码 `0`（`3 passed / 6 filtered out`，三次输出 `fixed scene max channel difference: 0`，无 `GpuUnavailable`）。
- **GPU 证据未夸大**：GPU 像素一致性结论只取自上述 `3` 项带 `--nocapture` 的真实测试输出，未从 `cargo run -p rgui-vertical-slice -- --backend both` 泛化；该命令仅作为双后端入口可运行证据记录。
- **无范围外功能**：本轮实现仅覆盖已批准规格的固定定位与视口包含块基础子集（`Position::Fixed`、`style!` `position: fixed`、视口包含块、脱离 flex 正常流、复用单轴 inset 求解、相对偏移/隐藏裁剪隔离、嵌套固定、固定节点作为绝对祖先、层叠独立组合、数值安全与双后端回归），未新增 crate/第三方依赖、未实现 `sticky`、完整 CSS 固定包含块条件、滚动/滚动条、grid、增量布局或其他超范围能力。
- **未修改已批准材料**：`proposal.md`、`design.md` 与六份 `specs/**/spec.md` 保持已批准内容；当前变更仍为活动变更，未执行 `openspec-sync-specs`、`openspec-archive-change`、分支、提交或推送，符合 `delivery_approved` 前禁止归档/提交的边界。

## 8. 结论

规格、计划、任务清单、实现、测试、公开文档与验证证据逐项一致，任务 `30/30` 与计划 `48/48` 全部完成且无未勾选条目，规格计数 `36 Requirements / 126 Scenarios` 与实际文件一致，GPU 结果来自真实固定定位测试且未泛化，无过期“`fixed` 未实现”声明，无超出批准规格的功能与依赖变化。未发现未解决一致性发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
