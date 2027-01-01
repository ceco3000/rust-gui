# 受限静态二维 matrix 仿射矩阵基础一致性复核报告

- 日期：2027-01-01
- 活动变更：`layout-transform-matrix-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：提案、设计、delta specs、任务、Superpowers 计划、实现与测试、公开文档、验证记录、ECC 审查报告和交付状态
- 完整验证日志：`/tmp/rgui-transform-matrix-verify-20270101-final-gate-3/`

## 1. OpenSpec 产物与数量

- 活动变更 `openspec/changes/layout-transform-matrix-foundation/` 包含 `9` 份 delta specs，合计 `92 Requirements / 100 Scenarios`：`compile-time-language` `10 / 11`、`layout-transform-containment` `8 / 8`、`layout-transform-list-foundation` `12 / 12`、`layout-transform-matrix-foundation` `6 / 13`、`layout-transform-rotate-affine` `14 / 14`、`layout-transform-scale-origin` `8 / 8`、`layout-transform-skew-foundation` `12 / 12`、`layout-transform-translate` `10 / 10`、`layout-tree-foundation` `12 / 12`。
- 批准产物为 `proposal.md`、`design.md`、`tasks.md` 与九份 `specs/**/spec.md`。任务收尾只更新 `tasks.md` 的复选框；已批准的 `proposal.md`、`design.md` 与全部 delta specs 正文未改写，审批摘要保持一致。
- 规格正文与实现一致覆盖版本 `1.19`、`Transform::Matrix { a, b, c, d, tx, ty }`、`TransformFunction::Matrix { a, b, c, d, tx, ty }`、共享分量归一、严格六参数编译期 `matrix(a, b, c, d, tx, ty)`、`TransformList` 中矩阵项、`F1 ∘ ... ∘ Fn` 顺序、单次 `T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own` 传播、`LayoutNode.transform_list` 与旧字段默认投影、显式单位/零矩阵有效身份、精确凸多边形/裁剪/命中、奇异降级与 CPU/GPU 共享管线。

## 2. 任务、计划与审查状态

- `openspec/changes/layout-transform-matrix-foundation/tasks.md`：`21/21` 项已勾选，`0` 项未勾选。
- `docs/superpowers/plans/2027-01-01-layout-transform-matrix-foundation.md`：`29/29` 个步骤复选框已勾选，`0` 项未勾选；执行状态为“实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。”。计划说明性文字中的三处 ``- [ ]`` 示例不属于步骤复选框，保持原样；已批准计划的实质正文未改写。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-01-layout-transform-matrix-foundation-review.md` 存在，记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；其中完整记录 `layout_box_model` 1.18 回归的发现、根因、修复、复跑与验证文档缺失的补齐结果。

## 3. 实现、文档与验证一致性

- 公开 API 与实现一致：`rgui-lang/src/style.rs` 为 `Transform` 与 `TransformFunction` 新增 `Matrix` 六字段变体，保持既有变体/字段、重导出与 `Debug + Clone + Copy + PartialEq`；`normalize_transform_matrix_component` 执行有限值 `±(f32::MAX / 4.0)` 钳制、`a`/`d` 非有限回退 `1.0`、其余分量非有限回退 `0.0`、负零归 `+0.0`，`TransformList::new` 与布局直接构造共享同一归一，容量仍为 1–8 项。
- 编译期语法与实现一致：`rgui-macros/src/css.rs` 只接受严格小写 `matrix(a, b, c, d, tx, ty)` 六参数，允许可选符号/小数与参数外围 ASCII 空白，拒绝单位、百分比、`calc()`、指数、非有限值、错误逗号/括号、额外 token、大写、`matrix3d` 与列表第 9 项；单矩阵展开 `Transform::Matrix`，列表中展开 `TransformFunction::Matrix`，无运行期 CSS 解析器。
- 映射、顺序、原点与传播一致：布局将矩阵映射为 `Affine2D { a, b, c, d, tx, ty }`，以 `f64` 执行 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`；列表按 `acc.after(function)` 折叠，单矩阵与所有列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，仅单 `Translate` 保留直接路径，最终沿祖先链 `parent ∘ own` 传播。
- 元数据与隔离一致：`LayoutNode.transform_list` 保留单矩阵与列表中矩阵项顺序；单矩阵及全部 `List` 的旧标量字段回退 `(0,0)`/`(1,1)`/`0`/`0`/`0` 且不从矩阵分量反推；有效 transform、原子层叠上下文与包含块候选继续由原始 `Style.transform.is_some()` 判定，显式单位/零矩阵仍有效，布局求解不读取最终仿射。
- 几何、显示、命中与回归修复一致：非奇异矩阵产生有限精确多边形、保守 AABB 与 `local_to_final`；`overflow-clip-margin` 先本地扩展再整体变换；奇异/近奇异/溢出/组合不可逆保持有限、无 panic、`visible = false`、显示列表跳过且不可命中；显式 `map_local_geometry` 修复有限退化多边形被误判溢出，使 `layout_box_model` 1.18 回归恢复通过。CPU/GPU/runtime/垂直切片消费同一显示列表与最终几何，无 GPU 专用矩阵分支、无 uniform/storage 变化，`UNIFORM_SIZE = 112`。
- 安全与架构红线一致：工作区 `unsafe_code = "deny"`；未新增 `unsafe`、第三方 crate、依赖清单变化、反向 DAG 边、运行期 CSS/几何解析器、JIT/VM/动态解释器或 tracing GC。`cargo metadata` 为 `11 packages / 11 workspace members`。成熟库评估（`euclid`、`kurbo`、`glam`、`nalgebra`、`cssparser`）及自研理由已记录在 `docs/layout-geometry.md`。
- 文档统一到版本 `1.19`：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 32 节已记录矩阵 API、语法、归一/映射、原点/顺序、元数据、精确几何/命中、成熟库评估、夹具迁移与剩余非目标，并保留 `skewX`/`skewY`、百分比、`calc()`、三维变换与 `matrix3d`、独立 perspective、`clip-path`、变换栈、动画/过渡及完整 CSS transform 语义等边界；历史版本语境保留。
- 最终验证日志 `/tmp/rgui-transform-matrix-verify-20270101-final-gate-3/` 中，`openspec validate`、`cargo fmt --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、两组文档守卫、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata`、`git diff --check`、`scripts/check-target-size.sh`、`compile_fail`、`render_consistency` 与 `cargo audit --no-fetch --stale` 退出码均为 `0`：workspace `145` 组、`667 passed / 0 failed / 0 ignored`；`rgui-workspace-checks` `9` 组、`16 passed / 0 failed`；`compile_fail` 驱动 `1 passed / 0 failed`，`trybuild` `15 pass / 211 fail`（共 `226`）；`transform_matrix_docs` `3 passed`，`transform_list_docs`、`transform_rotate_docs`、`transform_skew_docs` 各 `1 passed`；`render_consistency` `2 passed / 0 failed`，打印 `render_consistency max channel difference: 0` 与 `transform matrix render consistency max channel difference: 0`；`transform_matrix_render` `2 passed / 0 failed`，打印 `transform matrix render max channel difference: 1`；`cargo run -p rgui-vertical-slice -- --backend both` 无 `GpuUnavailable`（不声称该入口打印通道差）；target 体积为 `1.88 GiB（2018156544 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。
- 依赖审计如实记录：`cargo audit --no-fetch --stale` 退出码 `0`，输出 `warning: 1 allowed warning found`，为既有传递依赖 `paste 1.0.15` 的 `RUSTSEC-2024-0436` 未维护警告；`cargo deny check` 退出码 `5`，`advisories FAILED, bans ok, licenses FAILED, sources ok`（仓库无项目 `deny.toml`，默认配置拒绝现有依赖许可证并包含该未维护通告）。`cargo deny check` 未被记录为通过，本轮未新增依赖。
- 专项测试与文档一致：`style_transform_matrix_api` `1`、`style_transform_matrix_macro` `2`、`layout_transform_matrix_affine` `4`、`layout_transform_matrix_containment` `5`、`layout_transform_matrix_geometry` `3`、`layout_transform_matrix_hit` `3`、`layout_transform_matrix_isolation` `2`、`layout_transform_matrix_metadata` `6`、`layout_transform_matrix_numeric` `4`、`layout_transform_matrix_singular` `3`；CPU `transform_matrix` `2`、GPU `transform_matrix` `3`、运行时 `transform_matrix` `5`、垂直切片 `transform_matrix_render` `2`，14 条专项命令合计 `45 passed / 0 failed / 0 ignored`。
- `cargo clippy` 仅保留既有第三方 `block v0.1.6` future-incompatibility 提示，不是本轮源码 lint 或测试失败。本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。
- 当前仍为活动变更：尚未获得 `delivery_approved`，尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送。

## 4. 复核结论

规格、任务、计划、实现、测试、公开文档、验证记录、ECC 审查与交付状态一致，未发现未解决发现；陈述性测试数量、版本号、目标体积、GPU/像素差、依赖审计状态和能力边界与最新真实证据一致。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
