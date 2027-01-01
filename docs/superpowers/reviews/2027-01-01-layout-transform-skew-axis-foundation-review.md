# 受限静态二维 skewX/skewY 单轴切变基础 ECC 审查报告

- 日期：2027-01-01
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.20` 的受限静态二维 `skewX(<angle>deg)`/`skewY(<angle>deg)` 编译期语法、单轴映射与诊断、列表/原点/祖先继承、元数据与显式零身份、数值有限性、精确几何/裁剪/命中、奇异降级、CPU/GPU/无窗口运行时共享管线、夹具迁移、文档与最终门禁
- 审查依据：已批准的 `layout-transform-skew-axis-foundation` 提案、设计、六份 delta specs 与计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及最终真实日志 `/tmp/rgui-transform-skew-axis-verify-20270101-delivery-gate/`

## 1. 审查范围

- `rgui-macros/src/css.rs`：`parse_transform_list` 精确大小写白名单、`parse_transform` 中位于通用 `skew` 分支之前的 `skewX(`/`skewY(` 分派、`parse_transform_skew_axis` 单参数校验及独立属性语境诊断。
- 新增专项测试：`rgui-lang/tests/style_transform_skew_axis_macro.rs`、`layout_transform_skew_axis_{semantics,metadata,geometry,numeric,singular}.rs`、`rgui-graphics-cpu/tests/transform_skew_axis.rs`、`rgui-graphics-gpu/tests/transform_skew_axis.rs`、`rgui-runtime/tests/transform_skew_axis.rs`。
- 编译期夹具：`rgui-lang/tests/ui/pass/style_transform_skew_axis_valid.rs`、六组 `style_transform_skew_axis_{arguments,case,list,numeric,syntax,units}.rs/.stderr`，以及迁移后的 `style_transform_skew_{x,y}_alias.rs/.stderr` 与 `style_transform_list_invalid_function.rs/.stderr`。
- 文档与守卫：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 33 节与 `tools/rgui-workspace-checks/tests/transform_skew_axis_docs.rs`。
- `openspec/changes/layout-transform-skew-axis-foundation/` 的已批准规格与任务；未改写 `proposal.md`、`design.md`、delta specs 或任务条目正文。

## 2. 关键审查结论

- **编译期语法严格且无运行期解析器**：`parse_transform_list` 白名单仅加入精确大小写的 `skewX`/`skewY`；`parse_transform` 在通用 `skew` 与错误别名诊断之前匹配 `skewX(`/`skewY(`，不会误落入旧拒绝分支。`parse_transform_skew_axis` 只接受恰好一个无逗号、无嵌套括号的有限十进制 `deg` 角度，复用 `parse_transform_skew_angle`，拒绝错误大小写、空/多/尾随逗号参数、其他单位、`calc()`、表达式、指数、非有限字面量、函数名与左括号间空白、错误括号、额外 token 与第 9 项。`skewX(a)` 展开为既有 `TransformSpec::Skew { x_degrees: a, y_degrees: 0.0 }`，`skewY(b)` 展开为 `{ x_degrees: 0.0, y_degrees: b }`，列表项生成既有 `TransformFunction::Skew`；没有新增公开变体、字段、运行期 CSS 解析器或部分样式降级。
- **诊断满足规格且无阻断歧义**：独立 CSS 属性语境下的 `skewX(`/`skewY(` 给出明确非法属性诊断；列表与单函数路径的错误诊断包含 `transform` 与 `skewX`/`skewY` 或列表语境。多余右括号在列表路径被归类为列表分隔错误且仍包含函数名与列表语境，符合已批准规格对诊断内容的要求，不构成行为缺口。
- **等价、顺序、原点与祖先语义完整继承**：单轴函数生成既有 `Transform::Skew`，因此直接复用 `Affine2D::skew_degrees(a, 0.0)` 与 `skew_degrees(0.0, b)`，保持 `skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`；列表继续按 `acc = acc.after(function)` 从恒等矩阵保序折叠为 `F1 ∘ ... ∘ Fn`，单函数与全部列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，最终沿祖先链严格保持 `parent ∘ own`。
- **元数据、显式零与布局隔离正确**：单个 `skewX`/`skewY` 保留旧 `skew_x_degrees`/`skew_y_degrees` 投影与单元素保序 `transform_list`；多函数列表继续回退旧标量默认值；显式 `skewX(0deg)`/`skewY(0deg)` 保持 `Some`、有效 transform 身份、非根原子层叠上下文与包含块候选，仅 `transform-origin` 不构成有效 transform；正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块不读取最终仿射。
- **数值、精确几何、奇异降级与命中安全**：复用共享有限钳制 `±(f32::MAX / 4.0)`、非有限归零、负零归一、角度周期与 90° 正向有限系数；非奇异节点生成有限精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB 与精确逆仿射命中，`overflow-clip-margin` 先本地扩展再整体变换，圆角/描边在局部空间以逆仿射计算 SDF；与双轴 `skew`、缩放、矩阵、列表或祖先组合后不可逆/近奇异/映射溢出时保持有限、不可见、无显示命令、不可命中且无 panic。
- **双后端与安全红线无偏移**：CPU/GPU/无窗口运行时消费同一显示列表、最终仿射与精确裁剪契约，无 GPU 专用 `skewX`/`skewY` 分支、无 uniform/storage 布局变化，`UNIFORM_SIZE = 112`；本轮生产改动仅位于 `rgui-macros/src/css.rs`，未新增 `unsafe`、第三方 crate、`Cargo.toml`/`Cargo.lock` 变化、反向 DAG 边、全局可变状态、I/O、JIT/VM/GC 或运行期解析器。`cargo metadata` 仍为 `11 packages / 11 workspace members`。
- **测试、夹具迁移与文档收尾一致**：专项测试覆盖单轴映射、混合列表、8 项容量、重复声明、显式零、等价/顺序/原点/祖先、元数据投影、精确几何/裁剪/AABB 角外命中、周期/负零/极端角、奇异与溢出、CPU/GPU/runtime；旧失效夹具已迁移为非法小写 `skewx`/`skewy` 与未知 `skewZ`，未删除或放宽既有边界。五份文档统一到 `1.20`，记录四候选库（`cssparser`、`lightningcss`、`euclid`、`kurbo`）的许可证、维护/契合度与不引入理由，并保留百分比、`calc()`、三维、`matrix3d`、独立 perspective、`clip-path`、动画/过渡、运行期解析与新依赖等剩余非目标。

## 3. 发现与处理

- **F-01（已解决）**：初始验证时 `docs/verification.md` 缺少 1.20 第 33 节，导致 `rgui-workspace-checks` 的文档守卫失败；旧日志 `/tmp/rgui-transform-skew-axis-verify-20270101-final-gate/` 中全量工作区测试为 `143` 组、`693 passed / 1 failed`，`rgui-workspace-checks` 为 `8` 组、`17 passed / 1 failed`。补写第 33 节并在最终门禁复跑后，全量工作区测试与 `rgui-workspace-checks` 均退出 `0`，无失败或忽略用例。
- **F-02（已解决）**：最终门禁完成前第 33 节仍有待复跑占位符；现已用 `/tmp/rgui-transform-skew-axis-verify-20270101-delivery-gate/` 的真实结果替换，包括 `155` 组/`695 passed`、`10` 组/`19 passed`、GPU `3 passed` 且无 `SKIP`/`GpuUnavailable`，以及目标体积 `1.94 GiB（2081722368 bytes）`，并通过文档守卫与全量检查复跑确认。
- **F-03（已记录，非本轮新增）**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`25/26` 项通过；唯一失败为既有历史规格 `layout-flex-wrap` 的 `requirements[8]` 与 `requirements[11]` 超过 500 字符的 `WARNING`。本轮未改写历史规格，也未将该命令伪报为通过；非严格规格校验 `26 passed / 0 failed`，活动变更严格校验通过。
- **未解决发现**：`0`。关闭项为一次验证文档缺失与一次验证占位符收尾；未发现其余生产代码缺陷、安全漏洞或架构红线违规。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-skew-axis-verify-20270101-delivery-gate/`。`status.tsv` 保存 12 条命令的真实退出码与命令文本，各序号 `.log` 保存完整原始输出；其中严格全规格校验退出 `1`，其余命令退出码均为 `0`：

- `openspec validate layout-transform-skew-axis-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-skew-axis-foundation' is valid`；活动变更六份 delta specs 共 `63 Requirements / 69 Scenarios`。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`26` 项中 `25` 项通过；唯一失败为既有 `layout-flex-wrap` 的两个长需求 `WARNING`。
- `openspec validate --specs --no-interactive`：退出码 `0`，`Totals: 26 passed, 0 failed (26 items)`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace lint；仅保留既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`155` 个 test-result 分组、`695 passed / 0 failed / 0 ignored`；其中专项 `style_transform_skew_axis_macro` `2`、`layout_transform_skew_axis_semantics` `4`、`metadata` `3`、`geometry` `2`、`numeric` `3`、`singular` `3`，CPU/GPU/runtime `transform_skew_axis` 分别 `3/3/2`，`transform_skew_axis_docs` `3`，`compile_fail` 驱动 `1 passed`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`10` 个 test-result 分组、`19 passed / 0 failed / 0 ignored`，包含 `transform_skew_axis_docs` `3 passed` 及历史文档守卫。
- `cargo test -p rgui-graphics-gpu --test transform_skew_axis -- --nocapture`：退出码 `0`，`3 passed / 0 failed / 0 ignored`，日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`。
- `git diff --check`：退出码 `0`。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：1.94 GiB（2081722368 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。当前仍为活动变更，尚未同步主规格、归档、创建分支、提交或推送，交付受 `delivery_approved` 门禁约束。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
