# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 为 `Position` 增加 `Sticky`，保持 `Debug + Clone + Copy + PartialEq + Eq`、`Style` 字段、`Inset` 与逐字段 `apply_over` 级联不变
- [x] 1.2 确认 `rgui-lang/src/lib.rs` 根模块重导出覆盖 `Position::Sticky`，更新样式测试覆盖公开构造、匹配与显式 `Sticky` 覆盖
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `PositionSpec` 与 `position` 解析，接受大小写敏感的 `sticky` 并展开为 `rgui_lang::Position::Sticky`，继续拒绝错误大小写、空值与额外 token
- [x] 1.4 更新 `rgui-lang/tests/style_macro.rs`、宏单元测试与 UI 失败测试：把 `position: sticky` 改为合法通过用例，新增 `STICKY`、`sticky extra` 与未知关键字失败断言

## 2. 正常流与确定性粘性求解

- [x] 2.1 在 `NormalizedStyle` 中纳入 `Position::Sticky`，保持 inset 归一化规则与 `relative_offset` 仅服务 `Position::Relative`，确保粘性节点 `relative_offset == (0, 0)`
- [x] 2.2 确认粘性节点在 flex 行/列分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父尺寸与固有尺寸计算中与静态正常流一致，保留源树关系与节点身份
- [x] 2.3 在最终视觉阶段前逐轴求解粘性局部位移：同轴 `top`/`bottom`、`left`/`right` 优先级，百分比参照视口，零视口贡献为零，非有限 inset 归一化为已指定零
- [x] 2.4 实现父节点正常流 `content_box` 与视口共同约束的合法位移区间；根或无父节点使用视口；空区间与父尺寸小于节点时返回零位移
- [x] 2.5 实现最终视觉累计：相对偏移与粘性位移分开计算、祖先粘性位移向视觉后代传播、固定节点及其固定子树隔离固定节点之上的祖先视觉平移
- [x] 2.6 将 `Position::Sticky` 纳入最近定位祖先集合，确保绝对后代使用未移位的粘性正常流 `content_box` 求解，并在最终视觉阶段继承适用粘性位移

## 3. 裁剪、可见性、层叠、命中与数值安全

- [x] 3.1 确保粘性节点不重置祖先 `Overflow::Hidden` 裁剪基准；粘性容器自身隐藏裁剪使用最终视觉 `border_box` 裁剪后代，固定节点裁剪重置规则不变
- [x] 3.2 由最终 `border_box` 生成 `content_box`、`clip_rect` 与 `visible`，确保 `content_box` 为 padding 内缩且不越出边框盒、空交集归一化为确定空矩形
- [x] 3.3 确认 `Position::Sticky` 不自动创建层叠上下文、不改变 `z_index`/`stacking_context`/源先序排序，并与显式整数 `z-index` 独立组合
- [x] 3.4 确认 `LayoutTree::display_list` 与 `hit_test` 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`，粘性位移后的显示与命中一致
- [x] 3.5 使用 `f64` 中间精度与安全钳制处理粘性百分比、区间、累计与极端输入，保证零视口、极端 inset、父内容盒不足、嵌套粘性与重复布局确定有限且不 panic

## 4. 测试矩阵

- [x] 4.1 增加样式与宏测试：`Position::Sticky` 公开 API、重导出、级联、`position: sticky` 展开、错误大小写与额外 token 失败
- [x] 4.2 增加正常流不变量测试：粘性节点参与 flex 分组、`order`、`grow`/`shrink`、拉伸、gap、父尺寸与固有尺寸，不改变兄弟位置、正常流几何、`source_path` 与节点身份
- [x] 4.3 增加逐轴求解测试：`top`/`left` 与 `bottom`/`right`、同轴优先级、百分比、零视口、负值、`Auto`、非有限 inset、父内容盒约束、根节点视口约束、空区间零位移
- [x] 4.4 增加传播与包含块测试：嵌套粘性阈值使用未移位正常流、祖先粘性位移传播到正常流/相对/绝对后代、绝对包含块保持未移位、固定节点与固定子树隔离祖先相对与粘性位移
- [x] 4.5 增加裁剪与可见性测试：粘性节点受祖先隐藏裁剪、不重置裁剪基准、粘性容器自身隐藏裁剪使用最终边框盒、移动视口边界导致可见性变化
- [x] 4.6 增加层叠测试：粘性定位不创建上下文、不改变源先序、与正负 `z-index` 重叠时显示和命中一致
- [x] 4.7 增加数值安全与确定性测试：非有限 inset 作为已指定零、极端百分比与父盒尺寸、多个祖先位移累计、嵌套粘性、零视口与连续两次布局逐项一致
- [x] 4.8 运行既有 `320 x 200`、相对、绝对、固定、裁剪、层叠与垂直切片回归，并新增粘性场景的 CPU/GPU 双后端像素一致性验证

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/architecture.md`，记录 `Position::Sticky`、`style!` 语法、正常流参与、确定性求解、传播、绝对包含块、裁剪、层叠与限制
- [x] 5.2 更新 `docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度表与版本表至 `1.9`，并更新 `docs/verification.md`，记录真实验证证据与仍未实现的滚动、完整 CSS sticky、`transform`、grid、增量布局等边界
- [x] 5.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-sticky-positioning-foundation --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新本任务清单、验证证据与审查记录，通过后再同步规格与归档
