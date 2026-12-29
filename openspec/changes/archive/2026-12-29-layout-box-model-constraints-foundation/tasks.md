# Tasks

## 1. 公开长度类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 增加 `Length::{Px(f32), Percent(f32)}`、`BoxSizing::{BorderBox, ContentBox}`，并将 `gap`、`width`、`height`、四向 `min/max` 改为 `Option<Length>`，新增 `row_gap`、`column_gap`、`box_sizing`
- [x] 1.2 在 `rgui-lang/src/lib.rs` 重导出 `Length` 与 `BoxSizing`，保持 `Style` 的 `Default + Clone + PartialEq`
- [x] 1.3 更新 `Style::apply_over`，确保新字段与改造字段逐字段级联，显式 `Px(0)`/`Percent(0)`/`ContentBox` 可覆盖旧值，`gap` 与具体轴字段互不清除
- [x] 1.4 扩展 `rgui-macros/src/css.rs` 的 `StyleSpec` 与长度解析，支持像素/百分比静态值和 `box-sizing`、`row-gap`、`column-gap`，继续在编译期拒绝非法单位、负数、溢出与受限属性百分比
- [x] 1.5 更新 `rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/` 与 `rgui-lang/tests/ui/fail/`，覆盖全部合法值与非法诊断，并迁移直接构造 `Style` 长度字段的测试与组件调用方到 `Length::Px`

## 2. 长度解析、百分比包含块与 `box-sizing`

- [x] 2.1 在 `rgui-lang/src/layout.rs` 增加长度归一化、百分比解析与有限钳制辅助函数，区分像素值、确定包含块百分比与无包含块测得的未解析百分比
- [x] 2.2 为根节点建立目标视口包含块，为子项建立直接父容器同物理轴内容盒包含块，确保行方向与列方向下宽度/高度百分比均按物理轴解析
- [x] 2.3 实现 `BorderBox`/`ContentBox` 显式尺寸转换、自动尺寸兼容路径、`min/max` 边框盒约束及最终 `content_box` padding 内缩；保持 `flex-basis: Px` 既有边框盒基值与 `border_width` 仅绘制语义
- [x] 2.4 扩展 `intrinsic_size`：无确定包含块时百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束；按物理轴使用 `column_gap`/`row_gap` 回退 `gap` 并保留旧公式形状
- [x] 2.5 统一使用 `f64` 中间量与 `MAX_LAYOUT_EXTENT` 钳制，覆盖 `NaN`、无穷、负数、超百分比、过量 padding、零尺寸包含块与极大值，确保无 panic、无溢出且有界终止

## 3. 独立行/列间距与多行 flex 求解

- [x] 3.1 在 `NormalizedStyle` 中解析物理 `row_gap` 与 `column_gap`，落实“具体轴字段优先、未声明回退 `gap`、均未设置则为 0”且不受规则声明顺序影响
- [x] 3.2 在 `build_flex_lines` 中按方向使用解析后的主轴间距进行贪心换行，`Row` 使用 `column_gap`，`Column` 使用 `row_gap`
- [x] 3.3 让 `resolve_flex_main`、`justify-content` 额外间隙与主轴光标推进使用解析后的主轴间距，覆盖空子项、单子项与端点不加间距
- [x] 3.4 让 `align-content` 交叉自由空间、行间基础间距、行盒分布与交叉轴光标使用解析后的交叉间距，`Row` 使用 `row_gap`，`Column` 使用 `column_gap`
- [x] 3.5 保持 `align-self`/`align-items` stretch、`wrap-reverse`、`order` 与 `flex-basis`/grow/shrink 交互语义，不因新间距或百分比尺寸破坏既有有限数值回退

## 4. 共享几何、兼容基线与跨后端一致性

- [x] 4.1 确认最终 `border_box` 仍进入现有 `append_node`/`build_node` 链路，`content_box`、`visible`、`clip_rect`、`stacking_order`、`source_path` 与节点顺序保持既有规则
- [x] 4.2 增加 `box-sizing`、百分比与独立间距场景的显示列表/命中测试，验证绘制矩形等于 `border_box`、命中返回同一节点且不新增第二套几何
- [x] 4.3 运行缺省 `BorderBox`、缺省 `gap` 回退与既有 `320 x 200` 场景的布局、显示列表、命中、组件、运行期与 CPU/GPU 垂直切片回归，确认像素基线无变化且跨后端一致

## 5. 测试矩阵

- [x] 5.1 增加样式模型与级联测试，覆盖 `Length`/`BoxSizing` 公开 API、默认值、逐字段覆盖、`gap` 与具体轴字段共存及七个长度字段的 `Length::Px` 迁移
- [x] 5.2 增加 `style!` 通过与编译失败测试，覆盖像素、裸数字、百分比、未知单位、`em`/`rem`/`calc()`、负数、畸形数字、溢出、`padding`/`margin`/`flex-basis` 百分比与非法 `box-sizing`
- [x] 5.3 增加百分比与 `box-sizing` 测试，覆盖父子内容盒参照、根视口参照、物理轴不交换、`>100%`、`BorderBox`/`ContentBox` 差异、自动尺寸、`min/max` 边框盒约束与 `content_box` 钳制
- [x] 5.4 增加独立间距测试，覆盖 `row-gap`/`column-gap` 回退与覆盖、`gap` 百分比物理轴解析、Row/Column 映射、换行与行间分布、`justify-content` 额外间隙、单子项和端点规则
- [x] 5.5 增加固有尺寸与数值安全测试，覆盖无包含块百分比规则、自动父容器二次解析、物理轴像素间距、`NaN`/无穷/负数/超百分比、零尺寸容器、空容器与确定性终止
- [x] 5.6 增加至少一个可运行的盒模型/独立间距垂直切片场景，生成桌面与移动视口渲染证据并确认 CPU/GPU 输出一致

## 6. 文档、审查与质量门禁

- [x] 6.1 更新 `docs/language-subset.md` 与 `docs/layout-geometry.md`，记录新公开类型、宏语法、API 迁移、百分比包含块、`box-sizing` 转换顺序、独立间距回退、固有尺寸限制与非目标
- [x] 6.2 更新 `docs/architecture.md` 与 `docs/framework-blueprint.md` 第 6.1/6.4 节，准确描述已验证盒模型子集与剩余布局差距，不把蓝图改写为开发计划
- [x] 6.3 修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 6.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`openspec validate layout-box-model-constraints-foundation --strict --no-interactive`、`git diff --check` 与依赖元数据检查并记录结果
- [x] 6.5 在 `docs/verification.md` 记录实际命令、测试数量、垂直切片产物与桌面/移动视口证据，更新本任务清单后在交付门禁前完成一致性复核，再执行规格同步与归档
