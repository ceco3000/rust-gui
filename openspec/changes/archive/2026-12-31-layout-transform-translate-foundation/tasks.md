# Tasks

## 1. 类型、样式字段、级联与编译期语法

- [x] 1.1 在 `rgui-lang` 根模块新增并重导出 `Transform`，实现 `Transform::Translate { x: f32, y: f32 }` 及 `Debug + Clone + Copy + PartialEq`，确认既有 crate 边界与依赖方向不变
- [x] 1.2 在 `Style` 新增 `pub transform: Option<Transform>`，保持现有 `Default`/`Clone`/`PartialEq` 与所有既有字段兼容，并实现 `Style::apply_over` 的独立 `other.transform.or(self.transform)` 级联
- [x] 1.3 在 `LayoutNode` 新增公开归一化 `pub translate: Point`（缺省 `(0, 0)`），保持所有既有公开字段与布局入口签名不变
- [x] 1.4 扩展 `rgui-macros/src/css.rs`，编译期解析精确小写 `transform: translate(...)` 的一/两参数语法，支持可选符号、ASCII 数字、至多一个小数点、可选小写 `px`、ASCII 空白、重复声明取最后一次与 `-0.0` 归一化
- [x] 1.5 为 `transform` 声明补全属性语境诊断，拒绝 `rotate`/`scale`/`skew`/`transform-origin`、多函数、`none`、百分比、`calc`、表达式、科学计数法、`NaN`、`infinite`、超 f32、错误大小写、非法空格、空参数、额外逗号和畸形括号
- [x] 1.6 新增宏与样式测试，覆盖合法展开、非法诊断、级联独立性、缺省值与既有样式字段兼容性

## 2. 最终视觉平移、固定隔离与查询统一

- [x] 2.1 在布局最终视觉阶段累计祖先滚动、相对定位位移、粘性视觉位移以及祖先和自身 `translate`，使用确定顺序并保持正常流、尺寸、flex、margin、padding、`order` 与源树关系不变
- [x] 2.2 实现父 `translate` 向非固定后代传播与嵌套累计，确保 `Absolute` 非固定后代累计祖先 `translate` 但不改变绝对包含块、inset 求解、自动尺寸或滚动范围
- [x] 2.3 实现 `Position::Fixed` 边界对祖先滚动、相对位移、粘性视觉位移、继承 `translate` 与继承裁剪基准的重置，保留固定自身 `translate`、目标视口包含块与嵌套固定再次重置
- [x] 2.4 将 `translate` 纳入最终视觉 `border_box`/`content_box` 更新，保持 `clip_rect` 为唯一公开裁剪几何，并确保节点最终边框盒裁剪非固定后代、固定子树逃逸祖先裁剪
- [x] 2.5 确保 `clip_rect`、`visible`、`overflow_x`/`overflow_y`、粘性包含块与层叠元数据不因 `translate` 改变，移出有效区域不可见不可命中、移回恢复
- [x] 2.6 确保 `display_list` 与 `hit_test` 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，不重新解析样式或重算定位/滚动/裁剪

## 3. 测试矩阵

- [x] 3.1 宏与类型测试：`Transform` 根导入/构造/trait、`Style.transform` 缺省与级联、`style!` 单/双参数、符号/裸数字/小数/`px`/空白/重复声明与全部非法语法矩阵
- [x] 3.2 布局不变量测试：`translate` 不改变正常流、尺寸、兄弟、父尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动范围/偏移、粘性求解输入、绝对包含块与层叠顺序
- [x] 3.3 传播与定位组合测试：祖先传播、嵌套累计、相对/绝对非固定后代累计、粘性输入不受 `translate` 影响、滚动范围排除 `translate`、固定边界重置自身保留、嵌套固定隔离
- [x] 3.4 裁剪与查询测试：自身 `translate` 更新最终边框与内容盒、被裁后代保留完整几何、祖先最终边框裁剪非固定后代、固定逃逸、裁剪边距与逐轴溢出组合、`display_list`/`hit_test` 一致及移出/移回行为
- [x] 3.5 数值与确定性测试：`NaN`/无穷归零、有限极值钳制、`-0.0` 归零、零视口、极端嵌套与重复布局逐项一致，公开坐标有限、宽高非负且内容盒不越出边框盒
- [x] 3.6 双后端测试：CPU 与 GPU 消费同一 `DisplayList` 并在既有容差内一致，覆盖 `translate`、相对/绝对/固定/粘性/滚动/裁剪组合与旧零平移基线

## 4. 文档、审查与质量门禁

- [x] 4.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表，记录 `1.13`、受限静态 `translate` API/语法/语义与剩余非目标
- [x] 4.2 更新 `docs/verification.md`，记录真实执行的命令、结果、双后端证据与极端数值覆盖，移除“基础 `transform`/`translate` 完全未实现”的过期声明
- [x] 4.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 4.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate --strict --no-interactive` 与 `git diff --check`
- [x] 4.5 在交付门禁前完成一致性复核，更新任务状态、验证证据与审查记录，通过后再同步规格与归档
