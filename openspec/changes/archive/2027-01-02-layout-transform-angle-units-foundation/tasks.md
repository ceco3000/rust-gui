# Tasks

## 1. 规格与门禁

- [x] 1.1 完成 OpenSpec 严格校验，记录 `spec_artifacts` 证据并通过 `spec_ready` 检查；请求 `spec_approved` 并在用户明确批准前不修改计划或源码
- [x] 1.2 规格获批后使用 Superpowers `writing-plans` 编写实施计划，记录 `plan_artifacts` 证据并通过 `plan_ready` 检查；请求 `plan_approved` 并在用户明确批准前不开始实现
- [x] 1.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，保持 T2 的 OpenSpec → Superpowers → ECC 路由，审查阶段加载 `security-review`

## 2. 测试先行与夹具复查

- [x] 2.1 先新增会失败的编译期与公开值测试：`rotate`/`skew`/`skewX`/`skewY` 的 `deg`、`rad`、`grad`、`turn`、负号、包裹 ASCII 空白、负零、混合单位双轴 `skew`、混合单位列表，断言编译通过并展开为精确有限 `f32` 度值、未指定轴为 `0.0`、显式 `Some` 与列表顺序保留
- [x] 2.2 新增单位换算与既有语义测试：验证 `rad = n * 180 / PI`、`grad = n * 0.9`、`turn = n * 360` 的 `f64` 中间换算到有限 `f32`、负零归 `+0.0`、结果不可表示为有限 `f32` 时编译失败；验证 `rotate(1turn)`/`rotate(0.5turn)`/`rotate(-0.25turn)` 与等价度数的 `(-180, 180]` 归一及特殊角规则一致，`skew`/`skewX`/`skewY` 保持既有存储角钳制与 `skew_degrees` 周期/特殊角规则
- [x] 2.3 验证 `skewX(a)` 与 `skew(a, 0)`、`skewY(b)` 与 `skew(0, b)` 的公开 `Style`、`transform_list` 与最终几何等价，`skewX`/`skewY` 未指定轴精确为 `0.0`，`Transform::Rotate`/`Transform::Skew` 与 `TransformFunction` 字段类型/派生不变
- [x] 2.4 复查并迁移实际 UI 夹具：`style_transform_rotate_rad.rs`、`style_transform_rotate_turn.rs`、`style_transform_skew_rad.rs`、`style_transform_skew_turn.rs`、`style_transform_skew_grad.rs` 与 `style_transform_skew_axis_units.rs` 中确认变为合法的角度行迁出失败断言或转为通过并同步 `.stderr`；保留裸数字、`%`、错误大小写、数值/单位间空白、`calc()`、表达式、指数、非有限、畸形括号/标点、错误参数数量、无空白相邻函数、函数间逗号与第 9 项继续失败，不虚构迁移
- [x] 2.5 新增拒绝矩阵测试：`rotate(10)`、`rotate(10%)`、`rotate(1e2rad)`、`rotate(calc(1rad))`、`rotate(1 rad)`、`rotate(1RAD)`、`rotate(1radx)`、`rotate(NaN deg)`、空/双参数/尾随逗号/嵌套括号；`skew`、`skewX`、`skewY` 同类非法单位/数值/参数/分隔；`scale`/`scaleX`/`scaleY` 传入 `deg`/`rad`/`grad`/`turn`；`matrix` 与 `transform-origin` 角度单位均编译失败并保持 `transform`/函数语境，确认新增测试先红

## 3. 编译期角度单位解析与展开

- [x] 3.1 在 `rgui-macros/src/css.rs` 为 `rotate`、`skew`、`skewX`、`skewY` 整理共享角度解析：每个角度参数严格接受有限十进制值紧邻严格小写 `deg`/`rad`/`grad`/`turn`，外围 ASCII 空白可忽略，执行 `f64` 换算并转有限 `f32`，负零归 `+0.0`，溢出/不可表示/非有限输入编译失败，保留具体函数语境诊断
- [x] 3.2 使 `rotate`、`skew`、`skewX`、`skewY` 仅生成既有 `Transform::Rotate`/`Skew` 与 `TransformFunction::Rotate`/`Skew` 的 `f32` 度字面量；保持 `skew(a)`/`skew(a, b)`、`skewX(a)`→`skew(a, 0)`、`skewY(b)`→`skew(0, b)` 映射与未指定轴 `0.0`，不生成单位类型、字符串、运行期解析器或额外公开变体
- [x] 3.3 保持 `Transform`/`TransformFunction`/`Style`/`TransformList` 公开字段、派生、独立级联、最后声明覆盖、1 至 8 项容量与顺序不变；确认 `rotate` 的既有 `(-180, 180]` 归一和 `skew` 的既有钳制未被宏提前或改写，`scale`/`translate`/`matrix`/`transform-origin` 解析路径不接收角度单位

## 4. 几何、命中与双后端回归

- [x] 4.1 验证 `rotate`、`skew`、`skewX`、`skewY` 的四单位写法分别与等价 `deg` 写法产生相同公开 `transform_list`、`local_to_final`、精确 `border_polygon`/`content_polygon`；覆盖混合单位列表、顺序差异、缺省/像素/百分比/混合 `transform-origin`、平移/缩放/旋转/切变/矩阵组合与祖先传播
- [x] 4.2 验证单个旋转/切变与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`，单 `Translate` 直接路径、祖先 `parent ∘ own` 不变；添加、移除或切换角度单位写法不改变正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订
- [x] 4.3 覆盖 `rotate(0turn)`/`rotate(1turn)`/负单位角、`skew(45deg, 45deg)`/`skew(50grad, 50grad)`、接近奇异阈值、零缩放/奇异矩阵/列表组合、极端有限角与溢出导致的不可逆，验证公开几何有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中；验证精确 `clip_polygon`、保守 AABB、`overflow-clip-margin`、逆仿射命中与局部圆角/描边 SDF、`stacking_order`
- [x] 4.4 运行 CPU 与 GPU 同一显示列表回归（含四单位旋转/切变、单轴切变、混合列表、原点、裁剪、圆角/描边与不可逆命令）及无窗口交互验证，确认两端在既有容差内一致、不可逆命令不可命中、`GpuUnavailable` 语义不伪造，且不新增后端字段、分支、shader 布局、`unsafe` 或依赖

## 5. ECC 审查与文档

- [x] 5.1 完成 ECC Rust 代码审查与 `security-review`，检查角度单位矩阵仅接受有限十进制紧邻严格小写 `deg`/`rad`/`grad`/`turn`、拒绝裸数字/`%`/其他单位/大小写/空白/表达式/非有限、`f64` 到 `f32` 换算有限性与负零、公开 `f32` 模型兼容、旋转/切变归一、`skewX`/`skewY` 等价、无运行期解析、无新依赖与无 `unsafe`，记录并解决全部发现
- [x] 5.2 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.25`，准确记录四单位语法、编译期 `f64` 到 `f32` 换算、公开 `f32` 度模型与源码身份取舍、旋转/切变归一顺序、单轴等价、列表/原点/祖先、奇异/反射、精确几何/命中/CPU+GPU、实际夹具迁移、成熟库评估、真实命令结果和剩余非目标
- [x] 5.3 核对文档不再把合法角度单位列为非法或未实现，同时明确裸数字、`%`、错误大小写、单位空白、`calc()`、表达式/指数、`scale` 角度单位、`matrix3d`、三维/透视、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 tracing GC 等非目标边界

## 6. 验证、一致性与交付门禁

- [x] 6.1 运行 `openspec validate layout-transform-angle-units-foundation --strict --no-interactive` 与 `openspec validate --specs --strict --no-interactive`，记录实际结果
- [x] 6.2 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实输出与退出码
- [x] 6.3 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 执行 `cargo clean` 后重试，未通过不得声称完成或测试通过；GPU/CUDA 不可用时保持既有显式 `GpuUnavailable` 语义，不伪造通过
- [x] 6.4 记录命令、审查与证据，更新 OpenSpec `tasks.md` 与一致性检查；仅在 `delivery_approved` 后执行规格同步与归档，未经明确要求不提交、不推送
