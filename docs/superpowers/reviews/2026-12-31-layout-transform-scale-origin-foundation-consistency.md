# 静态 scale 与 transform-origin 基础一致性复核报告

- 日期：2026-12-31
- 复核对象：`layout-transform-scale-origin-foundation` 的已批准规格、实现、测试、`1.15` 文档与真实验证日志
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 日志目录：`/tmp/rgui-transform-scale-origin-verify-20261231-212558/`

## 1. 规格、任务与计划一致性

- 活动变更 `openspec/changes/layout-transform-scale-origin-foundation/` 包含 `15` 份 delta specs，共 `247 Requirements / 281 Scenarios`；`openspec validate layout-transform-scale-origin-foundation --strict --no-interactive` 退出码 `0`，输出 `Change 'layout-transform-scale-origin-foundation' is valid`。
- `proposal.md`、`design.md`、全部 delta specs 保持已批准的冻结内容；`tasks.md` 为 `21/21` 已勾选、`0` 未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-31-layout-transform-scale-origin-foundation.md` 为 `33/33` 已勾选、`0` 未完成。
- 实现与规格的核心契约一致：`Transform::{Translate, Scale}`、`Style.transform_origin`、`rgui_lang::Point` 根重导出、`LayoutNode.translate`/`scale`/`transform_origin`；`transform` 与 `transform_origin` 独立级联；有效 `transform` 严格基于原始 `Style.transform.is_some()`；缩放不回写正常流、尺寸、flex、滚动、粘性、包含块或布局树关系。
- 最终视觉语义与规格一致：未缩放基准含正常流、祖先滚动、相对与粘性位移；自身变换先于最近祖先到根祖先的受限轴对齐链；多祖先缩放逐轴相乘；负缩放端点归一化；零缩放不可见不可命中；`overflow-clip-margin` 先本地扩展后缩放；`clip_rect`、`visible`、`display_list`、`hit_test` 与运行时统一消费最终几何；固定隔离、层叠上下文与包含块保持未缩放规则。
- 数值限制与安全规则一致：`MAX_TRANSFORM_SCALE = 1_000_000.0`、`MAX_CHAIN_SCALE = 1_000_000_000_000.0`、`MAX_CHAIN_OFFSET = MAX_LAYOUT_EXTENT as f64 * 16.0`；非有限、极值、负零、零视口和 16 层混合链均有实现与测试依据。

## 2. 实现、测试与证据一致性

- 宏与样式事实由 `style_scale_origin`（`2 passed`）、`style_transform_scale_macro`（`1 passed`）与 `compile_fail`（trybuild 驱动 `1 passed`）覆盖，且对应合法/非法夹具存在。
- 布局、裁剪、包含块、数值与查询事实分别由 `layout_transform_scale`（`6 passed`）、`layout_transform_scale_clipping`（`6 passed`）、`layout_transform_scale_containment`（`4 passed`）、`layout_transform_scale_numeric`（`4 passed`）、`layout_transform_scale_queries`（`4 passed`）覆盖。
- 运行时与双后端事实由 `rgui-runtime --test transform_scale`（`2 passed`）与 `rgui-vertical-slice --test transform_scale`（`1 passed`）覆盖；CPU/GPU 共同消费同一 `DisplayList`，测试内断言最大通道差 `<= 3`。由于未使用 `--nocapture`，日志未记录具体通道差，本报告与验证文档均未声称差值为 `0`。
- 全量证据与日志逐条一致：`exit-codes.txt` 记录 18 条命令全部退出码 `0`；全量测试 `89` 组、`486 passed / 0 failed / 0 ignored`；`rgui-workspace-checks` `9 passed / 0 failed`；元数据 `11 packages / 11 workspace members`；全部日志未出现 `GpuUnavailable`；`git diff --check` 在本轮全部文档与报告完成后重新执行并记录退出码 `0`。
- 安全与依赖证据一致：无新增 `unsafe`、crate、第三方依赖、反向 DAG 边、运行期 CSS 解析器、JIT/VM/GC 或通用 `Affine` 绘制命令；既有第三方 `block v0.1.6` future-incompatibility 提示已如实列为风险。

## 3. 文档与版本一致性

- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md` 与 `docs/framework-blueprint.md` 当前能力声明已统一为 `1.15`，删除当前能力中对 `scale`/`transform-origin` 未实现的过期描述，同时保留 `rotate`、`skew`、多函数、百分比/`calc()`、三维、通用 `Affine` 与完整 CSS transform 的未实现边界。
- `docs/framework-blueprint.md` 保留 `1.13`、`1.14` 历史行原样，并在 `1.14` 后新增 `1.15` 历史行；6.1、6.4 的当前概览、差距与证据链接均指向 `docs/verification.md` 第 28 节。
- `docs/verification.md` 第 28 节记录 18 条命令、真实结果、测试计数、严格 OpenSpec 校验、日志目录、`15` 份 delta specs / `247 Requirements / 281 Scenarios`、`tasks.md 21/21`、计划 `33/33`、第三方提示、`design_change = false`、`ui = false`、`a11y_checked = false` 与未记录通道差的边界。
- ECC 审查报告与一致性复核报告均存在、内容与真实证据一致，并记录零开放项。

## 4. 状态与未完成门禁

- 当前尚未同步主规格、尚未归档 `layout-transform-scale-origin-foundation`、尚未创建分支、尚未提交或推送。
- 本报告只支持推进到 `consistency_verified` 并请求 `delivery_approved`；在用户明确批准交付前，不得同步规格、归档、提交或推送。
- 本轮未发现规格、实现、测试、文档、日志或计数之间的未解决不一致；`open_findings = 0`。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
