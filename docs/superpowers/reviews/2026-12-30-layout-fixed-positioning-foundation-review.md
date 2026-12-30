# 固定定位与视口包含块基础 ECC 审查报告

- 日期：2026-12-30
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 样式模型、过程宏、布局求解、测试、CPU/GPU 渲染回归、公开文档与 OpenSpec 变更
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定、`cargo fmt`/Clippy/测试真实结果与交付证据

## 审查范围

- `rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_fixed_positioning.rs`、`rgui-lang/tests/layout_absolute_positioning.rs`
- `rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_position_*`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs` 与 `docs/verification.md` 第 21 节
- `openspec/changes/layout-fixed-positioning-foundation/` 的提案、设计、规格与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`

## 关键检查结论

- **内存安全与运行期红线**：本轮修改的生产源码、宏代码与测试无 `unsafe`；工作区 `unsafe_code = "deny"` 保持不变。新增生产路径未引入 `unwrap()`/`expect()`；未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。`position: fixed` 在过程宏展开期由精确小写白名单接受并直接展开为 `rgui_lang::Position::Fixed`，不存在运行期字符串解析。
- **依赖与 crate 边界**：未新增 crate、第三方依赖、反向边或循环依赖；`Cargo.toml` 与 `Cargo.lock` 未改变。`cargo metadata --no-deps --format-version 1` 退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-workspace-checks` 的 `9` 项依赖与运行期策略测试全部通过。
- **公开 API 与样式级联**：`Position` 保持 `Debug + Clone + Copy + PartialEq + Eq`，新增 `Fixed` 并由根模块重导出；既有 `Static`/`Relative`/`Absolute`、`Inset::{Auto, Px(f32), Percent(f32)}`、`Style` 五个定位字段、缺省 `None` 与逐字段 `Style::apply_over` 均未破坏。`style_model.rs` 共 `13` 项通过，覆盖新变体穷举匹配、公开构造、显式 `Fixed` 覆盖旧定位及未覆盖字段保留旧值。
- **宏语法与诊断**：`rgui-macros/src/css.rs` 仅在 `parse_position` 增加大小写敏感的 `fixed` 分支，并对应扩展到 `rgui_lang::Position::Fixed`；既有 `static`/`relative`/`absolute`、重复声明最后生效与有符号 inset 白名单不变。`style_macro.rs` 共 `17` 项通过；trybuild 的 `4` 个通过夹具与 `85` 个失败夹具全部通过，覆盖 `fixed` 合法展开、`FIXED`/`fixed extra`/`fixedx` 与 `sticky` 失败诊断。
- **视口包含块与遍历状态隔离**：`TraversalContext` 新增 `viewport_rect`，固定节点求解无条件使用归一化后的目标视口，不读取祖先的相对偏移、绝对/固定求解位置、裁剪或可见性；`descendant_absolute_containing_block` 将 `Position::Fixed` 纳入定位祖先，使固定节点求解后的正常流 `content_box` 成为后代绝对定位的最近定位祖先包含块。`fixed_node_always_uses_viewport_for_every_ancestor_position`、`fixed_content_box_is_absolute_containing_block_for_descendants` 测试通过。
- **脱离 flex 正常流与源树身份**：建树阶段将固定子节点与正常流、绝对子节点分离；固定子节点不进入行分组、gap、grow/shrink、交叉轴拉伸、游标推进与父/自身固有尺寸贡献，但仍按源索引写回 `children`、`source_path`、节点 ID 源先序，保持直接父子关系与重复布局确定性。列向 flex 场景与固定-only 自动尺寸父容器场景均有回归测试通过。
- **单轴 inset 求解与数值安全**：固定节点复用 `resolve_absolute_axis`，继续使用 `f64` 中间精度与 `MAX_LAYOUT_EXTENT` 钳制；自动拉伸、双指定明确尺寸起始侧优先、单侧锚定、无侧默认、`Auto` 回退、正负 px/百分比、`margin`、`min/max`、`box-sizing` 与零视口均保持既有确定求解；非有限 inset 归一化为零但保留“已指定”语义。极端几何、单轴零视口、百分比 min/max 与重复布局测试通过。
- **视觉几何、裁剪、显示与命中**：`apply_visual_geometry` 在固定节点处将祖先相对偏移累计清零并以视口重置裁剪基准；固定子树内部相对偏移继续累计，嵌套固定重新锚定视口。固定节点自身 `Overflow::Hidden` 以最终 `border_box` 裁剪普通/绝对后代，但不裁剪后续固定后代；祖先隐藏裁剪在固定节点处被跳过。`display_list` 与 `hit_test` 继续只消费最终 `border_box`/`content_box`/`clip_rect`/`visible`/`stacking_order`，行为一致。
- **层叠规则**：固定定位不创建层叠上下文，不改变 `z_index`/`stacking_context`/`stacking_order`，正负/正常与同值源先序保持确定；`fixed_position_does_not_create_stacking_context_and_preserves_z_order` 与 GPU 层叠场景通过。
- **双后端渲染与兼容基线**：`cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`；新增 `3` 项固定定位垂直切片测试带 `--nocapture` 运行，三次均输出 `fixed scene max channel difference: 0`，未出现 `GpuUnavailable`；全量 `cargo test --workspace --all-features` 为 `315 passed / 0 failed / 0 ignored`。GPU 像素一致性结论仅取自这三项实际测试，未从 `cargo run` 泛化。
- **公开文档与边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 21 节已同步固定定位基础、真实命令与未实现边界，未将本轮表述为完整 CSS 定位或完整布局系统，也未提前声称归档。

## 发现与处理

### Critical（0）

- 无。

### Important（1，已修复）

1. **公开文档中的过期“`fixed` 未实现”表述**：审查发现 `docs/architecture.md`、`docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/framework-blueprint.md` 在实现前仍将 `fixed` 列为未实现能力。已在实现阶段同步更新四份公开文档与第 21 节验证记录，移除过期声明，仅保留 `sticky`、完整 CSS 固定包含块条件、滚动、自动对齐、完整 shrink-to-fit、BFC、grid 与增量布局等真实边界；复检未发现过期“`fixed` 未实现”声明。已关闭。

### Minor（3，均已通过回归测试覆盖并关闭）

1. **单轴零视口百分比裁剪**：当视口仅一个轴为零时，固定节点的百分比 inset 应在该轴为零、另一轴仍按视口解析且几何有限。已由 `single_axis_zero_viewport_preserves_non_zero_axis_for_fixed_percentages` 与 `fixed_root_and_zero_viewport_percentages_stay_finite` 覆盖并通过。
2. **仅含固定子节点的自动尺寸父容器**：父容器无正常流子节点时仍应保留自身 padding，且固定子节点不反向撑大父容器尺寸。已由 `fixed_only_auto_parent_keeps_padding_and_ignores_fixed_children` 覆盖并通过。
3. **列向 flex 与百分比 `min/max` 视口轴覆盖**：固定子节点脱离列向 flex 的 `grow`/`gap` 分配，且百分比 `min/max` 约束按视口对应物理轴解析。已由 `fixed_children_leave_column_flex_flow_without_affecting_grow_or_gap` 与 `fixed_percentage_min_max_constraints_reference_viewport_axes` 覆盖并通过。

## 验证证据摘要

执行时间：`2026-12-30 16:31:00–16:31:15 +0800`（实现完成、交付审批前）。

- `cargo fmt --all -- --check`：退出码 `0`。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`；仅既有 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`60` 个 test-result 分组，`315 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`；仅确认命令成功，不作为 GPU 像素验证的唯一依据。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11` packages / `11` workspace members。
- `openspec validate layout-fixed-positioning-foundation --strict --no-interactive`：退出码 `0`，变更有效。
- `git diff --check`：退出码 `0`。
- `cargo test -p rgui-lang --test layout_fixed_positioning`：退出码 `0`，`15 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-vertical-slice --test vertical_slice fixed_ -- --nocapture`：退出码 `0`，`3 passed / 0 failed / 6 filtered out`；三次输出 `fixed scene max channel difference: 0`，未出现 `GpuUnavailable`。
- trybuild 编译夹具：`4` 个通过夹具与 `85` 个失败夹具全部通过（包含在 `cargo test --workspace --all-features` 的 `compile_fail` 中）。

## 安全、可访问性与 UI 结论

- 静态安全检查（`security-review`）：无新增 `unsafe`、动态执行、解析器、JIT/GC、外部 VM、未受控依赖或外部输入执行路径；数值路径继续使用有限值归一化与钳制，无 panic 路径新增。`security_checked = true`。
- `ui = false`、`design_change = false`：本轮不涉及页面/组件结构、视觉方向或交互设计变化，无 Chrome CDP 桌面/移动截图要求；`a11y_checked = false`。
- 审查后无未解决发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
