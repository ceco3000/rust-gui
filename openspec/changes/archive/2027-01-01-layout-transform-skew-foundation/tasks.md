# Tasks

## 1. 公开几何、类型与编译期语法

- [x] 1.1 在 `rgui-graphics-core` 为 `Affine2D` 新增 `skew_degrees(x_degrees, y_degrees)`，实现 CSS 2×3 切变矩阵、`180deg` 等价切变角、0/45/90/135 精确规则、`f64` 中间精度、有限钳制与负零归一
- [x] 1.2 在 `rgui-lang` 扩展 `Transform::Skew { x_degrees, y_degrees }`、节点自身 `skew_x_degrees`/`skew_y_degrees` 与程序化非有限/极端值归一，保持既有派生和字段兼容
- [x] 1.3 在 `rgui-macros` 扩展 `TransformSpec::Skew` 与 `style!` 编译期解析，支持单/双参数严格小写 `skew(<angle>deg[, <angle>deg])`、负零归一、`skew(0deg)` 存在性与完整 `transform`/`skew` 诊断
- [x] 1.4 迁移既有 `style_transform_skew` 拒绝夹具：新增合法单/双参数与重复声明编译通过测试，并为裸数字、错误单位、百分比、`calc`、表达式、科学计数法、非有限值、错误大小写、空/缺失/尾随/双逗号、超过两参数、`skewX`/`skewY`、多函数、额外 token 与畸形括号保留或新增匹配 `transform`/`skew` 语境的 compile-fail 测试

## 2. 原心仿射、包含块与代理字段

- [x] 2.1 将布局归一化与 `own_visual_affine` 扩展到 `Transform::Skew`，以 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)` 构造自身仿射；保持 `Translate` 不读取原点、其余变换围绕本地未缩放 `transform_origin`
- [x] 2.2 在 `LayoutNode`/布局构建阶段记录自身 `skew_x_degrees`/`skew_y_degrees`，保持缺省 `0.0`、不累计祖先、不改变节点 ID/父子关系/`source_path`
- [x] 2.3 保持 `parent ∘ own` 传播，验证 skew 祖先影响后代最终位置、形状、裁剪与命中但不写回正常流、flex、尺寸、兄弟分配、滚动范围/偏移、粘性输入与绝对/固定未缩放包含块
- [x] 2.4 保持有效 transform 由原始 `Style.transform.is_some()` 判定：`skew(0deg)`/`skew(0deg, 0deg)` 建立原子层叠上下文和包含块候选，仅 `transform-origin` 不建立；固定边界继续按无有效 transform 祖先条件隔离

## 3. 精确几何、奇异矩阵与双后端管线

- [x] 3.1 验证/补齐布局可见性判定：非奇异 skew 使用精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB；奇异、近奇异或不可映射矩形的节点 `visible = false`
- [x] 3.2 验证显示列表跳过奇异 skew 命令，非奇异 skew 命令继续携带局部边框、局部圆角/描边、精确 `Clip` 与 `local_to_final`，不新增后端特异的 skew 分支或 GPU uniform/storage 布局变化
- [x] 3.3 验证 `hit_test` 严格按“精确 `clip_polygon` → 逆仿射 → 本地 `local_border_box`”，覆盖单轴/双轴非奇异 skew、负角度、精确边界、AABB 角外点与奇异节点不可命中
- [x] 3.4 验证 CPU/GPU 消费同一 skew 显示列表，在既有容差内输出一致的平行四边形、局部圆角/描边、准确裁剪边缘与透明区域；确认无窗口交互/事件重放消费同一最终几何与 `stacking_order`

## 4. 测试矩阵与数值安全

- [x] 4.1 `Affine2D` 单元测试：恒等 skew、单轴 X/Y、双轴、`after` 顺序、逆变换回映、行列式 `1 - tan(x) * tan(y)`、0/45/90/135 精确规则、周期角、非有限输入、负零、极端有限值、溢出映射与重复计算确定性
- [x] 4.2 布局测试：缺省/显式原点、单/双参数、`skew(0deg)` 自身上下文化、祖先 skew + translate/scale/rotate 组合、负角度、负缩放组合、后代多边形/裁剪精确交集、AABB 保守性
- [x] 4.3 布局隔离测试：skew 与 `transform-origin` 变化不改变正常流、flex、尺寸、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块、树关系与来源路径；固定节点仅在无有效 transform 祖先时隔离
- [x] 4.4 奇异与可见性测试：`skew(45deg, 45deg)`、`skew(30deg, 60deg)`、接近阈值双轴、零缩放与 `skew(90deg, 0deg)` 极端映射，断言公开几何有限、无 panic、`visible = false`、显示无命令、命中无结果、重复布局逐项一致
- [x] 4.5 回归 1.16 基线：无变换、translate、scale、rotate、精确仿射/凸裁剪、局部圆角/描边、GPU 半平面与命中结果不回归；对 `Style.transform == None` 与显式零 skew 区分包含块/层叠但保持单位视觉几何

## 5. 文档、审查、验证与交付门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.17`，移除 `skew` 未实现表述，保留 `skewX`/`skewY`/多函数/百分比/`calc`/三维/`clip-path` 等剩余非目标
- [x] 5.2 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决发现
- [x] 5.3 运行 `openspec validate layout-transform-skew-foundation --strict --no-interactive`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实命令输出与结果
- [x] 5.4 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 则执行 `cargo clean`，未通过前不得声称完成或测试通过
- [x] 5.5 更新本 `tasks.md` 与真实证据，完成一致性复核、同步规格与归档，并遵守 `spec_approved`、`plan_approved` 与 `delivery_approved` 门禁
