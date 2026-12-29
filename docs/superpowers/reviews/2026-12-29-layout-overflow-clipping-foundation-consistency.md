# 溢出裁剪与嵌套裁剪区基础一致性审计

- 日期：2026-12-29
- 变更：`layout-overflow-clipping-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 当前分支与 HEAD：`main` / `495c2be`
- 当前变更位置：`openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/`（已归档）
- 当前阶段：已完成实现、测试、文档、ECC 审查与 OpenSpec 归档，主规格已同步；归档后一致性复核与证据记录推进 `consistency_verified` → `archived`，并等待最终交付门禁确认。当前尚未提交、尚未推送，最终门禁状态以 `.codex/delivery-state.json` 为准。

## 审计范围

- OpenSpec 提案、设计、规格与任务清单
- Superpowers 实施计划及执行状态
- ECC Rust 与安全审查报告
- `docs/verification.md` 第 17 节与本轮相关文档
- 本轮 Rust 源码、样式宏、布局测试与双后端回归
- 当前 Git 工作区与交付审批边界

## 自动一致性与人工核对结果

- OpenSpec 状态：变更已归档至 `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/`，主规格已同步至 `openspec/specs/layout-overflow-clipping/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`；`openspec validate --archived --strict --no-interactive` 退出码 `0`，输出 `8 passed, 0 failed (8 items)`；`openspec validate layout-overflow-clipping --type spec --strict --no-interactive` 与 `openspec validate layout-tree-foundation --type spec --strict --no-interactive` 均退出码 `0` 并报告规格有效。全量 `openspec validate --specs --strict --no-interactive` 退出码 `1`，仅因既有 `layout-flex-wrap` 规格的 `requirements[8]`、`requirements[11]` 长需求警告；该历史规格本轮未修改，不影响本次归档变更通过校验。
- 规格完整性：`proposal.md`、`design.md`、`specs/layout-overflow-clipping/spec.md` 与 `specs/layout-tree-foundation/spec.md` 保持已批准内容，未在实现或验证阶段改写需求；本报告仅核对实现与批准规格的对应关系。
- 任务与计划：`openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/tasks.md` 全部 `24/24` 项已勾选、`0` 项未完成；`docs/superpowers/plans/2026-12-29-layout-overflow-clipping-foundation.md` 无未勾选步骤，执行状态为“已完成实现、验证与归档。”，与已批准计划的实质范围一致。
- ECC 审查报告：`docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-review.md` 存在，记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；本轮 `ui = false`、`design_change = false`，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁。
- 验证记录：`docs/verification.md` 第 17 节列出本轮真实执行命令、退出码与结果，包括 `56` 个 test-result 分组、`218 passed / 0 failed / 0 ignored`、`rgui-workspace-checks` 的 `5` 个分组与 `9 passed / 0 failed`；`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、垂直切片与布局视口示例、OpenSpec 严格校验、`git diff --check` 与 `cargo metadata --no-deps --format-version 1` 均退出码 `0`。
- 渲染证据：既有七组 CPU/GPU 产物与上一迭代基线一致，包括 `vertical-slice`、`layout-desktop/mobile`、`layout-wrap-desktop/mobile` 与 `box-model-desktop/mobile`；每对 CPU/GPU 的尺寸、字节数与 SHA-256 相同。新增裁剪场景由 `clipped_layout_renders_consistently_on_cpu_and_gpu` 在内存帧上断言裁剪区内绿色、裁剪区外黑色、容器自身红色以及 CPU/GPU 最大通道差 `<= 3`，不额外落盘静态 PNG。
- 依赖与运行期边界：`cargo metadata --no-deps --format-version 1` 显示 workspace 共 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖恰好为 `rgui-graphics-core` 与 `rgui-lang`，内部依赖图无环；本轮无 `unsafe`、无运行期 HTML/CSS/JS 解析器、无动态引擎、无 JIT、无 tracing GC 或外部 VM，未新增第三方依赖，`Cargo.toml` / `Cargo.lock` 无变化。
- 行为兼容：缺省样式的既有垂直切片、桌面、移动与多行换行 CPU/GPU PNG 尺寸、字节数与 SHA-256 均与上一迭代基线一致；`compute_layout`、`LayoutTree`、`display_list`、`hit_test` 的公开签名未改变；`display_list` 与 `hit_test` 仍共享同一 `LayoutTree` 几何。

## Requirement 与实现/测试证据映射

- `Overflow` 类型与 `Style` 字段公开并逐字段级联：`rgui-lang/src/style.rs` 公开 `Overflow::{Visible, Hidden}` 与 `Style.overflow`，`rgui-lang/src/lib.rs` 重导出，`Style::apply_over` 使用 `other.overflow.or(self.overflow)`；`style_model.rs` 的 `overflow_is_public_reexported_and_defaults_to_none` 与 `apply_over_overwrites_overflow_when_present_and_preserves_it_when_none` 提供证据。
- `style!` 编译期语法与诊断：`rgui-macros/src/css.rs` 的 `parse_overflow` 仅匹配精确小写 `visible`/`hidden` 并展开为公开枚举字面量；`style_macro.rs` 覆盖合法值与最后声明覆盖；`ui/pass/style_valid.rs` 通过；`compile_fail` 的 `3` 组合法样例与 `44` 组失败样例通过，其中本轮新增 `8` 组 `style_invalid_overflow_{auto,clip,empty,extra_token,scroll,uppercase,x,y}` 验证非法输入在编译期失败。
- `overflow: hidden` 只裁剪后代而不裁剪自身：`layout.rs` 先为当前节点消费继承裁剪，再在自身为 `Hidden` 时为后代生成 `intersect_or_empty(clip_rect, border_box)`；`layout_overflow_clipping.rs` 的 `hidden_container_clips_only_descendants_and_keeps_full_layout_geometry` 断言隐藏容器自身仍可见、可绘制、可命中，后代保留完整几何并共享裁剪区；`fully_clipped_descendant_keeps_tree_relations_but_is_not_drawn_or_hit` 断言完全越界后代保留树关系但无绘制、不可命中。
- 嵌套隐藏祖先逐层求交与空裁剪归一化：`normalize_clip_rect` 与 `intersect_or_empty` 处理无正面积交集，统一归一化为 `(0,0,0,0)`；`nested_hidden_ancestors_intersect_with_viewport_and_each_other`、`hidden_container_beyond_viewport_clips_descendants_to_viewport_intersection` 与 `separated_touching_zero_area_and_empty_viewport_have_deterministic_empty_clips` 覆盖多层交集、视口组合、分离、边界接触、零面积与空视口，并断言所有裁剪有限、无负宽高、无 `NaN`/无穷、无 panic。
- 边框盒近似与布局不变性：`overflow_only_changes_clipping_and_uses_border_box_approximation` 断言 `padding` 与 `border_width` 不改变裁剪盒，仅切换 `overflow` 时所有节点几何、父子关系、样式快照与层叠顺序保持不变；`implicit_none_and_explicit_visible_overflow_are_equivalent` 断言 `None` 与显式 `Visible` 的布局、显示列表与命中一致。
- 显示列表与命中共享几何：`layout.rs` 的 `display_list` 仅为可见节点生成命令且使用 `Clip::new(node.clip_rect)`；`hit_test` 只检查可见节点的 `clip_rect` 与 `border_box`；`layout_overflow_clipping.rs` 断言命令 `Clip` 等于节点 `clip_rect`、裁剪区内外命中结果与可见性一致；既有 `layout_tree` 12 项、`hit_testing` 5 项与 `layout_pipeline` 21 项通过。
- 跨后端一致与缺省回归：`apps/rgui-vertical-slice/tests/vertical_slice.rs` 新增 `clipped_layout_renders_consistently_on_cpu_and_gpu`，`vertical_slice` 共 3 项通过；`cargo run -p rgui-vertical-slice -- --backend both` 与 `--example layout_viewports` 均退出码 `0`，既有渲染产物尺寸、字节数与 SHA-256 不变。
- 文档与能力边界：`docs/language-subset.md` 与 `docs/layout-geometry.md` 记录 `Overflow`、`style!` 语法、后代裁剪、`border_box` 近似、空裁剪与限制；`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md` 第 17 节同步真实命令、测试数量和渲染证据；文档明确滚动偏移、滚动条、分轴溢出、`clip-path`、z 序、定位、grid、增量布局等尚未实现。
- 历史文本核对：`docs/verification.md` 第 1–16 节关于此前重建基线与各迭代的归档、审批、测试数量和历史能力边界属于历史章节，不是本轮变更的交付声明；本轮结论以第 17 节与本报告为准。
- 交付边界：OpenSpec 归档、主规格同步及归档后文档路径更新已完成；当前工作区变更尚未提交、尚未推送。归档后需重新记录 `consistency_audit` 与归档证据并推进 `archived` 门禁；若归档改动使既有交付审批摘要失效，需按门禁流程重新请求用户显式确认 `delivery_approved`。

## 发现与结论

- `open_findings = 0`
- `findings_resolved = true`

归档后一致性复核通过：任务清单与计划全部完成，ECC 审查与验证证据齐全，文档和实现范围一致，未发现阻塞最终交付确认的问题。

本报告记录归档后的真实状态；归档证据重记与最终门禁以交付状态文件中的显式记录为准。
