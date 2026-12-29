# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 新增 `Position::{Static, Relative}`、`Inset::{Auto, Px(f32), Percent(f32)}` 与 `Style.position`/`top`/`right`/`bottom`/`left`，保持 `Default + Clone + PartialEq`，并更新 `Style::apply_over` 五字段逐项级联
- [x] 1.2 在 `rgui-lang/src/lib.rs` 重导出 `Position` 与 `Inset`，确认根模块导入、变体匹配、默认值与 `None` 保留语义
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `StyleSpec`、属性分派与宏展开，支持 `position: static|relative` 与四边 `auto`/有符号 px/百分比/裸数字，新增独立 inset 解析与编译期诊断，不复用或放宽 `parse_length` 的非负契约
- [x] 1.4 更新 `rgui-lang/tests/style_model.rs`、`rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/` 与 `rgui-lang/tests/ui/fail/`，覆盖合法值、级联矩阵、重复声明与编译失败诊断

## 2. 相对偏移解析与正常流不变量

- [x] 2.1 在 `rgui-lang/src/layout.rs` 的 `NormalizedStyle` 中归一化 `position` 与四边 inset，缺省位置为 `Static`，非有限 inset 归一化为零
- [x] 2.2 实现仅 `Relative` 生效的方向解析：`top` 向下、`bottom` 向上、`left` 向右、`right` 向左，支持负值反向；同轴 `top` 优先于 `bottom`、`left` 优先于 `right`，`Auto` 视为未指定
- [x] 2.3 实现包含块参照：非根节点横轴使用父节点正常流 `content_box` 宽度、纵轴使用其高度；根节点使用目标视口宽高；零尺寸包含块与百分比乘法安全归一化
- [x] 2.4 保持正常流求解不变：相对定位不得改变节点尺寸、兄弟位置、父容器尺寸、flex 换行/对齐/分配、`order`、节点 ID、父子关系与来源路径
- [x] 2.5 在 `LayoutNode` 增加公开 `position: Position` 与本地 `relative_offset: Point`；`Static` 时偏移恒为零，`Relative` 时只记录自身解析偏移而不包含祖先累计
- [x] 2.6 实现自身与祖先累计视觉平移：最终 `border_box`/`content_box` 平移自身及全部祖先偏移；后代正常流仍基于未平移的父内容盒排布，根节点相对偏移平移整棵树

## 3. 最终视觉几何、裁剪、显示与命中

- [x] 3.1 用最终视觉几何重算 clipping 阶段：视口保持固定，`clip_rect` 为目标视口与路径上全部 `Overflow::Hidden` 祖先最终 `border_box` 的正面积交集
- [x] 3.2 在最终视觉几何上重算 `visible`；完全移出视口或隐藏祖先裁剪区的节点保留完整视觉几何与关系但 `visible = false`，隐藏节点自身仍不裁剪自身
- [x] 3.3 确认 `LayoutTree::display_list` 按最终 `stacking_order` 升序、使用最终 `border_box` 与 `clip_rect` 输出可见节点，不重新解析样式或偏移
- [x] 3.4 确认 `LayoutTree::hit_test` 按最终 `stacking_order` 降序、同时检查最终 `clip_rect` 与 `border_box`，不重算偏移或裁剪
- [x] 3.5 确认相对定位不创建层叠上下文、不改变 `z_index`/`stacking_context`/`stacking_order`，并与现有正负/正常 `z-index` 规则独立组合
- [x] 3.6 更新内部 `synthetic_node` 与相关辅助构造，补齐新公开字段并保持既有命中与裁剪单测语义

## 4. 测试矩阵

- [x] 4.1 增加样式模型与级联测试，覆盖 `Position`/`Inset` 公共 API、重导出、默认值、五字段独立覆盖、显式 `Static`/`Auto` 覆盖与 `None` 保留
- [x] 4.2 增加 `style!` 通过与编译失败测试，覆盖 `static`/`relative`、`auto`、正负 px/百分比/裸数字、重复声明；非法关键字、单位、空白、大小写、非有限值、多小数点、指数与额外 token
- [x] 4.3 增加方向与优先级测试，覆盖四方向正负值、`top` 覆盖 `bottom`、`left` 覆盖 `right`、`Auto` 回退另一侧、无有效 inset 与 `Static` 忽略 inset
- [x] 4.4 增加百分比包含块测试，覆盖父级 `content_box` 宽高、根视口宽高、零尺寸包含块、父相对偏移不改变子百分比参照、flex 行/列与换行空间不因偏移重排
- [x] 4.5 增加正常流不变量测试，覆盖仅添加相对偏移时节点 ID、关系、来源路径、尺寸、兄弟位置、父矩形、flex 对齐/换行、`order` 与 `stacking_order` 不变
- [x] 4.6 增加祖先累计与元数据测试，覆盖父子同时偏移、静态中间节点继承累计、根节点偏移全树、`relative_offset` 仅本地偏移、`border_box`/`content_box` 最终视觉几何与 padding 内缩
- [x] 4.7 增加裁剪与查询测试，覆盖偏移越界、移出后移回、隐藏祖先平移后裁剪后代、后代越过隐藏边界、视口外隐藏祖先与视口内后代、零面积/边界接触、显示列表与命中共享最终几何
- [x] 4.8 增加层叠组合测试，覆盖相对定位不创建上下文、偏移不改变 `stacking_order`、重叠偏移节点与正负/正常 `z-index` 的显示及命中顺序
- [x] 4.9 增加数值安全与确定性测试，覆盖 `NaN`/无穷/极大有限 px 与百分比、负坐标合法、矩形有限且宽高非负、连续两次布局逐项一致
- [x] 4.10 运行既有 `320 x 200`、溢出裁剪、层叠上下文与垂直切片 CPU/GPU 双后端回归，并补充相对定位场景的双后端像素一致性验证

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/language-subset.md` 与 `docs/layout-geometry.md`，记录 `Position`/`Inset`、`style!` 语法、方向/优先级/包含块、正常流不变、最终视觉几何与裁剪/命中规则
- [x] 5.2 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`，记录已验证的相对定位基础、简化边界、未实现的绝对/固定/粘性定位及真实验证证据
- [x] 5.3 修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-relative-positioning-foundation --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新本任务清单后再同步规格与归档
