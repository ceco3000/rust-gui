# layout-absolute-positioning Specification

## Purpose

在既有绝对定位契约上纳入 `Position::Fixed` 公开变体：扩展公开类型与编译期语法，明确固定节点既可作为绝对定位最近定位祖先、自身又始终以目标视口为包含块，并更新裁剪、数值安全与迭代文档边界。

## MODIFIED Requirements

### Requirement: Position::Absolute 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省 `None` 和 `Default + Clone + PartialEq`，`Style::apply_over` SHALL 继续对五个字段逐字段覆盖，不改变 `Inset`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Absolute
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，并构造 `Position::Absolute`，与 `Position::Static`、`Position::Relative`、`Position::Fixed` 比较，且匹配全部四个变体
- **THEN** `Position::Absolute` 可复制、比较和按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，现有代码可无歧义地穷举或处理新增变体

#### Scenario: 显式 Absolute 覆盖而 None 保留旧值
- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则设置 `position: Some(Position::Absolute)`，且其余字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 覆盖为 `Absolute`，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

### Requirement: style! 编译期接受 position: absolute

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute` 与 `position: fixed`，并把 `absolute` 与 `fixed` 分别直接展开为 `rgui_lang::Position::Absolute` 与 `rgui_lang::Position::Fixed`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明以最后一次为准，且不得引入运行期解析。`position: sticky`、空值、错误大小写与附带额外 token 的值 SHALL 继续编译失败并给出包含 `position` 语境的诊断。

#### Scenario: 展开绝对定位声明
- **WHEN** 在 `style!` 中声明 `position: absolute`，并依次把同一 `position` 声明为 `relative` 与 `absolute`
- **THEN** 宏成功展开为 `Some(Position::Absolute)`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 展开固定定位声明
- **WHEN** 在 `style!` 中声明 `position: fixed`，并依次把同一 `position` 声明为 `relative`、`absolute` 与 `fixed`
- **THEN** 宏成功展开为 `Some(Position::Fixed)`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 未支持或畸形 position 编译失败
- **WHEN** `style!` 收到 `position: sticky`、`position: ABSOLUTE`、`position: absolute extra`、`position: FIXED` 或空 `position` 值
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

### Requirement: 最近定位祖先或视口定义绝对定位包含块

对 `Position::Absolute` 节点，包含块 SHALL 取最近祖先中归一化 `position` 为 `Position::Relative`、`Position::Absolute` 或 `Position::Fixed` 的节点的正常流 `content_box`。相对祖先使用不含自身相对偏移的正常流 `content_box`；绝对祖先使用完成自身绝对定位求解后的 `content_box`，但不含祖先相对视觉偏移；固定祖先使用完成目标视口固定定位求解后的正常流 `content_box`，但不含祖先相对视觉偏移或固定节点之上祖先的相对偏移。`Position::Static` 或 position 缺省的祖先 SHALL NOT 建立包含块，选择 SHALL 继续向上查找。根节点或不存在定位祖先的节点 SHALL 使用目标视口作为包含块；静态根节点 SHALL NOT 仅因位于根位置而成为后代的包含块。固定节点自身作为 `Position::Fixed` 始终以目标视口为包含块，SHALL NOT 反过来使用其祖先包含块，也不因其自身是定位节点而改变这一规则。包含块选择 SHALL NOT 受祖先裁剪、可见性、是否位于视口内或 flex 行/列方向影响。包含块宽高 SHALL 先归一化为有限非负值；零尺寸包含块的百分比 inset 与百分比尺寸 SHALL 解析为零。

#### Scenario: 选择最近相对或绝对定位祖先
- **WHEN** 一个绝对节点位于静态中间容器内，其上方最近定位祖先分别为 `Relative` 与 `Absolute`，且祖先正常流内容盒均为 `(40, 30, 200, 100)`
- **THEN** 两类定位祖先都成为包含块，节点百分比 inset 与百分比尺寸参照该内容盒的 `200 x 100`，静态中间节点不改变参照

#### Scenario: 跳过静态祖先并回退到视口
- **WHEN** 根节点为静态且其下多层静态容器包含一个绝对节点，另一个场景中根节点自身为 `Absolute`，第三个场景根节点自身为 `Fixed`
- **THEN** 第一个绝对节点跳过全部静态祖先并以其目标视口为包含块，绝对根节点与固定根节点也以同一视口为包含块，静态根内容盒不成为后代包含块

#### Scenario: 隐藏祖先与零尺寸包含块仍保持确定参照
- **WHEN** 最近定位祖先设置 `overflow: hidden`、位于视口外或内容盒宽高为零，其后代绝对节点声明像素和百分比 inset
- **THEN** 祖先仍被选为包含块；像素 inset 保持原值，百分比 inset 与百分比尺寸按零解析，裁剪或可见性不改变包含块身份

#### Scenario: 固定祖先内容盒成为绝对后代包含块
- **WHEN** 固定祖先经视口求解后的内容盒为 `(20, 10, 200, 100)`，其内部绝对节点声明 `left: 25%; top: 50%; width: 50%`
- **THEN** 绝对节点以固定祖先内容盒为包含块，百分比 inset 与尺寸参照 `200 x 100` 求解；固定祖先自身仍以目标视口为包含块，不因祖先包含块改变固定位置

### Requirement: 绝对节点后代布局与相对偏移累计分离

`NormalizedStyle::relative_offset` SHALL 只在 `Position::Relative` 时解析；`Position::Static`、`Position::Absolute` 与 `Position::Fixed` 的 `relative_offset` SHALL 恒为 `(0, 0)`。绝对节点自身的位置与尺寸 SHALL 只由绝对定位求解表达，固定节点自身的位置与尺寸 SHALL 只由目标视口求解表达，不得通过 `relative_offset` 重复计入。绝对节点的正常流子节点 SHALL 基于该绝对节点解析后的正常流 `content_box` 排布，百分比尺寸、百分比 gap 与相对定位百分比 inset 均参照该内容盒。若绝对节点或固定节点自身是定位节点，其解析后的 `content_box` SHALL 成为后代绝对节点的包含块。相对祖先的本地偏移 SHALL NOT 改写任何后代的正常流或绝对定位求解参照，只在最终视觉几何累计阶段应用一次；该累计 SHALL 同时平移正常流后代与绝对定位后代，但固定节点及其固定子树 SHALL 隔离固定节点之上的祖先相对偏移。

#### Scenario: 绝对节点 local offset 恒为零
- **WHEN** 一个 `Position::Absolute` 节点声明非零 `left`/`top`/`right`/`bottom` inset 并完成布局
- **THEN** 其公开 `position` 为 `Absolute`，`relative_offset` 为 `(0, 0)`，最终位置仅由绝对定位求解与祖先相对累计产生

#### Scenario: 固定节点 local offset 恒为零且祖先偏移隔离
- **WHEN** 一个 `Position::Fixed` 节点位于具有非零相对偏移的祖先内，声明非零 inset 并完成布局
- **THEN** 其公开 `position` 为 `Fixed`，`relative_offset` 为 `(0, 0)`，最终位置仅由视口求解产生，不累计祖先相对偏移

#### Scenario: 绝对节点后代使用其解析后内容盒
- **WHEN** 一个绝对节点求解后内容盒为 `200 x 100`，其正常流子节点声明 `width: 50%; left: 25%; top: 10%`，并设置包含该内容盒参照的百分比 gap
- **THEN** 后代百分比尺寸、间距和相对 inset 均按 `200 x 100` 解析，正常流子节点从绝对节点内容盒起点排布

#### Scenario: 固定节点后代使用其解析后内容盒
- **WHEN** 一个固定节点求解后内容盒为 `200 x 100`，其正常流子节点声明 `width: 50%; left: 25%; top: 10%`，并设置包含该内容盒参照的百分比 gap
- **THEN** 后代百分比尺寸、间距和相对 inset 均按 `200 x 100` 解析，正常流子节点从固定节点内容盒起点排布

#### Scenario: 嵌套绝对定位与相对祖先偏移只累计一次
- **WHEN** 相对定位祖先具有偏移 `(12, 8)`，其中绝对定位容器内再嵌套一个绝对定位子节点，且两者都设置定位边；另有一个固定节点位于该相对祖先内，固定节点内再包含绝对后代
- **THEN** 内层绝对节点以绝对容器的解析后内容盒作为最近定位祖先包含块；祖先偏移仅通过最终视觉累计同时平移外层与内层各一次；固定节点及其固定子树不累计该相对祖先偏移，但其内部绝对后代仍以固定节点内容盒为包含块

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中

系统 SHALL 以“正常流或绝对/固定定位求解后的边框盒 + 允许累计的 `relative_offset`”生成最终 `border_box`，并据此生成最终 `content_box`、`clip_rect` 与 `visible`。目标视口 SHALL 保持固定；每个节点的 `clip_rect` SHALL 为目标视口与有效裁剪链上全部 `Overflow::Hidden` 祖先最终 `border_box` 的正面积交集，但遇到 `Position::Fixed` 节点时裁剪初始基准重置为目标视口，固定节点之上的祖先隐藏裁剪不再作用于该固定节点及其固定子树；固定节点自身 `overflow: hidden` 仍裁剪其正常流和绝对定位后代，但不裁剪后续固定定位后代。绝对节点最终 `border_box` 完全位于视口或有效裁剪区之外时 SHALL 保留完整最终几何与树关系但 `visible = false`。`LayoutTree::display_list` 与 `hit_test` SHALL 只消费最终几何、裁剪、可见性与 `stacking_order`，不得重新解析或再次应用绝对/固定位置与相对偏移。

#### Scenario: 隐藏祖先裁剪绝对后代
- **WHEN** 一个可见的 `overflow: hidden` 容器拥有绝对定位子节点，其中一子节点部分越出容器最终边框盒，另一子节点完全越出
- **THEN** 部分越界后代的 `clip_rect` 被限制为容器最终边框盒与继承裁剪的有效交集且保持可见，完全越界后代保留几何但 `visible = false`，两者显示与命中均不得越过裁剪

#### Scenario: 固定节点逃逸隐藏祖先裁剪
- **WHEN** 一个可见的 `overflow: hidden` 容器同时拥有绝对定位子节点与固定定位子节点，其中固定子节点位于容器边框盒之外但位于视口内
- **THEN** 绝对后代仍被限制为容器最终边框盒与继承裁剪的有效交集，越界后不可见且不命中；固定子节点及其固定子树以目标视口为裁剪基准，不被该隐藏容器裁剪并可按视口可见性绘制与命中

#### Scenario: 绝对节点移出与移回视口
- **WHEN** 相同绝对节点先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无隐藏裁剪
- **THEN** 移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 固定节点移出与移回视口
- **WHEN** 相同固定节点先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无隐藏固定祖先
- **THEN** 移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 显示列表与命中共享最终几何
- **WHEN** 对包含绝对定位、固定定位、相对偏移、隐藏裁剪与重叠节点的同一布局树调用 `display_list` 和 `hit_test`
- **THEN** 每个可见节点的绘制矩形等于其最终 `border_box`、命令裁剪等于最终 `clip_rect`，命中仅检查可见节点并按最终 `stacking_order` 降序返回最上层节点

### Requirement: 绝对定位独立组合 z-index 层叠规则

`position: absolute` 与 `position: fixed` SHALL NOT 自动创建层叠上下文，也不得改变节点的 `z_index`、`stacking_context` 或按既有规则计算的 `stacking_order`。根节点 SHALL 继续始终创建层叠上下文，非根节点 SHALL 仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组、同值源先序和子上下文原子规则 SHALL 保持不变。绝对/固定定位与 `z-index` 组合时，绘制顺序与命中优先级 SHALL 由最终 `stacking_order` 决定，而绘制矩形、裁剪与命中范围 SHALL 由最终视觉几何决定。

#### Scenario: 绝对定位不改变层叠元数据
- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Absolute` 并设置 inset，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态定位基线逐项一致，仅几何、裁剪与可见性按绝对定位规则变化

#### Scenario: 绝对节点与正负 z-index 重叠
- **WHEN** 两个最终视觉矩形重叠的绝对节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的绝对节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点

#### Scenario: 固定定位不改变层叠元数据
- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Fixed` 并设置视口 inset，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态定位基线逐项一致，仅几何、裁剪与可见性按固定定位规则变化

#### Scenario: 固定节点与正负 z-index 重叠
- **WHEN** 两个最终视觉矩形重叠的固定节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的固定节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点

### Requirement: 非有限 inset 与极端绝对几何保持有限确定

系统 SHALL 把 `Inset::Px` 与 `Inset::Percent` 中的 `NaN` 和正负无穷归一化为数值零，同时为 `Position::Absolute` 与 `Position::Fixed` 保留该侧“已指定”的语义，使其仍参与两侧指定判断、自动拉伸与起始侧优先。百分比换算、拉伸空间、margin、坐标、padding 内缩、裁剪交集、绝对与相对视觉累计 SHALL 使用 `f64` 中间精度并钳制到安全有限范围。所有最终坐标、偏移、矩形边界和裁剪矩形 SHALL 有限，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；负坐标 SHALL 允许用于表达位于包含块起点或视口起点左上方或视口外的位置。极值、零尺寸包含块、零视口与重复布局 SHALL NOT 导致 panic、非有限矩形或非确定结果。

#### Scenario: 非有限 inset 作为已指定零参与求解
- **WHEN** 程序化样式给绝对节点或固定节点设置 `left: Inset::Px(f32::NAN)`、`right: Inset::Px(f32::INFINITY)`，或给 `top`/`bottom` 设置非有限值，同时宽高为自动
- **THEN** 两侧仍被视为已指定并进入自动拉伸路径，但对应 inset 贡献为零，布局不 panic，最终矩形有限且宽高非负

#### Scenario: 极端 inset、百分比与祖先累计保持有限
- **WHEN** 绝对节点使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，并位于具有极大相对偏移的祖先内
- **THEN** 所有中间运算与最终累计被钳制到安全有限范围，最终坐标与边界不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 零视口与固定极端几何保持有限
- **WHEN** 固定节点位于零尺寸视口中并使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，同时位于具有极大相对偏移的祖先内
- **THEN** 所有百分比贡献为零，所有中间运算与最终累计被钳制到安全有限范围，最终坐标与边界不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 复杂绝对场景重复布局确定一致
- **WHEN** 对包含嵌套绝对定位、非有限 inset、隐藏祖先、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、裁剪、可见性、层叠顺序及显示结果逐项相同

#### Scenario: 复杂固定场景重复布局确定一致
- **WHEN** 对包含嵌套绝对定位、嵌套固定定位、非有限 inset、隐藏祖先、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、裁剪、可见性、层叠顺序及显示结果逐项相同

### Requirement: 文档与蓝图记录绝对定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.4 节及成熟度/版本表、`docs/verification.md`，准确记录 `position: static|relative|absolute|fixed` 子集、最近定位祖先（含固定节点）包含块规则、简化 inset 求解、脱离正常流、后代排布与最终视觉真值关系、固定定位由独立规格约束、版本 `1.8` 和实际验证命令。文档 SHALL 明确固定定位已实现目标视口包含块基础，仍不包含粘性定位、完整 CSS 固定定位包含块选择（如 `transform`、`filter`、`contain` 或滚动容器）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、`transform`/`translate`、滚动、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点系统；不得把本轮描述为完整 CSS 定位系统。

#### Scenario: 文档能力与非目标一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明相对定位、绝对定位与固定定位各自职责、当前简化包含块和求解边界，包含固定定位目标视口包含块与裁剪隔离说明，不包含已实现粘性定位、完整 CSS 包含块、滚动或 transform 的错误声明

#### Scenario: 验证证据来自实际结果
- **WHEN** 核对蓝图和验证记录中的命令、测试数量、后端一致性与版本 `1.8` 声明
- **THEN** 每项数字与结论均来自实际执行的验证命令和产物，失败或未运行项被如实标明且不得写成通过
