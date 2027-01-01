# Tasks

## 1. 公开矩阵模型与编译期语法

- [x] 1.1 在 `rgui-lang` 为 `Transform` 与 `TransformFunction` 新增 `Matrix { a, b, c, d, tx, ty }`，保持既有变体/字段、重导出与 `Debug + Clone + Copy + PartialEq`，同步 workspace 全部穷尽匹配与构造点
- [x] 1.2 在 `rgui-lang` 实现矩阵分量归一：有限值钳制到 `±(f32::MAX / 4.0)`，`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`，负零归正零；`TransformList` 保持 1 至 8 项容量、顺序与 `Matrix` 列表项，拒绝空及第 9 项
- [x] 1.3 在 `rgui-macros` 扩展 `TransformSpec` 与 `parse_transform`，严格解析小写 `matrix(a, b, c, d, tx, ty)`：恰好六个有限十进制参数，允许可选符号/小数与参数外围 ASCII 空白，拒绝单位/百分比/`calc`/指数/非有限值/错误参数与括号/额外 token/大写/`matrix3d`
- [x] 1.4 在宏展开中区分单矩阵 `Transform::Matrix` 与列表项 `TransformFunction::Matrix`，保持旧单函数展开兼容、列表空白分隔与 8 项上限，并补充含 `transform`/`matrix` 语境的编译通过/失败测试

## 2. 矩阵仿射、原点与布局元数据

- [x] 2.1 在布局归一化与 `transform_function_affine` 中把 `Matrix` 映射为 `Affine2D { a, b, c, d, tx, ty }`，验证 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty` 及 `f64` 中间精度、负零、极端值归一
- [x] 2.2 保持列表累积 `acc = acc.after(function)` 的 `F1 ∘ ... ∘ Fn` 顺序，覆盖 `matrix` 位于列表首、中、尾与旧四函数混合；验证矩阵与 `translate` 不同顺序产生符合各自组合公式的结果
- [x] 2.3 让单个 `Transform::Matrix` 与含矩阵列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，保留单个 `Translate` 等价路径与 `local_to_final = parent ∘ own`，覆盖缺省/显式原点、反射与祖先矩阵传播
- [x] 2.4 在 `LayoutNode.transform_list` 保留单矩阵与列表中矩阵项的顺序；单矩阵及所有 `List` 旧标量字段回退 `(0,0)`/`(1,1)`/`0`/`0`/`0`；有效 transform、原子层叠上下文与包含块候选覆盖显式单位/零矩阵并保持布局求解隔离

## 3. 精确几何、奇异矩阵与双后端管线

- [x] 3.1 验证非奇异矩阵输出精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，`overflow-clip-margin` 先本地扩展再随矩阵变换，`visible` 仅依据精确正面积交集、正本地尺寸与非奇异最终仿射
- [x] 3.2 验证零行列式、近奇异阈值、极端映射溢出及与列表/祖先组合后不可逆时公开几何有限确定、`inverse()` 为 `None`、`visible = false`、无 panic；显示跳过命令且 `hit_test` 不命中，重复布局逐项一致
- [x] 3.3 验证 `hit_test` 按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”，覆盖矩阵反射、切变、非均匀缩放、AABB 角外区域与精确边界
- [x] 3.4 验证显示命令继续携带局部几何与单一最终仿射，局部圆角/描边 SDF 随矩阵变形；CPU/GPU 消费同一显示列表并在既有容差内输出一致裁剪、形状与透明区域，不新增后端矩阵分支、GPU uniform/storage 字段或 shader 布局变化

## 4. 回归矩阵与数值安全

- [x] 4.1 API 单元测试：矩阵变体字段与派生、`TransformList` 含矩阵的 1/2/8/9 项边界、顺序与显式单位/零矩阵、非有限/极端/负零归一、单矩阵与程序化单元素列表、旧四函数与 `List` 兼容
- [x] 4.2 几何与布局测试：矩阵映射公式、两种 `matrix`/`translate` 顺序、混合旧函数、缺省/显式原点、祖先矩阵传播、单矩阵/列表/祖先奇异、`transform_list` 与旧字段投影、有效 transform/包含块与布局输入快照
- [x] 4.3 显示、命中与双后端测试：非奇异矩阵精确凸裁剪/圆角/描边、AABB 角外不误命中、奇异/零行列式/溢出无命令不可命中、无窗口交互与事件重放消费同一最终几何、CPU/GPU 既有容差一致
- [x] 4.4 1.18 全量回归：无变换、单函数 translate/scale/rotate/skew、无序列表/有序列表、原心与祖先传播、精确裁剪、局部 SDF、命中、`Clip` 仅 `Clone`、`Clip::new(rect)`、GPU uniform/storage 兼容与旧基线不回归

## 5. 文档、审查、验证与交付门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.19`，记录 `matrix` 六参数语法、公开模型、归一化、原点/顺序、节点元数据、成熟库评估、夹具迁移与全部剩余非目标
- [x] 5.2 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决发现
- [x] 5.3 运行 `openspec validate layout-transform-matrix-foundation --strict --no-interactive`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实命令输出与结果
- [x] 5.4 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 则执行 `cargo clean`，未通过前不得声称完成或测试通过
- [x] 5.5 更新本 `tasks.md` 与真实证据，完成一致性复核、同步规格与归档，并遵守 `spec_approved`、`plan_approved` 与 `delivery_approved` 门禁
