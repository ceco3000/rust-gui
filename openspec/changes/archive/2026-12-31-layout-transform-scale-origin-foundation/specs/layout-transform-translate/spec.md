## REMOVED Requirements

### Requirement: Transform 类型与 Style、LayoutNode 公开字段兼容
**Reason**: 公开模型扩展为 `Translate`/`Scale`、`Style.transform_origin` 与 `LayoutNode.scale/transform_origin`，需要更新兼容契约。
**Migration**: 改用下方“Transform 类型与 Style、LayoutNode 公开字段兼容（版本 1.15）”。

### Requirement: style! 编译期接受受限 transform translate 语法
**Reason**: 宏语法新增 `scale(...)` 和 `transform-origin`，并需拒绝两者不受支持的语法。
**Migration**: 改用下方“style! 编译期接受受限 transform translate/scale 与 transform-origin 语法（版本 1.15）”。

### Requirement: 有效 transform 进入最终视觉几何并保持布局与布局树不变量
**Reason**: 最终视觉阶段需同时处理 Translate/Scale/原点，不变量还须覆盖未缩放包含块与滚动/粘性求解。
**Migration**: 改用下方“有效 transform 进入最终视觉几何并保持未缩放布局与布局树不变量（版本 1.15）”。

### Requirement: 祖先 translate 按路径传播并仅在无有效 transform 的固定边界重置
**Reason**: 缩放与平移形成不可交换链，祖先缩放也会影响后代；固定边界重置需同时清除祖先缩放链。
**Migration**: 改用下方“祖先 translate 与 scale 按固定顺序传播并仅在无有效 transform 固定边界重置（版本 1.15）”。

### Requirement: 固定节点按有效 transform 候选选择包含块与视觉边界
**Reason**: Scale 祖先同样成为固定包含块候选，几何求解使用未缩放 content_box，最终视觉消费缩放链。
**Migration**: 改用下方“固定节点按有效 transform 候选选择未缩放包含块与缩放后视觉边界（版本 1.15）”。

### Requirement: 裁剪、可见性、显示列表与命中统一消费最终几何和原子层叠顺序
**Reason**: 裁剪边距需先在本地扩展再随缩放变换，显示/命中还需处理负缩放与零缩放。
**Migration**: 改用下方“裁剪、可见性、显示列表与命中统一消费缩放后最终几何和原子层叠顺序（版本 1.15）”。

### Requirement: translate 数值安全、1.14 确定性与双后端一致
**Reason**: 数值与确定性约束需扩展至 Scale、transform_origin、负缩放和零缩放。
**Migration**: 改用下方“translate 与 scale 数值安全、版本 1.15 确定性与双后端一致”。

### Requirement: 文档与蓝图记录版本 1.14 的 translate 迭代边界
**Reason**: 文档必须升级到版本 `1.15` 并记录受限缩放与原点模型。
**Migration**: 改用下方“文档与蓝图记录版本 1.15 的 translate 与 scale 迭代边界”。

### Requirement: 文档保留未实现 transform 函数与平台非目标边界
**Reason**: `scale` 与 `transform-origin` 已在 1.15 实现，不能继续列为未实现；剩余非目标需转向 `rotate`、`skew`、多函数和三维等。
**Migration**: 改用下方“文档保留未实现 transform 函数与平台非目标边界（版本 1.15）”。

## ADDED Requirements

### Requirement: Transform 类型与 Style、LayoutNode 公开字段兼容（版本 1.15）
`rgui_lang` 根模块 SHALL 重导出 `Point` 并公开 `Transform::{Translate, Scale}`；`Style` SHALL 新增独立级联的 `transform_origin: Option<Point>`；`LayoutNode` SHALL 新增归一化 `translate: Point`、`scale: Point`、`transform_origin: Point`。既有 `Translate` 构造、`Style` 字段、布局入口、`Clip`、定位和溢出 API 保持兼容，`translate` 仅自身 Translate 贡献，`scale` 仅自身 Scale 贡献，原点为本地已解析坐标。

#### Scenario: 新旧 API 同时可用

- **WHEN** 构造既有 `Transform::Translate` 与新增 `Transform::Scale`，并解析只声明 `transform-origin` 或 `scale` 的样式
- **THEN** 默认值、字段级联与构造均可编译运行，`translate`/`scale` 互不污染，`transform_origin` 独立覆盖且缺省为中心

#### Scenario: 原点声明不伪装成 transform

- **WHEN** 样式仅设置 `transform_origin` 而未设置 `transform`
- **THEN** `LayoutNode.transform_origin` 仍被解析，`translate=(0,0)`、`scale=(1,1)`，有效 transform 仍为 false

### Requirement: style! 编译期接受受限 transform translate/scale 与 transform-origin 语法（版本 1.15）
`style!` SHALL 保留 `translate(12px, -4.5px)`/`translate(12px)`，并接受 `scale(s)`/`scale(sx, sy)` 与 `transform-origin: <x> <y>`。缩放参数只允许无单位有限 `f32` 字面量，原点只允许两个 ASCII 空白分隔的裸数字或 `px`。重复声明取最后，`-0.0` 归零；MACRO MUST 拒绝单位、百分比、关键字、`calc()`、表达式、科学计数法、非有限值、错误大小写、非法空格、额外 token/参数和畸形括号，并给出含属性语境诊断。

#### Scenario: 合法 translate/scale/origin 展开

- **WHEN** 规则声明 `transform: translate(12px, -4.5)`、`transform: scale(2, -0.5)` 与 `transform-origin: 10 -20px`
- **THEN** 编译期展开为对应公开类型，无运行期解析调用

#### Scenario: 非法缩放和原点被拒绝

- **WHEN** 编译 `transform: scale(1em)`、`transform: scale(1,2,3)`、`transform-origin: 1px`、`transform-origin: 50% 50%` 或 `transform-origin: calc(1px + 2px)`
- **THEN** 编译失败并在诊断中指出对应属性，不生成样式规则

### Requirement: 有效 transform 进入最终视觉几何并保持未缩放布局与布局树不变量（版本 1.15）
系统 SHALL 以原始 `Style.transform.is_some()` 判定有效 transform，覆盖 Translate/Scale 零值与负值。Translate 与 Scale 只进入最终视觉阶段，SHALL NOT 改变正常流、尺寸、flex、margin、padding、`order`、节点 ID、树关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块或布局入口；最终结果统一写入 `LayoutNode` 供查询。

#### Scenario: 旋转互斥子集仍保持完整布局不变量

- **WHEN** 对同一布局分别应用缺省、Translate、Scale 或负/零 Scale，保持非 transform 样式不变
- **THEN** 布局盒、节点身份、父子/兄弟顺序、源路径、滚动与粘性输入和未缩放包含块逐项相同，仅最终视觉字段按 transform 规则变化

#### Scenario: 原点不改变布局

- **WHEN** 对同一带 scale 的视图修改 `transform-origin` 从中心到任意有限本地坐标
- **THEN** 正常流、布局盒、滚动与包含块完全不变，仅最终缩放位置与裁剪变化

### Requirement: 祖先 translate 与 scale 按固定顺序传播并仅在无有效 transform 固定边界重置（版本 1.15）
每个节点 SHALL 先以布局盒、祖先滚动、相对偏移与粘性视觉位移组成未缩放基准，再应用自身变换（Translate 不读原点，Scale 围绕自身解析原点），最后按父到根逆序应用祖先变换链。祖先 Scale SHALL 缩放后代最终位置、尺寸、自身平移/缩放、相对/粘性与滚动后位置；祖先 Translate 继续嵌套累计。固定节点仅在不存在有效 Transform/Scale 祖先时重置祖先滚动、相对/粘性位移、继承变换链与裁剪基准；存在候选祖先时沿普通链消费。

#### Scenario: Translate 与 Scale 祖先非交换组合

- **WHEN** 父节点声明 Scale、子节点声明 Translate（或祖先 Translate、后代 Scale），并与交换顺序的布局比较
- **THEN** 最终边框遵循“子自身先、父后”的固定链；平移不受仅属于缩放的 `transform_origin` 影响，交换组合在缩放原点非退化时得到不同结果

#### Scenario: 固定边界清除或保留整条变换链

- **WHEN** 固定节点分别位于无有效 transform 的滚动/相对/粘性祖先与带 `scale(2)` 和 `translate` 的有效 transform 祖先内
- **THEN** 前者重置全部祖先位移、缩放链与裁剪，后者使用该祖先未缩放 `content_box` 求解并按普通链消费位移、缩放与裁剪

### Requirement: 固定节点按有效 transform 候选选择未缩放包含块与缩放后视觉边界（版本 1.15）
固定节点 SHALL 在最近有效 Transform/Scale 祖先存在时以其未缩放 `content_box` 求解 inset，再按祖先滚动、相对/粘性、Translate/Scale 链生成缩放后最终边框与裁剪；不存在候选时以目标视口为包含块。固定节点自身有效 transform 不作为自身包含块，但成为内部后代候选；节点自身 Scale 只作用于自身与后代最终视觉，不写回固定求解输入。

#### Scenario: 缩放祖先内的固定节点求解与显示

- **WHEN** 带 `scale(2, 0.5)` 的静态祖先作为固定包含块，内部固定节点使用左右/上下 inset 与自身 `translate`
- **THEN** 固定节点按祖先未缩放内容盒求解，最终视觉框消费祖先缩放与自身平移，裁剪由缩放后祖先边界决定

#### Scenario: 缩放固定节点与嵌套固定

- **WHEN** 固定节点自身声明 `scale(-1, 1)` 且内部包含嵌套固定节点
- **THEN** 自身不作为自身包含块但成为嵌套固定候选；嵌套固定按最近候选条件隔离并消费最终缩放几何，不泄漏外层隔离链

### Requirement: 裁剪、可见性、显示列表与命中统一消费缩放后最终几何和原子层叠顺序（版本 1.15）
最终 `border_box`、`content_box`、`clip_rect`、`visible`、`scale`、`transform_origin` 与 `stacking_order` SHALL 是显示列表、命中测试和无窗口交互运行时唯一真值。缩放后祖先边框逐轴求交生成唯一 `clip_rect`；`overflow-clip-margin` 先在本地 Clip 轴扩展再随节点/祖先缩放。`scale(0)` 轴使节点不可见且不可命中，负缩放按归一化覆盖区命中；显示与命中不得重新解析样式或重算链。

#### Scenario: 缩放后可见、显示和命中共享结果

- **WHEN** 布局包含缩放裁剪边距、负缩放重叠兄弟、零缩放节点和被裁剪后代
- **THEN** 显示命令使用最终缩放边框/裁剪，零缩放节点无命令且不可命中，负缩放命中按镜像归一化区域，顺序与 `stacking_order` 完全一致

#### Scenario: CPU 与 GPU 共享同一受限变换结果

- **WHEN** 两后端消费包含 Translate、Scale、原点、固定条件隔离和缩放裁剪的同一 `DisplayList`
- **THEN** 两者在既有容差内一致，且不引入后端独立 Affine 命令或样式重算

### Requirement: translate 与 scale 数值安全、版本 1.15 确定性与双后端一致
系统 SHALL 对 Translate 非有限分量继续按 `normalize_signed` 归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`；对 Scale 非有限分量归 `1.0`、有限极端值钳制到安全上限；对 `transform_origin` 非有限分量归 `0.0`、有限极端值钳制到安全上限。变换链使用 `f64` 中间精度并检查有限性；公开坐标、尺寸、scale/origin 与裁剪有限、负零归零、宽高非负。重复布局逐项一致，CPU/GPU 共享 `DisplayList`，缺省/零平移基线不回归。

#### Scenario: 非有限与极端变换保持有限确定

- **WHEN** 程序化输入包含 `NaN`/无穷/极大 Translate、Scale 与原点，视图含多层缩放和零视口，连续布局两次
- **THEN** 输入按规则归一化/钳制，所有公开字段有限且负零归零，两次几何、裁剪、可见、层叠与显示命令逐项一致且无 panic

#### Scenario: 旧基线与双后端不回归

- **WHEN** 对缺省无 transform 与显式 `translate(0, 0)` 原有场景执行布局、命中与 CPU/GPU 渲染
- **THEN** 除既有 1.14 有效 transform 语义外几何基线不变，两后端在既有容差内一致

### Requirement: 文档与蓝图记录版本 1.15 的 translate 与 scale 迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档，准确记录 `translate`/`scale`/`transform-origin` 语法、中心原点、组合顺序、缩放传播、未缩放包含块、零/负缩放、裁剪/命中/交互与 `1.15` 真实验证结果。文档 SHALL 移除“scale 与 transform-origin 完全未实现”及旧静态平移上限的过期表述，保留本轮非目标。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对语言、几何、架构、蓝图和验证文档
- **THEN** 文档一致说明 1.15 的 translate/scale 组合边界与真实命令结果，版本为 `1.15` 且不存在冲突旧声明

### Requirement: 文档保留未实现 transform 函数与平台非目标边界（版本 1.15）
文档 SHALL 明确受限静态 `Translate` 与 `Scale`（含单原点）已经落地，同时继续把 `rotate`、`skew`、多函数 transform 列表、百分比/`calc`、三维变换、边框宽度/圆角/文本/描边各向异性缩放、`clip-path`、完整 CSS transform/包含块规则、grid、文本测量、增量布局、运行期 CSS 解析器、原生窗口、IME、pointer capture 与完整无障碍列为非目标。

#### Scenario: 非目标边界不夸大

- **WHEN** 阅读语言、几何、架构与蓝图中的 transform 能力说明
- **THEN** 可以区分已实现的 Translate/Scale/transform-origin 与仍未实现的函数、通用仿射、三维、绘制缩放和平台能力
