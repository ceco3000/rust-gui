# 逐轴 Overflow 与确定性逐轴滚动 ECC 审查报告

- 日期：2026-12-30
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：逐轴样式模型、过程宏折叠、布局权威轴字段与保守投影、逐轴滚动范围/归一化/裁剪/粘性/固定、交互运行时 `Wheel` 与 `sync`、定向及全量测试、CPU/GPU 混合轴场景、公开文档与 OpenSpec 证据
- 审查依据：`rust-patterns`、`rust-testing`、`security-review` 的输入校验/秘密与危险调用检查、工作区约束、真实命令日志 `/tmp/rgui-per-axis-verify-XbumEB/`

## 1. 审查范围

- `rgui-lang/src/style.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/src/layout.rs`
- `rgui-runtime/src/runtime.rs`
- `rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/layout_per_axis_overflow.rs`、`rgui-lang/tests/layout_per_axis_clipping.rs`、`rgui-lang/tests/layout_per_axis_positioning.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与逐轴 overflow 编译失败夹具
- `rgui-runtime/tests/wheel_scroll.rs`、`rgui-runtime/tests/wheel_per_axis.rs`
- `apps/rgui-vertical-slice/tests/per_axis_overflow.rs`
- `openspec/changes/layout-per-axis-overflow-foundation/` 的提案、设计、九份规格与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 24 节

## 2. 关键检查结论

- **内存安全与运行期红线**：工作区 `unsafe_code = "deny"` 保持不变；本轮新增/修改的生产源码、宏代码与测试无新增 `unsafe`，未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，也未发现秘密、外部 I/O 或新增危险调用。`overflow`/`overflow-x`/`overflow-y` 仅作为过程宏编译期属性名和精确小写关键字解析，最终直接展开为 `Overflow` 枚举字面量。
- **依赖与 crate 边界**：未新增 crate、第三方依赖、反向边或循环依赖；`cargo metadata --no-deps --format-version 1` 为 `11 packages / 11 workspace members`；`rgui-workspace-checks` 的 `9` 项依赖方向、运行期约束与禁止 `unsafe` 检查全部通过。
- **公开样式 API 与单样式优先级**：`Style` 公开 `overflow: Option<Overflow>`、`overflow_x: Option<Overflow>`、`overflow_y: Option<Overflow>`，缺省均为 `None`。`NormalizedStyle` 每轴严格按 `overflow_x`/`overflow_y` → `overflow` 简写 → `Overflow::Visible` 解析；轴字段为 `None` 时才回退简写，显式 `Visible` 可覆盖简写。`style_model.rs` `17 passed`，覆盖公开类型、默认值、混合轴级联与无跨轴泄漏。
- **跨规则级联与宏源码顺序**：`Style::apply_over` 在后续规则出现 `overflow` 时同时设置/重置两轴，否则仅以 `overflow_x`/`overflow_y` 各自覆盖对应轴。`rgui-macros/src/css.rs` 将三种属性同规则按声明源码顺序折叠到 `StyleSpec` 的三组状态，再展开为静态字面量；`style_macro.rs` `20 passed`。trybuild 共 `98` 个夹具（`5 pass / 93 fail`），覆盖合法简写、相反声明顺序、重复声明及空值、`clip`、错误大小写、带单位、额外 token 等非法输入。
- **布局权威字段与保守投影**：`LayoutNode` 公开权威 `overflow_x`、`overflow_y`，并将 `overflow` 作为兼容聚合字段，按 `Scroll > Auto > Hidden > Visible` 选择较强行为；内部滚动、裁剪、粘性和布局函数只读取 `NodeVisualMeta`/节点轴字段，不从 `LayoutNode.overflow` 反推轴值，因而投影不会驱动内部行为。
- **逐轴滚动范围与 `f64` 数值安全**：`compute_scroll_metrics` 基于未滚动正常流 `border_box` 扫描非 `Absolute`/`Fixed` 后代；每轴只在自身为 `Scroll`/`Auto` 时累计 `(content_extent - viewport_extent).max(0.0)`，中间计算使用 `f64` 并受 `MAX_LAYOUT_EXTENT` 约束。`normalize_scroll_axis` 对 `NaN`、正负无穷、负数与非正零返回零，再按 `f64` 同时钳制到安全上限与该轴范围，结果始终有限；两轴互不串扰。
- **逐轴裁剪与空交集归一化**：`ClipAxes` 独立保存 x/y 半开区间；仅非 `Visible` 轴与祖先 `border_box` 求交，`to_rect` 仅在两轴均有正面积时生成单一 `clip_rect`，任一轴为空即返回确定 `(0,0,0,0)`。单轴裁剪不误裁另一轴；节点 `visible`、显示命令和 `hit_test` 共用最终 `clip_rect` 与最终几何。
- **固定两轴隔离与粘性同轴祖先**：进入 `Position::Fixed` 时同时重置继承的 x/y 滚动累计与祖先裁剪基准，固定容器自身两个轴字段继续约束其内部后代；嵌套固定重新锚定目标视口。粘性求解按物理轴分别沿父链寻找最近同轴 `Scroll`/`Auto` 祖先，未命中轴回退相应视图约束，固定边界阻断外部祖先滚动。
- **运行时 `Wheel` 整体有限性与独立轴路由**：`position.x`、`position.y`、`delta.x`、`delta.y` 四分量任一非有限时整体返回空消息，布局、偏移、焦点与按下次态均不变。有效输入先 `hit_test`，x/y 分别沿父链查找最近同轴可滚动祖先，允许两轴更新不同容器；各轴按 `source_path` 累加，最终只调用一次 `compute_layout_with_scroll_offsets`。`Wheel` 始终返回空 `Vec<M>`，不生成点击、不改变焦点或已有按下状态。
- **`sync` 保留与清理规则**：`sync` 先以空偏移计算基础布局，仅保留 `source_path` 仍存在且任一轴仍为 `Scroll`/`Auto` 的滚动键；随后以新布局逐轴重新钳制并写回实际偏移，不可滚动轴归零；节点消失或两轴均不可滚动时清除。`wheel_scroll` `12 passed`、`wheel_per_axis` `2 passed`，覆盖确定性重放与焦点/按下保持。
- **测试与 CPU/GPU 证据**：`cargo fmt --all -- --check` 通过；Clippy 全 workspace 全 target `-D warnings` 通过且仅有既有 `block v0.1.6` future-incompatibility 提示；全量 `69` 组、`387 passed / 0 failed / 0 ignored`；语言定向 `45 passed`；垂直切片逐轴场景 `1 passed` 且 `per-axis scene max channel difference: 0`，未出现 `GpuUnavailable`；`--backend both` 退出码 `0`。日志与 `docs/verification.md` 第 24 节逐项一致。
- **公开文档边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md` 与 `docs/framework-blueprint.md` `1.11` 已同步逐轴能力、保守投影与运行时语义，并保留未实现滚动条、惯性/平滑/吸附、滚动事件、完整 CSS 包含块、`transform`、grid、增量布局等边界；`docs/framework-blueprint.md` 的 `1.10` 历史行保留历史时点措辞。
- **计划示例偏差**：已批准计划 Task 7 写 `sync` 后 `outer = (0, 40)`、`inner = (0, 9)`；实际 `rgui-runtime/tests/wheel_per_axis.rs` 在初始 `Wheel(7, 9)` 后为 `outer = (7, 0)`、`inner = (0, 9)`，`sync` 后为 `outer = (0, 0)`、`inner = (0, 9)`，因 `sync` 前 outer 的 y 实际为 `0`。该差异已记录于本报告与验证第 24 节，以真实测试和实现为准，未修改已批准计划正文。

## 3. 发现与结论

审查未发现未解决的语言、安全、运行时或数值一致性缺陷。文档记录了一处已解释的计划示例偏差，无代码或规格变更需求；实现、测试、公开文档与批准范围一致。

本轮 `ui = false`、`design_change = false`，按路由跳过 UI UX Pro Max、Chrome CDP 截图与无障碍审计；真实 CPU/GPU 离屏渲染证据已由垂直切片测试覆盖。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
