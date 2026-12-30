# Change: 建立固定定位与视口包含块基础

## Why

当前布局系统已经具备独立 `LayoutTree`、正常流像素盒模型、`overflow: hidden` 裁剪、静态 `z-index` 层叠上下文、`position: static|relative|absolute` 定位基础，以及最近定位祖先包含块与简化绝对定位求解。但节点仍无法以目标视口为参照脱离所有祖先包含块与裁剪链，因而不能承担视口浮层、固定角标、模态遮罩等下一阶段布局能力。

蓝图第 6.4 节仍把固定定位与视口包含块列为布局闭环的缺口。本轮不一次性实现完整 CSS 固定定位系统，而是在现有布局树、最终视觉几何、显示列表、命中与双后端渲染链路上增加一组确定、可验证的固定定位基础：公开 `Position::Fixed`，明确其始终以目标视口为包含块、脱离正常流、复用绝对定位的确定性单轴 inset 求解，并使固定子树隔离祖先相对偏移与隐藏裁剪，同时保留源树关系、节点身份、层叠规则与缺省兼容。缺省样式、相对定位、绝对定位与现有 CPU/GPU 基线必须保持兼容。

## What Changes

- 在 `rgui_lang` 的公开 `Position` 枚举中新增 `Fixed`，保持 `Debug + Clone + Copy + PartialEq + Eq` 与根模块重导出；`Style` 的五个定位字段、`Inset` 和逐字段级联契约不扩张。
- 扩展 `style!` 编译期语法以接受大小写敏感的 `position: fixed`，展开为 `rgui_lang::Position::Fixed`；继续拒绝 `sticky`、错误大小写、空值和额外 token，不引入运行期解析。
- 定义固定定位包含块：`Position::Fixed` 节点始终以目标视口为包含块，不受任何祖先 `Relative`、`Absolute`、`Fixed` 或静态节点影响；根节点为 `Fixed` 时同样使用目标视口。inset、百分比尺寸与百分比 `min/max` 全部参照目标视口，零尺寸视口的百分比贡献为零。
- 固定节点脱离父级正常流：不参与 flex 行分组、`grow`/`shrink`、交叉轴拉伸、`order` 重排、gap 计数、父容器尺寸或父固有尺寸计算；保留直接父子关系、`children` 顺序、`source_path`、源先序与确定性节点身份。
- 复用绝对定位的确定性单轴 inset 求解：两侧均指定且尺寸自动时拉伸并应用 `min/max`；两侧均指定且尺寸明确时起始侧优先（`left` 优先于 `right`、`top` 优先于 `bottom`）；仅一侧指定时按该侧锚定；两侧均未指定时落在视口起始边并计入非负 `margin`；遵循 `box-sizing`、`min/max`、百分比与零尺寸包含块规则；固定节点自身 `relative_offset` 恒为 `(0, 0)`。
- 隔离祖先视觉影响：固定节点忽略祖先定位、祖先相对视觉偏移与祖先 `overflow: hidden` 裁剪；固定节点及其固定子树的有效裁剪初始基准为目标视口，固定子树不累计固定节点之上的祖先相对偏移，固定子树内部的相对偏移正常累计；嵌套固定定位后代始终重新以目标视口为包含块并忽略中间祖先相对偏移。
- 明确固定节点自身是定位祖先：其内部绝对定位后代以固定节点解析后的正常流 `content_box` 为包含块；固定节点自身 `overflow: hidden` 仍裁剪其正常流后代和绝对定位后代，但不裁剪后续固定定位后代。
- 保持层叠规则独立组合：`position: fixed` 不自动创建层叠上下文；根节点始终创建，非根节点仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组及同值源先序规则保持不变。
- 保证非有限 `Inset::Px`/`Inset::Percent` 归一化为数值零但保留“已指定”语义；使用 `f64` 中间精度并钳制到安全范围；零视口、极端 inset、极大偏移、嵌套固定定位与连续两次布局均确定、有限且不 panic。
- 覆盖公开类型、宏通过/失败、视口包含块、脱离正常流、inset 求解、嵌套相对/绝对/固定定位、裁剪逃逸、相对偏移隔离、层叠、数值安全、缺省回归与 CPU/GPU 一致性测试，并更新语言、布局、架构、蓝图第 6.4 节、成熟度/版本表（推进到 1.8）与验证文档。

明确不纳入本轮：`position: sticky`、完整 CSS 固定定位包含块条件（`transform`、`filter`、`contain`、滚动容器等）、滚动偏移、`transform`/`translate`、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本与图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点系统；不引入运行期 HTML/CSS/JS 解析器、JIT、tracing GC、`unsafe`、反向依赖或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-fixed-positioning`: 定义 `Position::Fixed` 公开类型与 `style!` 语法、目标视口包含块、脱离正常流、复用确定性 inset 求解、固定子树裁剪与相对偏移隔离、固定节点作为绝对定位祖先、层叠独立组合、数值安全与双后端一致性契约。

### Modified Capabilities

- `layout-relative-positioning`: 修订公开 `Position`、`style!`、相对偏移适用范围、`LayoutNode` 元数据与迭代文档边界，加入 `Position::Fixed` 并明确相对偏移只服务 `Position::Relative`，同时更新版本与固定定位边界描述。
- `layout-absolute-positioning`: 修订公开 `Position` 与宏语法，明确绝对定位最近定位祖先包含 `Position::Fixed`，固定节点自身仍以目标视口为包含块，并更新裁剪、数值与文档边界。
- `layout-tree-foundation`: 修订盒模型、裁剪/可见性/层叠与极端数值要求，纳入固定定位的视口求解、脱离正常流、隐藏祖先裁剪逃逸、固定节点作为绝对定位祖先包含块、固定定位不自动创建层叠上下文，以及有限确定性边界。
- `layout-overflow-clipping`: 修订隐藏裁剪契约，明确隐藏祖先不裁剪固定定位节点，固定节点自身 `overflow: hidden` 只裁剪正常流与绝对定位后代、不裁剪后续固定定位后代，并更新文档边界。
- `layout-stacking-contexts`: 修订层叠上下文建立规则与迭代边界，明确固定定位不自动创建层叠上下文，与显式整数 `z-index` 独立组合，并移除固定定位仍未实现的旧表述。

## Impact

- `rgui-lang`: `style.rs` 为 `Position` 增加 `Fixed` 并保持公开 trait 与级联不变；`layout.rs` 增加固定节点视口包含块、正常流排除、单轴 inset 复用、固定子树裁剪/相对偏移隔离与最终几何整合；`compute_layout`、`LayoutTree`、`display_list` 与 `hit_test` 公开入口保持兼容。
- `rgui-macros`: `css.rs` 扩展 `PositionSpec` 与 `position` 解析，接受 `fixed`，继续拒绝 `sticky` 等未支持关键字并给出编译期诊断；不改变非负 `Length` 或 `Inset` 解析规则。
- 测试与组件: 新增样式模型、宏通过/失败、视口包含块、正常流不变量、inset 求解、嵌套定位、裁剪逃逸、相对偏移隔离、层叠与双后端渲染测试；更新原先把 `position: fixed` 视为失败用例的测试，现有缺省场景、相对定位、绝对定位与垂直切片不得回归。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.4 节、成熟度表和版本表至 `1.8`，以及 `docs/verification.md`；依赖 DAG、组件边界与安全红线保持不变。
