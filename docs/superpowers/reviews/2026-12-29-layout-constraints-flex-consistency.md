# 布局约束与单行 Flex 基础一致性审计

- 日期：2026-12-29
- 变更：`layout-constraints-flex-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 当前分支与 HEAD：`main` / `621b2a3`
- 已归档变更：`openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/`
- 当前阶段：OpenSpec 变更已归档且主规格已同步；一致性报告与证据已按归档后路径复核。由于归档后的文档修订与一致性证据更新，上一轮交付审批摘要已失效，当前等待重新确认 `delivery_approved`；尚未提交、尚未推送。最终交付门禁状态以 `.codex/delivery-state.json` 为准。

## 审计范围

- OpenSpec 提案、设计、规格与任务清单
- Superpowers 实施计划及执行状态
- ECC Rust 与安全审查报告
- `docs/verification.md` 第 14 节与本轮相关文档
- 当前 Git 工作区与交付审批边界

## 自动一致性与人工核对结果

- 归档路径：`openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/`；主规格已同步至 `openspec/specs/layout-constraints-flex/spec.md`（新增 `22` 条需求，`0` 修改/移除/重命名）。
- `openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/tasks.md`：`26/26` 个任务已勾选、`0` 个未完成。
- `docs/superpowers/plans/2026-12-29-layout-constraints-flex-foundation.md`：无未勾选步骤，执行状态为“已完成并归档。”，与已批准计划的实质范围一致。
- ECC 审查报告：`docs/superpowers/reviews/2026-12-29-layout-constraints-flex-review.md` 存在，`open findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = true`；规格算例笔误与 `flex-shrink = 0` 兼容差异作为已记录事项，不阻塞本轮。
- 验证记录：`docs/verification.md` 第 14 节列出本轮真实执行命令、退出码与结果，包括 `51` 个 test-result 分组、`151 passed / 0 failed`、`rgui-workspace-checks` 的 `9 passed / 0 failed`、既有垂直切片 CPU/GPU PNG 尺寸 `320 x 200`、大小 `4902` 字节及一致的 SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- 视口渲染证据：`layout-desktop-cpu/gpu.png` 为 `320 x 200`、`7873` 字节、SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`；`layout-mobile-cpu/gpu.png` 为 `720 x 1280`、`78621` 字节、SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`；每对 CPU/GPU 字节数与哈希一致，桌面与移动产物均经目视核对。
- 依赖与运行期边界：`cargo metadata --no-deps --format-version 1` 显示 workspace 共 `11` 个 package，`rgui-runtime` 正常直接依赖恰好为 `rgui-graphics-core` 与 `rgui-lang`；工作区内部依赖图无环；本轮无 `unsafe`、动态引擎、JIT、tracing GC 或外部 VM，未新增外部第三方依赖，`Cargo.toml`/`Cargo.lock` 无变化。
- 行为兼容：缺省样式的既有 `320 x 200` 垂直切片 CPU/GPU PNG 尺寸、字节数与 SHA-256 与上一迭代基线完全一致；`compute_layout`、`build_display_list`、`LayoutTree` 与 `InteractionRuntime` 的公开签名未改变；显示列表与命中测试仍共享同一 `LayoutTree` 几何。
- OpenSpec 校验：`openspec validate layout-constraints-flex-foundation --strict --no-interactive` 退出码 `0`，变更有效。
- 规格笔误核对：已批准 `spec.md` 中 `space-between`/`space-evenly` 场景的 `35px`/`12.5px` 为算例笔误，正确值为 `65px`/`32.5px`；实现、测试、`docs/layout-geometry.md` 与 `docs/verification.md` 均采用正确值，已批准规格文本未改动。
- 文档一致性：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 OpenSpec 规格对已实现的像素约束与单行 flex 子集、缺省差异和剩余差距描述一致；未将本轮描述为完整 flex/grid、滚动或增量布局完成。
- 历史文本核对：`docs/verification.md` 第 1–13 节关于 2026-12-28 重建基线与 2026-12-29 之前各迭代的归档、审批和测试数量属于历史章节，不是对本轮变更的交付声明；本轮结论以第 14 节及本报告为准。
- 交付边界：OpenSpec 变更已归档到 `openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/`，主规格已同步；当前工作区变更尚未提交、尚未推送。上一轮 `delivery_approved` 因归档后文档修订与新增一致性证据而摘要失效，需按门禁流程由用户重新显式确认。

## 发现与结论

- `open findings = 0`
- `findings_resolved = true`

归档后一致性复核通过：任务清单与计划全部完成，ECC 审查与验证证据齐全，文档和实现范围一致，未发现阻塞最终交付确认的问题。

本报告记录归档后的真实状态；交付审批与门禁推进以交付状态文件中的显式记录为准。
