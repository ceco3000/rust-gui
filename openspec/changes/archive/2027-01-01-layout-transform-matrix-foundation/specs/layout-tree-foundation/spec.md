# layout-tree-foundation Specification

## REMOVED Requirements

### Requirement: 布局与显示分层输出精确局域/最终几何（版本 1.18）
**Reason**: 布局/显示分层契约需从旧函数与列表扩展到单矩阵和含矩阵列表，并保持显示阶段不重解析矩阵、顺序或几何。
**Migration**: 改用下方“布局与显示分层输出精确局域/最终几何（版本 1.19）”。

### Requirement: 布局树公开局部、仿射与精确多边形真值（版本 1.18）
**Reason**: `LayoutNode.transform_list` 与公开真值需保留单矩阵及含矩阵列表顺序，并明确单矩阵和所有列表的旧标量字段回退规则。
**Migration**: 改用下方“布局树公开矩阵、局部仿射与精确多边形真值（版本 1.19）”。

### Requirement: 未缩放盒模型、精确列表多边形与隔离边界（版本 1.18）
**Reason**: 未缩放基准与布局隔离需覆盖矩阵分量、含矩阵列表和显式零矩阵，最终凸多边形由矩阵仿射精确生成。
**Migration**: 改用下方“未缩放盒模型、精确矩阵多边形与隔离边界（版本 1.19）”。

### Requirement: 精确裁剪、可见性、层叠与列表逆仿射命中（版本 1.18）
**Reason**: 精确裁剪、可见性、原子层叠与命中需覆盖矩阵反射/切变/缩放、含矩阵列表及矩阵自身/组合后奇异降级。
**Migration**: 改用下方“精确裁剪、可见性、层叠与含矩阵列表逆仿射命中（版本 1.19）”。

### Requirement: 公开列表几何类型与安全确定性查询（版本 1.18）
**Reason**: 公开模型新增 `Transform::Matrix`/`TransformFunction::Matrix`、六分量归一与矩阵查询契约，安全确定性边界同步扩展。
**Migration**: 改用下方“公开矩阵几何类型与安全确定性查询（版本 1.19）”。

### Requirement: 版本 1.18 兼容迁移、双后端与文档证据（版本 1.18）
**Reason**: 1.19 需保留 1.18 列表/`Clip`/局部 SDF/GPU 布局基线，补充矩阵语义、验证矩阵、文档证据及更新后的剩余非目标。
**Migration**: 改用下方“版本 1.19 兼容迁移、双后端与文档证据（版本 1.19）”。

## ADDED Requirements

### Requirement: 布局与显示分层输出精确局域/最终几何（版本 1.19）
`compute_layout`、`compute_layout_with_scroll_offsets` 与 `LayoutTree::display_list` SHALL 保持既有签名和分层契约。布局阶段从原始 `Style.transform.is_some()` 判定有效 transform，独立解析 `transform_origin`，求得未缩放布局、旧函数、单个矩阵或 1 至 8 项含矩阵列表的仿射、精确多边形/AABB、`visible` 与 `stacking_order`；列表按 `F1 ∘ ... ∘ Fn` 且原点仅对整表应用一次，单个 `Matrix` 也必须执行一般原点路径。显示阶段 MUST NOT 重解析样式、矩阵、列表、几何、包含块、仿射链、裁剪或层叠，只消费节点字段并跳过不可见/不可逆/退化节点，CPU/GPU 与交互共享同一 `DisplayList`。

#### Scenario: 布局输出直接驱动矩阵显示与命中

- **WHEN** 对含单矩阵、含矩阵多函数列表、显式原点、五类定位、混合轴溢出、滚动、粘性、裁剪边距与条件固定的视图布局后调用显示与命中
- **THEN** 显示命令只消费 `local_border_box`、`local_content_box`、`local_to_final`、精确 `Clip`、`visible` 与 `stacking_order`，不重新读取样式或重算矩阵/列表/几何/祖先链，奇异矩阵节点不产生显示命令

#### Scenario: 兼容入口一致

- **WHEN** 分别调用 `build_display_list`、`compute_layout(...).display_list()` 与空偏移显式滚动布局再生成显示列表，包含单矩阵、含矩阵列表、显式单位/零矩阵与奇异矩阵节点
- **THEN** 三者的目标、清屏颜色、命令数量、顺序、局部几何、仿射、颜色与精确裁剪字段完全一致，奇异命令均被跳过

### Requirement: 布局树公开矩阵、局部仿射与精确多边形真值（版本 1.19）
系统 SHALL 公开 `LayoutTree`、`LayoutNode` 与稳定 `LayoutNodeId`，节点保留树关系、`source_path` 与既有字段，并公开 `transform_list`、旧变换/原点字段、局部边框/内容盒、`local_to_final` 与三类精确多边形。`transform_list` 仅记录自身规范化顺序且不累计祖先；无 transform 为 `None`，单旧函数或单矩阵为单元素 `Some`，多函数保留显式/重复/单位/矩阵项。仅单旧函数沿用 1.18 旧标量字段；单矩阵与任意 `Transform::List`（含程序化单元素列表）旧标量字段 MUST 回退为 `(0, 0)`、`(1, 1)` 与 `0.0`。`border_box`/`content_box`/`clip_rect` SHALL 为对应精确多边形的保守 AABB，布局不得改变节点身份或树关系。

#### Scenario: 公开局部与最终矩阵几何字段自洽

- **WHEN** 对无变换、旧单函数、单矩阵、含矩阵 2 至 8 项混合列表、显式单位/零矩阵、反射、负缩放、非均匀缩放与矩阵自身/组合后奇异节点完成布局，并比较局部几何、仿射与最终多边形
- **THEN** `local_border_box` 宽高等于未缩放布局边框尺寸，`local_content_box` 由本地 padding 派生，非奇异节点 `local_to_final` 映射局部四角精确等于 `border_polygon` 顶点（矩阵形成相应精确凸多边形），三个 AABB 为对应多边形的保守边界；奇异节点公开几何有限且安全退化

#### Scenario: 树身份、矩阵顺序与旧字段投影稳定

- **WHEN** 对含嵌套旧函数、单个矩阵与顺序相关含矩阵列表、显式单位/零矩阵、五类定位、滚动与混合轴溢出的视图连续布局两次
- **THEN** 两次节点数量、ID、父子关系、来源路径、子序列与全部公开元数据逐项一致；`transform_list` 按自身输入顺序保留完整矩阵与函数且不包含祖先累计，单矩阵与多函数列表的旧字段为既定默认值，仅单旧函数保持旧投影

### Requirement: 未缩放盒模型、精确矩阵多边形与隔离边界（版本 1.19）
既有像素盒模型、flex、自动尺寸、`box-sizing`、`min/max`、gap 与百分比求解 SHALL 保持未缩放语义；`Sticky` 与 `Static` 等价参与正常流，`Absolute`/`Fixed` 不贡献父级流尺寸。正常流、滚动范围/偏移、粘性求解、相对偏移与绝对/固定包含块 MUST 使用未缩放基准，父级或自身矩阵分量、含矩阵列表、原点与最终仿射不得写回这些输入。最终 `border_polygon` SHALL 是局部边框盒经 `local_to_final` 映射的精确凸多边形，`content_polygon` 对应本地内容盒，`overflow-clip-margin` 先本地扩展再随完整变换映射；矩阵反射、切变、非均匀缩放、负缩放、零矩阵与含矩阵有序列表不得被替换为 AABB 归一化近似。固定节点无有效 transform 祖先时 SHALL 重置祖先滚动、位移、仿射与裁剪到目标视口；单矩阵、含矩阵列表与显式单位/零矩阵仍作为有效 transform 候选。

#### Scenario: 矩阵变换不写回布局与未缩放包含块

- **WHEN** 对同一视图分别应用单矩阵、顺序相关含矩阵列表、显式单位/零矩阵、负行列式与混合轴列表，并包含 Absolute/Fixed/Sticky 后代和滚动
- **THEN** 正常流、父尺寸、flex、margin/padding、兄弟分配、滚动范围/偏移、粘性输入、相对偏移与绝对/固定包含块尺寸逐项不变，仅最终仿射、精确多边形、裁剪、显示与命中变化

#### Scenario: 固定边界与显式单位/零矩阵候选

- **WHEN** 固定节点路径仅含滚动、位移、原点或 overflow 祖先，或含单矩阵、含矩阵列表、显式单位矩阵与零矩阵有效 transform 祖先
- **THEN** 前者以目标视口求解并重置祖先滚动、位移、仿射与裁剪；后者使用最近有效 transform 祖先的未缩放 `content_box`，并在最终视觉阶段消费其矩阵或列表仿射与精确凸裁剪

### Requirement: 精确裁剪、可见性、层叠与含矩阵列表逆仿射命中（版本 1.19）
布局树 SHALL 统一输出节点精确继承 `clip_polygon`、保守 `clip_rect`、`visible`、`border_polygon`、`content_polygon` 与最终 `stacking_order`。`clip_polygon` 为视口与有效祖先裁剪的精确凸交集，`overflow-clip-margin` 先本地扩展再随矩阵或列表仿射变换；`visible` 要求正本地面积、非奇异最终仿射及边框与裁剪正面积交集，不得用变形 AABB 判定。有效单矩阵与含矩阵 `Transform::List`（含显式单位/全零矩阵）按原始 `Style.transform.is_some()` 建立原子层叠上下文。`hit_test` SHALL 按 `stacking_order` 逆序执行精确裁剪→逆仿射→本地边框盒，矩阵自身、列表或与祖先组合后奇异/不可逆、溢出、零尺寸或零缩放轴不可命中。

#### Scenario: 矩阵 AABB 角外误命中与精确边界回归

- **WHEN** 对顺序相关含矩阵列表、显式单位/零矩阵、反射与切变矩阵节点查询变形 AABB 角外点、精确裁剪内但局部边框外点以及精确多边形内点
- **THEN** 仅精确裁剪内且反仿射后位于本地边框盒内的点可命中，最上层可见节点按 `stacking_order` 返回，AABB 角外区域不误命中

#### Scenario: 嵌套矩阵裁剪、正面积可见与组合奇异降级

- **WHEN** 多层含矩阵列表、矩阵反射/切变或非均匀缩放祖先设置 `overflow: clip` 与边距并裁剪部分越界后代，且节点包含零行列式矩阵或与祖先组合后落入相对奇异阈值
- **THEN** 非奇异后代 `clip_polygon` 为逐层凸交集，`clip_rect` 是保守 AABB；仅精确交集正面积时 `visible = true`，矩阵自身/组合后奇异、无正面积或不可映射节点 `visible = false`、无显示命令且不命中，重复布局结果一致

### Requirement: 公开矩阵几何类型与安全确定性查询（版本 1.19）
`rgui_graphics_core` SHALL 公开 `Affine2D`/`ConvexPolygon`，`rgui_lang` 重导出 `Transform`、五变体 `TransformFunction`、`TransformList`、`TransformListError`、`MAX_TRANSFORM_FUNCTIONS = 8`、`Affine2D` 与 `Point`。`Transform` 与 `TransformFunction` 新增同字段 `Matrix { a, b, c, d, tx, ty }` 并映射为 `Affine2D`。`TransformList::new` 拒绝空与超 8 项、保序且可只读访问，公开值类型保持 `Debug + Clone + Copy + PartialEq`。列表按 `acc.after(Fi)` 得 `F1 ∘ ... ∘ Fn`；矩阵归一、`f64` 中间精度、相对奇异阈值与旧 `skew_degrees` 语义 MUST 保持，极端输入安全归一或返回错误且无 panic。

#### Scenario: 矩阵、旧仿射与含矩阵列表凸多边形基础查询

- **WHEN** 构造平移、缩放、旋转、skew、矩阵与 1 至 8 项含矩阵混合列表，并计算 `outer.after(inner)`、列表累积、点映射、逆矩阵、多边形 `bounds`/`contains`/`transformed` 与凸求交
- **THEN** 组合顺序先 `inner` 后 `outer`，列表按 `F1 ∘ ... ∘ Fn` 且最右先作用，矩阵六字段与映射公式精确一致，旧 `skew_degrees` 字段保持规定公式，逆矩阵可回映原点，凸多边形保持规范绕序与保守 AABB，奇异或非有限矩阵逆变换返回 `None`

#### Scenario: 极端矩阵输入与列表容量边界可重复且无 panic

- **WHEN** 构造空/1/2/8/9 项列表，对零矩阵、零/负行列式、奇异/极端矩阵、旧函数与矩阵组合奇异、非有限或极端 transform、极端原点、零视口和多层矩阵/旋转/倾斜裁剪连续布局并查询两次
- **THEN** 空列表与 9 项返回对应构造错误；合法输入的所有公开仿射、列表元数据、多边形、AABB、裁剪、可见与命中结果有限、负零归零且逐项一致，无 panic

### Requirement: 版本 1.19 兼容迁移、双后端与文档证据（版本 1.19）
`Clip` SHALL 保持 `{ rect, polygon }`、`Debug + Clone + PartialEq`（仅 `Clone`）、`Clip::new(rect)` 与 `Clip::from_polygon`，调用点继续 `.clone()`。矩形显示命令保持 `affine`，圆角与描边在局部空间随单矩阵或含矩阵列表变形，旧无变换、旧四函数、1.18 列表与 `Clip` 基线不回归。CPU/GPU 共享逆仿射局部 SDF、精确凸半平面与保守 scissor，保持 `UNIFORM_SIZE` 与只读 storage buffer，不新增后端矩阵分支或 GPU 字段。实现 SHALL 覆盖矩阵 API、语法、顺序/原点/传播、元数据、隔离、奇异与双后端回归，完成 ECC Rust/安全审查并更新 1.19 文档与真实证据，保留既有剩余非目标。

#### Scenario: 旧无变换/旧函数/1.18 列表基线与 Clip 兼容

- **WHEN** 回归无 transform、单函数 translate/scale/rotate/skew、1.18 有序列表、单位仿射、`Clip::new(rect)`、`DisplayList::fill_rect`/`stroke_rect` 与显式 `affine` 场景
- **THEN** 旧签名与轴对齐裁剪继续可用，旧几何/显示/像素基线不回归，`Clip` 复制调用点经 `.clone()` 正常编译，单矩阵与含矩阵列表的公开字段按 1.19 规则输出

#### Scenario: 双后端与 1.19 文档证据

- **WHEN** CPU 与 GPU 渲染含单矩阵、含矩阵列表、矩阵/旋转/非均匀缩放祖先、精确凸裁剪、局部圆角/描边和奇异矩阵命令的同一 `DisplayList`，并核对文档
- **THEN** 两端在既有容差内一致且奇异命令跳过，文档准确记录 1.19 矩阵公开模型/语法/顺序/单一原点、分量归一、元数据回退、布局与精确几何真值、成熟库评估、断言迁移、GPU uniform/storage 兼容、真实验证命令结果与剩余非目标
