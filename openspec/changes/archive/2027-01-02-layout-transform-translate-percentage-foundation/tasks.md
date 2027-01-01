# Tasks

## 1. 规格与门禁

- [x] 1.1 完成 OpenSpec 严格校验，记录 `spec_artifacts` 证据并通过 `spec_ready` 检查；请求 `spec_approved` 并在用户明确批准前不修改计划或源码
- [x] 1.2 规格获批后使用 Superpowers `writing-plans` 编写实施计划，记录 `plan_artifacts` 证据并通过 `plan_ready` 检查；请求 `plan_approved` 并在用户明确批准前不开始实现
- [x] 1.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，保持 T2 的 OpenSpec → Superpowers → ECC 路由，审查阶段加载 `security-review`

## 2. 测试先行与夹具复查

- [x] 2.1 先新增会失败的编译期与单元测试：`translate(10%, 20%)`、单参数 `translate(25%)`、`translateX(50%)`、`translateY(-25%)`、px/% 混合坐标、显式零、合法外围空白与负零，断言编译通过并产生 `Length::Px`/`Length::Percent` 精确字段与等价关系
- [x] 2.2 复查 `rgui-lang/tests/ui/` 的实际夹具；迁移或拆分 `style_transform_percent.rs` 中 `translate(10%, 20%)` 与 `style_transform_axis_functions_units.rs` 中 `translateX(10%)`，同步移除/更新对应 `.stderr`；保留 `translateY(10em)`、`scaleX(2px)`、`scaleY(50%)` 及其他非法单位继续失败，不虚构迁移
- [x] 2.3 新增完整拒绝矩阵：`scale`/`scaleX`/`scaleY`/`rotate`/`skew`/`skewX`/`skewY`/`matrix` 百分比继续失败；`translate` 系列的 `calc()`、其他单位、表达式、指数、非有限字面量、空/逗号/额外/尾随/双逗号参数、畸形括号、错误大小写、函数名与 `(` 间空白、数字与单位间非法空白、相邻函数无空白、逗号分隔函数与第 9 项继续失败，确认新增测试先红

## 3. 编译期解析与公开模型迁移

- [x] 3.1 在 `rgui-macros/src/css.rs` 扩展 `parse_translate_coordinate` 返回 `LengthSpec::{Px, Percent}`，无单位/紧邻 `px` 生成 `Px`、紧邻 `%` 生成 `Percent`，复用 `parse_transform_axis_argument` 的单参数严格边界，并保持 `scale`/角度/矩阵解析不接收 `%`
- [x] 3.2 将宏内部 `TransformSpec::Translate` 坐标迁移为 `LengthSpec`，生成 `Length::Px`/`Length::Percent` 的既有 `Transform::Translate`/`TransformFunction::Translate`；单参数 `translate`、`translateX`/`translateY` 未指定轴生成 `Length::Px(0.0)`；保留显式零、负零归正零与重复声明整体替换，不生成运行期解析器
- [x] 3.3 将 `rgui_lang::Transform::Translate` 与 `TransformFunction::Translate` 的 `x`/`y` 字段从 `f32` 迁移为既有 `Length`，更新 `EMPTY_TRANSFORM_FUNCTION`、`TransformList::new`、宏生成表达式、仓内全部构造器、模式匹配、示例与测试；不新增枚举变体、重复坐标类型或依赖
- [x] 3.4 实现并验证 signed 平移载荷归一：`Px`/`Percent` 的非有限值归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)`、负零归正零，保留 `Px`/`Percent` 身份，不在列表构造阶段解析或折叠百分比，不以非负布局长度规则处理负百分比

## 4. 最终边框盒解析、元数据与几何回归

- [x] 4.1 在布局视觉几何阶段、节点最终本地 `border_box` 与 `transform_origin` 已知后，用纯函数解析平移百分比：x 使用 `border_box.width`、y 使用 `border_box.height`；以 `f64` 计算 `base * percent / 100.0` 后按平移范围钳制、非有限归零、负零归正零；基准包含元素自身 border 与 padding，不使用 `content_box`、祖先、包含块或中间变换盒
- [x] 4.2 验证单个 `Transform::Translate` 解析后继续走直接平移等价路径；完整列表中每个 `Translate` 在原始位置使用同一最终本地 `border_box` 解析，严格保持 `F1 ∘ F2 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、后代 `parent ∘ own` 与 `translateX`/`translateY` 等价关系，不重排、不折叠、不去重
- [x] 4.3 验证 `LayoutNode.transform_list` 保存带 `Length` 身份和显式零项的规范化列表；`LayoutNode.translate: Point` 仅对单个 `Transform::Translate` 投影解析后的像素值（`Px` 直接、`Percent` 按最终本地 `border_box`），单元素列表、多函数列表及其他函数回退既有默认投影；`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)` 等保持 `Some` 与有效身份
- [x] 4.4 验证给祖先或节点添加、移除、重排或改变百分比平移、原点与列表时，正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订结果逐项不变，仅最终仿射、精确多边形、裁剪、显示与命中变化
- [x] 4.5 覆盖负百分比、零宽/零高、极端有限值、非有限程序化值、重复布局、混合 px/% 列表、祖先旋转/缩放、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、圆角/描边局部 SDF、CPU/GPU 同一显示契约与无窗口交互；确认不新增后端字段、分支、shader 布局、`unsafe` 或依赖

## 5. ECC 审查与文档

- [x] 5.1 完成 ECC Rust 代码审查与 `security-review`，检查公开 `Length` 字段迁移、编译期后缀解析无运行期回退、signed 归一、最终边框盒基准、数值有限性、列表/原点/祖先一致、无 `unsafe`、无新变体与依赖，记录并解决全部发现
- [x] 5.2 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.22`，准确记录百分比平移语法、`Length` 公开模型与源码迁移、自身 `border_box` 基准、解析时机、列表/原点/祖先、元数据/显式零、数值与几何、夹具迁移、成熟库评估、真实命令结果和剩余非目标
- [x] 5.3 核对文档不再把 `translate`/`translateX`/`translateY` 百分比列为非法或未实现，同时保留 `scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、`matrix3d`、三维/透视、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 tracing GC 等非目标边界

## 6. 验证、一致性与交付门禁

- [x] 6.1 运行 `openspec validate layout-transform-translate-percentage-foundation --strict --no-interactive` 与 `openspec validate --specs --strict --no-interactive`，记录实际结果
- [x] 6.2 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实输出与退出码
- [x] 6.3 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 执行 `cargo clean` 后重试，未通过不得声称完成或测试通过；GPU/CUDA 不可用时保持既有显式 `GpuUnavailable` 语义，不伪造通过
- [x] 6.4 记录命令、审查与证据，更新 OpenSpec `tasks.md` 与一致性检查；仅在 `delivery_approved` 后执行规格同步与归档，未经明确要求不提交、不推送
