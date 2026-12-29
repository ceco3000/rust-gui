# 盒模型、百分比与独立间距基础一致性审计

- 日期：2026-12-29
- 变更：`layout-box-model-constraints-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 当前分支与 HEAD：`main` / `a4c67bd`
- 当前变更位置：`openspec/changes/layout-box-model-constraints-foundation/`（尚未归档）
- 当前阶段：已完成实现、测试、文档与 ECC 审查，正在记录审查/验证证据并推进 `reviewed` → `verified` → `consistency_verified`；在最终交付审批前停止。当前尚未归档、尚未提交、尚未推送，最终门禁状态以 `.codex/delivery-state.json` 为准。

## 审计范围

- OpenSpec 提案、设计、规格与任务清单
- Superpowers 实施计划及执行状态
- ECC Rust 与安全审查报告
- `docs/verification.md` 第 16 节与本轮相关文档
- 本轮 Rust 源码、样式宏、布局测试与渲染示例
- 当前 Git 工作区与交付审批边界

## 自动一致性与人工核对结果

- OpenSpec 状态：变更仍位于 `openspec/changes/layout-box-model-constraints-foundation/`，交付审批确认前不归档、不同步主规格；`openspec validate layout-box-model-constraints-foundation --strict --no-interactive` 退出码 `0`，输出 `Change 'layout-box-model-constraints-foundation' is valid`。
- 任务与计划：`openspec/changes/layout-box-model-constraints-foundation/tasks.md` 全部 `29/29` 项已勾选、`0` 项未完成；`docs/superpowers/plans/2026-12-29-layout-box-model-constraints-foundation.md` 无未勾选步骤，执行状态为“已完成实现与验证，等待交付确认。”，与已批准计划的实质范围一致。
- ECC 审查报告：`docs/superpowers/reviews/2026-12-29-layout-box-model-constraints-foundation-review.md` 存在，记录 `open findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；本轮 `ui = false`、`design_change = false`，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁。
- 验证记录：`docs/verification.md` 第 16 节列出本轮真实执行命令、退出码与结果，包括 `55` 个 test-result 分组、`207 passed / 0 failed / 0 ignored`、`rgui-workspace-checks` 的 `5` 个分组与 `9 passed / 0 failed`；`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、垂直切片与布局视口示例、OpenSpec 严格校验、`git diff --check` 与 `cargo metadata --no-deps --format-version 1` 均退出码 `0`。
- 渲染证据：既有五组渲染产物与上一迭代基线一致：`vertical-slice-cpu/gpu.png` 为 `320 x 200`、`4902` 字节、SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`；`layout-desktop-cpu/gpu.png` 为 `320 x 200`、`7873` 字节、SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`；`layout-mobile-cpu/gpu.png` 为 `720 x 1280`、`78621` 字节、SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`；`layout-wrap-desktop-cpu/gpu.png` 为 `320 x 200`、`6795` 字节、SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`；`layout-wrap-mobile-cpu/gpu.png` 为 `720 x 1280`、`37456` 字节、SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`。
- 新增渲染证据：`box-model-desktop-cpu.png` / `box-model-desktop-gpu.png` 为 `320 x 200`、`6112` 字节、SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`；`box-model-mobile-cpu.png` / `box-model-mobile-gpu.png` 为 `720 x 1280`、`47699` 字节、SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`；每对 CPU/GPU 尺寸、字节数与 SHA-256 一致。
- 依赖与运行期边界：`cargo metadata --no-deps --format-version 1` 显示 workspace 共 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖恰好为 `rgui-graphics-core` 与 `rgui-lang`，内部依赖图无环；本轮无 `unsafe`、无运行期 HTML/CSS/JS 解析器、无动态引擎、无 JIT、无 tracing GC 或外部 VM，未新增第三方依赖，`Cargo.toml` / `Cargo.lock` 无变化。
- 行为兼容：缺省样式的既有垂直切片、桌面、移动与多行换行 CPU/GPU PNG 尺寸、字节数与 SHA-256 均与上一迭代基线一致；`compute_layout`、`build_display_list`、`LayoutTree` 与 `InteractionRuntime` 的公开签名未改变；`display_list` 与 `hit_test` 仍共享同一 `LayoutTree` 几何。
- 实现语义核对：`Length::{Px, Percent}` 与 `BoxSizing::{BorderBox, ContentBox}` 由 `rgui_lang` 重导出；`gap`、`row_gap`、`column_gap`、`width`、`height` 与四向 `min/max` 为 `Option<Length>`，`padding`、`margin`、`border_width`、`border_radius` 仍为 `Option<f32>`，`flex_basis` 仍为 `Option<FlexBasis>`；根节点包含块为目标视口，子项为直接父容器同物理轴 `content_box`，不交换物理轴；`ContentBox` 显式尺寸先加 `2 * padding` 得边框盒候选，再应用边框盒 `min/max`，`max < min` 时 `min` 优先；`border_width` 仅绘制，`flex-basis: Px` 仍为边框盒基值；无包含块时百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束，固有尺寸主轴计入 `(n - 1) * 主轴间距`、交叉轴取最大子项贡献且不计间距，`200 x 20` 算例正确；`f64` 中间量与 `MAX_LAYOUT_EXTENT` 钳制使 `NaN`、无穷、负值和极端输入保持有限、确定、无 panic。
- 间距物理轴核对：`Row` 主轴间距用 `column-gap`、行间用 `row-gap`；`Column` 主轴间距用 `row-gap`、行间用 `column-gap`；具体轴字段优先于 `gap`，未声明时回退 `gap`，两者均未声明时为 `0`，行首、行尾与容器端点不注入间距；`gap` 与具体轴字段互不清除，优先级不受声明顺序影响。
- 编译期诊断核对：合法 `trybuild` 样例 `3` 组全部通过；失败样例共 `36` 组，本轮新增 `style_invalid_box_sizing`、`style_invalid_length_negative`、`style_invalid_length_overflow`、`style_invalid_length_syntax`、`style_invalid_length_units`、`style_invalid_percent_restricted`，验证非法关键字、负数、溢出、畸形语法、未知单位、强制 `auto` 与受限属性百分比均在过程宏展开期失败。
- 文档一致性：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 OpenSpec 规格对已实现的盒模型、百分比与独立间距子集、缺省值、公开 API 迁移、固有尺寸限制和非目标边界描述一致；未将本轮描述为完整 flex/grid、滚动、定位或增量布局完成。
- 历史文本核对：`docs/verification.md` 第 1–15 节关于此前重建基线与各迭代的归档、审批、测试数量和“上一轮多行像素 flex 未实现项”属于历史章节，不是对本轮变更的交付声明；本轮结论以第 16 节与本报告为准。
- 交付边界：当前工作区变更尚未归档、尚未提交、尚未推送。交付审批确认后，仍需执行 OpenSpec 同步与归档，将本报告及验证文档更新为归档后路径，重新记录 `consistency_audit` 并重新推进归档门禁；若归档改动使交付审批摘要失效，需按门禁流程重新请求用户显式确认 `delivery_approved`。

## 发现与结论

- `open findings = 0`
- `findings_resolved = true`

交付前一致性复核通过：任务清单与计划全部完成，ECC 审查与验证证据齐全，文档和实现范围一致，未发现阻塞最终交付确认的问题。

本报告记录交付审批前的真实状态；归档后的路径刷新、证据重记与最终门禁以交付状态文件中的显式记录为准。
