# Tasks

## 1. 规格与门禁

- [x] 1.1 完成 OpenSpec 严格校验，记录 `spec_artifacts` 证据并通过 `spec_ready` 检查；请求 `spec_approved` 并在用户明确批准前不修改计划或源码
- [x] 1.2 规格获批后使用 Superpowers `writing-plans` 编写实施计划，记录 `plan_artifacts` 证据并通过 `plan_ready` 检查；请求 `plan_approved` 并在用户明确批准前不开始实现
- [x] 1.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，保持 T2 的 OpenSpec → Superpowers → ECC 路由，审查阶段加载 `security-review`

## 2. 测试先行与夹具复查

- [x] 2.1 先新增会失败的编译期与单元测试：`transform-origin: 10% 20%`、`0% 50%`、`100% 100%`、`-12.5% +4px`、px/% 混合坐标、显式零、外围 ASCII 空白与负零，断言编译通过并产生精确 `TransformOrigin { x: Length, y: Length }` 字段、独立级联与最后声明覆盖
- [x] 2.2 复查 `rgui-lang/tests/ui/` 的实际夹具；迁移或拆分 `style_transform_origin_percent.rs` 中的 `10% 20px` 并同步处理对应 `.stderr`；保持 `style_transform_origin_property.rs`、`style_transform_origin_single_value.rs`、`style_transform_origin_three_values.rs`、`style_transform_origin_exponent.rs`、`style_transform_origin_expression.rs` 与 `style_transform_origin_unit.rs` 继续失败，不虚构迁移
- [x] 2.3 新增完整拒绝矩阵：`center`/`top`/`left` 关键字、空值、单值、三值及以上、`calc()`、其他单位、表达式、指数、非有限字面量、错误大小写/单位（`PX`/`Px`/`%%`）、数字与单位间空白、单位前导/尾随额外 token、缺失第二坐标及畸形标点均编译失败，确认新增测试先红

## 3. 编译期解析与公开模型迁移

- [x] 3.1 在 `rgui-macros/src/css.rs` 将 `TransformOriginSpec` 两轴迁移为 `LengthSpec::{Px, Percent}`，复用严格十进制与单位解析，支持无单位/紧邻小写 `px`/紧邻 `%` 两轴独立混合，保留恰好两个 ASCII 空白分隔参数及现有 `transform-origin` 参数/坐标诊断，不生成运行期解析器
- [x] 3.2 将宏展开从 `rgui_lang::Point::new` 迁移为 `rgui_lang::TransformOrigin` 与 `rgui_lang::Length::Px`/`Percent`，保持显式零、负零归正零、重复声明整体替换及其他 `transform` 函数规则不变
- [x] 3.3 在 `rgui-lang/src/style.rs` 新增并派生 `TransformOrigin { pub x: Length, pub y: Length }`，将 `Style.transform_origin` 从 `Option<Point>` 迁移为 `Option<TransformOrigin>`，从 `rgui_lang/src/lib.rs` 重导出；机械迁移仓内全部构造、模式匹配、宏展开、compile-pass 断言、布局测试与示例，不新增专用百分比枚举或重复坐标类型

## 4. 归一、最终边框盒解析与几何回归

- [x] 4.1 在布局规范化阶段对 `TransformOrigin` 两轴的 `Px`/`Percent` 载荷执行 signed 归一：非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归正零，保留单位身份且不提前折算百分比；`NormalizedStyle.transform_origin` 使用规范化后的 `Option<TransformOrigin>`
- [x] 4.2 在 `append_node` 最终本地 `border_box` 与规范化样式已知后，用纯函数解析原点到 `LayoutNode.transform_origin: Point`：x 使用 `border_box.width`、y 使用 `border_box.height`，`Percent` 以 `f64` 计算并钳制/非有限归零/负零归正零，基准含自身 border 与 padding、不使用 `content_box`/祖先/包含块/滚动/中间盒；允许负百分比和越界原点；`None` 保持中心解析，显式 `50% 50%`/显式零保留 `Some` 身份且仅原点不建立 `has_transform`
- [x] 4.3 验证单个 `Transform::Translate` 继续走不依赖原点的直接平移路径；单个 `Scale`/`Rotate`/`Skew`/`Matrix` 与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`；列表顺序、单元素列表、`translateX`/`translateY` 等价、后代 `parent ∘ own`、混合 px/% 平移与原点的同一最终边框盒基准均保持正确
- [x] 4.4 验证给节点或祖先添加、移除、改变百分比/像素原点或切换其单位时，正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订结果逐项不变，仅最终仿射、精确多边形、裁剪、显示与命中变化
- [x] 4.5 覆盖负百分比、零宽/零高、极端有限值、非有限程序化值、负零、重复布局、border/padding 基准、祖先旋转/缩放、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、圆角/描边局部 SDF、CPU/GPU 同一显示契约与无窗口交互；确认不新增后端字段、分支、shader 布局、`unsafe` 或依赖

## 5. ECC 审查与文档

- [x] 5.1 完成 ECC Rust 代码审查与 `security-review`，检查公开 `TransformOrigin` 字段迁移、编译期严格解析无运行期回退、signed 归一、最终边框盒基准、`f64` 有限性、显式零/缺省中心、单 Translate/列表/祖先单次原点、无 `unsafe`、无新枚举与依赖，记录并解决全部发现
- [x] 5.2 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.23`，准确记录百分比原点语法、`TransformOrigin` 公开模型与源码迁移、自身 `border_box` 基准、解析时机、显式零/缺省中心、单 Translate/列表/祖先、数值与几何、实际夹具迁移、成熟库评估、真实命令结果和剩余非目标
- [x] 5.3 核对文档不再把 `transform-origin` 百分比列为非法或未实现，同时保留 `center` 等关键字、单值简写、`calc()`、其他单位、`matrix3d`、三维/透视、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 tracing GC 等非目标边界

## 6. 验证、一致性与交付门禁

- [x] 6.1 运行 `openspec validate layout-transform-origin-percentage-foundation --strict --no-interactive` 与 `openspec validate --specs --strict --no-interactive`，记录实际结果
- [x] 6.2 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实输出与退出码
- [x] 6.3 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 执行 `cargo clean` 后重试，未通过不得声称完成或测试通过；GPU/CUDA 不可用时保持既有显式 `GpuUnavailable` 语义，不伪造通过
- [x] 6.4 记录命令、审查与证据，更新 OpenSpec `tasks.md` 与一致性检查；仅在 `delivery_approved` 后执行规格同步与归档，未经明确要求不提交、不推送
