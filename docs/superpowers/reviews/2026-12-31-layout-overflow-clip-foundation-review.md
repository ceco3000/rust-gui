# 逐轴 Overflow::Clip 与静态裁剪边距 ECC 审查报告

- 日期：2026-12-31
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：五值与 `overflow_clip_margin` 样式模型、过程宏编译期解析、布局裁剪区间扩展、`Clip` 静态非滚动身份、固定子树隔离、显示/命中最终裁决、运行时 `Wheel`/`sync` 隔离、测试与公开文档
- 审查依据：`rust-patterns`、`rust-testing`、`security-review` 的输入校验与危险调用检查、工作区约束、真实命令日志 `/tmp/rgui-clip-validate/`

## 1. 审查范围

- `rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-runtime/src/runtime.rs`
- `rgui-lang/tests/layout_overflow_clip.rs`、`rgui-lang/tests/layout_scroll_container.rs`、`rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `overflow`/`overflow-clip-margin` 编译失败夹具
- `rgui-runtime/tests/wheel_per_axis.rs`
- `apps/rgui-vertical-slice/tests/clip_margin.rs`
- `openspec/changes/layout-overflow-clip-foundation/` 的提案、设计、十份 delta specs 与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 25 节

## 2. 关键审查结论

- **样式与宏边界**：`Style` 公开 `overflow_clip_margin: Option<f32>`，缺省为 `None`；`normalize_length` 将 `NaN`、正负无穷与负值归为 `0.0`，正有限值钳制到 `MAX_LAYOUT_EXTENT`。`Style::apply_over` 中 `overflow_clip_margin` 独立级联，不被 `overflow` 简写或 `overflow-x`/`overflow-y` 轴声明重置。`style!` 仅接受五值精确小写 `overflow`/`overflow-x`/`overflow-y` 及受限非负有限像素 `overflow-clip-margin`，非法值、单位、大小写与额外 token 均由编译期夹具覆盖。
- **区间扩展与数值安全**：`ClipInterval::expanded_by` 使用 `f64` 对区间两端扩展，只扩展正区间；空区间、零宽区间、非法区间以及非有限或非正边距均保持原状。仅有效 `Clip` 轴按归一化裁剪边距扩展当前节点 `border_box`；`Hidden`/`Scroll`/`Auto` 仅求交不扩展。嵌套交集与空交集统一归一化为 `(0,0,0,0)`，所有裁剪矩形保持有限且宽高非负。
- **五变体聚合与权威字段**：`LayoutNode` 公开权威 `overflow_x`/`overflow_y`/`overflow_clip_margin`；兼容字段 `overflow` 仅按 `Visible < Clip < Hidden < Auto < Scroll` 生成保守聚合投影，不驱动内部布局、滚动或裁剪决策。
- **`Clip` 静态非滚动身份**：只有 `Scroll`/`Auto` 进入滚动范围、`Wheel` 最近同轴可滚动祖先查找、`sync` 键保留条件及粘性同轴滚动参考；`Clip` 在以上路径均被明确排除，且不会改变点击、焦点或按下次态。
- **固定隔离与唯一最终裁决**：`Clip` 仅裁剪非固定后代；固定节点及其固定子树同时逃逸祖先裁剪并重新锚定目标视口，固定节点自身非 `Visible` 轴继续约束其普通后代。`LayoutTree` 的最终 `clip_rect`、`visible` 与 `stacking_order` 是显示列表和命中测试唯一共享的最终几何裁决，二者不重新解析样式或推算裁剪。
- **内存安全与运行期红线**：工作区 `unsafe_code = "deny"` 保持；本轮生产源码、宏代码与测试无新增 `unsafe`，未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，未发现秘密、外部 I/O 或新增危险调用。
- **依赖与 crate 边界**：未新增 crate、第三方依赖、反向边或循环依赖；`cargo metadata --no-deps --format-version 1` 为 `11 packages / 11 workspace members`；`rgui-workspace-checks` 的 `9` 项依赖方向、渲染与运行期约束检查全部通过。

## 3. 测试与验证证据

以下结果均来自 `/tmp/rgui-clip-validate/` 的真实日志，全部退出码为 `0`：

- `cargo fmt --all -- --check` 与 `git diff --check`：无格式或空白错误；日志 `fmt.log`、`diff_check.log`。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：无 workspace lint 警告，仅既有第三方 `block v0.1.6` future-incompatibility 提示；日志 `clippy.log`。
- `cargo test --workspace --all-features`：`71` 组，`408 passed / 0 failed / 0 ignored`；日志 `workspace_test.log`。
- `cargo test -p rgui-workspace-checks`：`9 passed / 0 failed`（依赖 `6`、渲染 `1`、运行期依赖 `2`）；日志 `workspace_checks.log`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：驱动 `1 passed`，trybuild `5 pass / 107 fail`，共 `112` 个夹具，预期失败夹具全部匹配；日志 `compile_fail.log`。
- `cargo test -p rgui-vertical-slice --test clip_margin -- --nocapture`：`1 passed / 0 failed`，输出 `clip margin scene max channel difference: 0`，未触发 `GpuUnavailable`；日志 `clip_margin.log`。
- `cargo run -p rgui-vertical-slice -- --backend both`：双后端运行成功；日志 `vertical_slice.log`。
- `cargo metadata --no-deps --format-version 1`：`11 packages / 11 workspace members`；日志 `metadata.log`。
- `openspec validate layout-overflow-clip-foundation --strict --no-interactive`：输出 `Change 'layout-overflow-clip-foundation' is valid`；日志 `openspec.log`。

## 4. OpenSpec、文档与范围边界

- 活动变更包含 `10` 份 delta specs，合计 `78 Requirements / 344 Scenarios`，批准产物 `13` 个；`tasks.md` 为 `20/20`，Superpowers 计划为 `69/69`，均已勾选且状态一致。
- 已批准并冻结的 `proposal.md`、`design.md` 与全部规格正文未被修改；当前尚未同步主规格、归档、创建分支、提交或推送。
- 公开文档已同步 `Overflow::Clip`、受限 `overflow-clip-margin`、独立级联、五变体聚合优先级、静态非滚动语义及未实现边界；`docs/framework-blueprint.md` 中 `1.10`/`1.11` 历史版本行按历史时点保留。
- 本轮 `design_change = false`、`ui = false`，跳过 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查（`a11y_checked = false`）；渲染证据采用真实 CPU/GPU 离屏静态裁剪边距场景测试。
- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，不影响退出码；本轮仅完成静态 `Clip` 与受限裁剪边距基础子集，完整 CSS `overflow-clip-margin`、`clip-path`、遮罩、圆角裁剪、滚动条、滚动事件、完整包含块、`transform`、grid 与增量布局仍不在范围内。

## 5. 结论

实现、测试、文档、规格、任务与计划逐项一致，未发现未解决的正确性、安全或一致性发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
