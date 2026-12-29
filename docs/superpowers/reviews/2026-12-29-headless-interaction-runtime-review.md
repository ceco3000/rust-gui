# 无窗口交互运行时基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ecc-rust`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、测试、工作区检查、相关文档与 OpenSpec 变更材料
- 审查规范：ECC `rust-patterns`、`rust-testing`、`security-review`

## 审查范围

- `rgui-runtime/Cargo.toml`
- `rgui-runtime/src/input.rs`
- `rgui-runtime/src/lib.rs`
- `rgui-runtime/src/runtime.rs`
- `rgui-runtime/tests/input_events.rs`
- `rgui-runtime/tests/pointer_routing.rs`
- `rgui-runtime/tests/focus_keyboard.rs`
- `rgui-runtime/tests/replay.rs`
- `apps/rgui-vertical-slice/src/lib.rs`
- `apps/rgui-vertical-slice/tests/interaction_session.rs`
- `tools/rgui-workspace-checks/tests/dependency_policy.rs`
- `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`
- `docs/interaction-runtime.md`
- `docs/architecture.md`
- `docs/framework-blueprint.md`
- `openspec/changes/headless-interaction-runtime-foundation/` 下的提案、设计、规格与任务

## 关键检查结论

- 本轮变更源码与新增测试中无 `unsafe`，工作区 `unsafe_code = "deny"` 约束保持不变。
- 未引入运行期 HTML/CSS/JS 解析器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM。
- `rgui-runtime` 的正常直接依赖恰好是 `rgui-lang` 与 `rgui-graphics-core`；不依赖 CPU/GPU 后端、组件、应用或过程宏解析依赖，所有组件直接与传递依赖均不包含 `rgui-runtime`，workspace 内部依赖图无环且保持向下拓扑。
- `InteractionRuntime<M>` 以显式所有权保存当前视图、布局树、修订号、按下次态与焦点快照，不依赖全局可变状态；公开构造与无副作用查询方法已按项目约定标注 `#[must_use]`。
- 非有限指针坐标不会命中目标或改变按下次态与焦点：无效 `PointerPress`、`PointerRelease` 在状态变更前返回，`PointerMove` 始终只读且不改变状态。
- 指针目标只通过 `LayoutTree::hit_test` 解析；仅同一布局修订中命中同一节点的按下与释放才形成一次点击，错位释放、无命中、先释放及 `sync` 后的旧按下均不触发消息。
- `sync` 递增布局修订号、清除尚未完成的按下次态，并按 `source_path + source_id + visible + Tag::Button` 复核焦点；失效焦点被清除且不会自动转移。
- `click` 消息从目标节点沿 `parent` 链冒泡到根节点，节点内沿用 `ViewNode.events` 的原始顺序，事件绑定从当前同步视图按 `source_path` 解析。
- 焦点候选按布局树先序仅收集可见 `Button`；`Tab`/`Shift+Tab` 的回绕、无焦点首尾、单候选保持与无候选清空均符合规格；成功点击将焦点转移到目标到根最近可见按钮，非按钮路径保持原焦点。
- 键盘仅在 `KeyDown` 的 `Enter`/`Space` 上激活当前有效焦点按钮并复用同一点击冒泡路由，`KeyUp` 不重复激活；指针点击与键盘激活均不修改未完成的指针按下次态。
- 垂直切片 `VerticalSliceSession` 保持既有 `VerticalSlice` 接口与渲染行为，按顺序应用类型化消息、在状态变化后重建视图并 `sync`，新增会话测试覆盖真实按钮几何点击、键盘操作、焦点保留及无效输入边界。
- 测试覆盖输入类型、命中与冒泡顺序、非有限值与边界、布局修订隔离、焦点遍历与复核、键盘激活、确定性重放、垂直切片会话及工作区依赖策略。
- 文档准确区分本轮无窗口交互基础子集与仍未实现的平台事件循环、pointer capture、hover/disabled、焦点陷阱、异步任务、失效传播与帧调度等能力，未夸大交付范围。
- 可访问性核对仅涉及当前已实现的确定性焦点顺序与 `Enter`/`Space` 键盘等价路径；本轮无 UI 视觉或结构性设计改动，不声明完整无障碍语义树或屏幕阅读器支持，不触发 UI 视觉门禁或 Chrome CDP。

## 发现与结论

- `open findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = true`（限键盘焦点与激活语义）

审查未发现阻塞交付的代码、安全、键盘可达性或文档问题；本轮结果可进入最终验证证据记录与一致性审计阶段。
