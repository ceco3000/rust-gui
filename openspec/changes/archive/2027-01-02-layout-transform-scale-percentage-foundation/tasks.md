# Tasks

## 1. 规格与门禁

- [x] 1.1 完成 OpenSpec 严格校验，记录 `spec_artifacts` 证据并通过 `spec_ready` 检查；请求 `spec_approved` 并在用户明确批准前不修改计划或源码
- [x] 1.2 规格获批后使用 Superpowers `writing-plans` 编写实施计划，记录 `plan_artifacts` 证据并通过 `plan_ready` 检查；请求 `plan_approved` 并在用户明确批准前不开始实现
- [x] 1.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，保持 T2 的 OpenSpec → Superpowers → ECC 路由，审查阶段加载 `security-review`

## 2. 测试先行与夹具复查

- [x] 2.1 先新增会失败的编译期与公开值测试：`scale(50%)`、`scale(50%, 2)`、`scale(2, -25%)`、`scale(50%, 150%)`、`scaleX(50%)`、`scaleY(-100%)`、`scale(-0%)`、带合法外围 ASCII 空白、百分比/无单位混合与 1/2/8 项列表，断言编译通过并展开为精确 `Transform::Scale`/`TransformFunction::Scale` 的 `f32` 比例、缺省轴为 `1.0`、显式 `Some` 身份保留
- [x] 2.2 新增百分比与无单位等价测试：断言 `scale(p%)`、`scaleX(p%)`、`scaleY(p%)` 的公开 `Style` 分别与 `scale(p / 100)`、`scaleX(p / 100)`、`scaleY(p / 100)` 完全相等，负零归正零；确认不新增 `ScaleValue`、枚举变体、`Length` 缩放字段、运行期解析器或公开字段迁移
- [x] 2.3 复查并迁移实际 UI 夹具：`style_transform_scale_percent.rs` 的 `scale(50%)`、`style_transform_axis_functions_units.rs` 的 `scaleY(50%)` 与 `style_transform_translate_percent_invalid_units.rs` 的 `scale(50%)`/`scaleY(50%)` 迁出失败断言或转为通过并同步 `.stderr`；保留 `style_transform_scale_unit.rs`（`scale(1px)`）、`scaleX(2px)`、`scaleX(2em)`、`scaleY(-1.5deg)`、非法平移单位、指数、表达式、额外 token、非有限、溢出、空参数及 `rotate`/`skew`/`matrix` 百分比继续失败，不虚构迁移
- [x] 2.4 新增拒绝矩阵测试：`scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(50 % )`/`scale(50 %)`、`scale(%50)`、`scale(50%%)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、空参数、尾随/多参数、嵌套括号、错误函数大小写、函数间无分隔与第 9 项均编译失败并保持 `transform`/函数语境，确认新增测试先红

## 3. 编译期百分比缩放解析与展开

- [x] 3.1 在 `rgui-macros/src/css.rs` 为 `scale`/`scaleX`/`scaleY` 整理统一参数解析：每个参数独立接受严格有限十进制无单位值或紧邻小写 `%` 的百分比，继续拒绝 `px` 与其他单位；保留 `scale(a)` 双轴同值、`scale(a, b)` 分轴、`scaleX` 未指定 y 为 `1.0` 与 `scaleY` 未指定 x 为 `1.0` 的映射
- [x] 3.2 在过程宏编译期以 `f64` 将百分比点数除以 `100.0` 后折回有限 `f32` 比例，负零归 `+0.0`，仅生成 `Transform::Scale`/`TransformFunction::Scale` 的 `f32` 字面量；不提前钳制上限，不生成字符串、`ScaleValue`、运行期解析器或单位转换回退
- [x] 3.3 保持 `Transform`/`TransformFunction`/`Style`/`TransformList` 公开字段、派生、独立级联、最后声明覆盖、1 至 8 项容量与顺序不变；确认 `scale(100%)`/`scale(0%)` 等显式值保留 `Some` 身份且不影响其他 `transform` 函数规则

## 4. 几何、命中与双后端回归

- [x] 4.1 验证 `scale(50%)`、`scaleX(50%)`、`scaleY(-100%)`、混合参数与含百分比缩放的列表分别与无单位等价值产生相同公开 `transform_list`、`local_to_final`、精确 `border_polygon`/`content_polygon`；覆盖缺省/像素/百分比/混合 `transform-origin`、px/% 平移、旋转、切变与矩阵组合
- [x] 4.2 验证单个 `Scale` 与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`，单 `Translate` 直接路径、祖先 `parent ∘ own` 不变；添加、移除或切换百分比/无单位缩放写法不改变正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订
- [x] 4.3 覆盖 `0%`/`scaleX(0%)`/`scaleY(0%)` 奇异、负百分比反射、极端有限比例与程序化非有限载荷归一、重复布局确定性；验证精确 `clip_polygon` 与保守 AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部圆角/描边 SDF、`stacking_order`，奇异/反射无 AABB 误判
- [x] 4.4 运行 CPU 与 GPU 同一显示列表回归（含百分比缩放、原点、列表、裁剪、圆角/描边与不可逆命令）及无窗口交互验证，确认两端在既有容差内一致、不可逆命令不可命中、`GpuUnavailable` 语义不伪造，且不新增后端字段、分支、shader 布局、`unsafe` 或依赖

## 5. ECC 审查与文档

- [x] 5.1 完成 ECC Rust 代码审查与 `security-review`，检查缩放单位矩阵仅接受无单位/`%`、拒绝 `px`、`f64` 到 `f32` 折算有限性与负零、公开 `f32` 模型兼容、归一顺序、显式身份、无运行期解析、无新依赖与无 `unsafe`，记录并解决全部发现
- [x] 5.2 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.24`，准确记录缩放无单位/`%` 语法、编译期 `f64` 折算、公开 `f32` 模型与源码身份取舍、归一顺序、显式零/单位、原点/列表/祖先、奇异/反射、精确几何/命中/CPU+GPU、实际夹具迁移、成熟库评估、真实命令结果和剩余非目标
- [x] 5.3 核对文档不再把 `scale`/`scaleX`/`scaleY` 百分比列为非法或未实现，同时明确 `px`、`calc()`、其他函数百分比、`ScaleValue` 源码身份、三维/透视、`matrix3d`、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 tracing GC 等非目标边界

## 6. 验证、一致性与交付门禁

- [x] 6.1 运行 `openspec validate layout-transform-scale-percentage-foundation --strict --no-interactive` 与 `openspec validate --specs --strict --no-interactive`，记录实际结果
- [x] 6.2 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实输出与退出码
- [x] 6.3 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 执行 `cargo clean` 后重试，未通过不得声称完成或测试通过；GPU/CUDA 不可用时保持既有显式 `GpuUnavailable` 语义，不伪造通过
- [x] 6.4 记录命令、审查与证据，更新 OpenSpec `tasks.md` 与一致性检查；仅在 `delivery_approved` 后执行规格同步与归档，未经明确要求不提交、不推送
