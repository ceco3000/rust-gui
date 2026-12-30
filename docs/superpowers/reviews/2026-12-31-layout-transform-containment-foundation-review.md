# 有效 transform 包含块与层叠上下文基础 ECC 审查报告

- 日期：2026-12-31
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：有效 `transform` 身份、层叠上下文与 `Auto` 原子排序、绝对/固定包含块选择、固定条件隔离、最终视觉/裁剪/显示/命中/运行时消费、数值安全、测试矩阵与 1.14 文档
- 审查依据：ECC `rust-patterns`、`rust-testing`、`security-review`、工作区安全与依赖约束、真实日志 `/tmp/rgui-transform-containment-verify/`
- 复审对象：`layout-transform-containment-foundation` 的活动变更产物、实现、测试与文档

## 1. 审查范围

- `rgui-lang/src/layout.rs`
- `rgui-runtime/src/runtime.rs`
- `rgui-lang/tests/layout_stacking_contexts.rs`
- `rgui-lang/tests/layout_transform_clipping.rs`
- `rgui-lang/tests/layout_transform_numeric.rs`
- `rgui-lang/tests/layout_transform_translate.rs`
- 新增 `rgui-lang/tests/layout_transform_containment.rs`
- `rgui-runtime/tests/transform_translate.rs`
- `apps/rgui-vertical-slice/tests/transform_translate.rs`
- 新增 `apps/rgui-vertical-slice/tests/transform_containment.rs`
- `openspec/changes/layout-transform-containment-foundation/` 的提案、设计、十四份 delta specs 与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 27 节

## 2. 关键审查结论

- **有效身份不依赖归一化结果**：`NormalizedStyle::from_style` 直接记录 `has_transform: style.transform.is_some()`；显式 `Transform::Translate { x: 0.0, y: 0.0 }` 与 `None` 不等价，非有限平移在数值归一化后仍保留有效身份。布局不通过 `LayoutNode.translate == (0, 0)` 反推 `transform` 存在性，符合规格。
- **层叠上下文与原子性**：根节点始终建立上下文；非根节点仅在显式整数 `z_index` 或有效 `transform` 时建立上下文。`Auto + transform` 保留正常流组身份，同时作为父级排序的原子边界；内部负整数、正常流与正整数后代保持连续且不逃逸。显式整数上下文沿用负整数、正常流/`Integer(0)`、正整数分组与原树先序，`stacking_order` 仍为稠密稳定序列。
- **绝对与固定包含块**：绝对节点按路径选择最近 `Position != Static` 或有效 `transform` 祖先的正常流 `content_box`，当前节点不作为自身候选；固定节点选择最近有效 `transform` 祖先的 `content_box`，无候选时回退目标视口。根节点与节点自身可以有效成为其子树的候选，零尺寸候选按几何值参与而不被静默跳过。
- **固定条件隔离与运行时一致**：`LayoutTree::is_fixed_viewport_isolated(id)` 仅在节点为 `Position::Fixed` 且不存在有效 `transform` 祖先时为 `true`；运行时滚轮祖先搜索消费该方法，不再把所有固定节点无条件视为视口隔离。存在有效 `transform` 祖先时，固定节点按路径累计祖先滚动、相对/粘性位移、`translate` 与裁剪；无有效祖先时维持固定边界重置及嵌套固定重锚定。
- **最终几何统一消费**：视觉阶段结束后，最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 驱动 `display_list` 与 `hit_test`；显示与命中不重新解释样式或重算定位。CPU 与 GPU 路径消费同一 `DisplayList`，条件固定与 `Auto` 上下文的裁剪/层叠结果一致。
- **布局不变量**：有效 `transform` 与包含块/层叠扩展不改变正常流、尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入；节点自身平移与祖先累计保持分离。
- **数值安全与确定性**：沿用非有限归零、有限极值钳制、`-0.0` 归零与 `f64` 中间累计；新增测试覆盖非有限平移仍为有效 `transform`、零视口、极端包含块与重复布局确定性，未发现 panic、非有限公开几何或重排漂移。
- **Rust 实现与安全红线**：新增逻辑保持现有所有权与借用模式，无全局可变状态、无新增并发或外部 I/O；工作区 `unsafe_code = "deny"` 保持，未新增 `unsafe`、crate、第三方依赖、反向 DAG 边；未引入运行期 CSS 解析器、JIT/VM/动态引擎、tracing GC、秘密或危险调用。依赖方向、渲染与运行期约束由 `rgui-workspace-checks` 实际验证。

## 3. 测试与命令证据

以下结果来自 `/tmp/rgui-transform-containment-verify/` 的真实日志：

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异（`01-fmt.log`）。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅有第三方 `block v0.1.6` future-incompatibility 提示（`02-clippy.log`）。
- `cargo test --workspace --all-features`：退出码 `0`，`80` 个分组，`454 passed / 0 failed / 0 ignored`（`03-workspace-test.log`）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`（`01-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_containment`：退出码 `0`，`11 passed / 0 failed`（`05-command.log`）。
- `cargo test -p rgui-lang --test layout_stacking_contexts`：退出码 `0`，`20 passed / 0 failed`（`06-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_clipping`：退出码 `0`，`5 passed / 0 failed`（`07-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_numeric`：退出码 `0`，`4 passed / 0 failed`（`08-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_translate`：退出码 `0`，`5 passed / 0 failed`（`09-command.log`）。
- `cargo test -p rgui-runtime --test transform_translate -- --nocapture`：退出码 `0`，`7 passed / 0 failed`（`04-command.log`）。
- `cargo test -p rgui-vertical-slice --test transform_containment -- --nocapture`：退出码 `0`，`2 passed / 0 failed`；最大通道差均为 `0`（`02-command.log`）。
- `cargo test -p rgui-vertical-slice --test transform_translate -- --nocapture`：退出码 `0`，`4 passed / 0 failed`；最大通道差均为 `0`（`03-command.log`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`（`10-command.log`）。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`（`11-command.log`）。
- `openspec validate --all --no-interactive`：退出码 `0`，`21 passed / 0 failed`（`12-command.log`）。
- `git diff --check`：退出码 `0`（`14-command.log`）。
- 全部测试与运行日志均未出现 `GpuUnavailable`，因此 CPU/GPU 一致性声明有真实实测依据。

## 4. 发现与处理结论

- 审查未发现需要修复的代码缺陷、安全缺陷、规格偏差、数值问题或双后端不一致。
- `openspec validate layout-transform-containment-foundation --strict --no-interactive` 退出码为 `1`，原因仅为 `41` 条需求正文超过 `500` 字符的 warning，无 error；已如实记录为非阻断残余风险，未伪报为通过，未改写冻结规格正文。
- 非 UI 迭代，未执行浏览器/截图/无障碍检查；`a11y_checked = false`。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
