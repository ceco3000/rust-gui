# Change: 建立绝对定位与最近定位祖先包含块基础

## Why

当前布局系统已经具备独立 `LayoutTree`、正常流像素盒模型、`overflow: hidden` 裁剪、静态 `z-index` 层叠上下文，以及 `position: static|relative` 与四边有符号 inset 的相对定位基础。但节点仍不能脱离正常流，也不能相对祖先内容盒独立锚定或拉伸，因而不适合承担浮层、角标、覆盖面板等下一阶段布局能力。

蓝图第 6.4 节仍把绝对定位与包含块选择列为布局闭环的缺口。本轮不一次性实现完整 CSS 定位系统，而是在现有布局树、最终视觉几何、显示列表与命中链路上增加一组确定、可验证的绝对定位基础：公开 `Position::Absolute`，明确最近定位祖先包含块与简化 inset 求解，使绝对节点脱离父级正常流但不破坏树关系，并继续让最终几何成为裁剪、可见性、显示、命中与双后端渲染的唯一真值。缺省样式、相对定位与现有 CPU/GPU 基线必须保持兼容。

## What Changes

- 在 `rgui_lang` 的公开 `Position` 枚举中新增 `Absolute`，保持 `Debug + Clone + Copy + PartialEq + Eq` 与根模块重导出；`Style` 的五个定位字段、`Inset` 和逐字段级联契约不扩张。
- 扩展 `style!` 编译期语法以接受大小写敏感的 `position: absolute`；继续在编译期拒绝 `fixed`、`sticky`、错误大小写、空值和额外 token，不引入运行期解析。
- 定义绝对定位包含块：最近祖先的归一化 `position` 为 `Relative` 或 `Absolute` 时，使用该祖先的正常流 `content_box`；静态祖先不建立包含块；不存在定位祖先时回退到目标视口，根节点绝对定位同样使用目标视口。
- 定义简化横纵轴求解：`left`/`right` 与 `top`/`bottom` 独立处理；同轴两侧均指定且尺寸为自动时拉伸，宽高下限为零；两侧均指定且尺寸明确时起始侧优先（`left` 优先于 `right`、`top` 优先于 `bottom`）；仅一侧指定时按该侧锚定；两侧均未指定时定位到包含块起始边并计入无负值 `margin`；`Inset::Auto` 与缺省值均视为未指定。
- 将绝对节点从父级正常流中排除：不参与 flex 行分组、`grow`/`shrink`、间距累计、父容器固有尺寸或兄弟位置计算；保留直接父子关系、`source_path`、子节点源顺序、源先序与节点身份确定性。
- 明确绝对节点自身 `relative_offset` 恒为零；`relative_offset` 仍只表示相对定位节点的本地偏移。绝对节点的正常流后代先基于该绝对节点解析后的内容盒排布，百分比尺寸、inset 与间距使用该内容盒；定位祖先的相对偏移通过最终视觉累计带动正常流与绝对定位后代；绝对节点可成为后代绝对节点的最近定位祖先。
- 保持最终几何为裁剪、可见性、`display_list`、`hit_test` 与 CPU/GPU 渲染的单一真值：隐藏祖先继续裁剪绝对后代，视口保持固定，完全移出裁剪区的节点保留几何但 `visible = false`。
- 保持 `position: absolute` 不自动创建层叠上下文；继续遵循根节点始终创建、非根节点仅显式整数 `z-index` 创建，以及同值源先序规则，不改变 `z_index` 或 `stacking_context`。
- 保证非有限 inset 归一化为数值零但保留“已指定”语义；拉伸空间、百分比乘法、坐标与偏移累计使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`，最终几何有限、宽高非负且 `content_box` 不越出 `border_box`。
- 覆盖公开类型、宏通过/失败、包含块、脱离正常流、inset 求解、嵌套绝对定位、裁剪/可见性、显示/命中、层叠规则、极端数值、缺省回归与 CPU/GPU 一致性测试，并更新语言、布局、架构、蓝图第 6.4 节、成熟度/版本表（1.7）与验证文档。

明确不纳入本轮：固定定位、粘性定位、完整 CSS 包含块选择（如由 `transform`、`filter`、`contain` 或滚动容器建立包含块）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、`transform`/`translate`、滚动、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本与图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点系统；不引入运行期 HTML/CSS/JS 解析器、JIT、tracing GC、`unsafe`、反向依赖或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-absolute-positioning`: 定义 `Position::Absolute` 公开类型与 `style!` 语法、最近定位祖先包含块、脱离正常流、确定性 inset 求解、绝对节点后代布局、最终几何驱动裁剪/显示/命中、层叠规则独立组合、数值安全与双后端一致性契约。

### Modified Capabilities

- `layout-tree-foundation`: 修订布局树关系、盒模型、裁剪/可见性/层叠与极端数值要求，使绝对定位与相对偏移共同形成最终几何，同时绝对节点仍保留源树关系与确定性源先序。
- `layout-relative-positioning`: 修订公开 `Position`、`style!`、相对偏移作用范围、`LayoutNode` 元数据与迭代文档边界，加入 `Position::Absolute` 并明确相对偏移仍只服务相对定位。

## Impact

- `rgui-lang`: `style.rs` 为 `Position` 增加 `Absolute` 并保持公开 trait 与级联不变；`layout.rs` 增加定位祖先包含块状态、正常流排除、绝对定位尺寸与 inset 求解、后代内容盒参照和最终几何整合；`compute_layout`、`LayoutTree`、`display_list` 与 `hit_test` 公开入口保持兼容。
- `rgui-macros`: `css.rs` 扩展 `PositionSpec` 与 `position` 解析，接受 `absolute`，继续拒绝未支持关键字并给出编译期诊断；不改变非负 `Length` 或 `Inset` 解析规则。
- 测试与组件: 新增样式模型、宏通过/失败、包含块、正常流不变量、inset 求解、嵌套绝对定位、裁剪、命中与双后端渲染测试；更新原先把 `position: absolute` 视为失败用例的测试，现有缺省场景、相对定位场景与垂直切片不得回归。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.4 节、成熟度表和版本表至 `1.7`，以及 `docs/verification.md`；依赖 DAG、组件边界与安全红线保持不变。
