# Tasks

## 1. 公开列表模型与编译期语法

- [x] 1.1 在 `rgui-lang` 新增并重导出 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定容量 `TransformList`、`TransformListError`，实现安全程序化构造（拒绝空列表与超过 8 项）、`len`/`is_empty`/`as_slice`、既有一致归一及 `Debug + Clone + Copy + PartialEq`
- [x] 1.2 在 `rgui-lang` 扩展 `Transform::List(TransformList)`，保留既有四变体字段和 `Style.transform: Option<Transform>`，同步 workspace 内全部穷尽匹配与构造点并验证单函数展开保持旧变体
- [x] 1.3 在 `rgui-macros` 将 `style!` 的 `transform` 解析扩展为 1 至 8 个函数的空白分隔列表：复用既有函数参数解析，强制函数间 ASCII 空白，拒绝逗号/相邻括号分隔、嵌套 `calc()`、空项/尾随/双逗号、错误括号/额外 token、大小写/单位/数量/非有限值与 `skewX`/`skewY`，单函数展开旧变体、多函数展开 `Transform::List`
- [x] 1.4 迁移并扩展宏测试：覆盖 1/2/8 项合法组合、混合四函数、重复声明最后一次整体替换、显式零/单位列表与完整 9 项超限及畸形空白/括号/逗号/参数拒绝矩阵，断言诊断含 `transform` 与对应函数语境

## 2. 列表仿射顺序、原点与布局元数据

- [x] 2.1 在布局归一化与自身仿射计算中支持 `Transform::List`：从 `Affine2D::IDENTITY` 开始按顺序执行 `acc = acc.after(function)`，验证 `F1 F2 ... Fn = F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点
- [x] 2.2 对整个列表只应用一次 `T(origin) ∘ list ∘ T(-origin)`，保持单函数既有 Translate 原点忽略等价结果与 Scale/Rotate/Skew 原心语义，并保持 `local_to_final = parent ∘ own`
- [x] 2.3 在 `LayoutNode` 新增仅记录自身规范化的 `transform_list: Option<TransformList>`；无 transform 为 `None`，单函数成为单元素 `Some`，列表保留顺序/单位项；恰一项时旧标量字段沿用 1.17 规则，多函数时回退 `(0,0)`/`(1,1)`/`0`/`0`/`0`
- [x] 2.4 保持有效 transform、原子层叠上下文、绝对/固定包含块候选严格由原始 `Style.transform.is_some()` 判定，覆盖 `Transform::List` 与显式单位/全零列表；验证列表和原点不写回正常流、flex、尺寸、兄弟、滚动范围/偏移、粘性、相对偏移或未缩放包含块

## 3. 精确几何、奇异列表与双后端管线

- [x] 3.1 验证非奇异列表输出有限精确 `local_to_final`、`border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，`overflow-clip-margin` 先本地扩展再随完整列表变换，`visible` 仅依据精确正面积交集、正本地尺寸与非奇异仿射
- [x] 3.2 验证列表中单项奇异、组合后奇异/近奇异、非有限映射或退化多边形时公开几何有限且确定、`inverse()` 为 `None`、`visible = false`、无 panic；显示列表跳过该节点，`hit_test` 不可命中，重复布局逐项一致
- [x] 3.3 验证 `hit_test` 按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”，覆盖混合 translate/scale/rotate/skew 顺序、负缩放、非均匀缩放、AABB 角外点与精确边界
- [x] 3.4 验证显示命令继续携带局部几何与单一最终仿射，局部圆角/描边 SDF 随列表变形；CPU/GPU 消费同一显示列表并在既有容差内输出一致裁剪、形状与透明区域，不新增后端特定列表分支、GPU uniform/storage 字段或 shader 布局变化

## 4. 回归矩阵与数值安全

- [x] 4.1 API 单元测试：`TransformList` 空/1/2/8/9 项、切片访问与顺序、`Copy`/`PartialEq`、各函数非有限/极端/负零归一、显式单位列表、单函数与程序化单元素列表兼容
- [x] 4.2 几何与布局测试：`translate rotate` 对比 `rotate translate`、混合四函数、负角度/负缩放、显式与缺省原点、祖先列表传播、列表/组合奇异、`transform_list` 与旧字段默认投影、有效 transform/包含块与布局输入快照
- [x] 4.3 显示、命中与双后端测试：列表非奇异精确凸裁剪/圆角/描边、AABB 角外不误命中、奇异无命令不可命中、无窗口交互与事件重放消费同一最终几何、CPU/GPU 在既有容差内一致
- [x] 4.4 1.17 全量回归：无变换及单函数 translate/scale/rotate/skew、原心与祖先传播、局部 SDF、精确裁剪、命中、`Clip` 仅 `Clone`、`Clip::new(rect)`、GPU uniform/storage 兼容与旧无变换/单函数基线不回归

## 5. 文档、审查、验证与交付门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.18`，记录列表语法与上限、顺序/原点、公开模型、元数据、成熟库评估、夹具迁移和全部剩余非目标
- [x] 5.2 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决发现
- [x] 5.3 运行 `openspec validate layout-transform-list-foundation --strict --no-interactive`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1` 与 `git diff --check`，记录真实命令输出与结果
- [x] 5.4 运行 `scripts/check-target-size.sh` 并记录结果；若超过 5 GB 则执行 `cargo clean`，未通过前不得声称完成或测试通过
- [x] 5.5 更新本 `tasks.md` 与真实证据，完成一致性复核、同步规格与归档，并遵守 `spec_approved`、`plan_approved` 与 `delivery_approved` 门禁
