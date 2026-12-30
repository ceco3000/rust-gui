# 粘性定位与静态视觉基础 ECC 审查报告

- 日期：2026-12-30
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 样式模型、过程宏、粘性定位求解、最终视觉几何、测试、CPU/GPU 渲染回归、公开文档与 OpenSpec 变更
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定、`cargo fmt`/Clippy/测试真实结果与交付证据

## 审查范围

- `rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_sticky_positioning.rs`、`rgui-lang/tests/layout_absolute_positioning.rs`
- `rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/style_valid.rs`、`rgui-lang/tests/ui/pass/style_position_sticky.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_position_*`
- `apps/rgui-vertical-slice/src/lib.rs`、`apps/rgui-vertical-slice/tests/sticky_vertical_slice.rs` 与 `docs/verification.md` 第 22 节
- `openspec/changes/layout-sticky-positioning-foundation/` 的提案、设计、七份规格与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`

## 关键检查结论

- **内存安全与运行期红线**：本轮修改的生产源码、宏代码与测试无 `unsafe`；工作区 `unsafe_code = "deny"` 保持不变。新增生产路径未引入 `unwrap()`/`expect()`；未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。`position: sticky` 在过程宏展开期由精确小写分支接受并直接展开为 `rgui_lang::Position::Sticky`，不存在运行期字符串解析。
- **依赖与 crate 边界**：未新增 crate、第三方依赖、反向边或循环依赖；`Cargo.toml` 与 `Cargo.lock` 未改变。`cargo metadata --no-deps --format-version 1` 退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-workspace-checks` 的 `9` 项依赖方向与运行期策略测试全部通过。
- **公开 API 与样式级联**：`Position` 保持 `Debug + Clone + Copy + PartialEq + Eq`，新增 `Sticky` 并由根模块重导出，形成 `{Static, Relative, Absolute, Fixed, Sticky}` 五值枚举；既有变体、`Inset::{Auto, Px(f32), Percent(f32)}`、`Style` 五个定位字段、缺省 `None` 与逐字段 `Style::apply_over` 均未破坏。`style_model.rs` 共 `15` 项通过，其中 `position_sticky_is_public_copyable_and_matchable` 覆盖公开构造、trait 与五变体穷举匹配，`sticky_overrides_position_without_disturbing_other_insets` 覆盖显式 `Sticky` 覆盖及 `None` 保留其他 inset。
- **宏语法与诊断**：`rgui-macros/src/css.rs` 新增 `PositionSpec::Sticky`，仅在 `parse_position` 以大小写敏感的方式匹配精确小写 `sticky`，并展开为 `rgui_lang::Position::Sticky`；既有 `static`/`relative`/`absolute`/`fixed`、重复声明最后生效与有符号 inset 白名单不变。`style_macro.rs` 共 `18` 项通过，`style_macro_expands_sticky_and_last_position_wins` 覆盖合法展开与重复声明；trybuild 的 `5` 个通过夹具与 `90` 个失败夹具共 `95` 个全部通过，覆盖 `STICKY`、`Sticky`、`sticky extra`、`stickyx`、`STICKY-CUSTOM` 与未知关键字的编译期失败诊断并携带 `position` 语境。
- **正常流参与与源树身份**：`NormalizedStyle` 将 `Position::Sticky` 纳入正常流定位，`Sticky` 与 `Static` 等价参与行/列 flex 分组、主轴游标、`order`、`grow`/`shrink`、交叉轴拉伸、`gap`、父容器尺寸与固有尺寸计算；`relative_offset` 仅由 `Position::Relative` 产生，粘性节点公开本地偏移恒为 `(0, 0)`。`sticky_matches_static_normal_flow_for_flex_sizing_order_and_gap`、`sticky_column_gap_grow_shrink_stretch_and_intrinsic_sizes_match_static`、`sticky_retains_node_ids_source_paths_direct_children_and_source_order` 覆盖静态基线一致性、`children`、`source_path`、直接父子关系、节点 ID、源先序与重复布局确定性。
- **逐轴确定性粘性求解**：`solve_sticky_axis` 在最终视觉阶段前基于未移位正常流 `border_box` 与父正常流 `content_box` 预计算位移；同轴 `top`/`left` 优先于 `bottom`/`right`，百分比参照视口对应轴，`Auto` 与缺省视为未指定，非有限 inset 归一化为数值零但保留“已指定”语义。合法区间由父内容盒与视口共同约束，根节点或无父节点使用视口，空区间或父内容盒小于节点时返回零位移。`sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically`、`sticky_parent_content_box_and_root_viewport_constrain_displacement`、`sticky_negative_insets_auto_and_same_axis_fallback_are_deterministic` 与 `nested_sticky_thresholds_use_unshifted_normal_flow_geometry` 通过。
- **视觉传播、固定子树隔离与绝对包含块**：`apply_visual_geometry` 在非固定节点累计 `parent + relative_offset + sticky`，在 `Fixed` 节点清零累计并重置裁剪基准，固定子树内部相对与粘性偏移继续累计，嵌套粘性求解互不反馈。`descendant_absolute_containing_block` 将 `Sticky` 纳入最近定位祖先，绝对后代在正常流阶段使用粘性祖先未移位的 `content_box` 求解，最终视觉阶段再继承粘性位移。`sticky_displacement_propagates_to_flow_relative_and_absolute_descendants`、`sticky_ancestor_absolute_containing_block_uses_unshifted_content_box`、`fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves` 与 `nested_sticky_thresholds_use_unshifted_normal_flow_geometry` 通过。
- **裁剪、可见性、显示与命中**：粘性节点不重置祖先 `Overflow::Hidden` 裁剪基准并持续受其裁剪；粘性节点自身取消隐藏时按所有祖先和视口交集裁剪且保留完整几何，自身设置 `Overflow::Hidden` 时以最终视觉 `border_box` 裁剪正常流与绝对后代，但不裁剪后续固定后代。最终 `content_box` 由最终 `border_box` 按 `padding` 内缩且不越界；`display_list` 与 `hit_test` 和可见性均只消费最终几何、裁剪与 `stacking_order`。`sticky_clipping_and_stacking_preserve_final_geometry_contract`、`sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport`、`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box`、`sticky_overflow_hidden_final_border_clips_flow_but_fixed_child_escapes` 与 `hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry` 通过。
- **层叠规则**：`Position::Sticky` 不创建层叠上下文，不改变 `z_index`、`stacking_context`、`stacking_order` 或源先序排序；与显式正负/零 `z-index` 独立组合，显示与命中由同一最终顺序决定。`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit` 通过。
- **数值安全与确定性**：粘性求解继续使用 `f64` 中间精度，对坐标、尺寸与 inset 执行有限性检查与 `MAX_LAYOUT_EXTENT` 钳制，非有限输入返回零位移；极端 inset、百分比、父内容盒不足、零视口、多个祖先累计与嵌套粘性均保持有限确定且不 panic。`extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic` 与 `assert_geometry_safe` 断言覆盖全部测试场景。
- **双后端渲染与兼容基线**：`cargo run -p rgui-vertical-slice -- --backend both` 退出码 `0`，仅作为双后端入口可运行证据。`cargo test -p rgui-vertical-slice --test sticky_vertical_slice -- --nocapture` 共 `2 passed`，真实输出 `sticky scene max channel difference: 0` 且无 `GpuUnavailable`，覆盖最终几何、裁剪、正负 `z-index` 重叠与 CPU/GPU 采样一致；全量 `cargo test --workspace --all-features` 退出码 `0`，`62` 个 test-result 分组、`337 passed / 0 failed / 0 ignored`。
- **公开文档与边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（版本 `1.9`）与 `docs/verification.md` 第 22 节已同步粘性定位基础、真实命令与未实现边界；未将本轮表述为完整 CSS sticky、滚动驱动定位或完整布局系统，也未提前声称归档。蓝图版本 `1.8` 与验证文档第 21 节中的旧表述属于历史时点。

## 发现与处理

### Critical（0）

- 无。

### Important（0）

- 无。

### Minor（0）

- 无。

审查未发现未解决发现；已批准的 `proposal.md`、`design.md` 与七份 `specs/**/spec.md` 保持批准内容未修改。

## 验证证据摘要

执行时间：`2026-12-30 17:34–17:45 +0800`（实现完成、交付审批前）；真实日志位于 `/tmp/rgui-sticky-verify/`。

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`；仅既有 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`62` 个 test-result 分组，`337 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`；仅作为双后端入口可运行证据，不作为 GPU 像素一致性的唯一依据。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11` packages / `11` workspace members。
- `openspec validate layout-sticky-positioning-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-sticky-positioning-foundation' is valid`。
- `git diff --check`：退出码 `0`。
- `cargo test -p rgui-lang --test layout_sticky_positioning`：退出码 `0`，`17 passed / 0 failed`。
- `cargo test -p rgui-vertical-slice --test sticky_vertical_slice -- --nocapture`：退出码 `0`，`2 passed / 0 failed`，真实输出 `sticky scene max channel difference: 0`，未出现 `GpuUnavailable`。
- `cargo test -p rgui-lang --test style_model`：退出码 `0`，`15 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_macro`：退出码 `0`，`18 passed / 0 failed`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，驱动测试通过；trybuild `5` 个通过夹具与 `90` 个失败夹具共 `95` 个全部通过。

## 安全、可访问性与 UI 结论

- 静态安全检查（`security-review`）：无新增 `unsafe`、动态执行、解析器、JIT/GC、外部 VM、未受控依赖或外部输入执行路径；数值路径保持有限值归一化与钳制，未新增 panic 路径。`security_checked = true`。
- `ui = false`、`design_change = false`：本轮不涉及页面/组件结构、视觉方向或交互设计变化，无 Chrome CDP 桌面/移动截图要求；`a11y_checked = false`。
- 审查后无未解决发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
