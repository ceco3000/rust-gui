# layout-transform-origin-percentage-foundation Specification

## Purpose

TBD

## Requirements

### Requirement: 受限编译期百分比 transform-origin 语法与 Length 展开（版本 1.23）
`style!` SHALL 在编译期严格解析 `transform-origin`：值 MUST 由恰好两个 ASCII 空白分隔坐标组成，每个轴独立接受无单位有限十进制像素、紧邻小写 `px` 的有限十进制像素或紧邻 `%` 的有限十进制百分比，并可按轴混合单位；数字可选单个 `+`/`-`、含 ASCII 数字与至多一个小数点且至少一位数字，单位必须紧邻数值，负零 MUST 归正零。合法输入 MUST 展开为 `rgui_lang::TransformOrigin { x: Length, y: Length }` 的精确 `Px`/`Percent` 字段并保持重复声明整体替换；实现 MUST NOT 生成运行期字符串解析器。

#### Scenario: 合法百分比、像素、混合坐标与显式零在编译期展开

- **WHEN** `style!` 声明 `transform-origin: 10% 20%`、`0% 50%`、`100% 100%`、`10% 20px`、`-12.5% +4px`、`0px 0%`、`0% 0%`、带合法外围 ASCII 空白或负零的坐标及重复声明
- **THEN** 编译通过并展开为 `TransformOrigin`，每轴保持精确 `Length::Px` 或 `Length::Percent` 身份，负零归正零且参数有限，重复声明只保留最后一次，显式零保持 `Some`，编译产物不含运行期原点字符串解析器

#### Scenario: 关键字、其他单位、数值与数量错误在编译期失败

- **WHEN** `style!` 尝试编译 `center`、`top left`、空值、单值 `10px`、三值 `1px 2px 3px`、`calc(10%) 20px`、`1e2% 20px`、`NaN 0`、`10em 20%`、`10rem 0`、`10pt 20px`、`10vw 0%`、`10PX 20px`、`10%% 20%`、`10 % 20px`、单位前空白、缺失第二坐标或畸形标点
- **THEN** 编译失败，诊断定位源码并包含 `transform-origin` 与参数数量或坐标语境，不生成降级样式、部分 AST、隐式单位转换或运行期解析回退

### Requirement: 公开 TransformOrigin 模型、样式级联与源码迁移（版本 1.23）
`rgui_lang` SHALL 新增并重导出公开 `TransformOrigin { pub x: Length, pub y: Length }`，保持 `Debug + Clone + Copy + PartialEq`；`Style.transform_origin` MUST 从 `Option<Point>` 迁移为 `Option<TransformOrigin>`，保持独立级联、最后声明整体替换与 `Style` 派生。`Point` MUST NOT 被改为长度类型，`LayoutNode.transform_origin` MUST 保持解析后的本地像素 `Point`；实现 MUST NOT 新增专用百分比坐标枚举或重复类型，并须由编译器穷尽迁移仓内全部字段构造与模式匹配。

#### Scenario: 程序化构造与独立级联保留 TransformOrigin 身份

- **WHEN** 通过程序化 `Style` 分别设置 `TransformOrigin` 的 `Px`/`Percent`/混合轴、显式零、多个 class 规则及仅有原点的规则，并查询 `Style::default`、级联覆盖与最终 `LayoutNode`
- **THEN** `Style::default().transform_origin = None`，规则按声明顺序独立覆盖且只保留最后一个原点，显式原点保持 `Some(TransformOrigin)` 与精确 `Length` 身份，`Debug`/`Clone`/`Copy`/`PartialEq` 可用，全部仓内构造与断言迁移到新模型

#### Scenario: 仅原点声明不建立 transform 身份

- **WHEN** 非根节点仅声明 `transform-origin: 10% 20%`、`0px 0%` 或 `100% 100%`，且没有 `transform` 声明
- **THEN** `Style.transform = None`、`LayoutNode.transform_list = None`，不建立层叠上下文或包含块候选，最终仿射保持单位矩阵，仅公开解析后的 `transform_origin`

### Requirement: signed 归一、最终本地 border_box 延迟解析与 f64 数值安全（版本 1.23）
原点两轴的 `Px`/`Percent` 载荷 SHALL 执行同一 signed 归一，保持单位身份且不得提前折算。百分比原点 MUST 在元素最终本地 `border_box` 确定后，按自身 width/height 以 `f64` 比例解析和有限钳制；基准 MUST 包含自身 border 与 padding，不得使用 `content_box`、祖先、包含块、滚动或其他变换中间盒。负百分比与越界原点 SHALL 合法，重复布局 MUST 得到一致的有限结果且无 panic。

#### Scenario: border/padding、零尺寸、负百分比与越界基准

- **WHEN** 布局具有不同 border/padding、显式/自动宽度高度、零宽/零高及祖先尺寸的节点，并声明 `0% 50%`、`100% 100%`、`50% 20px`、`-25% 150%`、`200% -10%` 与 px/% 混合原点
- **THEN** x/y 分别按节点自身最终本地 `border_box.width`/`height` 解析，基准包含自身 border 与 padding 且不受 `content_box`、祖先、包含块、滚动或其他 transform 影响；负百分比与越界原点保持解析结果，零尺寸对应轴归零，重复布局逐项一致且有限

#### Scenario: 非有限与极端载荷归一且显式零/缺省中心可区分

- **WHEN** 程序化注入 `Px(-0.0)`、`Percent(-0.0)`、`NaN`、正负无穷及正负 `f32::MAX` 的 `TransformOrigin`，并比较缺省原点、显式 `50% 50%`、`0px 0%` 与 `0% 0%`
- **THEN** 两轴非有限载荷归零、极值钳制到既有范围、负零归正零且保留 `Px`/`Percent` 身份；缺省原点解析为边框盒中心，显式 `50% 50%` 数值等价但保持 `Some`，显式零解析为零并保持 `Some`，所有公开结果有限且无 panic

### Requirement: 单次原点、单 Translate、列表/祖先组合与布局隔离（版本 1.23）
百分比与像素原点解析为同一本地像素 `Point` 后只应用一次：单个 `Transform::Translate` MUST 保持不依赖原点的直接平移等价路径；单个 `Scale`/`Rotate`/`Skew`/`Matrix` 与所有 `Transform::List` MUST 继续计算 `T(origin) ∘ M ∘ T(-origin)`，其中 `M = F1 ∘ F2 ∘ ... ∘ Fn`，列表顺序不得重排、折叠或重复应用原点；后代传播 MUST 保持 `parent ∘ own`。百分比原点与百分比平移 MUST 各自使用同一节点最终本地 `border_box`。原点变化 MUST NOT 写回正常流、flex、尺寸、定位、滚动范围/偏移、粘性、包含块尺寸或 `source_path`。

#### Scenario: 单函数、列表与祖先传播按单次解析原点组合

- **WHEN** 分别以缺省、像素、百分比及混合单位原点布局单个 `translate`、`scale`、`rotate`、`skew`、`matrix`、`translateX`/`translateY`、单元素列表、多函数混合列表及旋转/缩放祖先下的后代节点
- **THEN** 单个 `translate` 的结果与其原点无关；其他单函数及列表只应用一次解析原点并保持 `F1 ∘ F2 ∘ ... ∘ Fn`，单元素与等价单函数结果一致，祖先链严格为 `parent ∘ own`，百分比原点与平移均使用同一最终本地边框盒，显式 `0% 0%` 与 `0px 0px` 结果一致

#### Scenario: 原点切换不改变布局求解输入

- **WHEN** 给节点或祖先添加、移除、修改像素/百分比原点或切换 `Px`/`Percent`，同时包含 flex、滚动、粘性、相对定位、绝对/固定子节点及百分比 inset
- **THEN** 正常流、尺寸、子节点顺序、margin/padding、定位结果、滚动范围/偏移、粘性输入、未缩放包含块尺寸与 `source_path` 逐项不变，只有最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 百分比原点精确几何、命中与 CPU/GPU 双后端一致（版本 1.23）
原点解析后的最终 `Affine2D` SHALL 继续驱动精确 `border_polygon`/`content_polygon`、与视口及有效祖先裁剪做精确凸交的 `clip_polygon`、保守 AABB 与基于精确交集和有效非奇异仿射的 `visible`；`overflow-clip-margin` MUST 先本地扩展再随最终仿射映射。显示列表 MUST 保持局部几何与单一最终 `Affine2D`，圆角/描边通过既有逆仿射局部 SDF 变形；`hit_test` MUST 按 `stacking_order` 逆序先查精确裁剪、再逆仿射到本地边框盒。CPU、GPU 与无窗口交互 MUST 消费同一最终几何真值；组合后奇异/不可逆时继续不可见、无显示命令且不可命中，不得新增后端字段、分支或 shader 布局。

#### Scenario: 精确多边形、裁剪与逆仿射命中不受 AABB 角外误判

- **WHEN** 对使用 `0% 0%`、`50% 50%`、`100% 100%`、负百分比及越界原点进行缩放、旋转、切变、矩阵与混合列表变换的节点及裁剪祖先，查询变形 AABB 角外点、精确多边形内点、裁剪边界内外点与逆仿射后本地边框边界点
- **THEN** `border_polygon`/`content_polygon`/`clip_polygon` 精确等于对应凸变换与凸交，AABB 仅保守；仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中，负/越界原点按解析位置正确参与变换，奇异组合无命令且不可命中

#### Scenario: CPU、GPU 与无窗口交互消费同一百分比原点显示契约

- **WHEN** CPU 与 GPU 渲染含百分比/混合原点、缩放/旋转/切变/矩阵、px/% 平移列表、裁剪祖先、局部圆角/描边及奇异组合的同一 `DisplayList`，并通过无窗口交互查询命中
- **THEN** 两端在既有容差内渲染一致，GPU scissor 保持保守范围、shader 继续使用精确凸半平面与逆仿射 SDF，交互命中与 CPU/GPU 最终几何一致，不可逆命令跳过，无原点变化基线不回归且不新增后端字段或分支

### Requirement: 1.23 夹具迁移、成熟库评估、文档与剩余非目标（版本 1.23）
实现 MUST 按新语法迁移确认冲突的 UI 夹具并保持其余原点拒绝矩阵继续失败；MUST 完成成熟库评估、ECC Rust/安全审查、完整回归及 `1.23` 文档更新，MUST NOT 虚构迁移或验证结果。实现 MUST NOT 新增第三方依赖、`unsafe`、运行期 CSS/几何解析器、JIT 或 tracing GC。

#### Scenario: 夹具事实与编译诊断回归一致

- **WHEN** 复查并运行 `rgui-lang` UI 编译通过/失败套件与完整 workspace 测试，核对实际迁移的 `style_transform_origin_percent.rs` 及对应 `.stderr`、迁移到 `TransformOrigin` 的 compile-pass/仓内构造，以及其余 `style_transform_origin_*` 拒绝夹具
- **THEN** `10% 20px` 从失败套件移除或迁为通过用例，`center`、单值、三值、指数、表达式与非法单位继续匹配 `transform-origin` 诊断，迁移清单与仓库内容一致，旧 `1.22` 平移/列表原点/裁剪/命中/双后端基线不回归

#### Scenario: 1.23 文档、成熟库评估与真实验证结果一致

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`，并检查 OpenSpec 严格校验、格式/lint、workspace 测试、`rgui-workspace-checks`、垂直切面双后端、metadata、`git diff --check` 与目标体积检查记录
- **THEN** 文档准确说明百分比原点语法、`TransformOrigin` 公开字段迁移、最终本地 `border_box` 基准、signed 归一与 `f64` 解析、显式零/缺省中心、单 Translate/单次原点/列表/祖先、精确几何/命中/CPU+GPU、实际夹具迁移、成熟库评估结论、剩余非目标与真实命令退出结果，不存在把已实现能力列为未实现或把非目标宣称为支持的内容
