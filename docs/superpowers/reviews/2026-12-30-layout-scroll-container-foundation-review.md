# 滚动容器与确定性滚动偏移 ECC 审查报告

- 日期：2026-12-30
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 样式模型、过程宏、滚动范围与偏移归一化、滚动后最终几何、固定子树隔离、裁剪/显示/命中一致性、交互运行时滚轮与同步、测试、CPU/GPU 回归、公开文档与 OpenSpec 变更
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定、`cargo fmt`/Clippy/测试真实结果与交付证据

## 审查范围

- `rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs`、`rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-runtime/src/input.rs`、`rgui-runtime/src/runtime.rs`
- `rgui-lang/tests/layout_scroll_container.rs`、`rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/hit_testing.rs` 与定位/裁剪回归测试
- `rgui-runtime/tests/wheel_scroll.rs`、`rgui-runtime/tests/support/mod.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_overflow_*`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs` 与 `docs/verification.md` 第 23 节
- `openspec/changes/layout-scroll-container-foundation/` 的提案、设计、八份规格与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md`

## 关键检查结论

- **内存安全与运行期红线**：本轮修改的 Rust 生产源码、宏代码与测试无新增 `unsafe`；工作区 `unsafe_code = "deny"` 保持不变。新增生产路径未引入 `unwrap()`/`expect()`；未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。`overflow` 关键字在过程宏展开期由大小写敏感的精确分支匹配并直接展开为 `rgui_lang::Overflow::{Visible, Hidden, Scroll, Auto}`，不存在运行期字符串解析。
- **依赖与 crate 边界**：未新增 crate、第三方依赖、反向边或循环依赖；`Cargo.toml` 与 `Cargo.lock` 未改变。`cargo metadata --no-deps --format-version 1` 退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-workspace-checks` 的 `9` 项依赖方向与运行期策略测试全部通过。
- **公开 API 与样式级联**：`Overflow` 保持 `Debug + Clone + Copy + PartialEq + Eq` 并扩展为 `{Visible, Hidden, Scroll, Auto}` 四值枚举；新增 `ScrollOffset { x: f32, y: f32 }`，保持 `Debug + Clone + Copy + PartialEq + Default`，默认值为零偏移；二者均由 `rgui_lang` 根模块重导出。`Style.overflow` 缺省 `None` 仍归一化为 `Visible`，`Style::apply_over` 逐字段合并，显式 `Visible`/`Hidden`/`Scroll`/`Auto` 可覆盖先前值，未声明 `None` 保留旧值。`style_model.rs` 共 `16` 项通过。
- **宏语法与编译期诊断**：`rgui-macros/src/css.rs` 的 `parse_overflow` 仅接受精确小写 `visible`/`hidden`/`scroll`/`auto`，重复声明遵守最后生效规则，并展开为枚举字面量。`style_macro.rs` 共 `19` 项通过；trybuild 的 `5` 个通过夹具与 `93` 个失败夹具共 `98` 个全部符合预期，覆盖 `AUTO`、`Auto`、`Scroll`、`scroll extra`、`scrollx`、`overflow-x`/`overflow-y`、空值与未知关键字，诊断保留 `overflow` 语境。
- **滚动范围与 `f64` 数值安全**：`compute_scroll_metrics` 基于未滚动正常流基础 `border_box` 扫描非 `Absolute`/`Fixed` 后代，跳过脱离正常流子树且不纳入 `Relative`/粘性视觉偏移；目标视口任一轴为零时范围为收缩零，否则以 `f64` 累加并钳制到 `MAX_LAYOUT_EXTENT`。`normalize_scroll_axis` 对 `NaN`、正负无穷、负数与非正零返回零，对有效正值按 `f64` 精度同时钳制到 `MAX_LAYOUT_EXTENT` 与 `[0, max_scroll]`，最终始终有限；输入映射通过只读 `&BTreeMap<Vec<usize>, ScrollOffset>` 接收，不会被修改。
- **显式入口与兼容边界**：`compute_layout_with_scroll_offsets` 只对存在的 `Scroll`/`Auto` 容器按稳定 `source_path` 应用归一化偏移，忽略未知路径、`Visible`/`Hidden` 与非滚动节点；`LayoutTree::applied_scroll_offset` 对有效滚动容器返回实际偏移，对其他路径返回 `None`。`compute_layout` 委托空映射入口，空映射结果与显式零偏移入口逐项一致；`compute_layout_matches_explicit_zero_scroll_layout`、`non_finite_negative_extreme_and_zero_range_offsets_are_normalized`、`zero_target_viewport_forces_zero_offsets_even_when_content_overflows` 与 `scroll_range_excludes_absolute_fixed_and_visual_offsets` 通过。
- **只读正常流快照、嵌套累计与固定隔离**：滚动偏移先归一化，再由 `compute_scrolled_base_borders` 从根向后代累计；容器自身基础几何不因自身偏移移动，仅对子级累计负偏移，嵌套容器自然叠加。`Position::Fixed` 节点处清空继承滚动累计，固定子树内部自己的 `Scroll`/`Auto` 容器重新独立生效。正常流几何与源树身份不被滚动阶段写回；`scrolling_preserves_structural_identity_and_normal_flow_layout`、`nested_scroll_offsets_accumulate_and_fixed_subtrees_escape` 与固定隔离回归测试通过。
- **滚动感知粘性、统一裁剪与显示/命中**：`precompute_sticky_displacements` 在滚动后基础几何上查找最近滚动祖先，以滚动后容器视口、滚动后节点边框与滚动后父内容盒求解粘性位移；`nearest_scroll_ancestor` 在 `Fixed` 边界停止，固定子树不会误连外层滚动容器。`apply_visual_geometry` 统一累计父级相对偏移、祖先滚动与粘性位移，`Hidden`/`Scroll`/`Auto` 均把最终边框盒与继承裁剪的交集向普通后代传播，固定节点重置裁剪基准；最终 `visible`、`clip_rect`、`border_box`、`stacking_order` 同时驱动 `display_list` 与 `hit_test`。部分/完全滚出、固定逃逸、粘性裁剪与命中边界由 `scroll_clipping_visibility_and_hit_testing_share_final_geometry_boundaries`、`sticky_scroll_container_uses_scrolled_base_geometry_and_clips_to_container`、`sticky_inside_fixed_subtree_ignores_external_scroll_viewport` 及切片回归覆盖。
- **交互运行时滚轮状态隔离**：`InteractionRuntime` 持有 `StyleSheet` 与按 `source_path` 键控的 `BTreeMap<Vec<usize>, ScrollOffset>`。`InputEvent::Wheel { position, delta }` 先拒绝非有限坐标/增量，再通过最终命中节点沿父链查找最近 `Scroll`/`Auto` 容器，遇到 `Fixed` 停止；偏移累加使用 `f64` 中间值并钳制到 `f32` 范围，随后经显式布局入口重新归一化/限制到当前滚动范围并写回实际生效值。滚轮不生成点击消息，不改变既有 pressed/focus 状态；无命中、无滚动祖先或非有限输入保持状态不变。`wheel_scroll.rs` 共 `12` 项通过，覆盖钳制、双轴独立、固定边界、非有限矩阵、状态保留与确定性重放。
- **`sync` 保留与清理**：`sync` 先用空偏移计算基础布局，仅保留在新视图中仍存在且仍为 `Scroll`/`Auto` 的 `source_path` 键，再以旧偏移重算并按新滚动范围重新钳制，最后只保存实际生效偏移；消失节点、变为 `Visible`/`Hidden` 的节点及超出新范围的偏移被清理或收缩。`sync_preserves_reclamps_and_clears_scroll_paths`、`sync_reclamps_retained_offset_to_new_nonzero_range` 与焦点复核回归通过。
- **双后端与全量回归**：`cargo test -p rgui-vertical-slice --test vertical_slice -- --nocapture` 共 `13 passed`，真实输出包含 `11` 条场景最大通道差均为 `0` 且未出现 `GpuUnavailable`，覆盖滚动溢出、嵌套滚动、粘性滚动、固定逃逸与既有定位/层叠基线；`cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`，仅作为双后端入口可运行证据。全量 `cargo test --workspace --all-features` 退出码 `0`，`64` 个 test-result 分组、`374 passed / 0 failed / 0 ignored`。
- **文档与真实边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md`（版本 `1.10`）与 `docs/verification.md` 第 23 节已同步四值 `Overflow`、`ScrollOffset`、显式滚动入口、嵌套累计、固定隔离、滚动感知粘性、裁剪/显示/命中、滚轮与 `sync` 规则。文档明确保留未实现边界：滚动条、惯性/平滑/吸附、滚动事件协议、分轴 `overflow-x`/`overflow-y`、完整 CSS 滚动包含块、完整 CSS sticky、`transform`/`translate`、grid、增量布局等，不将本轮夸大为完整滚动系统。

## 发现与处理

### Critical（0）

- 无。

### Important（0）

- 无。

### Minor（0）

- 无。

审查未发现未解决发现；已批准的 `proposal.md`、`design.md` 与八份 `specs/**/spec.md` 保持批准内容未修改。

## 验证证据摘要

真实日志位于 `/tmp/rgui-scroll-verify-20261230-220136/`，以下 14 条命令退出码均为 `0`：

- `cargo fmt --all -- --check`：无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：无源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：`64` 个 test-result 分组，`374 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：`5` 个 test-result 分组，`9 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_scroll_container`：`12 passed / 0 failed`。
- `cargo test -p rgui-runtime --test wheel_scroll`：`12 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_model`：`16 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_macro`：`19 passed / 0 failed`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：驱动测试 `1 passed`；trybuild `5 pass / 93 fail`（共 `98` 个夹具）。
- `cargo test -p rgui-vertical-slice --test vertical_slice -- --nocapture`：`13 passed / 0 failed`；`11` 条场景最大通道差均为 `0`，无 `GpuUnavailable`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`。
- `cargo metadata --no-deps --format-version 1`：`11` packages / `11` workspace members。
- `openspec validate layout-scroll-container-foundation --strict --no-interactive`：输出 `Change 'layout-scroll-container-foundation' is valid`。
- `git diff --check`：无空白错误。

## 安全、可访问性与 UI 结论

- 静态安全检查（`security-review`）：无新增 `unsafe`、动态执行、解析器、JIT/GC、外部 VM、未受控依赖或外部输入执行路径；滚动与滚轮数值路径保持有限值归一化、只读输入与安全钳制，未新增 panic 路径。`security_checked = true`。
- `ui = false`、`design_change = false`：本轮不涉及页面/组件结构、视觉方向或交互设计变化，因此按路由跳过 UI UX Pro Max、Chrome CDP 桌面/移动截图与无障碍检查；`a11y_checked = false`。
- 审查后无未解决发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
