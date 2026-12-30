# Change: 建立粘性定位与最终视觉位移基础

## Why

当前布局系统已经具备 `LayoutTree`、正常流像素盒模型、`overflow: hidden` 裁剪、基础 `z-index` 层叠上下文，以及 `position: static|relative|absolute|fixed` 定位基础。节点已经可以在正常流、绝对定位包含块和目标视口之间切换，但还不能在保持正常流占位、父子关系和源顺序不变的前提下，根据目标视口与父内容盒约束产生视觉上的粘性位移。

蓝图第 6.4 节和多个已归档变更都把 `position: sticky` 与完整滚动语义列为剩余缺口。本轮在既有布局树、最终视觉几何、显示列表、命中与 CPU/GPU 双后端链路上增加一组确定、可验证的粘性定位基础：公开 `Position::Sticky`，扩展 `style!` 编译期语法，让粘性节点继续参与正常流布局，只在最终视觉几何阶段依据目标视口 inset 和父节点正常流 `content_box` 求解位移，并让所有消费最终几何的裁剪、可见性、显示与命中逻辑保持一致。本轮不实现滚动偏移或完整 CSS sticky。

缺省样式、`Static`、`Relative`、`Absolute`、`Fixed`、现有 `overflow: hidden`、层叠上下文、命中与 CPU/GPU 像素基线必须保持兼容。

## What Changes

- 在 `rgui_lang` 公开 `Position::Sticky`，使 `Position` 变为 `{Static, Relative, Absolute, Fixed, Sticky}`，保持 `Debug + Clone + Copy + PartialEq + Eq` 与根模块重导出；`Style` 的 `position`、四边 inset、`Inset` 和逐字段 `apply_over` 契约不扩张。
- 扩展 `style!` 编译期语法，以大小写敏感方式接受 `position: sticky` 并直接展开为 `rgui_lang::Position::Sticky`；空值、错误大小写、`sticky extra` 和未知关键字继续编译失败，不引入运行期解析。
- 粘性节点保持完整正常流参与：参与 flex 行/列分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap 计数、父容器尺寸和父固有尺寸；保留直接父子关系、`children` 源顺序、`source_path`、源先序、节点 ID 与确定性重复布局。
- 粘性位移只在最终视觉几何阶段求解，不回写正常流 `border_box`/`content_box`、兄弟位置、父尺寸、绝对定位包含块或固有尺寸。
- 逐轴定义确定性粘性求解：`top` 优先于 `bottom`，`left` 优先于 `right`；百分比参照目标视口对应轴；`Auto`/缺省视为未指定；非有限 inset 归一化为数值零但保留“已指定”语义；视口与父节点正常流内容盒共同给出合法位移区间，区间为空时位移为零；使用 `f64` 中间精度并钳制到安全范围。
- 粘性位移受父节点正常流 `content_box` 约束；根节点或无父节点时使用目标视口作为约束边界；父内容盒尺寸小于粘性节点时视为不存在合法位移区间并产生零位移。
- 嵌套粘性节点的阈值使用各自未移位的正常流几何求解，不依赖祖先粘性位移；祖先相对视觉偏移与粘性位移在最终视觉阶段传播给正常流、相对和绝对视觉后代，固定节点及其固定子树隔离固定节点之上的祖先相对与粘性视觉位移。
- 粘性节点成为最近定位祖先：其后代绝对定位包含块使用粘性节点未受粘性位移改写的正常流 `content_box`；粘性节点自身 `relative_offset` 恒为 `(0, 0)`，不重复把粘性位移表达为相对偏移。
- 粘性节点不逃逸祖先 `Overflow::Hidden` 裁剪，也不重置有效裁剪基准；粘性节点自身设置 `Overflow::Hidden` 时按最终视觉 `border_box` 裁剪其后代；后续固定节点仍按既有规则重置裁剪基准。
- 粘性定位不自动创建层叠上下文，也不改变 `z_index`、`stacking_context` 或源先序排序；可与显式整数 `z-index` 独立组合，显示与命中由最终 `stacking_order` 与最终视觉几何共同决定。
- 覆盖公开类型、宏通过/失败、正常流不变量、粘性求解、嵌套传播、绝对包含块、固定隔离、裁剪、层叠、极端数值、缺省回归及 CPU/GPU 双后端一致性测试；实现完成后更新语言、几何、架构、蓝图第 6.1/6.4 节、成熟度/版本表（推进到 `1.9`）和验证文档。

明确不纳入本轮：滚动偏移、滚动容器与滚动条、完整 CSS sticky（滚动驱动粘滞、`inset` 全条件、过约束、逻辑属性、RTL、`transform`/`filter`/`contain` 等完整包含块条件）、`transform`/`translate`、自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点系统；不引入运行期 HTML/CSS/JS 解析器、JIT、tracing GC、`unsafe`、反向依赖或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-sticky-positioning`: 定义 `Position::Sticky` 公开 API 与 `style!` 语法、正常流参与与保持、确定性的逐轴粘性位移求解、父内容盒约束、嵌套传播、绝对包含块、固定隔离、裁剪、层叠、数值安全与双后端一致性契约。

### Modified Capabilities

- `layout-relative-positioning`: 将公开 `Position` 与 `style!` 扩展到五个变体，明确 `relative_offset` 仍只服务 `Position::Relative`，粘性视觉位移与相对偏移在最终几何阶段分离累计，并更新裁剪、元数据和迭代边界。
- `layout-absolute-positioning`: 将 `Position::Sticky` 纳入最近定位祖先，明确绝对后代使用粘性祖先未移位的正常流 `content_box`，粘性视觉位移在最终几何阶段传播，并更新层叠与文档边界。
- `layout-fixed-positioning`: 将 `Position::Sticky` 纳入公开变体与祖先定位规则，明确固定节点忽略其上的相对和粘性视觉位移，同时保留固定子树内部正常流、相对、绝对与粘性后代规则。
- `layout-overflow-clipping`: 明确粘性节点受祖先隐藏裁剪且不重置裁剪基准，粘性容器自身隐藏裁剪使用最终视觉边框盒，并更新已实现能力与剩余差距。
- `layout-stacking-contexts`: 明确粘性定位不自动创建层叠上下文、不改变排序，且 `z-index` 不改变粘性求解或裁剪，并更新文档边界。
- `layout-tree-foundation`: 将粘性正常流参与、最终视觉位移、绝对包含块、裁剪/可见性/层叠、极端数值、双后端兼容与版本 `1.9` 文档证据纳入布局树真值契约。

## Impact

- `rgui-lang`: `style.rs` 扩展 `Position` 枚举并保持级联与 trait；`layout.rs` 纳入粘性正常流布局、逐轴确定性位移求解、最终视觉累计、绝对包含块选择、裁剪与数值安全；`LayoutNode::relative_offset` 语义保持不变。
- `rgui-macros`: `css.rs` 扩展 `position` 编译期解析以接受 `sticky`，保持既有 inset 语法与诊断；不引入运行期解析。
- 测试与组件: 新增样式、宏、粘性布局、嵌套传播、固定隔离、裁剪、层叠、数值安全与双后端测试，并更新原先断言 `position: sticky` 非法或未实现的测试；既有垂直切片与定位基线不得回归。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表与 `docs/verification.md`；依赖方向、组件边界与安全红线保持不变。
