# rgui 一致性审计报告

- 审计日期：`2026-12-28`
- Route：`T3 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：`compile-time-language`、`component-packages`、`git-preserving-reset`、`rendering-foundation` 共 4 个 capability、36 个 scenario
- 审查结论：`open findings = 0`，`findings_resolved = true`
- 当前基线：`HEAD = 155cf26de62ff55ab512598be28fcb7032ef6669`；`origin = https://github.com/ceco3000/rust-gui.git`；`branch.main.remote = origin`；`branch.main.merge = refs/heads/main`
- 交付边界：尚未创建提交、尚未推送；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/`；当前等待用户审批新的 `delivery_approved`

## 1. 交付工件一致性核对

| 核对项 | 实际结果 | 证据位置 |
|---|---|---|
| OpenSpec 任务清单 | `25/25` 已勾选，未勾选条目为 `0` | `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/tasks.md` |
| Superpowers 实施计划 | `59/59` 步骤已勾选，执行状态为已完成 | `docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md` |
| OpenSpec 校验 | 退出码 `0`，`valid=true`，`4/4 passed`，`0 failed`，`issues=[]` | `docs/verification.md` 第 7.1 节 |
| 格式检查 | `cargo fmt --all -- --check` 退出码 `0` | `docs/verification.md` 第 2.1、10 节 |
| 静态分析 | Clippy 全 target、全 feature、`-D warnings` 退出码 `0` | `docs/verification.md` 第 2.2、10 节 |
| 全量测试 | `cargo test --workspace --all-features` 退出码 `0`，`51 passed / 0 failed`；`trybuild` 3 pass / 11 fail | `docs/verification.md` 第 2.3、10 节 |
| Git 工作区检查 | `git diff --check` 退出码 `0`；`git status --short` 共 `241` 行 | `docs/verification.md` 第 7.2、10 节 |
| Rust 安全与架构审查 | 报告完成，`security_checked = true`、`open findings = 0`、`findings_resolved = true` | `docs/reviews/ecc-rust-security-review.md` |
| 验证报告与实测 | 报告章节与最终复核命令结果一致，无临时占位标记 | `docs/verification.md` 第 1–10 节 |
| 环境限制与已知 warning | 在线审计网络失败、`cargo deny` 无配置、第三方 warning 均已单独披露，不计为代码开放发现项 | `docs/verification.md` 第 9 节；`docs/reviews/ecc-rust-security-review.md` 第 6.2、7 节 |

## 2. `compile-time-language`：11 个 Scenario

| Scenario | 实现文件 | 测试或实际命令 | 实际结果 | 报告位置 |
|---|---|---|---|---|
| 编译带宏的组件 | `rgui-macros/Cargo.toml`、`rgui-macros/src/lib.rs`、`rgui-macros/src/view.rs`、`rgui-macros/src/css.rs`、`rgui-macros/src/script.rs`、`rgui-lang/src/lib.rs` | `cargo test --workspace --all-features`；`invalid_view_and_style_inputs_fail_at_compile_time` | `proc-macro = true`；合法输入编译通过，非法输入编译失败；全量 `51 passed / 0 failed` | `docs/verification.md` 第 2.3、6 节；ECC 报告第 1.1–1.2 节 |
| 生成状态由 Rust 管理 | `rgui-lang/src/view.rs`、`rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`、组件状态结构体 | `runtime_graph_bans_dynamic_engines_jit_gc_and_macro_parser_dependencies`；Button、CounterCard、垂直切片状态测试 | 状态由 Rust 结构体、所有权、借用与普通 Rust 分配管理，无 tracing GC 或外部 VM 堆；测试通过 | `docs/verification.md` 第 4.3、6 节；ECC 报告第 1.1 节 |
| 审计运行期依赖 | `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`、`tools/rgui-workspace-checks/src/lib.rs` | `cargo test --workspace --all-features`；`cargo tree -p rgui-lang -e normal --depth 1` | 运行期依赖闭包不含 JavaScript/CSS/HTML 解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM；测试通过 | `docs/verification.md` 第 4.1–4.3 节；ECC 报告第 1.1 节 |
| 隔离编译期解析依赖 | `rgui-macros/Cargo.toml`、`rgui-lang/Cargo.toml`、全部组件与应用的 manifest、`runtime_dependencies.rs` | `runtime_graph_bans_dynamic_engines_jit_gc_and_macro_parser_dependencies`；manifest 审计断言 | 仅 `rgui-macros/Cargo.toml` 声明 `syn`、`quote`、`proc-macro2`，其过程宏子树不进入目标运行期闭包；测试通过 | `docs/verification.md` 第 4.3 节；ECC 报告第 1.2 节 |
| 编译合法视图 | `rgui-macros/src/view.rs`、`rgui-lang/src/view.rs`、`rgui-lang/tests/ui/pass/view_valid.rs` | `view_macro_builds_nested_typed_tree_and_event_binding`、`expression_slots_accept_single_node_and_vec`、`view_valid.rs` | 嵌套树、属性、事件绑定、单节点与 Vec 表达式插槽均编译通过 | `docs/verification.md` 第 2.3、6 节 |
| 拒绝非法视图 | `rgui-macros/src/view.rs`、`rgui-lang/tests/ui/fail/*.rs`、`rgui-lang/tests/compile_fail.rs` | `view_unknown_tag.rs`、`view_unknown_attr.rs`、`view_mismatched_close.rs`、`view_invalid_nesting.rs`、`invalid_view_and_style_inputs_fail_at_compile_time` | 4 个非法视图样例均按预期编译失败并匹配诊断 | `docs/verification.md` 第 6 节 |
| 编译合法样式 | `rgui-macros/src/css.rs`、`rgui-lang/src/style.rs`、`rgui-lang/tests/ui/pass/style_valid.rs` | `style_macro_builds_ordered_typed_rules`、`later_matching_rule_overrides_earlier_fields`、`descendant_selector_matches_ancestor_chain`、`descendant_selector_can_skip_intermediate_ancestors`、`style_valid.rs` | 规则顺序、覆盖、后代选择器与跨中间祖先匹配均通过；合法样例编译通过 | `docs/verification.md` 第 2.3、6 节 |
| 拒绝非法样式 | `rgui-macros/src/css.rs`、`rgui-lang/tests/ui/fail/*.rs`、`rgui-lang/tests/compile_fail.rs` | `style_unknown_property.rs`、`style_invalid_color.rs`、`style_unsupported_selector.rs`、`invalid_view_and_style_inputs_fail_at_compile_time` | 3 个非法样式样例均按预期编译失败并匹配诊断 | `docs/verification.md` 第 6 节 |
| 编译合法行为 | `rgui-macros/src/script.rs`、`rgui-lang/tests/ui/pass/script_valid.rs`、`components/rgui-component-button/src/lib.rs`、`components/rgui-component-counter-card/src/lib.rs` | `script_valid.rs`、`script_compiled_update_handles_activate_and_reset`、`initial_display_list_places_label_and_blue_button`、`script_update_changes_visible_button_color_after_activate`、`reset_restores_initial_button_color`、`click_updates_state_display_list_and_cpu_frame` | 合法脚本样例编译通过，生成闭包通过借用检查并驱动按钮、复合组件和应用状态更新；测试通过 | `docs/verification.md` 第 2.3、6 节；ECC 报告第 1.1 节 |
| 拒绝未声明标识符或类型错误 | `rgui-macros/src/script.rs`、`rgui-lang/tests/ui/fail/script_*.rs` | `script_undeclared_identifier.rs`、`script_type_mismatch.rs`、`script_eval_rejected.rs`、`script_while_rejected.rs`；`rgui-macros/src/script.rs` 的 6 个单元测试 | 4 个非法脚本样例均按预期编译失败；6 个过程宏单元测试通过，动态标识符、循环和非白名单结构被拒绝 | `docs/verification.md` 第 6 节；ECC 报告第 1.1 节 |
| 运行宏测试套件 | `rgui-lang/tests/compile_fail.rs`、`rgui-lang/tests/ui/`、`rgui-macros/src/script.rs` | `cargo test --workspace --all-features`；`invalid_view_and_style_inputs_fail_at_compile_time` | `trybuild` 3 pass / 11 fail；6 个 `script::tests` 通过；全量 `51 passed / 0 failed` | `docs/verification.md` 第 2.3、6 节 |

## 3. `component-packages`：10 个 Scenario

| Scenario | 实现文件 | 测试或实际命令 | 实际结果 | 报告位置 |
|---|---|---|---|---|
| 枚举组件包 | `Cargo.toml`、`components/*/Cargo.toml`、`tools/rgui-workspace-checks/tests/dependency_policy.rs` | `components_are_independent_workspace_library_packages`；`cargo metadata --no-deps --format-version 1` | metadata 中恰好包含 Panel、Button、CounterCard 三个独立 component package，各有独立 manifest 与 `src/lib.rs`；测试通过 | `docs/verification.md` 第 3、4.3 节 |
| 独立编译单个组件 | `components/rgui-component-panel`、`components/rgui-component-button`、`components/rgui-component-counter-card` 的 manifest、源码与测试 | `cargo check -p rgui-component-panel`、`cargo check -p rgui-component-button`、`cargo check -p rgui-component-counter-card` | 三个命令均退出码 `0` | `docs/verification.md` 第 3 节 |
| 审计基础组件依赖 | Panel、Button 的 `Cargo.toml` 与 `dependency_policy.rs` | `leaf_components_only_depend_on_language_and_graphics_core`；`cargo tree -p rgui-component-panel -e normal --depth 1`、`cargo tree -p rgui-component-button -e normal --depth 1` | Panel 与 Button 的 GUI 直接依赖严格等于 `rgui-lang` + `rgui-graphics-core`，无其他组件、CPU/GPU 后端或应用依赖；测试通过 | `docs/verification.md` 第 4.1、4.3 节 |
| 基础组件使用宏语言 | `components/rgui-component-panel/src/lib.rs`、`components/rgui-component-button/src/lib.rs`、两者测试 | `component_sources_are_authored_with_language_macros`、`panel_is_an_independent_macro_authored_package`、`script_compiled_update_handles_activate_and_reset` | 组件源码使用 `view!`、`style!`，Button 同时使用 `script!`；测试通过，无运行期脚本引擎 | `docs/verification.md` 第 4.3、6 节；ECC 报告第 1.1、5 节 |
| 组合多个基础组件 | `components/rgui-component-counter-card/Cargo.toml`、`src/lib.rs`、`tests/counter_card.rs` | `cargo check -p rgui-component-counter-card`、`initial_display_list_places_label_and_blue_button` | CounterCard 静态组合 Panel 与 Button，独立 check 退出码 `0`，组合行为测试通过 | `docs/verification.md` 第 3、6 节 |
| 校验组件依赖图无环且向下 | `tools/rgui-workspace-checks/tests/dependency_policy.rs` | `component_dependency_graph_is_acyclic_and_downward_layered` | 依赖图无环；Panel 与 Button 为 level 0，CounterCard 为 level 1，所有边指向更低层组件，无 CPU/GPU 后端或应用边；测试通过 | `docs/verification.md` 第 4.3 节；ECC 报告第 5 节 |
| 拒绝非法组件依赖 | `tools/rgui-workspace-checks/tests/dependency_policy.rs`、`components/*/Cargo.toml` | `components_never_depend_on_render_backends_or_applications`、`component_dependency_graph_is_acyclic_and_downward_layered` | 审计测试对直接依赖和运行期闭包做 fail-closed 断言，并在违规时报告 package 与依赖边；当前零违规、测试通过 | `docs/verification.md` 第 4.3 节；ECC 报告第 5 节 |
| 检查组件变更影响范围 | 三个组件 package 边界、根 `Cargo.toml` | `touch components/rgui-component-panel/src/lib.rs && cargo check -p rgui-component-panel -p rgui-component-button -p rgui-component-counter-card -p rgui-vertical-slice` | 退出码 `0`；增量输出仅重新检查 Panel、CounterCard 与垂直切片，未重新检查无依赖关系的 Button | `docs/verification.md` 第 3、4.3 节 |
| 模拟点击并重新渲染 | `components/rgui-component-counter-card/src/lib.rs`、`apps/rgui-vertical-slice/src/lib.rs`、`apps/rgui-vertical-slice/tests/vertical_slice.rs` | `click_updates_state_display_list_and_cpu_frame`、`cpu_and_gpu_render_same_slice_within_declared_tolerance`、`script_update_changes_visible_button_color_after_activate`、`reset_restores_initial_button_color` | 点击后状态、显示列表与可见按钮颜色按编译期逻辑更新；CPU 与 GPU 测试均通过 | `docs/verification.md` 第 5、6 节 |
| 无动态引擎的端到端构建 | `apps/rgui-vertical-slice/`、`tools/rgui-workspace-checks/tests/runtime_dependencies.rs` | `cargo test --workspace --all-features`；`rgui-vertical-slice --backend cpu`、`--backend gpu`、`--backend both` | 运行期依赖图无动态引擎、JIT、tracing GC 或外部 VM；三次 CLI 均退出码 `0` 并生成 PNG 产物 | `docs/verification.md` 第 4.3、5 节；ECC 报告第 1、2 节 |

## 4. `git-preserving-reset`：6 个 Scenario

| Scenario | 实现或证据载体 | 实际命令 | 实际结果 | 报告位置 |
|---|---|---|---|---|
| 执行全量内容清理 | Git 工作区、保留的 `.git/`、`.codex/`、`openspec/` 与新建工作区文件 | `git status --short`、目录清单、Git 元数据检查 | 旧 crate、旧 docs、旧 tools、旧 `tasks.md` 与旧构建产物已移除；`.git/`、`.codex/`、`openspec/` 保留；工作区呈现预期删除与新增 | `docs/verification.md` 第 7.2 节 |
| 清理后检查可见内容 | 仓库根目录与重建后的分层目录树 | `git status --short`、`find . -maxdepth 3 -type f -not -path './.git/*' -not -path './target/*' -not -path './.codex/*'` | 根目录仅保留 Git/流程工件及新分层项目；旧实现目录不再存在 | `docs/verification.md` 第 7.2 节 |
| 核对远程地址 | `.git/config` 远程配置 | `git remote get-url origin` | 输出 `https://github.com/ceco3000/rust-gui.git`，退出码 `0` | `docs/verification.md` 第 7.2 节 |
| 核对分支上游 | `.git/config` 分支配置 | `git config --get branch.main.remote`、`git config --get branch.main.merge` | 分别输出 `origin` 与 `refs/heads/main`，退出码均为 `0` | `docs/verification.md` 第 7.2 节 |
| 检查改动可提交性 | Git 索引、对象库与提交身份配置 | `git status --short`、`git diff --check`、`git fsck --full`、`git var GIT_AUTHOR_IDENT` | `git diff --check` 与 `git fsck --full` 退出码均为 `0`；提交身份解析为 `chenchao <ceco3000@live.com> 1798469103 +0800`；工作区可检查、可暂存、可提交 | `docs/verification.md` 第 7.2 节 |
| 验收前不自动提交 | 当前 `HEAD` 与工作区状态 | `git rev-parse HEAD`、`git status --short` | `HEAD` 仍为 `155cf26de62ff55ab512598be28fcb7032ef6669`；未执行 `git commit` 或 `git push`；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/` | `docs/verification.md` 第 1、7.2、10 节 |

## 5. `rendering-foundation`：9 个 Scenario

| Scenario | 实现文件 | 测试或实际命令 | 实际结果 | 报告位置 |
|---|---|---|---|---|
| 检查绘制基础包清单与依赖方向 | `Cargo.toml`、`rgui-graphics-core/Cargo.toml`、`rgui-graphics-cpu/Cargo.toml`、`rgui-graphics-gpu/Cargo.toml` | `cargo tree -p rgui-graphics-core -e normal --depth 1`、`cargo tree -p rgui-graphics-cpu -e normal --depth 1`、`cargo tree -p rgui-graphics-gpu -e normal --depth 1` | 三个独立基础绘制包存在；Core 无外部依赖，CPU 只依赖 Core，GPU 依赖 Core 与 `wgpu`、`pollster`、`bytemuck`；三者均不依赖语言层、组件或应用 | `docs/verification.md` 第 4.2 节；ECC 报告第 2 节 |
| 检查后端归属 | `rgui-graphics-core/src/backend.rs`、`rgui-graphics-cpu/src/raster.rs`、`rgui-graphics-gpu/src/lib.rs`、`rgui-graphics-gpu/src/shader.wgsl` | `render_backend_is_object_safe`、CPU 像素测试、`gpu_renders_or_returns_explicit_unavailable_error` | 共享模型与 `RenderBackend` 契约位于 Core，CPU 与 GPU 光栅化实现分别位于对应后端 crate；测试通过 | `docs/verification.md` 第 2.3、4.2 节；ECC 报告第 2 节 |
| 审计上层依赖 | `rgui-lang/Cargo.toml`、`components/*/Cargo.toml`、`dependency_policy.rs` | `leaf_components_only_depend_on_language_and_graphics_core`、`components_never_depend_on_render_backends_or_applications`、`cargo tree -p rgui-lang -e normal --depth 1` | `rgui-lang` 与全部组件的 GUI 直接依赖只含 `rgui-graphics-core`，不含 `rgui-graphics-cpu` 或 `rgui-graphics-gpu`；测试通过 | `docs/verification.md` 第 4.1、4.3 节；ECC 报告第 5 节 |
| 应用显式选择后端 | `apps/rgui-vertical-slice/Cargo.toml`、`apps/rgui-vertical-slice/src/main.rs` | `defaults_to_both_backends`、`accepts_supported_backend_values`、`rejects_unsupported_arguments`；CLI `--backend cpu/gpu/both` | 应用显式依赖 CPU/GPU 后端并按参数选择；三个合法参数均退出码 `0`，非法参数按设计拒绝 | `docs/verification.md` 第 5 节；ECC 报告第 4 节 |
| 使用相同场景分别渲染 | `rgui-graphics-core/src/display_list.rs`、`rgui-graphics-cpu/src/raster.rs`、`rgui-graphics-gpu/src/lib.rs` | `cpu_and_gpu_match_on_solid_interiors_with_bounded_edge_difference`、`cpu_and_gpu_render_same_slice_within_declared_tolerance` | 同一不可变 `DisplayList` 与视口分别交由 CPU/GPU 渲染，输出尺寸与 RGBA8 布局一致，共享几何、颜色、圆角、裁剪语义 | `docs/verification.md` 第 5 节；ECC 报告第 2 节 |
| 无 GPU 环境执行 CPU 绘制 | `rgui-graphics-cpu/src/raster.rs`、`rgui-graphics-cpu/tests/cpu_renderer.rs` | `clear_and_opaque_fill_are_deterministic`、`clip_limits_fill_to_intersection`、`source_over_blending_writes_premultiplied_rgba8`、`rounded_corner_clears_corner_pixel_and_keeps_center`、`stroke_draws_border_not_center`、`zero_sized_target_is_explicit_invalid_display_list_error` | 6 项 CPU 测试全部通过；CPU 绘制不依赖 GPU 适配器且结果确定 | `docs/verification.md` 第 2.3 节；ECC 报告第 2 节 |
| GPU 在真实设备上完成绘制 | `rgui-graphics-gpu/src/lib.rs`、`src/shader.wgsl`、`tests/gpu_backend.rs`、`apps/rgui-vertical-slice/src/main.rs` | `gpu_renders_or_returns_explicit_unavailable_error`；`cargo run -p rgui-vertical-slice -- --backend gpu` | 当前机器使用硬件 GPU 成功渲染并生成 `vertical-slice-gpu.png`，退出码 `0`，未发生 CPU 回退 | `docs/verification.md` 第 5 节；ECC 报告第 2 节 |
| 显式请求 GPU 但设备不可用 | `rgui-graphics-gpu/src/lib.rs` 的 `map_no_adapter`、`map_device_error`、`validate_adapter_type` | `missing_adapter_maps_to_gpu_unavailable`、`software_adapter_is_rejected_as_gpu_unavailable`、`gpu_renders_or_returns_explicit_unavailable_error` | 无适配器、设备创建失败与软件适配器均映射为 `RenderError::GpuUnavailable`；不 panic、不回退 CPU；当前机器有硬件 GPU，真实不可用分支由单元/集成测试覆盖 | `docs/verification.md` 第 2.3、9 节；ECC 报告第 2 节 |
| 比较双后端渲染结果 | `tools/rgui-workspace-checks/tests/render_consistency.rs`、`apps/rgui-vertical-slice/tests/vertical_slice.rs`、`artifacts/renders/` | 双后端一致性测试；Pillow 逐像素比对；SHA-256 对比 | 实心区域通道完全一致，整帧 `max_channel_diff=0`、`diff_pixels=0`，低于测试容差 `3`；两份 PNG 均为 `320 x 200`、`4902` 字节且 SHA-256 相同 | `docs/verification.md` 第 5 节；ECC 报告第 2 节 |

## 6. 最终结论

- 4 个 capability 的 36 个 scenario 均映射到实际实现、自动测试或真实命令证据，未发现规格与实现不一致的开放问题：`open findings = 0`、`findings_resolved = true`。
- `tasks.md` 为 `25/25`，实施计划为 `59/59`，验证报告、ECC 审查报告与本一致性审计报告口径一致。
- `HEAD`、`origin`、分支上游和既有提交历史未被改写；当前仅存在工作区改动，尚未提交、尚未推送；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/`。
- 已知第三方 warning、镜像访问限制、在线审计网络失败和 `cargo deny` 未配置均属于环境或依赖上游事项，已在验证报告与 ECC 报告中如实披露，不属于本次代码开放发现项。
- 当前停在最终人工门禁：需要用户审批新的 `delivery_approved` 后，才可执行提交与推送。
