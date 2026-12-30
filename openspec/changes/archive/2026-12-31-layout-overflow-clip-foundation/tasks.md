# Tasks

## 1. 五变体、裁剪边距与编译期语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 将 `Overflow` 扩展为五变体并新增 `Style.overflow_clip_margin: Option<f32>`，保持既有 trait、默认 `None` 与其他样式字段契约
- [x] 1.2 在 `Style::apply_over` 中独立级联合并裁剪边距，确保 `overflow`/`overflow-x`/`overflow-y` 简写与长属性均不重置该字段
- [x] 1.3 扩展 `rgui-macros/src/css.rs`，大小写敏感解析第五关键字 `clip`，并新增 `overflow-clip-margin` 非负有限像素语法与属性语境诊断
- [x] 1.4 更新旧宏失败用例并新增合法/非法语法、重复声明、边距级联独立性与源码顺序折叠测试

## 2. Clip 与裁剪边距布局语义

- [x] 2.1 在 `LayoutNode` 公开归一化 `overflow_clip_margin`，将兼容 `overflow` 聚合优先级更新为 `Visible < Clip < Hidden < Auto < Scroll`，确保内部逻辑只读逐轴权威值
- [x] 2.2 实现 `Clip` 轴向静态裁剪与非滚动身份：只裁剪非固定后代、不裁剪自身、最大滚动范围恒为零，不进入滚动容器、粘性同轴滚动参考、滚轮查找或同步滚动键保留
- [x] 2.3 实现 `overflow-clip-margin` 仅扩展有效 `Clip` 轴的最终裁剪区间：向两端扩展、安全归一化/钳制、与视口及其他祖先逐轴求交，非 `Clip` 轴不扩展
- [x] 2.4 将 `Clip` 与扩展区间纳入嵌套裁剪、相对/绝对非固定后代、粘性裁剪、固定子树双轴重置与嵌套固定内部自有裁剪
- [x] 2.5 保持正常流、兄弟、父子关系、来源路径、节点身份、层叠顺序与被裁后代完整布局几何不变，并确保 `display_list` 与 `hit_test` 只消费最终 `clip_rect`

## 3. 测试矩阵

- [x] 3.1 样式与宏测试：五变体公开构造匹配、`Clip` 关键字与大写/畸形输入、边距默认与级联、简写不重置边距、裸数字/`px`/零值、负面非法语法
- [x] 3.2 静态裁剪测试：`Clip` 不滚动、忽略偏移、范围为零、不成为粘性滚动参考、不参与滚轮与同步留键，展示与 `Hidden` 行为共性和模式身份差异
- [x] 3.3 裁剪边距测试：`Clip` 双轴扩展、`Clip + Hidden`/`Visible`/`Scroll`/`Auto` 仅扩展 Clip 轴、零边距等价、嵌套扩展求交、与视口求交及空交集归一化
- [x] 3.4 定位组合测试：相对/绝对非固定后代被扩展区间裁剪、粘性节点受祖先 Clip 约束且不作为滚动参考、固定子树逃逸祖先 Clip/边距、固定内部 Clip 与嵌套固定重置
- [x] 3.5 运行时与查询测试：Clip 路径滚轮返回空消息且不改状态，`sync` 将改为仅 Clip/Hidden/Visible 的键移除，显示裁剪与命中一致，不可见节点无命令不可命中
- [x] 3.6 数值与双后端测试：负值/非有限/超限边距归一化、零视口与极端嵌套逐项确定有限、CPU/GPU 消费同一显示列表且在既有容差内一致且旧四变体基线不回归

## 4. 文档、审查与质量门禁

- [x] 4.1 更新 `docs/layout-geometry.md`、`docs/language-subset.md` 与 `docs/architecture.md`，记录五变体、Clip 静态语义、裁剪边距基础子集、兼容优先级与版本 `1.12`
- [x] 4.2 更新 `docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表与 `docs/verification.md`，记录实际验证命令、结果与双后端证据，移除 `overflow: clip` 未实现声明并保留非目标
- [x] 4.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 4.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate --strict --no-interactive` 与 `git diff --check` 并记录实际结果
- [x] 4.5 在交付门禁前完成一致性复核，更新任务状态、验证证据与审查记录，通过后再同步规格与归档
