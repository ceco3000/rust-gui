# layout-sticky-positioning Specification

## REMOVED Requirements

### Requirement: Position::Sticky 公开并保持级联与 1.15 有效 transform 存在性（版本 1.15）
**Reason**: 1.16 保留公开 Position/Inset/Overflow/Point 与独立级联，但有效 transform 扩展至 Rotate，最终几何与命中升级为精确仿射、凸多边形和局部空间 SDF。
**Migration**: 改用下方“Position::Sticky 公开、级联与 1.16 单函数 transform 语义（版本 1.16）”。

### Requirement: style! 编译期支持 sticky 与 1.15 Translate/Scale/原点映射（版本 1.15）
**Reason**: `style!` 保留 sticky、inset、overflow、translate/scale/origin 映射，并新增严格 rotate 语法及完整拒绝矩阵。
**Migration**: 改用下方“Position::Sticky 公开、级联与 1.16 单函数 transform 语义（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: 粘性节点保持未缩放正常流、源树关系与 Translate/Scale 不变量（版本 1.15）
**Reason**: 未缩放正常流与树不变量保持，不写回范围扩展为 Translate/Scale/Rotate 与精确仿射，且滚动/粘性求解输入不得读取最终视觉。
**Migration**: 改用下方“未缩放正常流、滚动与粘性求解隔离（版本 1.16）”。

### Requirement: 粘性位移按轴、未缩放视口、父内容盒与同轴优先级求解（版本 1.15）
**Reason**: 逐轴求解规则保持不变，并明确不读取自身或祖先的 Translate/Scale/Rotate/原点仿射与本地空间形状。
**Migration**: 改用下方“未缩放正常流、滚动与粘性求解隔离（版本 1.16）”。

### Requirement: 粘性视觉位移进入最终缩放几何且与有效 transform 上下文分层（版本 1.15）
**Reason**: 粘性位移进入未缩放基准后应用 `parent ∘ own` 精确仿射，不再做轴对齐缩放归一化，旋转、非均匀缩放和反射生成精确凸多边形。
**Migration**: 改用下方“粘性位移、精确仿射传播、裁剪与包含块隔离（版本 1.16）”。

### Requirement: 粘性缩放裁剪、有效 transform 祖先与条件固定隔离组合（版本 1.15）
**Reason**: 裁剪升级为精确凸多边形交集，可见性要求正面积交集；固定隔离仍取决于是否存在有效 transform 祖先，且包含零角度 rotate。
**Migration**: 改用下方“粘性位移、精确仿射传播、裁剪与包含块隔离（版本 1.16）”。

### Requirement: 粘性定位祖先与有效 transform/Scale 绝对包含块候选保持未缩放正常流几何（版本 1.15）
**Reason**: 有效 transform 候选扩展至 Rotate（含零角度），粘性祖先及自身仍使用未缩放正常流 `content_box`，不得使用视觉位移或最终仿射。
**Migration**: 改用下方“粘性位移、精确仿射传播、裁剪与包含块隔离（版本 1.16）”。

### Requirement: 粘性定位不自动建上下文且按 z-index 与有效 transform/Scale 条件组合（版本 1.15）
**Reason**: 有效 transform 判定统一覆盖 Rotate（含 `rotate(0deg)`），显示与命中改为消费局部几何、仿射、精确多边形与最终 stacking_order。
**Migration**: 改用下方“显示命中、数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

### Requirement: 粘性边界数值安全、缩放条件固定与双后端一致（版本 1.15）
**Reason**: 数值安全与双后端一致性扩展至仿射逆、旋转、凸半平面、局部 SDF 与 GPU storage buffer，并要求公开结果有限和重复确定。
**Migration**: 改用下方“显示命中、数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

### Requirement: 文档与蓝图记录版本 1.15 粘性定位迭代边界
**Reason**: 文档、蓝图、验证与归档目标升级至 1.16，并须移除 rotate 未实现等过期表述，记录精确仿射、局部 SDF、Clip 与显示迁移。
**Migration**: 改用下方“显示命中、数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: Position::Sticky 公开、级联与 1.16 单函数 transform 语义（版本 1.16）
`rgui_lang` SHALL 公开并重导出 `Position::{Static, Relative, Absolute, Fixed, Sticky}`、`Inset`、`Overflow`、`Point` 与 `Affine2D`，保持 `Position::Sticky` 的 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 逐字段级联并独立保留 inset、overflow、`transform` 与 `transform_origin`，不得折叠或改写存在性；有效 transform 由原始 `Style.transform.is_some()` 判定并覆盖三变体及零值、负与非均匀缩放，单独 `transform_origin` 不构成有效 transform。`style!` SHALL 编译期接受 sticky、inset/overflow、translate/scale/origin 与严格 `rotate(<angle>deg)` 并拒绝全部非法语法，不得回退到运行期解析。

#### Scenario: 定位、变换与原点独立级联

- **WHEN** 基础样式声明 sticky、四边 inset、逐轴溢出、`rotate(0deg)` 与原点，覆盖规则只更新定位或只声明 `scale(0)`/负缩放
- **THEN** 未声明字段保持原值，transform 与原点分别覆盖，显式零角度/零缩放/负缩放保持 `Some`，仅原点不会使 `Style.transform` 变为 `Some`

#### Scenario: sticky 样式与合法/非法 rotate 编译期处理

- **WHEN** `style!` 分别声明合法 sticky、inset、overflow 与 `rotate(+90deg)`/`translate`/`scale`，以及非法角度单位、百分比、`calc()`、多函数 transform 或畸形括号
- **THEN** 合法声明展开为确定公开字段和 `Transform` 与规范角度，非法声明编译失败并给出 `position`/`transform`/`rotate` 语境诊断

### Requirement: 未缩放正常流、滚动与粘性求解隔离（版本 1.16）
`Position::Sticky` SHALL 在正常流、flex 分组、尺寸、gap 与固有尺寸计算中与 `Static` 等价；定位、溢出、滚动、三变体 transform、原点、祖先滚动与最终仿射 MUST NOT 改变兄弟正常流位置、父尺寸、节点 ID、父子关系、`children` 顺序、`source_path`、根先序或重复布局确定性。粘性位移 SHALL 仅在最终视觉阶段逐轴求解：沿祖先链选择最近同轴 `Scroll`/`Auto` 容器，以未缩放视口与滚动后正常流几何求解；横轴优先 `left` 后 `right`、纵轴优先 `top` 后 `bottom`，百分比参照未缩放约束视口，空区间得零位移，且求解不得读取任何仿射或最终本地形状。

#### Scenario: 粘性、缩放与旋转不改变正常流与滚动输入

- **WHEN** 同一行/列 flex 视图分别应用 sticky、translate、scale、负/零缩放、rotate、显式原点与祖先仿射，并连续布局两次
- **THEN** 节点数量、ID、父子/兄弟关系、来源路径、正常流几何、滚动范围、滚动偏移和粘性求解输入逐项相同；两次公开值有限且确定

#### Scenario: 逐轴粘性求解不读取仿射

- **WHEN** 粘性节点 x/y 轴分别位于不同可滚动祖先下，路径同时含 Clip/Hidden、Translate/Scale/Rotate、负缩放、显式原点、相对偏移与 Clip 边距
- **THEN** 每轴仅按最近同轴可滚动祖先、未缩放视口/父内容盒、同轴优先级与空区间规则求位移；所有仿射只进入后续最终视觉阶段

### Requirement: 粘性位移、精确仿射传播、裁剪与包含块隔离（版本 1.16）
粘性视觉位移 SHALL 先与祖先滚动、相对偏移构成未缩放基准，再应用自身单函数变换与祖先逆序链，满足 `parent ∘ own` 精确 `Affine2D`；`Translate` 不移动原点，`Scale`/`Rotate` 围绕本地未缩放 `transform_origin`。粘性定位祖先及有效 transform 祖先 SHALL 以未缩放正常流 `content_box` 作为绝对/固定包含块候选，视觉位移与仿射不得写回，节点自身不作为自身候选。固定子树仅无有效 transform 祖先时重置祖先滚动、位移、仿射与裁剪，否则消费精确结果。`clip_polygon` 为精确凸交集，`overflow-clip-margin` 先本地扩展再变换；`visible` 要求正宽高、非奇异仿射与正面积交集，禁止 AABB 近似。

#### Scenario: 粘性位移、自身变换与祖先仿射顺序

- **WHEN** 嵌套滚动容器中的粘性节点带有相对祖先、Translate/Scale/Rotate、显式原点与 Clip 祖先，并仅改变一个滚动轴
- **THEN** 先由未缩放滚动、相对和粘性得到基准，再应用自身变换与祖先 `parent ∘ own` 精确仿射；最终精确多边形、裁剪、可见性和包含块均符合分层规则

#### Scenario: 粘性祖先候选与条件固定

- **WHEN** 绝对节点位于粘性及 `rotate(90deg)`/非均匀缩放祖先内，固定后代分别位于无有效 transform 与有有效 transform 的滚动裁剪路径中
- **THEN** 绝对包含块取最近定位或有效 transform 祖先的未缩放正常流 `content_box`，不受粘性视觉位移影响；无候选固定重置祖先滚动/位移/仿射/裁剪，有候选固定消费精确最终仿射与凸裁剪

### Requirement: 显示命中、数值安全、双后端与版本 1.16 文档证据（版本 1.16）
`Position::Sticky`、逐轴 overflow、滚动、相对/固定定位与单独 `transform_origin` MUST NOT 自动建立层叠上下文；非根节点仅在显式整数 `z-index` 或原始有效 transform 时建立上下文，有效 transform 触发的 `z-index: auto` 节点原子化。显示 SHALL 消费局部几何、仿射与精确 `Clip`；命中按最终 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒，奇异、零宽高或零缩放轴不可命中。非有限值安全归一、极端值钳制，仿射/逆/凸求交/AABB 使用 `f64` 中间精度且公开结果有限、负零归零、重复确定。CPU/GPU 共享逆仿射局部 SDF 与精确半平面、扩展 uniform 与只读 storage buffer；实现完成 ECC 审查、旧断言迁移与 1.16 文档记录。

#### Scenario: 粘性层叠、旋转裁剪与精确命中

- **WHEN** 粘性节点经滚动、粘性位移、旋转、非均匀缩放与显式原点后与外部兄弟重叠，并查询旋转 AABB 角外区域与精确多边形内点
- **THEN** `z-index` 与源先序不变，角外区域不显示也不命中，精确裁剪内且反仿射后位于本地边框盒内的点按最终 `stacking_order` 命中

#### Scenario: 极端粘性重复布局、双后端与 1.16 文档

- **WHEN** 对含零视口、非有限/极值 inset 与 transform、零/负缩放、旋转、精确原点、条件固定和嵌套裁剪的视图连续布局两次并交给 CPU/GPU
- **THEN** 两次公开几何、裁剪、可见、层叠、显示与命中逐项一致且全部有限、无 panic；两后端在既有容差内一致，旧无 transform 基线不回归，文档准确记录 1.16 能力和全部剩余非目标
