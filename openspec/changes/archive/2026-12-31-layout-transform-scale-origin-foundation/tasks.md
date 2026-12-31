# Tasks

## 1. 公开模型与编译期语法

- [x] 1.1 在 `rgui-lang` 根模块重导出 `Point`，扩展 `Transform` 为 `Translate`/`Scale` 并保持 `Debug + Clone + Copy + PartialEq`，新增 `Style.transform_origin` 与独立 `apply_over` 级联
- [x] 1.2 为 `LayoutNode` 新增公开 `translate`、`scale`、`transform_origin` 归一化字段并保持既有字段、入口与缺省兼容
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 编译期 `scale(s)` / `scale(sx, sy)` 与 `transform-origin: <x> <y>` 解析，落实重复声明取最后、`-0.0` 归零与严格语法拒绝
- [x] 1.4 为 `scale` 与 `transform-origin` 补全属性语境诊断，拒绝单位/百分比/关键字/表达式/科学计数法/非有限值/错误 token 与错误参数个数
- [x] 1.5 新增宏与样式测试，覆盖合法展开、非法语法矩阵、级联独立性与既有字段兼容

## 2. 最终视觉缩放、传播与查询

- [x] 2.1 在 `apply_visual_geometry` 中按规格实现未缩放基准、解析原点、自身变换与祖先逆序变换链，精确处理滚动、相对、粘性、平移、缩放与固定条件隔离
- [x] 2.2 实现轴对齐矩形端点归一化、负缩放反射、零缩放不可见不可命中与 `content_box` 派生，保持正常流/滚动/粘性/包含块不写回
- [x] 2.3 将缩放纳入祖先最终裁剪与本地先扩展后缩放的 `overflow-clip-margin` 计算，保持单个 `clip_rect`、条件固定与逐轴裁剪语义
- [x] 2.4 确保 `Scale`/`Transform::Scale` 参与有效 transform 候选、原子层叠上下文与包含块选择，而 `transform_origin` 单独存在不触发有效 transform
- [x] 2.5 确保 `display_list`、`hit_test` 与无窗口交互运行时只消费最终缩放几何和 `stacking_order`，不新增通用仿射绘制命令或后端分支

## 3. 测试矩阵

- [x] 3.1 宏/样式测试：`scale` 单/双参数、符号/小数/空白/重复声明、`transform-origin` 裸数字与 `px`、拒绝百分比/关键字/单位/表达式/科学计数法及非有限值
- [x] 3.2 原点与组合测试：缺省中心原点、显式原点、平移不受原点影响、自身先变换后祖先链、多祖先缩放乘法、负缩放与零缩放
- [x] 3.3 传播与不变量测试：父缩放影响后代位置/尺寸/相对/粘性/滚动后位置，正常流/尺寸/flex/margin/padding/源树/滚动范围/粘性输入/包含块保持未缩放
- [x] 3.4 裁剪与查询测试：缩放祖先最终边框裁剪、逐轴求交、`overflow-clip-margin` 先本地扩展再缩放、条件固定、负缩放/零缩放可见性与点击、显示/命中/重放一致
- [x] 3.5 数值与确定性测试：`Scale` 非有限值归 `1.0`、极端值钳制、`transform_origin` 非有限值归 `0.0`、`-0.0` 归零、`MAX_LAYOUT_EXTENT`、零视口、极端嵌套与重复布局逐项一致
- [x] 3.6 双后端测试：CPU 与 GPU 消费同一 `DisplayList` 并在既有容差内一致，覆盖 1.15 缩放/原点/裁剪/定位/滚动/粘性/交互组合与旧基线

## 4. 文档、审查与质量门禁

- [x] 4.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至版本 `1.15`
- [x] 4.2 文档明确 `scale`/`transform-origin` 语法、轴对齐组合顺序、未缩放布局/滚动/包含块、裁剪边距先扩展后缩放、零/负缩放与剩余非目标
- [x] 4.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决发现
- [x] 4.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-transform-scale-origin-foundation --strict --no-interactive` 与 `git diff --check`
- [x] 4.5 在交付门禁前完成一致性复核，更新任务状态、真实验证证据与审查记录，通过后再同步规格与归档
