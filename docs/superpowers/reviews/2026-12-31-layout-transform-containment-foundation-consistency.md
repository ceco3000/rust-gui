# 有效 transform 包含块与层叠上下文基础一致性复核报告

- 日期：2026-12-31
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核对象：`layout-transform-containment-foundation` 的已批准规格、任务、计划、实现、测试、文档与真实验证证据
- 日志目录：`/tmp/rgui-transform-containment-verify/`

## 1. 规格、任务与计划状态

- 活动变更 `openspec/changes/layout-transform-containment-foundation/` 包含 `14` 份 delta specs，合计 `196 Requirements / 217 Scenarios`；已批准并冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文未被改写。
- `openspec/changes/layout-transform-containment-foundation/tasks.md` 的 `17/17` 项均已勾选。
- `docs/superpowers/plans/2026-12-31-layout-transform-containment-foundation.md` 的 `21/21` 个步骤均已勾选，执行状态为“已完成实现、验证与一致性复核。”；计划正文未改写。
- 当前仍为活动变更：尚未归档、尚未同步主规格、尚未创建分支、尚未提交或推送。

## 2. 规格到实现与测试的逐项核对

- **`layout-transform-containment`（7 Requirements / 16 Scenarios）**：`NormalizedStyle.has_transform` 直接取 `Style.transform.is_some()`；显式零平移与非有限归零仍有效；`Auto` 上下文原子化；绝对/固定选择有效 `transform` 候选；固定条件隔离；最终视觉/裁剪/查询不变量与数值/双后端基线均由新增 `layout_transform_containment` 与垂直切片测试覆盖。
- **`layout-stacking-contexts`（14 / 14）**：根始终建立上下文，非根显式整数或有效 `transform` 建立上下文；`Auto + transform` 原子且内部 `z-index` 不逃逸；整数分组、同值源树先序与稠密 `stacking_order` 由 `layout_stacking_contexts` `20 passed` 覆盖。
- **`layout-absolute-positioning`（14 / 14）**：最近 `Position != Static` 或有效 `transform` 祖先 `content_box`、自身排除与根候选、最终几何/显示/命中、数值与条件固定组合均由 `layout_transform_containment`、运行时与回归测试覆盖。
- **`layout-fixed-positioning`（18 / 17）**：最近有效 `transform` 祖先 `content_box`、无候选视口回退、`LayoutTree::is_fixed_viewport_isolated`、无有效祖先时边界重置、有有效祖先时祖先视觉/裁剪累计、嵌套固定重锚定均由源码与测试核对一致。
- **`layout-transform-translate`（14 / 12）**：有效身份进入最终视觉但仍保持布局不变量；祖先 `translate` 按路径传播并在条件固定边界决定重置或累计；显示/命中/CPU/GPU 统一由 `layout_transform_translate`、`layout_transform_clipping`、`layout_transform_numeric` 与切片测试验证。
- **`layout-overflow-clipping`（10 / 13）、`layout-overflow-clip`（8 / 10）、`layout-per-axis-overflow`（22 / 19）**：溢出不创建层叠上下文；固定子树仅在无有效 `transform` 祖先时跳过祖先裁剪；有效祖先存在时累计最终视觉裁剪，且不改变正常流、滚动范围或偏移。
- **`layout-scroll-container`（24 / 22）、`layout-sticky-positioning`（20 / 19）、`layout-relative-positioning`（22 / 21）**：滚动范围/偏移、相对偏移与粘性求解输入不因有效 `transform` 改变；粘性滚动参考仅在无有效 `transform` 的固定边界停止；运行时滚轮祖先搜索消费 `is_fixed_viewport_isolated`。
- **`layout-tree-foundation`（18 / 29）与 `headless-interaction-runtime`（3 / 6）**：`LayoutTree` 暴露最终几何、上下文元数据与条件隔离查询；运行时的指针/滚轮命中和同步重放统一消费最终字段，不重新解析样式。
- **`compile-time-language`（2 / 5）**：既有编译期 `translate(...)` 语法与 `Style.transform: Option<Transform>` 映射保持不变；本轮有效身份在布局归一化中基于原始 `Some/None` 判定，未引入运行期解析。

## 3. 真实验证证据一致性

- `cargo fmt --all -- --check`：退出码 `0`；`cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，仅有既有第三方 `block v0.1.6` 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`80` 组，`454 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`；`cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`。
- 专项测试：`layout_transform_containment` `11 passed`、`layout_stacking_contexts` `20 passed`、`layout_transform_clipping` `5 passed`、`layout_transform_numeric` `4 passed`、`layout_transform_translate` `5 passed`、运行时 `transform_translate` `7 passed`、垂直切片 `transform_containment` `2 passed`、垂直切片 `transform_translate` `4 passed`，全部退出码 `0`。
- CPU/GPU 离屏测试两个场景均输出最大通道差 `0`，全部日志无 `GpuUnavailable`；`cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`。
- `openspec validate --all --no-interactive` 退出码 `0`（`21 passed / 0 failed`）；`openspec validate layout-transform-containment-foundation --strict --no-interactive` 退出码 `1`，仅 `41` 条需求正文超 `500` 字符 warning，无 error；该结果已如实写入 `docs/verification.md` 与 ECC 审查报告，未伪报为通过。
- `git diff --check` 退出码 `0`。

## 4. 文档、过期声明与结论

- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 当前能力声明与版本表最新基线统一为 `1.14`，并准确记录 `None` 与 `translate(0,0)` 差异、`Auto` 原子上下文、绝对/固定 `content_box` 候选、固定条件隔离、最终消费与未实现边界。
- `docs/framework-blueprint.md` 的 `1.8`、`1.13` 等历史行按历史时点保留旧语义，不视为当前声明；当前文档中已移除“固定定位始终以目标视口为包含块”“非根节点 `stacking_context` 仅取决于显式整数”等过期当前能力描述。
- `docs/verification.md` 第 27 节记录的每条命令、退出码、测试数量、通道差、OpenSpec 计数、日志位置与能力边界均与真实输出一致，并明确记录 `design_change = false`、`ui = false`、`a11y_checked = false`。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-review.md` 与本报告均存在且零开放项；未发现规格、实现、测试、文档或证据之间的未解决不一致。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
