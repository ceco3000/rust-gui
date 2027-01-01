# 受限静态二维 skew 变换基础 ECC 审查报告

- 日期：2027-01-01
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：受限静态二维 `skew(<angle>deg)` / `skew(<angle>deg, <angle>deg)` 编译期语法、`Affine2D::skew_degrees`、`Transform::Skew`、布局字段与仿射传播、奇异矩阵安全、精确裁剪/显示/命中/运行时测试矩阵，以及当前已更新的 `1.17` 文档片段
- 审查依据：已批准的 `layout-transform-skew-foundation` 提案、设计、delta specs 与计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及最终真实日志 `/tmp/rgui-skew-review-20270101-5/`

## 1. 审查范围

- `rgui-graphics-core/src/geometry.rs` 与 `rgui-graphics-core/tests/affine_skew.rs`
- `rgui-macros/src/css.rs` 与 `rgui-lang/src/style.rs`
- `rgui-lang/src/layout.rs`
- `rgui-lang/tests/layout_skew_fields.rs`
- `rgui-lang/tests/layout_transform_skew_affine.rs`
- `rgui-lang/tests/layout_transform_skew_clipping.rs`
- `rgui-lang/tests/layout_transform_skew_containment.rs`
- `rgui-lang/tests/layout_transform_skew_display.rs`
- `rgui-lang/tests/layout_transform_skew_hit.rs`
- `rgui-lang/tests/layout_transform_skew_numeric.rs`
- `rgui-lang/tests/style_skew_api.rs`
- `rgui-lang/tests/style_transform_skew_macro.rs`
- `rgui-lang/tests/ui/pass/style_transform_skew_valid.rs` 与 `rgui-lang/tests/ui/fail/style_transform_skew_*`
- `rgui-graphics-cpu/tests/cpu_renderer.rs`、`rgui-graphics-gpu/tests/gpu_backend.rs`
- `rgui-runtime/tests/transform_skew.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md` 当前已变更的 `1.17` 声明
- `openspec/changes/layout-transform-skew-foundation/` 的已批准规格与计划；本次审查未改写冻结的 `proposal.md`、`design.md`、delta specs 或 `tasks.md` 正文

## 2. 关键审查结论

- **几何矩阵与数值规则正确**：`Affine2D::skew_degrees(x_degrees, y_degrees)` 按公开行向量语义构造 `a = 1.0`、`b = tan(y)`、`c = tan(x)`、`d = 1.0`、`tx = ty = 0.0`，与现有 `after`、映射和求逆保持一致。`skew_component` 对非有限角度按 `0.0` 处理，以 `f64` 对 `180.0` 取欧几里得余数，精确覆盖 `0°`、`45°`、`90°`、`135°`，并将输出钳制到 `MAX_AFFINE_COMPONENT`、规范化负零。`-90°` 按周期落入 `90°` 正极限，符合已批准设计。
- **奇异阈值调整安全**：`SINGULAR_REL_EPSILON` 从 `1e-12` 调整为 `f32::EPSILON as f64`，避免把 `f32` 可表示但相对于旧阈值过小的非奇异行列式误判为奇异；`inverse` 仍同时检查行列式有限性、缩放与相对阈值，并验证逆矩阵结果有限。双轴奇异 skew、单轴极限与不可逆组合均返回 `None` 且不 panic。
- **编译期语法边界严格**：宏仅接受小写 `skew(`，要求 1 或 2 个十进制角度且分别紧跟小写 `deg`；单参数令 Y 为 `0.0`，双参数依次为 X/Y。解析器拒绝 `skewX`/`skewY`、函数名或单位错误大小写、空白隔开的函数名/单位、裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、科学计数法、非有限值、空参数、缺失/尾随/双逗号、超过两个参数、额外 token、嵌套括号与多函数列表。诊断保留 `transform` 与 `skew` 语境，不存在运行期 CSS 解析或部分样式降级。
- **程序化字段与有效 transform 语义分离**：`Transform::Skew { x_degrees, y_degrees }` 的字段按计划公开；布局归一化把非有限角度归零，把有限极端角度钳制到 `±MAX_LAYOUT_EXTENT`，`LayoutNode.skew_x_degrees`/`skew_y_degrees` 记录该规范值且不按 `180°` 周期改写。有效 transform 与包含块/原子层叠上下文仍由原始 `Style.transform.is_some()` 的 `has_transform` 决定，因此 `skew(0deg)` 与 `skew(0deg, 0deg)` 不会退化为 `None`。
- **原点、组合与布局隔离一致**：自身矩阵为 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`，最终按 `parent_affine ∘ translation(base) ∘ own_affine` 传播；正常流、尺寸、flex、滚动、粘性求解、相对偏移与绝对/固定未缩放包含块不使用该最终仿射，未发现布局写回。
- **裁剪、可见性、显示、命中与运行时共享真值**：`clip_polygon` 为精确凸交集，`clip_rect`/`border_box` 仅为保守 AABB；`visible` 结合正本地尺寸、非奇异仿射与正面积交集。显示命令保留局部几何与仿射，命中按精确裁剪、逆仿射、有限逆映射、半开本地边框盒顺序执行，奇异 skew 不可见且不可命中。CPU/GPU 切片测试验证平行四边形绘制、圆角/描边局部变形、精确裁剪与奇异跳过；运行时测试验证最终字段与无窗口命中路径。
- **Rust 实现与安全红线满足**：生产改动未引入 `unsafe`、第三方 crate、依赖清单变化、全局可变状态、文件/网络/进程 I/O、秘密或危险调用；未引入运行期解析器、后端专用 skew 分支或新架构边。`MAX_AFFINE_COMPONENT` 与有限性检查约束公开矩阵，公开输出不会产生非有限分量或负零。
- **测试覆盖与当前边界明确**：专项测试覆盖矩阵顺序/周期/精确角/负零/非有限/极端/奇异、宏接受与拒绝矩阵、布局字段、原点、祖先组合、布局隔离、包含块、精确裁剪与边距、显示列表、逆仿射命中、CPU/GPU 与运行时。`docs/language-subset.md`、`docs/layout-geometry.md` 当前已更新片段与实现一致；其余三份文档、验证章节、完整工作区验证、`tasks.md`/计划收尾与一致性审计属于后续 `verified`/`consistency_verified` 阶段，不构成代码审查未解决发现。

## 3. 发现与处理

- **F-01（已解决）**：首轮 workspace clippy 在 `rgui-graphics-core/src/geometry.rs` 报告 `skew_component` 的 `value if value == 0.0` 为 `redundant_guard`。已改为行为等价的结构模式 `0.0`，见初轮日志 `/tmp/rgui-skew-review-20270101-2/02.log` 与最终通过日志 `/tmp/rgui-skew-review-20270101-5/02.log`。
- **F-02（已解决）**：继续检查时，`rgui-lang/src/layout.rs` 的旋转零角分支 `Rotate { degrees } if degrees == 0.0` 被 clippy 报告为 `redundant_guard`。已改为等价结构模式 `Rotate { degrees: 0.0 }`，见 `/tmp/rgui-skew-review-20270101-3/02.log` 与最终通过日志 `/tmp/rgui-skew-review-20270101-5/02.log`。
- **未解决发现**：`0`。两处发现均为纯 lint 等价修正，未改变通过测试所覆盖的运行时行为。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-skew-review-20270101-5/`；`status.tsv` 中 16 条命令退出码均为 `0`。14 个专项测试二进制的 test-result 合计 `43 passed / 0 failed / 0 ignored`；其中 `compile_fail` 为 1 个 trybuild 驱动测试，日志逐项显示全部合法/非法 UI 夹具通过。

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test -p rgui-graphics-core --test affine_skew`：退出码 `0`，`3 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_skew_fields`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_skew_affine`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_skew_clipping`：退出码 `0`，`3 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_skew_containment`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_skew_display`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_skew_hit`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_skew_numeric`：退出码 `0`，`3 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_skew_api`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_transform_skew_macro`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-lang --test compile_fail`：退出码 `0`，驱动 `1 passed / 0 failed`，全部 skew 合法/非法夹具与既有编译失败矩阵通过；仅出现既有测试夹具的 `unnecessary parentheses` 警告。
- `cargo test -p rgui-graphics-cpu --test cpu_renderer`：退出码 `0`，`16 passed / 0 failed`。
- `cargo test -p rgui-graphics-gpu --test gpu_backend`：退出码 `0`，`4 passed / 0 failed`，无 `GpuUnavailable` 或 `SKIP`。
- `cargo test -p rgui-runtime --test transform_skew`：退出码 `0`，`2 passed / 0 failed`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

本报告只声明上述已经实际执行的审查与专项验证；未将后续验证阶段的全 workspace 测试、文档契约测试、OpenSpec 校验、CPU/GPU 全工作区验证、规格同步或归档声称为已通过。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
