# 绝对定位与最近定位祖先包含块基础 ECC 审查报告

- 日期：2026-12-30
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 样式模型、过程宏、布局求解、测试、渲染回归、文档与 OpenSpec 变更
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定、编译器/Clippy/测试实际结果与交付证据

## 审查范围

- `rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs`、`rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_absolute_positioning.rs`、`layout_box_model.rs`、`layout_spacing.rs`、`layout_flex_wrap.rs`、`layout_overflow_clipping.rs`、`layout_relative_positioning.rs`、`layout_stacking_contexts.rs`、`layout_tree.rs`、`hit_testing.rs`
- `rgui-lang/tests/style_model.rs`、`style_macro.rs`、`ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_position_*`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs` 与 `docs/verification.md`
- `openspec/changes/layout-absolute-positioning-foundation/` 的提案、设计、规格与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`

## 关键检查结论

- **内存安全与运行期红线**：本轮修改的生产源码、宏代码与测试无 `unsafe`；工作区 `unsafe_code = "deny"` 保持不变。新增生产路径未引入 `unwrap()`/`expect()`；未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。`position: absolute` 在过程宏展开期由精确小写白名单接受并直接展开为 `rgui_lang::Position::Absolute`，不存在运行期字符串解析。
- **依赖与 crate 边界**：未新增 crate、第三方依赖、反向边或循环依赖；`Cargo.toml` 与 `Cargo.lock` 未改变。`cargo metadata --no-deps --format-version 1` 退出码为 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-workspace-checks` 的 `9` 项依赖与运行期策略测试全部通过。
- **公开 API 与样式级联**：`Position` 保持 `Debug + Clone + Copy + PartialEq + Eq`，新增 `Absolute` 并由根模块重导出；既有 `Static`/`Relative`、`Inset::{Auto, Px(f32), Percent(f32)}`、`Style` 五个定位字段、缺省 `None`、`Default + Clone + PartialEq` 与逐字段 `Style::apply_over` 均未破坏。`style_model.rs` 共 `12` 项通过，覆盖新变体穷举匹配、公开构造、显式 `Absolute` 覆盖及 `None` 保留旧值。
- **宏语法与诊断**：`rgui-macros/src/css.rs` 仅在 `parse_position` 增加大小写敏感的 `absolute` 分支，并对应扩展到 `rgui_lang::Position::Absolute`；既有 `static`/`relative`、重复声明最后生效与有符号 inset 白名单不变。`style_macro.rs` 共 `16` 项通过；trybuild 的 `3` 个通过样例与 `83` 个失败样例全部通过，覆盖 `absolute` 合法展开、`fixed`/`sticky`、错误大小写、空值和额外 token 失败诊断。
- **包含块与正常流分离**：`TraversalContext` 将父内容盒与 `absolute_containing_block` 分离；`descendant_absolute_containing_block` 只让归一化为 `Relative`/`Absolute` 的节点以其正常流 `content_box` 建立包含块，`Static` 或未定位祖先继续继承上层或视口，静态根不捕获后代。隐藏祖先、视口外祖先与零内容盒仍保持同一确定参照，`layout_absolute_positioning.rs` 对应测试通过。
- **脱离 flex 正常流与源树身份**：建树阶段将绝对子节点与正常流子节点分开，不把绝对项加入 flex 行分组、gap、grow/shrink、交叉轴拉伸、游标推进、父自动尺寸或父/自身固有尺寸贡献；仍按源索引统一写回子节点布局，保持 `children` 顺序、父子关系、`source_path`、节点 ID 源先序与重复布局确定性。相关 `3` 项核心场景及末子切换回归测试均通过。
- **绝对轴求解与数值安全**：`resolve_absolute_axis` 使用 `f64` 中间精度并钳制坐标与尺寸；两侧指定且自动尺寸时按 `max(0, cb_size - start - end - 2 * margin)` 拉伸后应用 `min/max`，明确尺寸走既有 `box-sizing`/`min/max` 规则，单侧与无侧按起始/终点锚定求解；`inset_is_specified` 让非有限数值 inset 归一化为零后仍保留“已指定”语义。零尺寸包含块、百分比、极大正负值、非有限值与重复布局均有测试覆盖。
- **后代排布与视觉阶段**：绝对节点自身 `relative_offset` 恒为零；其子节点以求解后的正常流 `content_box` 为父内容盒，百分比尺寸、inset 与 gap 正确参照；内嵌绝对节点继续以最近定位祖先解析，相对祖先偏移只在最终视觉阶段累计一次。最终 `border_box`/`content_box`/`clip_rect`/`visible` 仍由统一视觉阶段生成。
- **裁剪、显示、命中与层叠**：`display_list` 与 `hit_test` 继续只消费最终几何、裁剪、可见性与 `stacking_order`；绝对定位不自动创建层叠上下文，不改变 `z_index` 元数据，正负/正常分组与同值源先序保持确定。隐藏祖先裁剪绝对后代、移出与移回视口、得分/命中一致及重叠 `z-index` 均有真实测试。
- **双后端一致与兼容基线**：`cargo run -p rgui-vertical-slice -- --backend both` 与 `--example layout_viewports` 均退出码 `0`；新增 `absolute_positioning_renders_consistently_on_cpu_and_gpu` 实测 CPU/GPU 关键采样点一致，整帧最大通道差为 `0`（容差 `<= 3`），未出现 `GpuUnavailable`。7 组既有渲染产物尺寸、字节数与 SHA-256 与上一迭代基线一致。
- **文档与边界**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（第 6.4 节、成熟度与 `1.7` 版本表）与 `docs/verification.md` 第 20 节已同步实现范围、真实命令和未实现边界，未将本轮表述为完整 CSS 定位或完整布局系统。
- **已知规格笔误**：`openspec/changes/layout-absolute-positioning-foundation/specs/layout-absolute-positioning/spec.md` 的“两侧锚定与自动尺寸拉伸”场景写位置为 `(30, 30)`，按同场景公式正确边框盒起点为 `(25, 30)`、尺寸 `(160, 70)`。实现、单元测试 `resolve_absolute_axis_handles_stretch_origin_and_box_constraints` 与集成测试 `absolute_stretch_solves_origin_25_30_and_size_160_70` 采用正确值；已批准规格保持原文不改，笔误已在验证记录与本报告中明确登记。

## 验证证据摘要

- `cargo fmt --all -- --check`：退出码 `0`。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`；仅有既有 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`295 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，重新生成 7 组 CPU/GPU PNG。
- `cargo test -p rgui-vertical-slice --test vertical_slice absolute_positioning_renders_consistently_on_cpu_and_gpu -- --nocapture`：退出码 `0`，`1 passed`，最大通道差 `0`，未出现 `GpuUnavailable`。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11` packages / `11` members。
- `openspec validate layout-absolute-positioning-foundation --strict --no-interactive`：退出码 `0`，变更有效。
- `git diff --check`：退出码 `0`。

## 发现与结论

未发现未解决的阻塞性实现、安全或架构红线问题；已知规格笔误不涉及代码行为且未擅自修改已批准规格。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
