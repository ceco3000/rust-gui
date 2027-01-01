# Change: 建立受限静态二维单轴 translate/scale 函数语法基础

## Why

版本 `1.20` 已完成受限静态二维 `translate(...)`、`scale(...)`、`rotate(...)`、`skewX(...)`/`skewY(...)`、`skew(...)`、`matrix(...)`、1 至 8 项有序 `transform` 列表、单一 `transform-origin`、公开 `Affine2D`、精确凸裁剪、逆仿射命中与 CPU/GPU 局部空间 SDF。当前 `style!` 仍拒绝常见的单轴平移与单轴缩放函数，无法直接表达“仅沿 x/y 轴平移”或“仅沿 x/y 轴缩放”。

本轮推进版本 `1.21`：在 `style!` 编译期严格接受大小写敏感的 `translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`，并复用既有公开模型，不新增枚举变体、几何类型、后端字段或依赖。新语法分别映射到既有 `Transform::Translate`/`TransformFunction::Translate` 与 `Transform::Scale`/`TransformFunction::Scale`，完整继承列表顺序、单一原点、祖先传播、元数据投影、数值与奇异安全、精确裁剪、命中及双后端语义。

## What Changes

- 扩展 `style!` 编译期 `transform` 函数集合，大小写敏感地接受四个单参数函数：`translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`。函数名必须紧邻 `(`，恰有一个无逗号参数；`translateX`/`translateY` 复用既有平移坐标解析规则（可选 `px`、可选符号、ASCII 十进制数字与至多一个小数点，结果有限），`scaleX`/`scaleY` 复用既有缩放十进制解析规则（禁止 `px`，结果有限）。非法语法必须编译失败，不生成降级样式或运行期解析回退。
- 锁定四个函数到既有公开模型的精确映射：`translateX(a)` 展开为 `Transform::Translate { x: a, y: 0.0 }`（列表项为 `TransformFunction::Translate`），`translateY(b)` 展开为 `Transform::Translate { x: 0.0, y: b }`，`scaleX(a)` 展开为 `Transform::Scale { x: a, y: 1.0 }`，`scaleY(b)` 展开为 `Transform::Scale { x: 1.0, y: b }`。不新增 `Transform`、`TransformFunction`、`TransformList` 变体或字段，既有公开派生与穷尽匹配保持兼容。
- 锁定语法等价关系：`translateX(a)` 与 `translate(a)`、`translate(a, 0)` 等价；`translateY(b)` 与 `translate(0, b)` 等价，且不等于单参数 `translate(b)`；`scaleX(a)` 与 `scale(a, 1)` 等价；`scaleY(b)` 与 `scale(1, b)` 等价；单参数 `scale(a)` 必须继续保持 `(a, a)`。四个函数可作为单函数或 1 至 8 项 ASCII 空白分隔列表的普通项，严格保持 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点，不得重排、折叠或去重，重复 `transform` 声明整体替换。
- 保持原点与祖先语义：单个 `Translate` 沿用既有直接平移等价路径；单个 `Scale` 与任一完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，不得逐函数应用；后代 `local_to_final` 严格满足 `parent ∘ own`。这些变换只改变最终视觉几何，不得写回正常流、flex、尺寸、定位、滚动、粘性或未缩放包含块求解。
- 锁定元数据与存在性：单个 `Translate` 保持既有 `translate_x`/`translate_y` 投影，单个 `Scale` 保持既有 `scale_x`/`scale_y` 投影，多函数列表保序且旧标量字段按既有规则回退默认值；显式 `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 均保持 `Some` 与有效 transform 身份，仅 `transform-origin` 不构成有效 transform。`scaleX(0)`/`scaleY(0)` 是显式奇异缩放，不折叠为单位变换。
- 保持数值归一与数值安全：平移值非有限归 `0.0`、有限值钳制到 `f32::MAX / 4.0`、负零归正零；缩放值非有限归 `1.0`、有限值钳制到 `±1_000_000.0`、负零归正零。仿射组合、逆变换、凸求交与 AABB 继续使用 `f64` 中间精度，公开结果有限、确定、无 panic。`translateX`/`translateY` 不改变线性部分；`scaleX(0)`、`scaleY(0)` 及其与任意函数或祖先组合后的奇异、近奇异、溢出和退化情形继续遵循既有不可逆、不可见、无显示命令且不可命中的统一规则。
- 保持精确几何、裁剪、命中与双后端不变量：非奇异结果复用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`stacking_order`、显示列表、逆仿射命中和局部空间圆角/描边 SDF；CPU/GPU 与无窗口交互共享同一最终真值。不新增几何类型、后端分支、GPU uniform/storage 字段或 shader 布局变化。
- 完整拒绝非法语法：错误大小写（如 `translatex`/`translatey`/`TRANSLATEX`/`TranslateX`/`scalex`/`SCALEY`/`ScaleY`）、函数名与 `(` 间空白、空参数、逗号参数、额外参数、尾随逗号、双逗号、`translateX`/`translateY` 的非 `px` 单位与百分比、`scaleX`/`scaleY` 带 `px` 或百分比、`calc()`/表达式、科学计数法指数、`NaN`/无穷等非有限值、嵌套或畸形括号、无空白相邻函数、错误列表分隔（如逗号分隔函数）以及第 9 项均必须编译失败，并保留 `transform` 与对应函数或列表分隔语境。
- 检查并仅在确认存在时迁移旧失效夹具：现有 `rgui-lang/tests/ui/` 中未发现可确认的 `translateX`/`translateY`/`scaleX`/`scaleY` 旧失效夹具；例如 `style_transform_list_invalid_function` 当前使用 `skewZ`。实现阶段必须复查，仅在确认存在将上述新合法函数断言为非法的夹具时迁移，不得虚构迁移记录。
- 实现并验证后更新语言、布局几何、架构、框架蓝图与验证文档至 `1.21`，准确记录四函数语法、映射、等价性、列表/原点/祖先、元数据、数值与奇异、精确几何/命中/双后端、夹具检查结论、成熟库评估和真实命令结果。明确排除 `matrix3d`、三维/透视、其他单位、百分比、`calc()`、动画、`clip-path`、完整 CSS transform、grid、文本测量、增量布局、运行期 CSS/几何解析器、新依赖、`unsafe`、JIT 与 tracing GC。

## Capabilities

### New Capabilities

- `layout-transform-axis-functions-foundation`: 定义版本 `1.21` 的受限编译期 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数语法、到既有 `Translate`/`Scale` 公开模型的映射、与既有函数的等价关系、列表/原点/祖先传播、元数据/显式零身份、数值与奇异安全、精确几何/显示/命中/CPU/GPU 兼容及验证边界。

### Modified Capabilities

- `compile-time-language`: 扩展 `style!`、`view!`、`script!` 与诊断矩阵，加入四个单轴函数的编译期展开、透明样式传递、脚本驱动、拒绝边界和 `1.21` 文档证据。
- `layout-transform-translate`: 将 `translateX`/`translateY` 纳入平移语法与列表契约，并覆盖 `scaleX`/`scaleY` 作为既有列表项时的顺序、原点、元数据与布局隔离。
- `layout-transform-scale-origin`: 更新缩放公开模型与语法，明确 `scaleX`/`scaleY` 映射、单参数 `scale(a)` 不变、单一原点、奇异缩放与双后端不变量。
- `layout-transform-list-foundation`: 允许四个单轴函数作为 1 至 8 项列表普通项，保持容量、顺序、单一原点、元数据、精确几何、奇异降级与编译诊断。
- `layout-transform-rotate-affine`: 更新仿射公开模型、编译函数集合、原点/祖先传播、精确裁剪、显示/命中与 CPU/GPU 回归至 `1.21`。

## Impact

- `rgui-macros`: 扩展 `rgui-macros/src/css.rs` 的 transform 函数识别与调度，在通用 `translate(`/`scale(` 匹配前精确识别 `translateX(`/`translateY(`/`scaleX(`/`scaleY(`；复用 `parse_translate_coordinate`、`parse_plain_decimal` 与既有 `TransformSpec::Translate`/`Scale`，仅新增编译期解析与诊断，不引入运行期字符串解析。
- `rgui-lang`: 不新增公开枚举变体、字段或依赖；通过宏展开、既有 `Transform::Translate`/`Scale`、`TransformFunction::Translate`/`Scale`、归一化、自身仿射、`LayoutNode` 元数据、精确凸裁剪、逆仿射命中与局部 SDF 路径承接新语法，并新增或扩展 API、宏、布局与 UI 编译测试。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增几何类型、依赖、GPU uniform/storage 字段或后端分支，继续消费同一最终 `Affine2D`、精确 `Clip` 与显示列表，并增加轴函数与既有等价函数及双后端回归。
- 测试与文档: 新增四个函数的编译通过/失败、映射、等价性、列表顺序与容量、原点、祖先传播、元数据、显式零与奇异、极端数值、精确裁剪/命中与 CPU/GPU 对比测试；复查并在确认存在时迁移旧失效夹具；验证通过后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.21`。
