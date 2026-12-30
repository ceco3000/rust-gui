# 静态 2D transform translate ECC 审查报告

- 日期：2026-12-31
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：`Transform`/`Style.transform`/`LayoutNode.translate` 公开模型、独立样式级联、编译期 `translate(...)` 解析与诊断、最终视觉累计顺序、非固定后代传播、固定边界重置、裁剪/显示/命中统一、数值安全、测试与公开文档
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区安全与依赖约束、真实命令日志 `/tmp/rgui-transform-validate-final/`

## 1. 审查范围

- `rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`、`rgui-lang/src/lib.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/style_transform.rs`、`rgui-lang/tests/style_transform_macro.rs`
- `rgui-lang/tests/layout_transform_translate.rs`、`rgui-lang/tests/layout_transform_clipping.rs`、`rgui-lang/tests/layout_transform_numeric.rs`
- `rgui-lang/tests/ui/pass/style_transform_valid.rs` 与 `transform` 编译失败夹具及期望诊断
- `rgui-runtime/tests/transform_translate.rs`
- `apps/rgui-vertical-slice/tests/transform_translate.rs`
- `openspec/changes/layout-transform-translate-foundation/` 的提案、设计、十三份 delta specs 与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 26 节

## 2. 关键审查结论

- **公开 API 与兼容边界**：`Transform::Translate { x, y }` 由 `rgui-lang` 根模块重导出并具备 `Debug + Clone + Copy + PartialEq`；`Style.transform: Option<Transform>` 缺省为 `None`，未破坏其余字段或布局入口签名；`Style::apply_over` 使用 `other.transform.or(self.transform)`，后续未声明 `transform` 的规则不会清除低优先级值，其他样式字段继续独立级联。
- **宏语法、诊断与无运行期解析**：`rgui-macros/src/css.rs` 仅识别精确小写 `translate(x)`/`translate(x, y)`，坐标仅允许可选单个符号、ASCII 数字、至多一个小数点与可选小写 `px`，允许 ASCII 参数空白，裸数字按像素，单参数令 `y = 0`，重复声明取最后一次并归一化 `-0.0`。非法关键字、函数、单位、大小写、空格、参数数量、额外 token 与畸形括号在编译期报错并包含 `transform` 语境；展开为公开枚举字面量，不增加运行期 CSS 解析器。
- **最终视觉阶段与布局不变量**：`LayoutNode.translate` 只保存节点自身归一化视觉贡献，不含祖先累计。最终视觉阶段按祖先滚动、相对偏移、粘性位移、祖先与自身 `translate` 的确定顺序累计；正常流、尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动范围/偏移、粘性求解输入、绝对包含块与层叠顺序保持不变。
- **固定隔离**：`Position::Fixed` 边界同时重置祖先滚动、相对偏移、粘性位移、继承 `translate` 与继承裁剪基准，仅保留固定自身 `translate` 和目标视口包含块；嵌套固定再次重置，固定自身 `translate` 传播到固定子树内非固定后代但不改变包含块基准。
- **裁剪、可见性与查询统一**：最终 `border_box`/`content_box` 更新后，`clip_rect` 为唯一公开裁剪几何，`visible`、`display_list` 与 `hit_test` 只消费最终树字段和 `stacking_order`，不重新解析样式或重算定位/滚动/裁剪。节点最终边框盒裁剪非固定后代，固定子树逃逸祖先裁剪；被裁掉的后代保留几何与树关系但不可见不可命中，移回后恢复。
- **数值安全与确定性**：`normalize_signed` 将非有限值归零、有限值钳制到安全范围并将 `-0.0` 归零；最终视觉累计使用 `f64` 中间值，公开坐标有限、宽高非负、内容盒不越出边框盒；零视口、极端嵌套与重复布局保持确定性且不 panic。
- **安全与依赖红线**：工作区 `unsafe_code = "deny"` 保持；生产源码与宏代码无新增 `unsafe`，未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，未发现秘密、外部 I/O 或新增危险调用；未新增 crate、第三方依赖、反向边或循环依赖。

## 3. 测试与验证证据

以下结果均来自 `/tmp/rgui-transform-validate-final/` 的真实日志，全部退出码为 `0`：

- `cargo fmt --all -- --check`：无格式差异；日志 `fmt.log`。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：无 workspace lint 警告，仅既有第三方 `block v0.1.6` future-incompatibility 提示；日志 `clippy.log`。
- `cargo test --workspace --all-features`：`78` 个 test-result 分组，`429 passed / 0 failed / 0 ignored`；日志 `workspace_test.log`。
- `cargo test -p rgui-workspace-checks`：`9 passed / 0 failed`（依赖 `6`、渲染 `1`、运行期依赖 `2`）；日志 `checks_test.log`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：驱动 `1 passed`，trybuild `6 pass / 128 fail`，共 `134` 个夹具；日志 `compile_fail.log`。
- `cargo test -p rgui-lang --test style_transform`、`style_transform_macro`、`layout_transform_translate`、`layout_transform_clipping`、`layout_transform_numeric`：分别 `3`、`1`、`4`、`4`、`2` passed，合计 `14 passed / 0 failed`；日志 `transform_lang_tests.log`。
- `cargo test -p rgui-runtime --test transform_translate -- --nocapture`：`3 passed / 0 failed`；日志 `runtime_transform.log`。
- `cargo test -p rgui-vertical-slice --test transform_translate -- --nocapture`：`4 passed / 0 failed`，输出 `transform scene max channel diff: 0` 与 `zero-translate baseline max channel diff: 0`，未触发 `GpuUnavailable`；日志 `vertical_transform.log`。
- `cargo run -p rgui-vertical-slice -- --backend both`：双后端运行成功；日志 `vertical_both.log`。
- `cargo metadata --no-deps --format-version 1`：`11 packages / 11 workspace members`；日志 `metadata.log`。
- `openspec validate layout-transform-translate-foundation --strict --no-interactive`：输出 `Change 'layout-transform-translate-foundation' is valid`；日志 `openspec.log`。
- `git diff --check`：无空白错误或冲突标记；日志 `diff_check.log`。

## 4. OpenSpec、文档与范围边界

- 活动变更包含 `13` 份 delta specs，合计 `128 Requirements / 567 Scenarios`，批准产物 `16` 个；`tasks.md` 为 `23/23`，Superpowers 计划为 `33/33`，均已勾选且状态一致。
- 已批准并冻结的 `proposal.md`、`design.md` 与全部规格正文未被修改；当前仍为活动变更，尚未同步主规格、归档、创建分支、提交或推送。
- 公开文档已同步 `Transform::Translate`、`Style.transform`、`LayoutNode.translate`、受限编译期 `translate(...)` 语法、独立级联、最终视觉累计、固定边界重置、裁剪/显示/命中统一及完整 CSS transform 非目标；`docs/framework-blueprint.md` 中 `1.10`–`1.12` 历史版本行按历史时点保留。
- 本轮 `design_change = false`、`ui = false`，跳过 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查（`a11y_checked = false`）；渲染证据采用真实 CPU/GPU 离屏静态平移与零平移基线场景。
- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，不影响退出码；本轮仅完成静态 2D `translate` 基础子集，完整 CSS transform、`rotate`/`scale`/`skew`、`transform-origin`、百分比/`calc()`/多函数/三维变换、动画、矩阵组合、由 `transform` 触发的固定包含块或层叠上下文、grid、增量布局与完整无障碍仍不在范围内。

## 5. 结论

实现、测试、文档、规格、任务与计划逐项一致，未发现未解决的正确性、安全或一致性发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
