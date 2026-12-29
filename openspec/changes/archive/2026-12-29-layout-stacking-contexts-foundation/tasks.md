# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 新增 `ZIndex::{Auto, Integer(i32)}` 与 `Style.z_index: Option<ZIndex>`，保持 `Default + Clone + PartialEq`，并更新 `Style::apply_over` 逐字段级联
- [x] 1.2 在 `rgui-lang/src/lib.rs` 重导出 `ZIndex`，确认根模块导入、枚举匹配与 `Style::default().z_index` 缺省 `None`
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `StyleSpec`、`z-index` 属性分派与宏展开，支持 `auto` 与可选 `+`/`-` 的 `i32` 十进制整数，并给出非法值的 `z-index` 诊断
- [x] 1.4 更新 `rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/` 与 `rgui-lang/tests/ui/fail/`，覆盖合法值、级联矩阵、重复声明、极值与编译失败诊断

## 2. 层叠上下文与最终层叠顺序

- [x] 2.1 在 `rgui-lang/src/layout.rs` 的 `NormalizedStyle` 中归一化 `z_index`，并在 `LayoutNode` 增加公开 `z_index: ZIndex` 与 `stacking_context: bool`
- [x] 2.2 判定根始终为层叠上下文、非根仅显式整数为上下文，并确保 `Auto` 不创建上下文且不改变现有节点/几何字段
- [x] 2.3 在建树后按最近祖先层叠上下文收集成员，实现负整数、正常流、正整数三组排序及同组先序稳定决胜，并重写最终 `stacking_order`
- [x] 2.4 实现显式子上下文原子化与内部 `z-index` 不逃逸，确认 `Auto` 后代参与最近祖先上下文排序、`Integer(0)` 在正常流位置作为原子层输出
- [x] 2.5 确认根自身始终先输出且根 `z-index` 不影响子节点顺序，缺省全部 `Auto` 时最终 `stacking_order` 与原建树先序逐项一致
- [x] 2.6 确认 `z-index` 不改变 `border_box`、`content_box`、`clip_rect`、`visible`、父子关系、来源路径、节点 ID、flex 布局或 `order` 结果

## 3. 显示列表、命中与兼容基线

- [x] 3.1 确认 `LayoutTree::display_list` 仅按最终 `stacking_order` 升序绘制可见节点，且背景先于边框的既有命令结构不变
- [x] 3.2 确认 `LayoutTree::hit_test` 按最终 `stacking_order` 降序检查可见节点，仍同时验证 `clip_rect` 与 `border_box`，不重算样式或上下文
- [x] 3.3 更新 `rgui-lang/src/layout.rs` 内部 `synthetic_node` 构造，保持现有命中单元测试语义并覆盖透明节点仍可命中
- [x] 3.4 运行既有 `320 x 200` 场景、溢出裁剪场景与垂直切片 CPU/GPU 双后端回归，并为重叠 `z-index` 场景补充双后端像素一致性验证

## 4. 测试矩阵

- [x] 4.1 增加样式模型与级联测试，覆盖 `ZIndex` 公共 API、重导出、默认值、`Auto` 覆盖 `Integer`、`Integer` 覆盖 `Auto`、`None` 保留与 `i32` 极值
- [x] 4.2 增加 `style!` 通过与编译失败测试，覆盖 `auto`、正负整数、`+0`/`-0`、前导零、重复声明、空值、小数、指数、单位、错误大小写、关键字与溢出整数
- [x] 4.3 增加层叠上下文测试，覆盖根始终为上下文、根 `z-index` 不逃逸、非根整数（负/零/正）创建上下文、`Auto`/缺省不创建，以及 `LayoutNode` 查询字段
- [x] 4.4 增加分组与稳定性测试，覆盖负/正常/正三组顺序、负/正组按 `z-index` 升序、同值按先序、`Auto` 与 `Integer(0)` 正常流先序、上下文自身先于负后代
- [x] 4.5 增加原子性与不逃逸测试，覆盖显式子上下文内部极大 `z-index` 不越过外层兄弟、`Integer(0)` 原子层、非上下文 `Auto` 祖先的显式整数后代按最近祖先上下文排序
- [x] 4.6 增加不变量测试，覆盖同视图仅变更 `z-index` 时全部几何/裁剪/可见性/关系/ID/flex `order` 不变，高 `z-index` 仍被隐藏祖先与视口裁剪，flex `order` 不改变先序决胜
- [x] 4.7 增加显示列表与命中测试，覆盖最终顺序升序/降序一致、重叠负/正/正常节点、同值兄弟、透明节点、高 `z-index` 被裁节点不命中，以及缺省先序和 CPU/GPU 像素兼容

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/language-subset.md` 与 `docs/layout-geometry.md`，记录 `ZIndex`、`Style.z_index`、`style!` 语法、上下文规则、三组排序、原子性、简化边界与限制
- [x] 5.2 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`，准确记录已验证能力、剩余差距与真实命令/测试/渲染证据
- [x] 5.3 修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo run -p rgui-vertical-slice --example layout_viewports`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-stacking-contexts-foundation --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新本任务清单后再同步规格与归档
