# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 为 `Position` 增加 `Absolute`，保持 `Debug + Clone + Copy + PartialEq + Eq`、`Style` 字段、`Inset` 与 `Style::apply_over` 逐字段级联不变
- [x] 1.2 确认 `rgui-lang/src/lib.rs` 根模块重导出覆盖 `Position::Absolute`，并更新样式模型测试覆盖公开构造、匹配与显式 `Absolute` 覆盖
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `PositionSpec` 与 `position` 解析，接受大小写敏感的 `absolute` 并展开为 `rgui_lang::Position::Absolute`，继续拒绝 `fixed`/`sticky`、错误大小写、空值与额外 token
- [x] 1.4 更新 `rgui-lang/tests/style_macro.rs` 与 `rgui-lang/tests/ui/`：把 `style_invalid_position_absolute.rs` 改为合法通过用例，新增 `fixed`/`sticky` 等失败断言并核对诊断语境

## 2. 包含块、脱离正常流与绝对定位求解

- [x] 2.1 在 `rgui-lang/src/layout.rs` 的 `NormalizedStyle` 中保持 `Position::Absolute` 归一化、非有限 inset 数值零且仍保留已指定语义，并让 `relative_offset` 仅对 `Relative` 计算
- [x] 2.2 为布局遍历分离父内容盒与 `absolute_containing_block`：最近 `Relative`/`Absolute` 祖先使用其正常流 `content_box`，静态节点不建立包含块，无定位祖先或根节点使用目标视口
- [x] 2.3 在 `build_node` 与 `intrinsic_size` 中排除绝对子节点：不参与 flex 行分组、`grow`/`shrink`、交叉轴拉伸、gap 计数、游标推进、父尺寸或固有尺寸贡献
- [x] 2.4 实现绝对定位横纵轴求解：两侧指定且自动尺寸时拉伸并以零为下限；两侧指定且有明确尺寸时起始侧优先；单侧锚定时使用对应起始/终点边；无侧指定时落在包含块起始边并计入 `margin`；复用 `box-sizing`、`min/max` 与百分比包含块规则
- [x] 2.5 在保持 `children`、`source_path`、节点 ID 与源先序确定的前提下，把绝对子节点矩形求解与源顺序节点建树分开处理，避免绝对节点后置导致身份或顺序漂移
- [x] 2.6 让绝对节点自身 `relative_offset` 为零，子节点按该绝对节点解析后的正常流 `content_box` 布局；确保相对祖先偏移通过最终视觉累计带动正常流与绝对后代，且绝对节点可作为后代绝对节点的最近定位祖先

## 3. 最终几何、裁剪、层叠与数值安全

- [x] 3.1 将绝对定位后的正常流 `border_box` 纳入既有最终视觉阶段，由自身与祖先相对偏移累计生成最终 `border_box`/`content_box`，保持 `content_box` 为 padding 内缩且不越出边框盒
- [x] 3.2 确认隐藏祖先继续以最终 `border_box` 裁剪绝对后代、目标视口保持固定，完全移出裁剪区时保留几何但 `visible = false`
- [x] 3.3 确认 `LayoutTree::display_list` 与 `hit_test` 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`
- [x] 3.4 确认 `position: absolute` 不自动创建层叠上下文，不改变 `z_index`/`stacking_context`/`stacking_order`，继续按根节点、显式整数 `z-index`、负/正常/正分组与同值源先序排序
- [x] 3.5 使用 `f64` 中间精度处理百分比乘法、拉伸空间、坐标求解与视觉累计，钳制到 `MAX_LAYOUT_EXTENT`，保证负坐标允许但全部最终几何有限、宽高非负

## 4. 测试矩阵

- [x] 4.1 增加样式模型与宏通过/失败测试，覆盖 `Position::Absolute` 公开 API、重导出、显式级联、`position: absolute` 展开、旧失败用例更新及 `fixed`/`sticky` 编译失败
- [x] 4.2 增加包含块测试：最近相对/绝对祖先、静态中间节点不建立包含块、根或无定位祖先回退视口、零尺寸包含块、隐藏/不可见祖先不改变包含块
- [x] 4.3 增加脱离正常流测试：绝对节点不改变兄弟位置、父容器尺寸、flex 行分组、`grow`/`shrink`、gap 与父/自身固有尺寸，并保留直接父子、`source_path`、子顺序与节点身份确定性
- [x] 4.4 增加 inset 求解测试：四边锚定、同轴双指定自动拉伸、零下限、双指定明确尺寸起始侧优先、单侧锚定、无侧默认、`Auto` 回退、正负 px/百分比、`margin`、`min/max` 与零包含块
- [x] 4.5 增加后代与嵌套测试：绝对节点 `relative_offset` 恒零；正常流后代百分比尺寸、inset、gap 使用绝对节点内容盒；绝对节点内嵌绝对节点；相对祖先偏移带动正常流与绝对后代且不重复累计
- [x] 4.6 增加最终几何与查询测试：隐藏祖先裁剪绝对后代、视口外绝对节点保留几何且不可见、移回后恢复、显示列表与命中共享最终几何
- [x] 4.7 增加层叠测试：绝对定位不创建上下文、不改变 `z_index` 与同值源先序，与正负/正常 `z-index` 重叠时显示与命中仍由最终 `stacking_order` 决定
- [x] 4.8 增加数值安全测试：非有限 inset 作为已指定零参与求解、极大正负 px/百分比、拉伸空间溢出、祖先累计与连续两次布局确定性
- [x] 4.9 运行既有 `320 x 200`、相对定位、溢出裁剪、层叠上下文与垂直切片 CPU/GPU 回归，并新增绝对定位场景的双后端像素一致性验证

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/architecture.md`，记录 `Position::Absolute`、`style!` 语法、包含块、简化 inset 求解、脱离正常流、最终几何与限制
- [x] 5.2 更新 `docs/framework-blueprint.md` 第 6.4 节、成熟度表与版本表至 `1.7`，并更新 `docs/verification.md`，记录真实验证证据及未实现的固定/粘性定位、完整包含块、`transform`、滚动、grid、增量布局等边界
- [x] 5.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-absolute-positioning-foundation --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新本任务清单、验证证据与审查记录，通过后再同步规格与归档
