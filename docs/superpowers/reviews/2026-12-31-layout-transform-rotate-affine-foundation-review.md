# 受限二维通用仿射、rotate 与精确凸裁剪基础 ECC 审查报告

- 日期：2026-12-31
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T3 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：受限二维通用仿射、`rotate(<angle>deg)` 编译期语法、精确凸多边形裁剪、逆仿射命中、局部空间圆角/描边 SDF、CPU/GPU 共享半平面裁剪、奇异矩阵安全、运行时消费、测试矩阵与 `1.16` 文档
- 审查依据：ECC `rust-patterns`、`rust-testing`、`security-review`、工作区安全与依赖约束、真实日志 `/tmp/rgui-transform-rotate-verify-20270101-final2/`
- 复审对象：`layout-transform-rotate-affine-foundation` 的活动变更产物、实现、测试与文档

## 1. 审查范围

- `rgui-graphics-core/src/geometry.rs`、`rgui-graphics-core/src/display_list.rs`、`rgui-graphics-core/src/lib.rs`
- `rgui-graphics-core/tests/affine_convex.rs`、`rgui-graphics-core/tests/render_affine.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/src/style.rs`、`rgui-lang/src/layout.rs`、`rgui-lang/src/lib.rs`
- `rgui-lang/tests/style_rotate_affine_api.rs`、`style_transform_rotate_macro.rs`、`compile_fail` 及其合法/非法 UI 夹具
- `rgui-lang/tests/layout_transform_rotate_affine.rs`、`layout_transform_rotate_clipping.rs`、`layout_transform_rotate_containment.rs`、`layout_transform_rotate_display.rs`、`layout_transform_rotate_hit.rs`、`layout_transform_rotate_numeric.rs`
- `rgui-graphics-cpu/src/raster.rs`、`rgui-graphics-cpu/tests/cpu_renderer.rs`
- `rgui-graphics-gpu/src/lib.rs`、`rgui-graphics-gpu/src/shader.wgsl`、`rgui-graphics-gpu/tests/gpu_backend.rs`、`rgui-graphics-gpu/Cargo.toml`
- `rgui-runtime/tests/transform_rotate.rs`
- `apps/rgui-vertical-slice/tests/transform_rotate_render.rs`
- `tools/rgui-workspace-checks/tests/transform_rotate_docs.rs`
- `openspec/changes/layout-transform-rotate-affine-foundation/` 的提案、设计、`17` 份 delta specs 与任务清单
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 29 节

## 2. 关键审查结论

- **公开模型与所有权边界正确**：`rgui_graphics_core` 公开 `Affine2D { a, b, c, d, tx, ty }`、`ConvexPolygon` 与 `Clip { rect, polygon }`；`Clip` 仅派生 `Debug, Clone, PartialEq`，不实现 `Copy`，由 `compile_fail` 夹具验证误拷贝会被拒绝。`FillRect`/`StrokeRect` 的 `affine` 默认单位矩阵，`rgui_lang` 根模块重导出 `Affine2D` 与 `Point`，级联与既有 API 保持兼容。
- **编译期 rotate 语法受控**：`Transform::Rotate { degrees }` 仅由 `style!` 的严格小写 `rotate(<angle>deg)` 生成；宏只接受约定有限数字与 `deg`，拒绝裸数字、`rad`/`turn`、百分比、`calc()`、表达式、科学计数法、非有限值、错误大小写、多函数与额外 token。诊断保留属性语境，不引入运行期 CSS 解析器。
- **角度与矩阵归一化确定**：角度归一到 `(-180, 180]`，`0`、`±90`、`±180` 使用精确矩阵分量；程序化非有限角度返回单位矩阵。`Affine2D` 以 `f64` 做中间计算，写出 `f32` 前进行有限性检查与负零规范化，`MAX_AFFINE_COMPONENT = (f32::MAX / 4.0) as f64` 与相对奇异阈值约束极值和不可逆输入。
- **仿射传播与布局隔离一致**：`Translate` 不使用 `transform_origin`；`Scale`/`Rotate` 围绕未缩放本地 `transform_origin` 构造自身仿射。最终矩阵按 `parent ∘ own` 生成 `local_to_final` 与精确 `border_polygon`、`content_polygon`、`clip_polygon`；正常流、尺寸、flex、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块均不读取仿射，未发生布局写回或漂移。
- **精确裁剪与边距顺序正确**：`overflow-clip-margin` 先在未缩放本地边框盒上扩展，再随节点及祖先仿射变换；继承裁剪与逐轴裁剪使用精确凸多边形逐层求交。`Clip.rect`、`clip_rect`、`border_box` 与 `content_box` 仅作为精确多边形的保守 AABB/scissor；空交集与零面积结果保持一致不可见语义，禁止以 AABB 代替精确真值。
- **命中语义与显示/运行时一致**：`hit_test` 按有限点 → `visible` → 精确 `clip_polygon.contains` → 逆仿射成功 → 逆映射有限 → 半开本地边框盒执行；奇异矩阵、零缩放轴、空裁剪与零宽高不可命中。`display_list` 跳过不可见或不可逆节点，以局部矩形、局部圆角/描边、`local_to_final` 与精确 `Clip` 生成命令；显示列表、命中与无窗口运行时只消费最终真值，无独立近似或后端专属分支。
- **CPU/GPU 共享局部 SDF 与精确半平面**：CPU 在保守 AABB 内扫描、共享 `fill.affine.inverse()`、以精确半平面裁剪并在局部空间计算圆角/描边 SDF；GPU `UNIFORM_SIZE = 112`（7 个 `vec4`），通过 `@group(0) @binding(1) var<storage, read> clip_planes` 只读读取半平面，scissor 仅作保守优化。两条后端均使用同一逆仿射、半平面与局部 SDF 语义。
- **测试矩阵覆盖验收边界**：专项测试覆盖仿射单位/平移/缩放/旋转/`after` 顺序、逆失败、非有限/奇异/负零、`(-180, 180]` 回绕、原点与祖先传播、精确裁剪交集、边距本地先扩展、AABB 角误判回归、逆仿射命中、显示命令、局部半径/描边、负/零缩放、极值与确定性，以及 CPU/GPU 旋转场景一致性。
- **Rust 实现与安全红线**：保持工作区 `unsafe_code = "deny"` 与现有所有权/借用模式，无全局可变状态、无新增并发或 I/O；未新增 `unsafe`、crate、第三方依赖、反向 DAG 边、运行期 CSS/几何字符串解析器、JIT/VM/动态解释器或 tracing GC。唯一清单改动是对既有 `bytemuck` 启用 `derive` 特性，未引入新包或锁文件变化；未发现秘密或危险调用。
- **文档与规格一致**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 当前能力声明与 `1.16` 版本表、`docs/verification.md` 第 29 节均与实现一致；已批准且冻结的 `proposal.md`、`design.md` 与全部 delta specs 未被改写。
- **已知非目标保持明确**：本轮不是完整 CSS transform 实现；`skew`、多函数、百分比/`calc()`、三维变换、动画、完整固定包含块条件、其余层叠上下文、grid、增量布局与完整无障碍仍明确列为后续边界。

## 3. 测试与命令证据

补齐第 29 节前的首轮日志 `/tmp/rgui-transform-rotate-verify-20270101-final/` 中，23 条命令有 20 条退出码为 `0`，3 条仅因缺少 `## 29. 2026-12-31` 标题失败。补入该节后，在 `/tmp/rgui-transform-rotate-verify-20270101-final2/` 真实完整复跑；以下 23 条命令退出码均为 `0`：

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码警告；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`102` 个 test-result 分组，`532 passed / 0 failed / 0 ignored`，无 `GpuUnavailable`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`6` 个 test-result 分组合计 `10 passed / 0 failed`，依赖方向、CPU/GPU 渲染约束、运行期依赖约束与文档检查全部通过。
- `cargo test -p rgui-workspace-checks --test transform_rotate_docs`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-graphics-core --test affine_convex`：退出码 `0`，`10 passed / 0 failed`。
- `cargo test -p rgui-graphics-core --test render_affine`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_rotate_affine_api`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_transform_rotate_macro`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test compile_fail`：退出码 `0`，trybuild 驱动 `1 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_rotate_affine`：退出码 `0`，`3 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_rotate_clipping`：退出码 `0`，`5 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_rotate_containment`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_rotate_display`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_rotate_hit`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_transform_rotate_numeric`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-runtime --test transform_rotate`：退出码 `0`，`2 passed / 0 failed`。
- `cargo test -p rgui-vertical-slice --test transform_rotate_render -- --nocapture`：退出码 `0`，`1 passed / 0 failed`，日志真实打印 `rotated render max channel difference: 0`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，无 `GpuUnavailable`；日志未输出具体通道差数值，因此不将本命令泛化为最大通道差为 `0`。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`。
- `openspec validate layout-transform-rotate-affine-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-rotate-affine-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白或冲突标记问题。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：1.63 GiB（1755353088 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

## 4. 规格覆盖与结论

- 活动变更 `layout-transform-rotate-affine-foundation` 包含 `17` 份 delta specs，共 `235 Requirements / 166 Scenarios`，已通过严格 OpenSpec 校验；`tasks.md` 为 `23/24`，仅 `5.5`（一致性复核、主规格同步、归档与交付门禁）未勾选；Superpowers 计划为 `44/45`，仅最后记录证据与交付门禁步骤未勾选。
- 源码、宏、测试与文档覆盖公开 API 与 `Clip` 非 `Copy`、严格 `rotate(<angle>deg)` 编译期语法、角度归一化与精确 90/180 矩阵、`parent ∘ own` 与未缩放布局隔离、精确凸裁剪与空交集、`overflow-clip-margin` 本地先扩展、保守 AABB、逆仿射半开本地边框盒命中、奇异/零缩放安全、CPU/GPU 局部 SDF 与半平面、运行时消费最终真值、1.15 显式断言迁移及安全/依赖红线。
- 审查未发现未解决的实现、安全、数值、规格、测试或证据问题；`open_findings = 0`。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
