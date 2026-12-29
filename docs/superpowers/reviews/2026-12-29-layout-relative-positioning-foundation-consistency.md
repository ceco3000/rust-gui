# 相对定位与 inset 偏移基础一致性审计

- 日期：2026-12-29
- 变更：`layout-relative-positioning-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 当前分支与 HEAD：`main` / `b010573`
- 当前变更位置：`openspec/changes/archive/2026-12-29-layout-relative-positioning-foundation/`（已归档）
- 当前阶段：已完成实现、测试、文档、ECC 审查与 OpenSpec 归档，主规格已同步；归档后一致性复核与证据记录已更新，待按门禁流程重新确认 `delivery_approved` 后完成 `archived` 门禁；尚未提交、尚未推送，最终门禁状态以 `.codex/delivery-state.json` 为准。

## 审计范围

- OpenSpec 提案、设计、规格与任务清单
- Superpowers 实施计划及执行状态
- ECC Rust 与安全审查报告
- `docs/verification.md` 第 19 节与本轮相关文档
- 本轮 Rust 源码、样式宏、布局测试与双后端回归
- 当前 Git 工作区与交付审批边界

## 自动一致性与人工核对结果

- OpenSpec 状态：变更已归档至 `openspec/changes/archive/2026-12-29-layout-relative-positioning-foundation/`，主规格已同步至 `openspec/specs/layout-relative-positioning/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`；归档前 `openspec validate layout-relative-positioning-foundation --strict --no-interactive` 退出码 `0`，归档后 `openspec validate --archived --strict --no-interactive` 退出码 `0`（`10 passed, 0 failed (10 items)`），`openspec validate layout-relative-positioning --type spec --strict --no-interactive` 与 `openspec validate layout-tree-foundation --type spec --strict --no-interactive` 均退出码 `0` 并报告规格有效；归档同步提示的 delta Purpose ignored 不影响需求同步与校验。
- 规格完整性：已批准的 `proposal.md`、`design.md`、`specs/layout-relative-positioning/spec.md` 与 `specs/layout-tree-foundation/spec.md` 保持批准内容未修改，主规格已按 OpenSpec 归档流程同步；实现与测试覆盖均围绕已批准范围推进，本报告仅核对实现与批准规格的对应关系。
- 任务与计划：`openspec/changes/archive/2026-12-29-layout-relative-positioning-foundation/tasks.md` 全部 `31/31` 项已勾选、`0` 项未完成；`docs/superpowers/plans/2026-12-29-layout-relative-positioning-foundation.md` 执行状态为“已完成实现、验证与归档。”，计划正文的规格路径保持批准时文本以维持 `plan_approved` 摘要有效，归档位置以本报告与验证记录为准，与已批准计划的实质范围一致。
- ECC 审查报告：`docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-review.md` 存在，记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；本轮 `ui = false`、`design_change = false`，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁。
- 验证记录：`docs/verification.md` 第 19 节列出本轮真实执行命令、退出码与结果，包括 `58` 个 test-result 分组、`270 passed / 0 failed / 0 ignored`、`rgui-workspace-checks` 的 `5` 个分组与 `9 passed / 0 failed / 0 ignored`；`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、垂直切片与布局视口示例、`cargo metadata --no-deps --format-version 1`、OpenSpec 严格校验与 `git diff --check` 均退出码 `0`。
- 渲染证据：既有七组 CPU/GPU 产物与上一迭代基线一致，包括 `vertical-slice`、`layout-desktop/mobile`、`layout-wrap-desktop/mobile` 与 `box-model-desktop/mobile`；每对 CPU/GPU 的尺寸、字节数与 SHA-256 相同。新增相对定位场景由 `relative_positioning_renders_consistently_on_cpu_and_gpu` 在内存帧上断言 CPU/GPU 最大通道差 `<= 3`，不额外落盘静态 PNG。
- 依赖与运行期边界：`cargo metadata --no-deps --format-version 1` 显示 workspace 共 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖仍为 `rgui-graphics-core` 与 `rgui-lang`，内部依赖图无环；本轮无 `unsafe`、无运行期 HTML/CSS/JS 解析器、无动态引擎、无 JIT、无 tracing GC 或外部 VM，未新增第三方依赖，`Cargo.toml` / `Cargo.lock` 无变化。
- 行为兼容：缺省样式的既有垂直切片、桌面、移动与多行换行 CPU/GPU PNG 尺寸、字节数与 SHA-256 均与上一迭代基线一致；`compute_layout`、`LayoutTree`、`display_list`、`hit_test` 的公开签名未改变；`display_list` 与 `hit_test` 仍共享同一 `LayoutTree` 最终几何与最终 `stacking_order`。

## Requirement 与实现/测试证据映射

- `Position`/`Inset` 类型与 `Style` 五字段公开并逐字段级联：`rgui-lang/src/style.rs` 公开 `Position::{Static, Relative}`、`Inset::{Auto, Px(f32), Percent(f32)}` 与 `Style.position`/`top`/`right`/`bottom`/`left`，`rgui-lang/src/lib.rs` 重导出；`style_model.rs` 的 `position_and_inset_are_public_reexported_and_default_to_none`、`apply_over_cascades_position_and_all_four_insets_independently` 与 `apply_over_explicit_auto_overrides_inset_while_none_keeps_each_edge` 提供证据。
- `style!` 编译期语法与诊断：`rgui-macros/src/css.rs` 的 `PositionSpec`、`InsetSpec`、`parse_position`、`parse_inset` 与 `expand_inset` 实现静态白名单解析与公开枚举字面量展开；`style_macro.rs` 的 `style_macro_parses_position_and_signed_insets_into_typed_literals` 断言 `static`/`relative`、`auto`、正负 px/百分比/裸数字、前导零与 `.5` 形式、`+0`/`-0`、按值归一化及重复声明；`rgui-lang/tests/ui/pass/style_valid.rs` 与 `6` 组 `style_invalid_position_*`、`16` 组 `style_invalid_inset_*` 提供通过与编译失败证据。
- 方向、同轴优先级与 `Auto` 回退：`rgui-lang/src/layout.rs` 的 `NormalizedStyle::relative_offset` 按 `left` 优先 `right`、`top` 优先 `bottom` 解析并应用正负号；`layout_relative_positioning.rs` 的 `relative_insets_resolve_directions_and_signs_for_each_edge`、`same_axis_priority_and_auto_fallback_are_deterministic` 与 `missing_or_static_position_ignores_insets` 提供证据。
- 百分比包含块与非有限数值归一化：`layout.rs` 的 `normalize_signed`、`normalize_inset`、`resolve_inset_distance` 与 `relative_offset` 实现安全解析，`layout_relative_positioning.rs` 的 `percentage_insets_reference_parent_normal_flow_content_box`、`root_percentage_and_zero_containing_block_resolve_predictably`、`non_finite_insets_normalize_to_zero_without_becoming_auto`、`percentage_offsets_resolve_before_visual_translation` 与 `extreme_offsets_remain_finite_and_deterministic` 提供证据。
- 正常流几何不变：视觉阶段不写回正常流关系，`layout_relative_positioning.rs` 的 `relative_offsets_do_not_change_normal_flow_relationships_or_flex_order` 与 `flex_wrap_row_and_column_do_not_reflow_when_offsets_are_added` 断言节点 ID、关系、来源路径、尺寸、兄弟位置、父矩形、flex 对齐/换行与 `order` 不变。
- 元数据与祖先累计：`LayoutNode.position`/`relative_offset` 与 `apply_visual_geometry` 实现本地元数据与最终视觉几何分离，`layout_relative_positioning.rs` 的 `ancestor_offsets_accumulate_in_final_geometry_but_not_local_metadata`、`static_intermediate_inherits_ancestor_offset_and_root_offset_moves_whole_tree` 与 `assert_geometry_safe` 提供证据。
- 最终视觉几何上的裁剪与可见性：`apply_visual_geometry` 使用固定目标视口、隐藏祖先最终 `border_box` 交集重算 `clip_rect` 与 `visible`；`layout_relative_positioning.rs` 的 `viewport_clipping_and_visibility_follow_final_visual_geometry`、`hidden_ancestor_clips_descendants_with_its_final_border_box`、`nested_hidden_ancestors_intersect_and_become_empty_when_disjoint` 与 `layout_overflow_clipping.rs` 新增 `4` 项提供证据。
- 显示列表、命中与层叠独立组合：`LayoutTree::display_list` 按最终 `stacking_order` 升序消费最终字段，`hit_test` 按降序消费同一最终字段；`layout_relative_positioning.rs` 的 `display_list_and_hit_test_share_final_geometry_and_z_index_order`、`hit_testing.rs` 新增 `2` 项与 `layout_stacking_contexts.rs` 的 `relative_positioning_preserves_stacking_metadata_and_order` 提供证据。
- 跨后端一致与缺省回归：`apps/rgui-vertical-slice/tests/vertical_slice.rs` 新增 `relative_positioning_renders_consistently_on_cpu_and_gpu`，`vertical_slice` 共 `5` 项通过；`cargo run -p rgui-vertical-slice -- --backend both` 与 `--example layout_viewports` 均退出码 `0`，既有渲染产物尺寸、字节数与 SHA-256 不变。
- 文档与能力边界：`docs/language-subset.md` 与 `docs/layout-geometry.md` 记录 `Position`/`Inset`、`style!` 语法、方向/优先级、包含块规则、正常流不变、最终视觉几何与裁剪/命中规则；`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4/10 节与 `docs/verification.md` 第 19 节同步真实命令、测试数量和渲染证据；文档明确 `absolute`/`fixed`/`sticky` 定位、完整包含块、inset 自动对中/拉伸、`transform`/`translate`、滚动、分轴溢出、完整 CSS 绘制阶段层叠、`opacity`/`transform`/`filter`/`isolation` 上下文、grid、文本与增量布局等尚未实现。
- 历史文本核对：`docs/verification.md` 第 1–18 节关于此前重建基线与各迭代的归档、审批、测试数量和历史能力边界属于历史章节（其中第 18 节明确记录了上一轮已完成归档），不是本轮变更的交付声明；本轮结论以第 19 节与本报告为准。
- 交付边界：OpenSpec 归档、主规格同步及归档后文档路径更新已完成；当前工作区变更尚未提交、尚未推送。归档后已重新记录 `consistency_audit` 与归档证据；归档改动使上一轮 `delivery_approved` 摘要失效，需按门禁流程重新请求用户显式确认 `delivery_approved`。最终门禁状态以 `.codex/delivery-state.json` 为准。

## 发现与结论

- `open_findings = 0`
- `findings_resolved = true`

归档后一致性复核通过：任务清单与计划全部完成，ECC 审查与验证证据齐全，文档和实现范围一致，未发现阻塞最终交付确认的问题。

本报告记录归档后的真实状态；新一轮交付确认、归档证据与最终门禁以交付状态文件中的显式记录为准。
