# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform::Matrix/List、公开模型与兼容字段（版本 1.19）
**Reason**: 1.20 的 `skewX`/`skewY` 复用既有 `Transform::Skew`/`TransformFunction::Skew`，需锁定无新变体、旧字段投影与显式零存在性。
**Migration**: 改用下方“Transform::Skew/Matrix/List、公开模型与兼容字段（版本 1.20）”。

### Requirement: style! 编译期 matrix 与 transform 列表语法（版本 1.19）
**Reason**: 编译期 transform 函数集合新增 `skewX`/`skewY` 单轴语法糖，并须与 `translate`、矩阵和列表规则共同保持严格边界。
**Migration**: 改用下方“style! 编译期 skewX/skewY、matrix 与 transform 列表语法（版本 1.20）”。

### Requirement: matrix 与旧函数列表的仿射传播和布局隔离（版本 1.19）
**Reason**: `skewX`/`skewY` 作为既有 `Skew` 普通项参与列表顺序、单一原点和祖先传播，同时继续隔离翻译、流布局与包含块求解。
**Migration**: 改用下方“单轴切变、matrix 与旧函数列表的仿射传播和布局隔离（版本 1.20）”。

### Requirement: 矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.19）
**Reason**: 含 `skewX`/`skewY` 的精确凸几何、局部 SDF、逆仿射命中、奇异降级与 CPU/GPU 显示契约需纳入同一回归。
**Migration**: 改用下方“单轴切变、矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.20）”。

### Requirement: 版本 1.19 数值安全、兼容迁移与文档边界（版本 1.19）
**Reason**: 1.20 保持数值与容量安全、旧夹具迁移、零后端字段变化，并将 `skewX`/`skewY` 从剩余非目标移除。
**Migration**: 改用下方“版本 1.20 数值安全、兼容迁移与文档边界（版本 1.20）”。

## ADDED Requirements

### Requirement: Transform::Skew/Matrix/List、公开模型与兼容字段（版本 1.20）
`rgui_lang` SHALL 保留既有 `Transform`、`TransformFunction` 与 `List` 公开模型，不得为 `skewX`/`skewY` 新增变体或字段。单轴语法 MUST 映射为既有 `Transform::Skew` 的对应单轴字段，`Style.transform` 保持 `Option` 与最后声明覆盖；`LayoutNode.transform_list` 记录自身列表，单旧函数保留字段投影，单矩阵与任意列表旧标量字段回退默认值。

#### Scenario: 单轴切变、单矩阵、含矩阵列表与旧函数公开模型及旧字段投影

- **WHEN** 分别构造并布局 `Transform::Translate`、`Scale`、`Rotate`、`Skew`（含 `skewX`/`skewY` 展开后的单轴值）、`Matrix` 与含单轴切变/矩阵的 `Transform::List`
- **THEN** 单旧函数保留既有变体与对应字段投影，单 `skewX`/`skewY` 的 `transform_list` 为对应单元素 `Some`、旧 skew 字段等于 `(a, 0.0)` 或 `(0.0, b)`；单矩阵及多函数列表 `transform_list` 保序为 `Some`，单矩阵与多函数列表旧标量字段为 `(0,0)`、`(1,1)`、`0.0`、`0.0`、`0.0`；局部盒、仿射和三类多边形反映规范矩阵与祖先链

#### Scenario: 缺省、显式零单轴切变、单位矩阵与旧单位函数可区分

- **WHEN** 分别声明缺省、`translate(0px, 0px)`、`skewX(0deg)`、`skewY(0deg)`、`skew(0deg)`、`matrix(1, 0, 0, 1, 0, 0)`、`matrix(0, 0, 0, 0, 0, 0)` 与含单位矩阵或单轴切变单位项的列表
- **THEN** 缺省 `Style.transform` 与 `transform_list` 为 `None`；其余均为 `Some` 并保留有效 transform 存在性，列表不折叠显式函数，单位矩阵与零角单轴/双轴切变自身仿射等于单位矩阵

### Requirement: style! 编译期 skewX/skewY、matrix 与 transform 列表语法（版本 1.20）
`style!` SHALL 在编译期严格解析 1 至 8 个空白分隔的既有函数及 `skewX`、`skewY`、`matrix`，单轴仅接受一个无逗号有限 `deg` 参数，矩阵仅接受六个有限十进制参数；非法语法 MUST 编译失败且不得生成运行期解析或降级。单函数 SHALL 展开既有变体，多函数 SHALL 展开保序 `Transform::List`，重复声明仅保留最后一次。

#### Scenario: 合法单轴切变、单矩阵与混合列表声明展开

- **WHEN** `style!` 声明 `skewX(20deg)`、`skewY(-30.5deg)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translate(12px, -4.5px)`、`translate(10px, 0px) skewX(20deg) matrix(1, 2, 3, 4, 5, 6) skewY(-10deg) rotate(+90deg) skew(-0.5deg, +30deg)`、8 项含单轴切变/矩阵列表与重复 `transform` 声明
- **THEN** 单旧函数、单轴切变和单矩阵分别展开对应旧变体或 `Transform::Skew`/`Transform::Matrix`，多函数展开有序 `TransformList`，重复声明只保留最后一次且不追加旧列表，负零/角度规范化，编译产物无运行期源码解析

#### Scenario: 非法单轴切变、矩阵、分隔、参数与超限编译期失败

- **WHEN** 尝试编译 `skewx(10deg)`、`SKEWY(10deg)`、`skewX()`、`skewY(10deg, 20deg)`、`skewX(10rad)`、`skewY(10deg,)`、`skewX (10deg)`、`matrix()`、5/7 个参数、空参数、`matrix(1px, 0, 0, 1, 0, 0)`、百分比、`calc()`、指数、`NaN`、大写 `MATRIX`、`matrix3d`、额外 token、`skewX(10deg), rotate(10deg)`、无空白相邻函数或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与 `skewX`/`skewY`/`matrix` 或列表分隔语境及具体原因，不生成运行期解析或降级样式

### Requirement: 单轴切变、matrix 与旧函数列表的仿射传播和布局隔离（版本 1.20）
`skewX(a)`/`skewY(b)` SHALL 等价于既有单轴 `skew` 并作为列表普通项按顺序组合，矩阵按六分量映射，最右函数先作用。完整变换 SHALL 仅应用一次原点，后代仿射满足 `parent ∘ own`；这些变化 MUST NOT 写回正常流、定位、滚动、粘性或未缩放包含块输入，存在性仍依 `Style.transform.is_some()` 判定。

#### Scenario: 单轴切变与矩阵顺序、原点、祖先链精确传播

- **WHEN** 比较 `skewX(20deg) translate(10px, 0px)` 与反序、`matrix(1, 2, 3, 4, 5, 6) skewY(-10deg)` 与反序，并将含单轴切变/矩阵列表置于旋转/缩放祖先下且使用缺省或显式原点
- **THEN** 各顺序严格等于其 `F1 ∘ F2` 结果，自身先按列表顺序再围绕原点应用一次，后代 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射，布局输入逐项不变

#### Scenario: 单轴切变与矩阵存在性、固定边界保持

- **WHEN** 在固定路径上切换仅原点、`skewX(0deg)`、`skewY(0deg)`、单位矩阵、零矩阵、单旧函数与含单轴切变/矩阵混合列表祖先
- **THEN** 仅原点不构成有效 transform；显式零单轴切变、单位/零/混合矩阵均建立候选并按未缩放 `content_box` 与最终仿射参与固定边界，无候选时才重置祖先滚动、位移、仿射与裁剪

### Requirement: 单轴切变、矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.20）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随 `skewX`/`skewY`/矩阵/列表最终仿射映射。`visible` SHALL 依据精确边框与裁剪正面积交集、正本地宽高及有效非奇异最终仿射判定，不得使用变形 AABB。显示命令 SHALL 保持局部几何与单一最终 `Affine2D`，圆角/描边通过既有逆仿射局部 SDF 随单轴/双轴切变与矩阵变形；命中 SHALL 按 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒。单轴切变与缩放/矩阵/列表/祖先组合后行列式为零、近奇异、溢出或不可逆时，节点不可见、无显示命令、不可命中；CPU/GPU 与无窗口交互共享同一最终真值且不新增后端字段、分支或 shader 布局。

#### Scenario: 单轴切变/矩阵显示与 AABB 角外误命中回归

- **WHEN** 对含 `skewX`/`skewY`、反射/切变/非均匀缩放的矩阵与含单轴切变混合列表生成显示列表，并查询变形 AABB 角外点、精确多边形内点、裁剪边界外点与零行列式矩阵点
- **THEN** 命令映射精确等于 `border_polygon` 而非 `border_box`；仅精确裁剪内且反仿射后位于本地边框内的点可命中，AABB 角外不误命中，`skewX`/`skewY` 与等价 `skew` 结果一致，奇异组合无命令且不可命中

#### Scenario: 局部圆角描边与双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含单 `skewX`/`skewY`、单矩阵、含单轴切变/矩阵列表、矩阵/单轴切变祖先裁剪、局部圆角/描边与奇异命令的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面与逆仿射 SDF；两端在既有容差内一致，不可逆命令跳过，旧单函数、双轴 skew 与无变换基线不回归

### Requirement: 版本 1.20 数值安全、兼容迁移与文档边界（版本 1.20）
列表构造 SHALL 拒绝空与超 8 项并按既有规则安全归一单轴切变与矩阵；仿射与几何 MUST 使用 `f64` 中间精度，结果有限、确定、无 panic。实现 SHALL 迁移三组旧失效夹具、保持 `Clip` 与 GPU 布局兼容、完成成熟库评估并更新文档至 1.20，同时明确列出剩余非目标。

#### Scenario: 单轴切变与矩阵非有限、奇异、容量边界、重复布局及夹具迁移

- **WHEN** 用空/9 项构造列表、注入非有限/极端单轴切变与矩阵值、构造单轴切变与零缩放/奇异矩阵/近奇异/溢出及组合奇异并连续布局两次，同时检查三组迁移失效夹具
- **THEN** 非法容量在构造边界返回错误；合法列表的行列式结果、公开矩阵/元数据/多边形/AABB/裁剪与命中有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均跳过，旧失效夹具不再把 `skewX`/`skewY` 断言为非法

#### Scenario: 1.20 文档与实际证据一致

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明 `skewX`/`skewY` 单参数语法与 `Skew` 映射、与 `skew` 等价、公开模型、列表顺序/单一原点、`transform_list` 与旧字段投影、布局隔离、局部 SDF、GPU 兼容、夹具迁移及全部剩余非目标，测试与命令结果来自实际执行
