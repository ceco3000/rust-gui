# 静态 scale 与 transform-origin 基础 ECC 审查报告

- 日期：2026-12-31
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：静态 `scale(...)`、`transform-origin`、轴对齐最终视觉变换链、数值安全、缩放裁剪、包含块/层叠/固定隔离、显示/命中/运行时消费、测试矩阵与 `1.15` 文档
- 审查依据：ECC `rust-patterns`、`rust-testing`、`security-review`、工作区安全与依赖约束、真实日志 `/tmp/rgui-transform-scale-origin-verify-20261231-212558/`
- 复审对象：`layout-transform-scale-origin-foundation` 的活动变更产物、实现、测试与文档

## 1. 审查范围

- `rgui-macros/src/css.rs`
- `rgui-lang/src/style.rs`
- `rgui-lang/src/layout.rs`
- `rgui-lang/src/lib.rs`
- `rgui-lang/tests/style_scale_origin.rs`、`style_transform_scale_macro.rs`、`style_transform.rs`、`compile_fail` 及其合法/非法 UI 夹具
- `rgui-lang/tests/layout_transform_scale.rs`
- `rgui-lang/tests/layout_transform_scale_clipping.rs`
- `rgui-lang/tests/layout_transform_scale_containment.rs`
- `rgui-lang/tests/layout_transform_scale_numeric.rs`
- `rgui-lang/tests/layout_transform_scale_queries.rs`
- `rgui-runtime/tests/transform_scale.rs`
- `apps/rgui-vertical-slice/tests/transform_scale.rs`
- `openspec/changes/layout-transform-scale-origin-foundation/` 的提案、设计、十五份 delta specs 与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 28 节

## 2. 关键审查结论

- **公开模型与级联正确**：`rgui_lang::Point` 已从 crate 根重导出；`Transform::{Translate, Scale}` 与 `Style.transform_origin: Option<Point>` 保持既定 trait 和默认值；`Style::apply_over` 对 `transform` 与 `transform_origin` 分别执行 `other.or(self)`，重复声明与字段隔离符合规格。`LayoutNode` 公开 `translate`、`scale`、`transform_origin`，且只保存节点自身变换贡献。
- **编译期语法与诊断受控**：`style!` 以大小写敏感的委托解析接受 `scale(s)`、`scale(sx, sy)` 与两个坐标的 `transform-origin`，仅允许约定数字和可选 `px`，拒绝单位误用、百分比、关键字、`calc()`、表达式、科学计数法、非有限值、越界值、空参数与额外 token；诊断含属性语境。宏只生成原生 Rust 字面量赋值，不引入运行期 CSS 解析器。
- **有效身份严格**：`has_transform` 保持基于原始 `Style.transform.is_some()`；显式 `translate(0,0)`、`scale(0)`、负缩放、`scale(1,1)` 以及非有限归一化后仍有效，仅设置 `transform_origin` 不建立有效 `transform`、不创建层叠上下文、也不成为绝对/固定包含块候选。
- **变换顺序与布局不变量一致**：未缩放视觉基准包含正常流、祖先滚动、相对偏移与粘性位移；随后应用自身 `translate` 或围绕本地解析原点缩放，再按最近祖先到根祖先应用受限轴对齐变换链，多祖先缩放逐轴相乘。缩放不写回正常流、尺寸、flex、margin、padding、布局树关系、滚动范围/偏移、粘性求解或未缩放包含块。
- **负缩放与零缩放安全**：转换结果通过端点 `min/max` 归一化，公开宽度与高度保持非负；负缩放按轴反射覆盖区并参与显示/命中；零缩放轴宽度或高度为零，节点最终不可见且不可命中，后代保留结构与未缩放布局关系。
- **裁剪与边距顺序正确**：`overflow-clip-margin` 只对有效 `Clip` 轴先在未缩放本地边框盒上扩展，再随节点自身与祖先缩放链缩放；缩放后祖先按最终边框裁剪；最终 `clip_rect` 是单一最终交集，`visible` 与显示命令和命中结果一致。
- **包含块、层叠与固定隔离未被缩放破坏**：绝对/固定包含块继续使用未缩放 `content_box`；有效 `Scale` 建立原有效 `transform` 已有的层叠上下文与候选资格，单设 `transform_origin` 不建立；固定节点无有效 `transform` 祖先时保持视口隔离，有有效祖先时消费祖先缩放链与缩放后裁剪。
- **查询与后端统一消费**：`display_list`、`hit_test` 与无窗口交互运行时只消费最终 `LayoutNode` 几何和 `stacking_order`，不新增通用 `Affine` 绘制命令或后端特定分支；CPU/GPU 共同消费同一份 `DisplayList`。测试与双后端命令无 `GpuUnavailable`，但本轮日志未记录具体最大通道差，不能声称通道差为 `0`。
- **数值安全与确定性**：`MAX_TRANSFORM_SCALE = 1_000_000.0`、`MAX_CHAIN_SCALE = 1_000_000_000_000.0`、`MAX_CHAIN_OFFSET = MAX_LAYOUT_EXTENT as f64 * 16.0`；`Scale` 非有限分量归 `1.0`，`transform_origin` 非有限分量归 `0.0`，有限分量有符号钳制，`-0.0` 归 `0.0`，中间链使用 `f64` 并检查/限制端点。专项测试覆盖非有限、极值、负零、零视口、零/负缩放与 16 层混合链，未发现 panic、非有限公开几何或重复布局漂移。
- **Rust 实现与安全红线**：新增逻辑保持现有所有权与借用模式，无全局可变状态、无新增并发或外部 I/O；工作区 `unsafe_code = "deny"` 保持，未新增 `unsafe`、crate、第三方依赖或反向 DAG 边；未发现秘密、危险调用、运行期 CSS 解析器、JIT/VM/动态引擎或 tracing GC。依赖方向、渲染与运行期约束由 `rgui-workspace-checks` 实际验证。

## 3. 测试与命令证据

以下结果来自 `/tmp/rgui-transform-scale-origin-verify-20261231-212558/exit-codes.txt` 与对应日志，18 条命令退出码均为 `0`：

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码警告；仅有既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`89` 组，`486 passed / 0 failed / 0 ignored`，无 `GpuUnavailable`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`，依赖、渲染与运行期约束通过。
- `style_scale_origin` `2 passed`、`style_transform_scale_macro` `1 passed`、`compile_fail` trybuild 驱动 `1 passed`，退出码均为 `0`。
- `layout_transform_scale` `6 passed`、`layout_transform_scale_clipping` `6 passed`、`layout_transform_scale_containment` `4 passed`、`layout_transform_scale_numeric` `4 passed`、`layout_transform_scale_queries` `4 passed`，退出码均为 `0`。
- `rgui-runtime --test transform_scale` `2 passed`；`rgui-vertical-slice --test transform_scale` `1 passed`，退出码均为 `0`；后者在测试内断言 CPU/GPU 最大通道差 `<= 3`，日志未打印具体数值。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`。
- `openspec validate layout-transform-scale-origin-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-scale-origin-foundation' is valid`。
- `git diff --check`：在本报告与一致性复核报告完成后重新执行，退出码 `0`。

## 4. 规格覆盖与结论

- 活动变更 `15` 份 delta specs 共 `247 Requirements / 281 Scenarios`，已通过严格 OpenSpec 校验；`tasks.md` `21/21` 与 Superpowers 计划 `33/33` 全部完成。
- 源码与测试覆盖了公开 API/级联、编译期合法与拒绝矩阵、自身/祖先变换顺序、多级缩放、负/零缩放、裁剪边距本地先扩展后缩放、条件固定、未缩放包含块与层叠、正常流/滚动/粘性不变量、显示/命中/运行时重放、数值边界与双后端消费。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 当前能力声明与 `1.15` 版本表、`docs/verification.md` 第 28 节与本报告证据一致；完整 CSS transform 的 `rotate`、`skew`、多函数、百分比/`calc()`、三维、通用 `Affine` 等仍明确列为未实现边界。
- 审查未发现未解决的实现、安全、数值、规格或证据问题；`open_findings = 0`。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
