# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 为 `Position` 增加 `Fixed`，保持 `Debug + Clone + Copy + PartialEq + Eq`、`Style` 字段、`Inset` 与 `Style::apply_over` 逐字段级联不变
- [x] 1.2 确认 `rgui-lang/src/lib.rs` 根模块重导出覆盖 `Position::Fixed`，并更新样式模型测试覆盖公开构造、匹配与显式 `Fixed` 覆盖
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `PositionSpec` 与 `position` 解析，接受大小写敏感的 `fixed` 并展开为 `rgui_lang::Position::Fixed`，继续拒绝 `sticky`、错误大小写、空值与额外 token
- [x] 1.4 更新 `rgui-lang/tests/style_macro.rs` 与 `rgui-lang/tests/ui/`：把 `style_invalid_position_fixed.rs` 改为合法通过用例，保留 `sticky` 等失败断言并核对诊断语境

## 2. 视口包含块、脱离正常流与固定定位求解

- [x] 2.1 在 `rgui-lang/src/layout.rs` 的 `NormalizedStyle` 中纳入 `Position::Fixed`，保持非有限 inset 归一化为数值零且保留已指定语义，并让 `relative_offset` 仅对 `Relative` 计算
- [x] 2.2 为布局遍历传递目标视口与绝对/固定包含块状态：`Position::Fixed` 始终以目标视口为包含块，忽略任何祖先定位；根节点固定同样使用视口
- [x] 2.3 在 `build_node` 与 `intrinsic_size` 中排除固定子节点：不参与 flex 行分组、`grow`/`shrink`、交叉轴拉伸、`order`、gap 计数、游标推进、父尺寸或固有尺寸贡献
- [x] 2.4 复用绝对定位确定性单轴 inset 求解实现固定节点横纵轴求解：自动拉伸、`min/max`、`box-sizing`、明确尺寸起始侧优先、单侧锚定、无侧默认与 `margin`，百分比全部参照目标视口
- [x] 2.5 在保持 `children`、`source_path`、节点 ID 与源先序确定的前提下，让固定节点求解与源顺序节点建树分离，保留直接父子关系与固定节点自身 `relative_offset == (0, 0)`
- [x] 2.6 让固定节点的正常流子节点基于其解析后 `content_box` 布局，并让固定节点成为后代绝对定位的最近定位祖先；确保固定节点自身不被祖先包含块反向影响

## 3. 最终几何、裁剪、相对偏移隔离、层叠与数值安全

- [x] 3.1 在最终视觉阶段隔离固定子树：固定节点及其子树不累计固定节点之上的祖先相对偏移，固定子树内部相对偏移正常累计；嵌套固定定位重新锚定视口并忽略中间祖先偏移
- [x] 3.2 实现固定子树裁剪重置：祖先 `Overflow::Hidden` 不裁剪固定节点及其固定子树；固定节点自身 `overflow: hidden` 仍裁剪正常流与绝对定位后代，但不裁剪后续固定定位后代
- [x] 3.3 将固定定位后的正常流 `border_box` 纳入最终视觉阶段，由最终 `border_box` 生成 `content_box`/`clip_rect`/`visible`，保持 `content_box` 为 padding 内缩且不越出边框盒
- [x] 3.4 确认 `LayoutTree::display_list` 与 `hit_test` 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`；固定节点移出/移回视口、隐藏固定祖先与嵌套固定后代行为一致
- [x] 3.5 确认 `position: fixed` 不自动创建层叠上下文，不改变 `z_index`/`stacking_context`/`stacking_order`，继续按根节点、显式整数 `z-index`、负/正常/正分组与同值源先序排序
- [x] 3.6 使用 `f64` 中间精度处理固定定位百分比乘法、拉伸空间、坐标求解、裁剪交集与视觉累计，钳制到 `MAX_LAYOUT_EXTENT`，保证零视口、极端 inset、极大偏移、嵌套固定与连续布局确定有限且不 panic

## 4. 测试矩阵

- [x] 4.1 增加样式模型与宏通过/失败测试，覆盖 `Position::Fixed` 公开 API、重导出、显式级联、`position: fixed` 展开、旧失败用例更新及 `sticky`/错误大小写编译失败
- [x] 4.2 增加视口包含块测试：固定节点在静态/相对/绝对/固定祖先内始终参照视口、根节点固定参照视口、祖先相对偏移与祖先隐藏裁剪不改变包含块、零尺寸视口百分比为零
- [x] 4.3 增加脱离正常流测试：固定节点不改变兄弟位置、父容器尺寸、flex 行分组、`grow`/`shrink`、`order`、gap 与父/自身固有尺寸，并保留直接父子、`source_path`、子顺序与节点身份确定性
- [x] 4.4 增加固定 inset 求解测试：四边锚定、同轴双指定自动拉伸、零下限、双指定明确尺寸起始侧优先、单侧锚定、无侧默认、`Auto` 回退、正负 px/百分比、`margin`、`min/max`、`box-sizing` 与零视口
- [x] 4.5 增加相对偏移隔离与嵌套测试：固定节点 `relative_offset` 恒零；固定子树不累计祖先偏移但累计内部偏移；嵌套固定重新以视口为包含块并忽略中间偏移；固定节点内容盒为绝对后代包含块
- [x] 4.6 增加裁剪与可见性测试：隐藏祖先不裁剪固定节点；固定节点自身 `overflow: hidden` 裁剪正常流/绝对后代但不裁剪后续固定后代；固定节点移出与移回视口；显示列表与命中共享最终几何
- [x] 4.7 增加层叠测试：固定定位不创建上下文、不改变 `z_index` 与同值源先序，与正负/正常 `z-index` 重叠时显示与命中仍由最终 `stacking_order` 决定
- [x] 4.8 增加数值安全测试：非有限 inset 作为已指定零参与求解、极大正负 px/百分比、拉伸空间溢出、祖先累计、零视口与连续两次布局确定性
- [x] 4.9 运行既有 `320 x 200`、相对定位、绝对定位、溢出裁剪、层叠上下文与垂直切片 CPU/GPU 回归，并新增固定定位场景的双后端像素一致性验证

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/architecture.md`，记录 `Position::Fixed`、`style!` 语法、视口包含块、复用单轴 inset 求解、脱离正常流、固定子树裁剪/偏移隔离、最终几何与限制，并修正已归档绝对定位变更的过期活动描述
- [x] 5.2 更新 `docs/framework-blueprint.md` 第 6.4 节、成熟度表与版本表至 `1.8`，并更新 `docs/verification.md`，记录真实验证证据及未实现的 sticky、完整 CSS 包含块、`transform`、滚动、grid、增量布局等边界
- [x] 5.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-fixed-positioning-foundation --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新本任务清单、验证证据与审查记录，通过后再同步规格与归档
