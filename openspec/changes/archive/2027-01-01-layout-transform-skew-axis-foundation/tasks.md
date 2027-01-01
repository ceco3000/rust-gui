# Tasks

## 1. 规格与测试先行

- [x] 1.1 通过 `spec_approved` 与 `plan_approved` 后再修改 Rust 源码；首次修改前加载 ECC `rust-patterns` 与 `rust-testing`，保持 T2 的 OpenSpec → Superpowers → ECC 路由
- [x] 1.2 先新增会失败的编译期与单元测试：`skewX`/`skewY` 单函数、1/2/8 项混合列表、空白/符号/小数/负零、重复声明、显式零与与 `skew` 等价断言，确认测试先红
- [x] 1.3 迁移 `rgui-lang/tests/ui/fail/style_transform_skew_x_alias.rs/.stderr`、`style_transform_skew_y_alias.rs/.stderr` 与 `style_transform_list_invalid_function.rs/.stderr` 为真正不支持的函数样本，并新增 `skewX`/`skewY` 非法语法拒绝矩阵

## 2. 编译期单轴切变解析

- [x] 2.1 在 `rgui-macros/src/css.rs` 的 `parse_transform_list` 白名单加入精确大小写 `skewX`/`skewY`，保持函数名与 `(` 紧邻、ASCII 空白分隔与 1 至 8 项容量
- [x] 2.2 在 `parse_transform` 中、通用 `skew` 别名错误之前增加精确 `skewX(`/`skewY(` 分支，新增单轴解析辅助函数并复用 `parse_transform_skew_angle`，要求恰好一个无逗号角度参数
- [x] 2.3 将 `skewX(a)` 展开为 `TransformSpec::Skew { x_degrees: a, y_degrees: 0.0 }`、`skewY(b)` 展开为 `TransformSpec::Skew { x_degrees: 0.0, y_degrees: b }`，确保单函数输出既有 `Transform::Skew`、列表项输出既有 `TransformFunction::Skew`
- [x] 2.4 为大小写变体、未知/错误函数名、空/多/尾随/双逗号参数、缺失间隔、其他单位、`calc()`/表达式/指数/非有限、嵌套/畸形括号、函数名与括号间空白、错误列表分隔与第 9 项提供含 `transform` 与 `skewX`/`skewY` 或列表语境的稳定诊断

## 3. 语义、元数据与管线回归

- [x] 3.1 验证 `skewX(a)` 与 `skew(a)`、`skew(a, 0)` 等价，`skewY(b)` 与 `skew(0, b)` 等价；覆盖 0/45/135/225/负数/小数/负零、周期角与 90° 有限钳制，确认不新增枚举变体或改变既有 `skew`
- [x] 3.2 覆盖 `skewX`/`skewY` 位于列表首/中/尾、与 translate/scale/rotate/skew/matrix 混合、顺序相关组合、整表单一 `T(origin) ∘ M ∘ T(-origin)` 与祖先 `parent ∘ own` 传播
- [x] 3.3 验证单个 `skewX`/`skewY` 的 `transform_list` 保序与旧 `skew_x_degrees`/`skew_y_degrees` 投影、任意列表旧字段回退、显式零保持 `Some` 与有效 transform 身份、仅原点不构成 transform，以及布局输入快照不变
- [x] 3.4 覆盖非奇异精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF，以及单轴与双轴/缩放/矩阵/列表/祖先组合奇异、近奇异、映射溢出时不可逆/不可见/无命令/不可命中/有限确定/无 panic
- [x] 3.5 回归 CPU/GPU 同一显示契约、无窗口交互、旧 `skew`/`matrix`/列表/`Clip` 与 GPU uniform/storage 基线，确认未新增后端分支、字段、依赖或 `unsafe`

## 4. ECC 审查与文档

- [x] 4.1 完成 ECC Rust 代码审查与 `security-review`，检查编译期解析边界、错误诊断、数值有限性、无运行期解析器与无 `unsafe`，记录并解决全部发现
- [x] 4.2 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.20`，准确记录 `skewX`/`skewY` 语法与映射、等价性、拒绝矩阵、夹具迁移、成熟库评估、真实证据与剩余非目标
- [x] 4.3 核对文档与规格不再把 `skewX`/`skewY` 描述为非法或未实现，同时保留大小写变体、非 `deg` 单位、`calc()`、三维、`matrix3d`、`clip-path`、动画、运行期解析、新依赖等边界

## 5. 验证、一致性与交付门禁

- [x] 5.1 运行 `openspec validate layout-transform-skew-axis-foundation --strict --no-interactive` 与 `openspec validate --specs --strict --json --no-interactive` 并记录实际结果
- [x] 5.2 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实输出与退出码
- [x] 5.3 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 执行 `cargo clean` 后重试，未通过不得声称完成或测试通过；GPU/CUDA 不可用时保持既有显式 `GpuUnavailable` 语义，不伪造通过
- [x] 5.4 记录命令、审查与证据，更新 OpenSpec `tasks.md` 与一致性检查；仅在 `delivery_approved` 后执行规格同步与归档，未经明确要求不提交、不推送
