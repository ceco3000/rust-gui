# 一致性审计：布局缩放百分比基础

- 变更：`layout-transform-scale-percentage-foundation`
- 日期：`2027-01-02`
- 路由：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 事实源：`openspec/changes/layout-transform-scale-percentage-foundation/`、已批准规格 `WvTv2IKWmEAZig_R` 与已批准计划 `ACoousN5ypFWUxxh`
- 执行计划：`docs/superpowers/plans/2027-01-02-layout-transform-scale-percentage-foundation.md`
- ECC 审查：`docs/superpowers/reviews/2027-01-02-layout-transform-scale-percentage-foundation-review.md`

## 1. 审计范围与当前交付状态

- 活动变更包含 `3` 份 delta specs（`compile-time-language`、`layout-transform-scale-origin`、`layout-transform-scale-percentage-foundation`），严格校验为 `24 Requirements / 31 Scenarios`。
- OpenSpec `tasks.md` 的 `21/21` 项已完成；Superpowers 计划中的 `25/25` 个 Step 已完成，执行状态已回填为“实现已完成、审查与验证完成，等待最终交付审批”。
- 生产代码仅修改 `rgui-macros/src/css.rs`，新增 `parse_scale_argument`；其余改动为专项测试、trybuild 夹具与 `.stderr`、文档守卫测试、技术文档、验证记录、OpenSpec 变更与审查记录。
- 活动变更**尚未同步主规格、尚未归档**；工作区改动**尚未提交、尚未推送**。这两项都保留给 `delivery_approved` 获批后的交付阶段，符合门禁要求。
- 未修改历史主规格 `layout-flex-wrap` 或 `layout-transform-origin-percentage-foundation`。

## 2. 规格、任务、实现与测试一致性

- **语法与公开契约一致**：获批规格要求 `scale` / `scaleX` / `scaleY` 仅接受无单位数值或紧邻小写 `%`；实现拒绝 `px`、其他单位、空白分隔、科学计数法、表达式、非有限字面量和错误参数形式。未实现获批范围之外的能力。
- **公开模型与文档一致**：沿用既有公开 `f32` 模型而不引入 `ScaleValue`，因此在公开模型中 `50%` 与 `0.5` 不再可区分；显式 `0` / `1` 的 `Some` 身份仍保留。该取舍已在规格、设计、实现、测试和文档中一致记录。
- **数值与归一一致**：百分比先以 `f64` 折算，再验证 `f32` 结果有限并把负零归为 `+0.0`；宏不提前钳制。布局归一顺序、原点、列表顺序、祖先传播、奇异变换、反射、精确几何与命中的既有契约保持一致。
- **双后端一致**：CPU 与 GPU 专项测试均真实执行并通过，日志无 `SKIP` 或 `GpuUnavailable`；未增加 GPU 专用缩放百分比路径、uniform/storage 字段或动态着色器逻辑。GPU uniform 大小契约未改变。
- **测试覆盖与规格对齐**：新增宏语法、模型、数值、组合、几何、CPU、GPU、运行时测试，以及通过/失败 trybuild 夹具；`cargo test --workspace --all-features` 为 `192` 组、`806 passed / 0 failed / 0 ignored`，trybuild `21` pass 与 `240` fail 全部 `ok`，每个失败夹具均有配对 `.stderr`。
- **文档一致**：`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/verification.md` 均已更新到 `1.24`，不再把 `scale` / `scaleX` / `scaleY` 百分比列为非法或未实现，并保留 `px`、`calc()`、其他单位、三维/透视、`matrix3d`、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 tracing GC 等非目标边界。
- **工作区结构一致**：`cargo metadata --no-deps --format-version 1` 保持 `11 packages / 11 workspace members`；无 `Cargo.toml`、`Cargo.lock` 或依赖图变化。

## 3. 审查、安全与验证证据

- ECC 审查报告覆盖语法矩阵、拒绝路径、`f64 → f32` 数值安全、负零、归一、公开模型取舍、布局/几何/双后端、夹具、非目标、实际命令与历史严格校验说明；未解决发现为 `0`。
- 安全审计结果：无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC/动态执行器、无新增依赖、无架构红线违规；`security_checked = true`。
- 本次变更不涉及 UI 视觉、页面组件、设计系统或无障碍契约；`ui = false`、`a11y_checked = false`。
- 最终验证日志位于 `/tmp/rgui-transform-scale-percent-verify-20270102/final/`：格式、clippy、workspace 测试、workspace-checks、专项 CPU/GPU/运行时测试、双后端 vertical-slice、metadata、目标目录大小、活动变更严格校验、全规格非严格校验和 `git diff --check` 均退出 `0`。
- 全规格严格校验 `openspec validate --specs --strict --json --no-interactive` 退出 `1`，`30` 项中 `28 passed / 2 failed`；失败仅来自历史 `layout-flex-wrap` 两条超长需求的 `WARNING` 与历史 `layout-transform-origin-percentage-foundation` 的 Purpose 占位 `WARNING`。未改写历史规格，也未把该命令登记为通过。
- 本报告落盘后复跑 `cargo test -p rgui-workspace-checks` 与 `git diff --check`，结果将作为最终命令证据登记，不覆盖既有日志。

## 4. 审计结论

- 获批规格、计划、任务、实现、测试、文档、ECC 审查与验证记录相互一致，未发现范围漂移、证据缺口、未解决缺陷或安全红线违规。
- 剩余动作仅限：登记证据、推进至 `CONSISTENCY_VERIFIED`、请求 `delivery_approved` 审批；获批前不同步主规格、不归档、不提交、不推送。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
