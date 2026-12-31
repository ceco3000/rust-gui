## REMOVED Requirements

### Requirement: Position::Sticky 公开并保持级联与有效 transform 存在性（版本 1.14）
**Reason**: 版本 `1.15` 新增 `Transform::Scale` 与独立级联的 `Style.transform_origin`，粘性定位需保持这些公开字段、归一化与有效 transform 存在性互不改写。
**Migration**: 改用下方“Position::Sticky 公开并保持级联与 1.15 有效 transform 存在性（版本 1.15）”。

### Requirement: style! 编译期支持 sticky 与 1.14 有效 transform 映射（版本 1.14）
**Reason**: `style!` 现在需同时接受受限 `scale` 与 `transform-origin`，并拒绝 `rotate`、`skew` 等剩余未支持变换语法。
**Migration**: 改用下方“style! 编译期支持 sticky 与 1.15 Translate/Scale/原点映射（版本 1.15）”。

### Requirement: 粘性节点保持正常流、源树关系与 transform 不变量（版本 1.14）
**Reason**: 粘性不变量还需覆盖祖先与自身 `Scale`、`transform_origin` 及缩放后的最终几何，而滚动和粘性求解继续使用未缩放输入。
**Migration**: 改用下方“粘性节点保持未缩放正常流、源树关系与 Translate/Scale 不变量（版本 1.15）”。

### Requirement: 粘性位移按轴、视口、父内容盒与同轴优先级求解（版本 1.14）
**Reason**: 粘性求解需明确忽略 Translate/Scale/原点，始终基于滚动后的未缩放几何、视口和父内容盒。
**Migration**: 改用下方“粘性位移按轴、未缩放视口、父内容盒与同轴优先级求解（版本 1.15）”。

### Requirement: 粘性视觉位移进入最终几何且与有效 transform 上下文分层（版本 1.14）
**Reason**: 最终视觉顺序需从平移加法升级为“未缩放基准→自身变换→祖先链”，并处理原点、负缩放与零缩放。
**Migration**: 改用下方“粘性视觉位移进入最终缩放几何且与有效 transform 上下文分层（版本 1.15）”。

### Requirement: 粘性裁剪、有效 transform 祖先与条件固定隔离组合（版本 1.14）
**Reason**: 裁剪需消费缩放后的祖先最终边框盒，`overflow-clip-margin` 需先在本地扩展再随节点和祖先缩放，固定条件需重置或消费完整缩放链。
**Migration**: 改用下方“粘性缩放裁剪、有效 transform 祖先与条件固定隔离组合（版本 1.15）”。

### Requirement: 粘性定位祖先与有效 transform 绝对包含块候选保持正常流几何（版本 1.14）
**Reason**: `Scale` 同样进入有效 transform 包含块候选，但包含块始终使用未缩放 `content_box`，不因祖先或后代缩放而改写。
**Migration**: 改用下方“粘性定位祖先与有效 transform/Scale 绝对包含块候选保持未缩放正常流几何（版本 1.15）”。

### Requirement: 粘性定位不自动建上下文且按 z-index 与有效 transform 条件组合（版本 1.14）
**Reason**: 有效 `Scale`（含零与负缩放）也建立原子层叠上下文，而单独 `transform_origin` 与粘性定位仍不建立上下文。
**Migration**: 改用下方“粘性定位不自动建上下文且按 z-index 与有效 transform/Scale 条件组合（版本 1.15）”。

### Requirement: 粘性边界数值安全、条件固定与双后端一致（版本 1.14）
**Reason**: 数值安全、确定性与双后端契约需覆盖非有限/极值 Scale、原点、负零、零缩放、负缩放、缩放裁剪与条件固定。
**Migration**: 改用下方“粘性边界数值安全、缩放条件固定与双后端一致（版本 1.15）”。

### Requirement: 文档与蓝图记录版本 1.14 粘性定位迭代边界
**Reason**: 文档与蓝图需升级至版本 `1.15` 并记录缩放、原点、未缩放求解及剩余变换非目标。
**Migration**: 改用下方“文档与蓝图记录版本 1.15 粘性定位迭代边界”。

## ADDED Requirements

### Requirement: Position::Sticky 公开并保持级联与 1.15 有效 transform 存在性（版本 1.15）
`rgui_lang` SHALL 公开并重导出五种 `Position`、`Inset`、`Overflow` 与 `Point`，`Position::Sticky` 保持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 遵循逐字段 `Option` 级联，并分别以 `other.transform.or(self.transform)` 与 `other.transform_origin.or(self.transform_origin)` 合并 `transform: Option<Transform>` 和 `transform_origin: Option<Point>`。定位、溢出与粘性声明 MUST NOT 改写、归零或折叠二者；显式 `translate(0, 0)`、`scale(0)` 与负缩放保持 `Some`，仅 `transform_origin` 不构成有效 transform。

#### Scenario: 定位、变换与原点独立级联

- **WHEN** 基础样式声明 `Position::Sticky`、四边 inset、逐轴溢出、`transform: scale(2)` 与 `transform-origin: 10px 20px`，覆盖规则只更新定位或只声明缩放
- **THEN** 未声明字段保持原值，`transform` 与 `transform_origin` 分别覆盖，显式零平移、零缩放与负缩放均不被折叠为 `None`，仅原点不会使 `Style.transform` 变为 `Some`

#### Scenario: 显式零点保持有效 transform 语义

- **WHEN** 粘性节点分别声明 `translate(0, 0)`、`scale(0)` 与仅 `transform_origin`，并经定位与溢出级联
- **THEN** 前两者保持有效 transform 候选判定，仅原点者保持无效 transform 判定；三者定位与溢出字段均保持一致

### Requirement: style! 编译期支持 sticky 与 1.15 Translate/Scale/原点映射（版本 1.15）
`style!` SHALL 在编译期大小写敏感地接受 `position: sticky`、既有 inset 与溢出语法、`transform: translate(...)`、`transform: scale(s)`/`scale(sx, sy)` 以及 `transform-origin: <x> <y>`。缩放参数只允许无单位有限 `f32` 字面量，原点只允许两个 ASCII 空白分隔的裸数字或小写 `px`；单参数 scale 等价双轴同值，重复声明取最后一次，`-0.0` 归零且保留 `Some` 存在性。宏 MUST 拒绝空值、错误大小写、额外 token、`rotate`、`skew`、多函数列表、百分比、`calc()`、表达式、科学计数法、非有限值、非法空白与畸形括号，并给出包含 `position`、`transform` 或 `transform-origin` 语境的诊断，不生成运行期解析。

#### Scenario: 粘性与受限缩放声明编译期展开

- **WHEN** 规则声明 `position: sticky`、`transform: translate(0, 0)`，另一规则声明 `transform: scale(2, -0.5)` 与 `transform-origin: 10 -20px`
- **THEN** 宏展开为对应 `Some(Position::Sticky)`、`Some(Transform::Translate { .. })`、`Some(Transform::Scale { .. })` 与 `Some(Point { .. })` 字面量，重复声明以最后一次为准且没有运行期字符串解析

#### Scenario: 畸形粘性、缩放或原点编译失败

- **WHEN** `style!` 收到 `position: Sticky`、`transform: rotate(10deg)`、`transform: scale(1px)`、`transform-origin: 50% 50%` 或三值原点
- **THEN** 编译失败并在诊断中指出对应属性语境，不生成可执行样式规则

### Requirement: 粘性节点保持未缩放正常流、源树关系与 Translate/Scale 不变量（版本 1.15）
`Position::Sticky` SHALL 在正常流构建、flex 分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父容器尺寸与固有尺寸计算中与 `Static` 等价。定位、逐轴溢出、滚动偏移、有效 Translate/Scale、祖先或自身缩放/平移以及 `transform_origin` SHALL NOT 改变兄弟位置、父尺寸、节点 ID、直接父子关系、`children` 顺序、`source_path`、根先序、布局尺寸或重复布局确定性。滚动范围、滚动偏移与粘性求解输入 SHALL 只统计未缩放正常流几何；有效 transform 仅用于包含块候选与层叠上下文判定，SHALL NOT 写回正常流、滚动、粘性求解或未缩放包含块。

#### Scenario: 粘性与缩放不改变正常流空间

- **WHEN** 对同一行/列 flex 视图只把子节点改为 `Sticky`，并分别应用缺省、Translate、Scale、负缩放、零缩放与祖先缩放
- **THEN** 节点数量、ID、父子关系、来源路径、父尺寸、兄弟正常流位置、flex 分组、gap、滚动范围和粘性求解输入逐项相同，仅包含块结果、层叠与最终视觉几何按 transform 规则变化

#### Scenario: 原点与缩放不污染树和滚动输入

- **WHEN** 对含嵌套粘性、滚动、显式原点与祖先/自身 Scale 的视图连续执行两次布局
- **THEN** 两次的节点身份、父子/兄弟关系、`source_path`、正常流几何、滚动范围与粘性求解输入相同，全部公开数值有限且无 panic

### Requirement: 粘性位移按轴、未缩放视口、父内容盒与同轴优先级求解（版本 1.15）
系统 SHALL 仅在最终视觉阶段逐轴求解粘性局部位移，使用 `f64` 中间精度与安全钳制。每个轴独立沿祖先链寻找最近且该轴为 `Scroll`/`Auto` 的容器：找到时以该容器滚动后的未缩放视口边界和滚动后未缩放正常流几何求解；未找到时回退目标视口并保持静态规则。`Clip`、`Hidden`、`Visible`、`overflow-clip-margin`、Translate、Scale、`transform_origin`、相对偏移与粘性自身视觉位移 SHALL NOT 改变参考选择、阈值、父内容盒、合法区间或求解结果。横轴优先 `left` 后 `right`，纵轴优先 `top` 后 `bottom`；百分比参照该轴未缩放约束视口，空区间得到确定零位移，嵌套粘性各自使用未缩放几何求解。

#### Scenario: 缩放与原点不改变粘性求解

- **WHEN** 粘性节点 x/y 轴分别位于不同 `Scroll`/`Auto` 祖先下，路径同时包含 `Clip`、有效 Scale、负缩放、显式原点、相对偏移与 Translate
- **THEN** 每轴仍选择最近同轴可滚动祖先，约束视口、父内容盒、阈值、合法区间与粘性局部位移只由滚动后的未缩放几何决定，缩放仅进入后续最终视觉链

#### Scenario: 无滚动祖先与空区间仍按未缩放规则回退

- **WHEN** 粘性节点没有同轴可滚动祖先或父内容盒小于节点，并带有零缩放、负缩放、显式原点与溢出裁剪边距
- **THEN** 无滚动轴使用目标视口与零滚动静态规则，空区间得到零位移，缩放与边距不改变回退或空区间判定

### Requirement: 粘性视觉位移进入最终缩放几何且与有效 transform 上下文分层（版本 1.15）
系统 SHALL 保持正常流、绝对与固定基础求解不变，只在最终视觉阶段使用确定顺序：先由未缩放布局盒叠加祖先滚动、相对偏移与逐轴粘性视觉位移得到未缩放视觉基准；再应用节点自身变换——`Translate` 不受原点影响，`Scale` 围绕解析后的本地 `transform_origin` 逐轴缩放；最后按从直接父到根的逆序应用祖先变换链。祖先缩放因此作用于后代滚动后的位置、相对/粘性视觉位移、自身变换结果、尺寸与原点视觉位置，但不写回任何未缩放布局或求解输入。缩放结果按轴端点归一化，负缩放反射并得到非负宽高，`scale(0)` 对应轴宽高为零并使节点不可见且不可命中；`transform_origin` 缺省为本地边框盒中心，单独存在不建立上下文。

#### Scenario: 粘性位移、自身变换与祖先缩放顺序确定

- **WHEN** 嵌套滚动容器中存在粘性节点、相对祖先、有效 Scale 祖先、显式原点与自身 Translate/Scale，并只改变一个滚动轴
- **THEN** 内容先按未缩放滚动、相对与粘性得到基准，再应用自身变换，最后逆序应用祖先变换；祖先缩放缩放该视觉位移与尺寸，另一布局轴、滚动范围和粘性求解结果不变

#### Scenario: 负缩放、零缩放与中心原点归一化

- **WHEN** 粘性后代声明缺省中心原点、显式原点、负缩放或含零轴缩放，并位于缩放祖先内
- **THEN** 缺省原点为本地未缩放边框盒中心，Translate 不受原点影响，最终边框盒端点归一化且宽高非负；含零缩放轴的节点 `visible = false` 且不可命中，负缩放按归一化覆盖区参与显示与命中

### Requirement: 粘性缩放裁剪、有效 transform 祖先与条件固定隔离组合（版本 1.15）
每个祖先轴 SHALL 使用缩放后的最终视觉边框盒按 `Clip`、`Hidden`、`Scroll`、`Auto` 逐层求交，仅 `Clip` 轴先在本地未缩放边框盒上应用 `overflow_clip_margin` 扩展，再将本地裁剪几何随节点自身与祖先缩放链变换，不得在最终缩放矩形上直接加未缩放边距；`Visible` 轴保留继承区间。粘性节点自身非 `Visible` 轴裁剪符合条件的后代而不裁剪自身。固定后代 SHALL 仅在路径上不存在有效 transform 祖先时同时重置两轴裁剪基准至目标视口并隔离祖先滚动、相对/粘性位移、祖先变换链与裁剪；存在有效 Translate/Scale 祖先时使用最近候选的未缩放 `content_box` 求解并按普通链消费缩放后最终几何与裁剪。视口或有效裁剪任一轴无正面积交集时保留几何但 `visible = false`。

#### Scenario: 缩放粘性节点的祖先裁剪与自身裁剪

- **WHEN** 缩放粘性节点声明逐轴混合溢出、`overflow-clip-margin` 与祖先缩放，滚动到部分越界位置且其子节点位于本地扩展边距内
- **THEN** 粘性节点自身受缩放后祖先最终边框裁剪且不裁剪自身，其子节点先按本地边距扩展再随节点和祖先缩放，非 `Clip` 轴不扩展，空交集后代不可见

#### Scenario: 有有效 Scale 祖先时固定后代消费缩放链和裁剪

- **WHEN** 粘性/滚动路径中存在有效 `Scale` 祖先，内部固定节点一部分位于祖先缩放后裁剪区外但仍在目标视口内
- **THEN** 固定节点以最近有效 transform 祖先未缩放 `content_box` 为包含块，并沿普通链受缩放后祖先裁剪，越界部分无命令且不可命中；只有移除全部有效 transform 祖先后才按视口隔离规则逃逸

### Requirement: 粘性定位祖先与有效 transform/Scale 绝对包含块候选保持未缩放正常流几何（版本 1.15）
粘性节点作为最近定位祖先时 SHALL 为其绝对定位后代提供未缩放正常流 `content_box` 作为包含块，不因粘性视觉位移、滚动或缩放改写基础求解。系统 SHALL 将具有有效 `Style.transform`（Translate 或 Scale，包括零/负缩放）的祖先纳入绝对包含块候选：绝对包含块取最近满足 `Position != Position::Static` 或有效 transform 的祖先未缩放 `content_box`，无候选时回退目标视口；节点自身有效 transform 不作为自身包含块，但可作为后代候选。固定包含块取最近有效 transform 祖先的未缩放 `content_box`，不存在时回退目标视口；祖先或自身缩放只进入最终视觉链，不改变包含块尺寸与位置。

#### Scenario: 粘性祖先与静态 Scale 祖先竞争最近候选

- **WHEN** 绝对节点位于粘性祖先内，路径更近或更远位置存在带 Translate/Scale 的 `Static` 祖先，且粘性与 Scale 祖先均产生视觉位移/缩放
- **THEN** 包含块取最近满足定位或有效 transform 的祖先未缩放 `content_box`；若为粘性祖先则仍使用未移位正常流参照，缩放与偏移仅沿视觉链影响后代最终几何

#### Scenario: 根、自身与嵌套 Scale 候选

- **WHEN** 根、粘性或固定节点自身声明 `scale(0)` 或负缩放，内部包含绝对或固定后代
- **THEN** 声明节点自身不作为自己的包含块但成为后代的最近有效 transform 候选，包含块仍使用未缩放 `content_box`，嵌套定位继续按最近候选判定

### Requirement: 粘性定位不自动建上下文且按 z-index 与有效 transform/Scale 条件组合（版本 1.15）
`Position::Sticky`、逐轴溢出、滚动、相对/固定定位与单独 `transform_origin` SHALL NOT 自动创建层叠上下文，也不得改写 `z_index` 或源树先序。根节点始终建立上下文；非根节点仅在归一化整数 `z-index` 或有效 `Style.transform`（含 Translate、Scale、零缩放与负缩放）时建立上下文。仅由有效 transform 触发且 `z-index: auto` 的粘性节点 SHALL 作为正常流组中的原子上下文，内部后代不得逃逸；与显式整数并存时仍按整数所在负/正常/正组与同值源先序排序。零缩放节点虽然不可见不可命中，仍保留有效 transform 原子上下文结果。

#### Scenario: 粘性节点在 1.15 的层叠组合

- **WHEN** 分别测试仅 `Position::Sticky`、仅溢出、仅 `transform_origin`、仅 `translate(0, 0)`、仅 `scale(0)`、仅负缩放以及 transform 与整数 z-index 并存的非根粘性节点
- **THEN** 仅粘性、溢出与原点不建立上下文；三种有效 transform 均建立原子上下文或整数组上下文，内部后代不逃逸，零缩放节点仍为上下文但不可见不可命中

#### Scenario: 滚动、粘性与缩放不改写层叠命中优先级

- **WHEN** 粘性节点经滚动、粘性位移、负缩放与显式原点后与外部兄弟重叠，并同时存在原子上下文与整数上下文
- **THEN** `z_index` 与源先序不变，显示与命中共同按最终 `stacking_order`、归一化最终边框与有效裁剪选择唯一最上层可见节点

### Requirement: 粘性边界数值安全、缩放条件固定与双后端一致（版本 1.15）
系统 SHALL 对滚动、粘性、相对偏移、Translate、Scale、`transform_origin`、缩放/原点组合、裁剪边距、逐轴裁剪、包含块候选、条件固定与原子层叠使用 `f64` 中间精度并做有限检查/安全钳制。Translate 非有限分量归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`；Scale 非有限分量归 `1.0`，有限极端值钳制到安全上限；`transform_origin` 非有限分量归 `0.0`，有限极端值钳制到安全上限；负零归零且公开宽高非负。零视口、零缩放、负缩放、极端嵌套与重复布局 SHALL NOT panic、产生非有限值或不确定结果。包含粘性、缩放、原点、裁剪与条件固定的场景 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 共同消费，在既有容差内一致；工作区 SHALL NOT 引入新 crate、`unsafe`、反向/循环依赖、运行期解析器、JIT 或 tracing GC。

#### Scenario: 极端粘性、缩放与条件固定重复布局一致

- **WHEN** 对包含零视口、非有限/极值 inset、滚动偏移、Translate、Scale、原点、祖先/自身比例、显式原点与条件固定的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、几何、裁剪、可见性、层叠上下文/顺序、显示命令与命中逐项相同，所有数值有限且无 panic

#### Scenario: 粘性缩放双后端与旧基线一致

- **WHEN** 使用 CPU 与 GPU 渲染同一包含粘性、Translate/Scale、负/零缩放、原点、裁剪边距、滚动、层叠与条件固定的 `DisplayList`
- **THEN** 两后端矩形、裁剪与像素在既有容差内一致，无 transform 与零平移基线不回归，依赖与安全门禁通过

### Requirement: 文档与蓝图记录版本 1.15 粘性定位迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录版本 `1.15` 粘性定位的 Translate/Scale/原点语法、未缩放求解、确定视觉组合链、负/零缩放归一化、裁剪边距先扩展后缩放、条件固定、层叠与实测命令结果。文档 SHALL 移除“缩放仍完全未实现”等过期声明，并保留 `rotate`、`skew`、多函数列表、百分比/`calc`、三维、完整 CSS `transform`/包含块、`clip-path`、圆角精确裁剪、滚动条、grid、文本测量与增量布局等非目标。

#### Scenario: 粘性文档与 1.15 规格一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证文档
- **THEN** 文档准确说明 1.15 粘性与缩放/原点组合、未缩放求解、缩放裁剪、条件固定与双后端真实证据，无与规格冲突的过期陈述
