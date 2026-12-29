# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 新增 `Overflow::{Visible, Hidden}` 与 `Style.overflow: Option<Overflow>`，保持 `Default + Clone + PartialEq`，并更新 `Style::apply_over` 逐字段级联
- [x] 1.2 在 `rgui-lang/src/lib.rs` 重导出 `Overflow`，确认根模块导入、枚举匹配与 `Style::default()` 缺省 `None` 可用
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `StyleSpec`、属性分派与宏展开，支持 `overflow: visible|hidden`，并拒绝空值、未知关键字、带单位值与分轴属性
- [x] 1.4 更新 `rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/` 与 `rgui-lang/tests/ui/fail/`，覆盖合法值、重复声明、非法值与编译失败诊断

## 2. 有效裁剪传播与嵌套裁剪区

- [x] 2.1 在 `rgui-lang/src/layout.rs` 中把目标视口作为根的祖先有效裁剪，并将 `NormalizedStyle::overflow` 缺省解析为 `Overflow::Visible`
- [x] 2.2 调整 `LayoutBuilder::build_node`/`append_node` 计算每节点 `clip_rect`、`visible`，先计算节点自身有效裁剪，再为子节点传递隐藏祖先裁剪上下文
- [x] 2.3 实现隐藏祖先裁剪盒与继承裁剪的 `border_box` 交集，确保 `Hidden` 只裁剪后代、不裁剪自身，且 `padding`/`border_width` 不改变裁剪盒
- [x] 2.4 实现无正面积交集与非正面积视口的空裁剪归一化，保证所有 `clip_rect` 有限、宽高非负且重复计算确定一致
- [x] 2.5 保持被裁节点完整 `border_box`、`content_box`、父子关系、来源路径、层叠顺序与布局求解不变，仅通过 `visible = false` 排除绘制与命中

## 3. 共享几何与兼容基线

- [x] 3.1 确认 `LayoutTree::display_list` 仅为可见节点生成命令，所有命令的 `Clip` 等于节点 `clip_rect`，且不重新推算祖先裁剪
- [x] 3.2 确认 `LayoutTree::hit_test` 忽略不可见节点，并同时检查有效 `clip_rect` 与 `border_box`，与显示列表消费同一份布局树几何
- [x] 3.3 确认 `overflow: None` 与 `Overflow::Visible` 不改变既有视口裁剪、布局坐标、显示列表、命中、组件或垂直切片行为
- [x] 3.4 运行既有 `320 x 200` 场景与 CPU/GPU 双后端一致性回归，确认新增裁剪场景继续消费同一显示列表且像素基线无变化

## 4. 测试矩阵

- [x] 4.1 增加样式模型与级联测试，覆盖 `Overflow` 公开 API、重导出、默认值、`Visible`/`Hidden` 显式覆盖与 `None` 保留
- [x] 4.2 增加 `style!` 通过与编译失败测试，覆盖两个合法关键字、重复声明、空值、未知值、带单位值与 `overflow-x`/`overflow-y`
- [x] 4.3 增加单层裁剪测试，覆盖隐藏节点自身仍绘制和可命中、后代部分越界、后代完全越界、透明与带边框/背景节点，以及完整布局几何保留
- [x] 4.4 增加嵌套隐藏祖先、视口裁剪组合、边界接触、零面积盒子与空视口测试，断言逐层交集、确定空矩形、无负尺寸、无 `NaN`/无穷、无 panic
- [x] 4.5 增加盒模型近似与布局不变性测试，覆盖 `padding`、`border_width` 以及同视图仅切换 `overflow` 时几何/层级/层叠顺序完全一致
- [x] 4.6 增加显示列表与命中共源测试，覆盖裁剪区内外命中、被裁节点无绘制命令、命令 `Clip` 与节点 `clip_rect` 一致、缺省可见回归

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/language-subset.md` 与 `docs/layout-geometry.md`，记录 `Overflow`、`Style.overflow`、`style!` 语法、后代裁剪、`border_box` 近似、空裁剪与限制
- [x] 5.2 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`，准确记录已验证能力、剩余差距与实际命令/测试/渲染证据
- [x] 5.3 修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo run -p rgui-vertical-slice --example layout_viewports`、`openspec validate layout-overflow-clipping-foundation --strict --no-interactive`、`git diff --check` 与依赖元数据检查并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新本任务清单后再同步规格与归档
