# Tasks

## 1. 规格与门禁

- [x] 1.1 完成 OpenSpec 严格校验，记录 `spec_artifacts` 证据并通过 `spec_ready` 检查；请求 `spec_approved` 并在用户明确批准前不修改源码
- [x] 1.2 规格获批后使用 Superpowers `writing-plans` 编写实施计划，记录 `plan_artifacts` 证据并通过 `plan_ready` 检查；请求 `plan_approved` 并在用户明确批准前不开始实现
- [x] 1.3 实施前加载 ECC `rust-patterns` 与 `rust-testing`，保持 T2 的 OpenSpec → Superpowers → ECC 路由，审查阶段加载 `security-review`

## 2. 测试先行与夹具复查

- [x] 2.1 先新增会失败的编译期与单元测试：`translateX`/`translateY`/`scaleX`/`scaleY` 单函数、1/2/8 项混合列表、空白/符号/小数/负零、重复声明、显式零与单位值、映射字段及与旧函数等价断言，确认测试先红
- [x] 2.2 复查 `rgui-lang/tests/ui/` 是否存在把 `translateX`/`translateY`/`scaleX`/`scaleY` 断言为非法的旧夹具；仅在确认存在时迁移并同步 `.stderr`，未发现时保留事实记录，不虚构迁移
- [x] 2.3 新增四个轴函数的非法语法拒绝矩阵，覆盖错误大小写、函数名与 `(` 间空白、空/逗号/额外/尾随/双逗号参数、`translateX/Y` 非 `px` 单位与百分比、`scaleX/Y` 带 `px` 或百分比、`calc()`、表达式、指数、非有限值、嵌套/畸形括号、无空白相邻函数、错误列表分隔与第 9 项

## 3. 编译期轴函数解析与映射

- [x] 3.1 在 `rgui-macros/src/css.rs` 的列表识别与 `parse_transform` 中先精确匹配 `translateX(`、`translateY(`、`scaleX(`、`scaleY(`，再处理通用 `translate(`/`scale(` 与大小写诊断，保持函数名紧邻 `(`、ASCII 空白分隔与 1 至 8 项容量
- [x] 3.2 复用 `parse_translate_coordinate` 解析 `translateX`/`translateY`，复用 `parse_plain_decimal` 解析 `scaleX`/`scaleY`，每个轴函数只接受恰好一个无逗号有限参数，不复制或另写数值规则
- [x] 3.3 展开 `translateX(a)` -> `TransformSpec::Translate { x: a, y: 0.0 }`、`translateY(b)` -> `Translate { x: 0.0, y: b }`、`scaleX(a)` -> `TransformSpec::Scale { x: a, y: 1.0 }`、`scaleY(b)` -> `Scale { x: 1.0, y: b }`，确保单函数输出既有 `Transform` 变体、列表项输出既有 `TransformFunction` 变体
- [x] 3.4 确保诊断包含 `transform` 与对应轴函数或列表分隔语境及具体原因，非法输入不生成降级样式、运行期解析回退或部分可执行代码

## 4. 语义、元数据与几何管线回归

- [x] 4.1 验证 `translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`，并锁定 `translateY(b) != translate(b)`、单参数 `scale(a)` 仍为 `(a, a)`、`scaleX(1)`/`scaleY(1)` 保持单位值与显式身份
- [x] 4.2 覆盖四个函数位于列表首/中/尾、与 translate/scale/rotate/skew/skewX/skewY/matrix 混合、顺序敏感组合、单个 Translate 直接平移等价路径、单个 Scale 与完整列表仅一次 `T(origin) ∘ M ∘ T(-origin)`、后代 `parent ∘ own` 及仅原点不构成 transform
- [x] 4.3 验证单个 Translate/Scale 的 `transform_list` 保序与旧字段投影、多函数列表保序与旧字段回退、显式 `translateX(0px)`/`translateY(0px)`/`scaleX(0)`/`scaleY(0)`/`scaleX(1)`/`scaleY(1)` 保持 `Some`，以及正常流、flex、滚动、粘性、相对/绝对/固定与包含块输入逐项不变
- [x] 4.4 验证平移非有限归零/有限钳制/负零归正零与缩放非有限归 `1.0`/有限钳制 `±1_000_000.0`/负零归正零；覆盖 `scaleX(0)`、`scaleY(0)` 与任意项或祖先组合后的零行列式、近奇异、映射溢出和退化，要求公开几何有限确定、`inverse()` 为 `None`、不可见、无显示命令、不可命中且无 panic
- [x] 4.5 覆盖非奇异精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF，以及 CPU/GPU 同一显示契约、无窗口交互、旧函数/列表/`Clip`/GPU uniform/storage 基线；确认未新增后端分支、字段、依赖、公开枚举变体或 `unsafe`

## 5. ECC 审查与文档

- [x] 5.1 完成 ECC Rust 代码审查与 `security-review`，检查解析分支顺序、错误诊断、数值有限性、无运行期解析器、无 `unsafe`、无新变体和依赖，记录并解决全部发现
- [x] 5.2 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.21`，准确记录四函数语法、映射、等价关系、单参数 `scale(a)` 不变、拒绝矩阵、列表/原点/祖先、元数据、数值/奇异、精确几何/双后端、夹具复查结论、成熟库评估、真实证据与剩余非目标
- [x] 5.3 核对文档不再把四个轴函数描述为非法或未实现，同时保留错误大小写、其他单位、`px` 与 `scale` 边界、百分比、`calc()`、`matrix3d`、三维/透视、`clip-path`、动画、运行期解析与新依赖等非目标

## 6. 验证、一致性与交付门禁

- [x] 6.1 运行 `openspec validate layout-transform-axis-functions-foundation --strict --no-interactive` 与 `openspec validate --specs --strict --json --no-interactive`，记录实际结果
- [x] 6.2 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实输出与退出码
- [x] 6.3 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 执行 `cargo clean` 后重试，未通过不得声称完成或测试通过；GPU/CUDA 不可用时保持既有显式 `GpuUnavailable` 语义，不伪造通过
- [x] 6.4 记录命令、审查与证据，更新 OpenSpec `tasks.md` 与一致性检查；仅在 `delivery_approved` 后执行规格同步与归档，未经明确要求不提交、不推送
