# 静态 z-index 与层叠上下文基础一致性审计

- 日期：2026-12-29
- 变更：`layout-stacking-contexts-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 当前分支与 HEAD：`main` / `2485696`
- 当前变更位置：`openspec/changes/archive/2026-12-29-layout-stacking-contexts-foundation/`（已归档）
- 当前阶段：已完成实现、测试、文档、ECC 审查与 OpenSpec 归档，主规格已同步；归档后一致性复核与证据记录推进 `archived` 门禁并等待最终交付确认。当前尚未提交、尚未推送，最终门禁状态以 `.codex/delivery-state.json` 为准。

## 审计范围

- OpenSpec 提案、设计、规格与任务清单
- Superpowers 实施计划及执行状态
- ECC Rust 与安全审查报告
- `docs/verification.md` 第 18 节与本轮相关文档
- 本轮 Rust 源码、样式宏、布局测试与双后端回归
- 当前 Git 工作区与交付审批边界

## 自动一致性与人工核对结果

- OpenSpec 状态：变更已归档至 `openspec/changes/archive/2026-12-29-layout-stacking-contexts-foundation/`，主规格已同步至 `openspec/specs/layout-stacking-contexts/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`（新增 `10` 条需求、修改 `1` 条需求）；`openspec validate --archived --strict --no-interactive` 退出码 `0`，输出 `Totals: 9 passed, 0 failed (9 items)`；`openspec validate layout-stacking-contexts --type spec --strict --no-interactive` 与 `openspec validate layout-tree-foundation --type spec --strict --no-interactive` 均退出码 `0` 并报告规格有效。归档时既有 `layout-tree-foundation` 主规格保留原 `Purpose`，OpenSpec 提示 delta Purpose ignored，不影响需求同步与校验。全量 `openspec validate --specs --strict --no-interactive` 退出码 `1`，仅因既有 `layout-flex-wrap` 规格的 `requirements[8]`、`requirements[11]` 长需求警告；该历史规格本轮未修改，不影响本次归档变更通过校验。
- 规格完整性：`proposal.md`、`design.md`、`specs/layout-stacking-contexts/spec.md` 与 `specs/layout-tree-foundation/spec.md` 保持已批准内容，未在实现或验证阶段改写需求；主规格已按 OpenSpec 归档流程同步；本报告仅核对实现与批准规格的对应关系。
- 任务与计划：`openspec/changes/archive/2026-12-29-layout-stacking-contexts-foundation/tasks.md` 全部 `26/26` 项已勾选、`0` 项未完成；`docs/superpowers/plans/2026-12-29-layout-stacking-contexts-foundation.md` 无未勾选步骤，执行状态为“已完成实现、验证与归档。”，与已批准计划的实质范围一致。
- ECC 审查报告：`docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-review.md` 存在，记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；本轮 `ui = false`、`design_change = false`，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁。
- 验证记录：`docs/verification.md` 第 18 节列出本轮真实执行命令、退出码与结果，包括 `57` 个 test-result 分组、`242 passed / 0 failed / 0 ignored`、`rgui-workspace-checks` 的 `5` 个分组与 `9 passed / 0 failed / 0 ignored`；`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`（修复两处源码 lint 后退出码 `0`）、垂直切片与布局视口示例、`cargo metadata --no-deps --format-version 1`、OpenSpec 严格校验与 `git diff --check` 均退出码 `0`。
- 渲染证据：既有七组 CPU/GPU 产物与上一迭代基线一致，包括 `vertical-slice`、`layout-desktop/mobile`、`layout-wrap-desktop/mobile` 与 `box-model-desktop/mobile`；每对 CPU/GPU 的尺寸、字节数与 SHA-256 相同。新增重叠 `z-index` 与嵌套上下文场景由 `overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu` 在内存帧上断言 CPU/GPU 最大通道差 `<= 3`，不额外落盘静态 PNG。
- 依赖与运行期边界：`cargo metadata --no-deps --format-version 1` 显示 workspace 共 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖恰好为 `rgui-graphics-core` 与 `rgui-lang`，内部依赖图无环；本轮无 `unsafe`、无运行期 HTML/CSS/JS 解析器、无动态引擎、无 JIT、无 tracing GC 或外部 VM，未新增第三方依赖，`Cargo.toml` / `Cargo.lock` 无变化。
- 行为兼容：缺省样式的既有垂直切片、桌面、移动与多行换行 CPU/GPU PNG 尺寸、字节数与 SHA-256 均与上一迭代基线一致；`compute_layout`、`LayoutTree`、`display_list`、`hit_test` 的公开签名未改变；`display_list` 与 `hit_test` 仍共享同一 `LayoutTree` 几何与最终 `stacking_order`。

## Requirement 与实现/测试证据映射

- `ZIndex` 类型与 `Style` 字段公开并逐字段级联：`rgui-lang/src/style.rs` 公开 `ZIndex::{Auto, Integer(i32)}` 与 `Style.z_index`，`rgui-lang/src/lib.rs` 重导出，`Style::apply_over` 使用 `other.z_index.or(self.z_index)`；`style_model.rs` 的 `z_index_is_public_reexported_and_defaults_to_none` 与 `apply_over_cascades_z_index_with_explicit_auto_and_none` 提供证据。
- `style!` 编译期语法与诊断：`rgui-macros/src/css.rs` 的 `ZIndexSpec`、`StyleSpec.z_index`、`parse_z_index` 与 `expand_style` 实现静态白名单解析与公开枚举字面量展开；`style_macro.rs` 的 `style_macro_parses_z_index_keywords_and_integers` 断言 `auto`、正负整数、`+0`/`-0`、前导零、重复声明与 `i32` 极值；`rgui-lang/tests/ui/pass/style_valid.rs` 与 `16` 组 `rgui-lang/tests/ui/fail/style_invalid_z_index_*` 提供通过与编译失败证据。
- 根与显式整数层叠上下文资格：`rgui-lang/src/layout.rs` 的 `NormalizedStyle::z_index`、`LayoutNode.z_index`、`LayoutNode.stacking_context`、`LayoutBuilder::append_node` 实现归一化与资格判定；`layout_stacking_contexts.rs` 的 `root_is_always_stacking_context_and_its_z_index_does_not_reorder_children`、`non_root_auto_does_not_create_context_while_integers_do` 与 `extreme_z_index_and_clipped_invisible_nodes_keep_deterministic_metadata` 提供证据。
- 三组稳定排序与根值不逃逸：`layout.rs` 的 `apply_stacking_order` 按 `preorder_rank` 与负/正常/正三组生成连续唯一顺序；`layout_stacking_contexts.rs` 的 `groups_negative_normal_positive_inside_root_context`、`same_z_index_and_normal_flow_use_source_preorder`、`root_extreme_z_index_only_changes_root_metadata` 与 `all_auto_matches_original_preorder_and_repeat_computation_is_deterministic` 提供证据。
- 子上下文原子化与非上下文不阻断：`layout.rs` 的 `EmitContext` 任务与显式上下文成员收集实现原子展开与最近祖先归属；`layout_stacking_contexts.rs` 的 `explicit_context_self_precedes_negative_descendants_and_stays_atomic`、`integer_zero_context_is_atomic_in_normal_flow`、`auto_ancestor_does_not_block_descendants_in_nearest_context`、`negative_descendant_cannot_escape_nearest_explicit_context` 与 `stacking_order_is_unique_and_contiguous_across_nested_contexts` 提供证据。
- 布局、裁剪与 flex 不变性：`layout_stacking_contexts.rs` 的 `flex_order_changes_coordinates_without_changing_same_z_index_tie_order`、`z_index_changes_preserve_geometry_structure_clipping_and_flex_order` 与 `high_z_index_clipping_keeps_uncovered_low_layers_drawable_and_hittable` 断言仅变更 `z-index` 不改变几何、裁剪、可见性、树关系、来源路径、节点 ID、flex 几何与 `order`。
- 显示列表与命中共享最终顺序：`layout.rs` 的 `display_list` 按 `stacking_order` 升序、`hit_test` 按 `stacking_order` 降序消费同一布局树；`hit_testing.rs` 的 `z_index_orders_display_list_ascending_and_hit_testing_descending`、`same_z_index_and_normal_flow_auto_zero_use_source_preorder`、`transparent_high_z_index_node_wins_hit_without_draw_commands` 与 `high_z_index_nodes_respect_overflow_and_viewport_clipping` 提供证据；既有 `hit_testing` 其余用例与 `display_list` 背景先于边框断言保持通过。
- 跨后端一致与缺省回归：`apps/rgui-vertical-slice/tests/vertical_slice.rs` 新增 `overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu`，`vertical_slice` 共 `4` 项通过；`cargo run -p rgui-vertical-slice -- --backend both` 与 `--example layout_viewports` 均退出码 `0`，既有渲染产物尺寸、字节数与 SHA-256 不变。
- 文档与能力边界：`docs/language-subset.md` 与 `docs/layout-geometry.md` 记录 `ZIndex`、`Style.z_index`、`style!` 语法、上下文规则、三组排序、原子性、简化边界与限制；`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md` 第 18 节同步真实命令、测试数量和渲染证据；文档明确绝对/固定/粘性定位、滚动、分轴溢出、完整 CSS 绘制阶段层叠、`opacity`/`transform`/`filter`/`isolation` 上下文、grid、文本与增量布局等尚未实现。
- 历史文本核对：`docs/verification.md` 第 1–17 节关于此前重建基线与各迭代的归档、审批、测试数量和历史能力边界属于历史章节（其中第 17 节明确记录了上一轮已完成归档），不是本轮变更的交付声明；本轮结论以第 18 节与本报告为准。
- 交付边界：OpenSpec 归档、主规格同步及归档后文档路径更新已完成；当前工作区变更尚未提交、尚未推送。归档后已重新记录 `consistency_audit` 与归档证据并推进 `archived` 门禁；归档改动使上一轮 `delivery_approved` 摘要失效，需按门禁流程重新请求用户显式确认 `delivery_approved`。

## 发现与结论

- `open_findings = 0`
- `findings_resolved = true`

归档后一致性复核通过：任务清单与计划全部完成，ECC 审查与验证证据齐全，文档和实现范围一致，未发现阻塞最终交付确认的问题。

本报告记录归档后的真实状态；新一轮交付确认、归档证据与最终门禁以交付状态文件中的显式记录为准。
