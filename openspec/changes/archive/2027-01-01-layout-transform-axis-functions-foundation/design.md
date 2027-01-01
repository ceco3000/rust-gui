# Design

## Context

版本 `1.20` 已把静态二维变换统一为受限函数集合：`translate`、`scale`、`rotate`、`skew`、`skewX`/`skewY` 与 `matrix`。单个函数展开为 `Transform` 变体，2 至 8 项列表展开为 `Transform::List(TransformList)`；布局阶段统一构造最终 `Affine2D`，再复用单一 `transform-origin`、`parent ∘ own` 传播、精确凸裁剪、逆仿射命中与 CPU/GPU 显示契约。

当前底层 `Transform::Translate { x, y }`、`Transform::Scale { x, y }` 及对应 `TransformFunction` 已完整表达单轴平移和单轴缩放；缺少的是 `style!` 对单轴函数名的编译期识别与严格诊断。`translateX(a)`/`translateY(b)` 分别是 `translate(a, 0)`/`translate(0, b)` 的语法糖，`scaleX(a)`/`scaleY(b)` 分别是 `scale(a, 1)`/`scale(1, b)` 的语法糖。因此本能力只扩展编译期语法，不新增公开数据模型、几何计算或后端协议。

## Goals / Non-Goals

**Goals:**

- 在 `style!` 编译期接受严格大小写、紧邻左括号且恰好一个无逗号参数的 `translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`，支持单函数与 1 至 8 项列表普通项。
- 将四个函数精确映射到既有 `Transform::Translate`/`Scale` 与 `TransformFunction::Translate`/`Scale`，未指定轴保持零平移或单位缩放，不新增公开变体、字段或几何类型。
- 锁定与既有 `translate`/`scale` 的等价性，特别保持 `translateY(b) == translate(0, b)`（而非单参数 `translate(b)`）和单参数 `scale(a) == scale(a, a)`。
- 完整继承列表顺序 `F1 ∘ F2 ∘ ... ∘ Fn`、单一原点 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、元数据投影、显式零身份、数值归一、奇异降级、精确凸几何/裁剪、命中与 CPU/GPU 一致性。
- 保持零新增依赖、`unsafe_code = "deny"`、编译期展开和运行期无 CSS 解析器；复查旧 UI 夹具且仅在确认存在时迁移，并将文档更新至 `1.21`。

**Non-Goals:**

- 不改变双轴 `translate(x, y)`、单参数 `translate(a)`、双轴 `scale(x, y)` 或单参数 `scale(a)` 的既有语义。
- 不新增 `TranslateX`/`TranslateY`/`ScaleX`/`ScaleY` 枚举变体、独立公开类型、序列化字段或后端字段。
- 不支持错误大小写、函数名与 `(` 间空白、`translateX/Y` 的非 `px` 单位、`scaleX/Y` 的 `px`、百分比、`calc()`、表达式、指数、非有限字面量、空/逗号/额外参数、嵌套括号、相邻函数无空白、逗号分隔函数或第 9 项。
- 不实现 `matrix3d`、三维/透视、`clip-path`、动画、过渡、完整 CSS transform 引擎或运行期样式/几何解析器。
- 不改变布局流、flex、滚动、粘性、定位、未缩放包含块、GPU uniform/storage 布局或 shader 分支，不引入 JIT、tracing GC、`unsafe` 或新依赖。

## Decisions

### 1. 复用既有 `TransformSpec::Translate`/`Scale` 与公开模型

`rgui-macros` 继续用内部 `TransformSpec::Translate { x, y }` 和 `TransformSpec::Scale { x, y }` 表达解析结果：

- `translateX(a)` -> `TransformSpec::Translate { x: a, y: 0.0 }`；
- `translateY(b)` -> `TransformSpec::Translate { x: 0.0, y: b }`；
- `scaleX(a)` -> `TransformSpec::Scale { x: a, y: 1.0 }`；
- `scaleY(b)` -> `TransformSpec::Scale { x: 1.0, y: b }`。

单函数展开为既有 `Transform::Translate`/`Scale`，列表项展开为既有 `TransformFunction::Translate`/`Scale`。所有派生、`Style.transform: Option<Transform>`、`LayoutNode` 旧字段投影、归一化、仿射、裁剪和渲染代码都无需新增分支。替代方案是增加四个公开枚举变体，但会扩大 API、穷尽匹配和测试迁移面，并产生重复等价表示，因此拒绝。

### 2. 解析分支先精确匹配轴函数，再匹配通用 family

在 `rgui-macros/src/css.rs` 的 `parse_transform_list` 与 `parse_transform` 中，先精确识别 `translateX(`、`translateY(`、`scaleX(`、`scaleY(`，再进入通用 `translate(`/`scale(` 匹配与大小写错误分支，避免 `scaleX` 被误当作 `scale` 前缀或落入未知函数诊断。函数名与 `(` 必须紧邻，识别严格区分大小写，保持 ASCII 空白分隔列表、1 至 8 项容量及重复声明整体替换。

参数解析完全复用现有辅助函数：

- `translateX`/`translateY` 复用 `parse_translate_coordinate`：允许既有可选 `px`、可选 `+`/`-`、ASCII 数字与至多一个小数点，结果必须为有限 `f32`；拒绝其他单位、百分比、表达式、逗号、空值与畸形括号。
- `scaleX`/`scaleY` 复用 `parse_plain_decimal`：允许可选 `+`/`-`、ASCII 数字与至多一个小数点，结果必须为有限 `f32`；拒绝 `px`、百分比、表达式、科学计数法、非有限值与逗号。

每个轴函数只接受恰好一个无逗号参数；不允许第二参数、尾随/双逗号、`calc()`/嵌套括号、数值与单位间非法空白、函数名与 `(` 间空白、无空白相邻函数、错误列表分隔及第 9 项。诊断包含 `transform` 与出错函数或列表分隔语境及具体原因，由 Rust 编译期定位源码；非法输入不生成降级样式、部分可执行代码或运行期解析回退。

### 3. 精确等价表与不改变既有双参数语义

| 新语法 | 精确映射 | 等价旧语法 | 必须保持的区别 |
|---|---|---|---|
| `translateX(a)` | `Translate { x: a, y: 0.0 }` | `translate(a)`、`translate(a, 0)` | 未指定 y 为精确 `0.0` |
| `translateY(b)` | `Translate { x: 0.0, y: b }` | `translate(0, b)` | 不等于单参数 `translate(b)` |
| `scaleX(a)` | `Scale { x: a, y: 1.0 }` | `scale(a, 1)` | 未指定 y 为精确 `1.0` |
| `scaleY(b)` | `Scale { x: 1.0, y: b }` | `scale(1, b)` | 不等于单参数 `scale(b)` |

单参数 `translate(a)` 继续映射到 `(a, 0.0)`，单参数 `scale(a)` 继续映射到 `(a, a)`；本轮不得把 `scale(a)` 改成 x 轴缩放。四个轴函数作为列表项时与旧函数共用同一排序、累积和原点路径，不重排、不折叠、不去重，显式零/单位值不得因看起来是恒等而移除。

### 4. 列表顺序、单一原点与祖先传播

完整变换严格按 `M = F1 ∘ F2 ∘ ... ∘ Fn` 组合，最右函数先作用于点。单个 `Translate`（含 `translateX`/`translateY`）继续走既有等价直接平移路径；单个 `Scale`（含 `scaleX`/`scaleY`）和所有 `Transform::List` 只应用一次 `T(origin) ∘ M ∘ T(-origin)`，不能逐函数应用原点。缺省原点为本地未缩放边框盒中心，显式原点保持局部有限坐标。后代最终仿射继续严格为 `parent ∘ own`，祖先平移、缩放、旋转、切变、矩阵或列表按同一公式传播。

这些变换不得写回正常流、flex 尺寸与分配、margin/padding、定位、滚动范围/偏移、粘性求解、相对偏移或绝对/固定未缩放包含块。存在性仍由 `Style.transform.is_some()` 决定；仅 `transform-origin` 不建立有效 transform。

### 5. 元数据投影与显式零身份

`TransformSpec` 使用既有 `Translate`/`Scale`，因此节点元数据自动遵循现有规则：

- 单个 `Translate`（含 `translateX`/`translateY`）的 `transform_list` 为保序单元素 `Some`，旧字段投影为 `translate_x = x`、`translate_y = y`。
- 单个 `Scale`（含 `scaleX`/`scaleY`）的 `transform_list` 为保序单元素 `Some`，旧字段投影为 `scale_x = x`、`scale_y = y`。
- 多函数列表保留原始函数顺序与对应 `TransformFunction`，旧标量字段继续回退到既有默认值，不尝试从列表中反推投影。

显式 `translateX(0px)`、`translateY(0px)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)` 以及旧单位函数均保持 `Some`，并建立既有有效 transform 身份与上下文候选。`scaleX(0)`/`scaleY(0)` 是显式奇异缩放，不得折叠为缺省或单位缩放。

### 6. 数值归一、奇异降级与精确几何/双后端

平移继续遵循现有归一化：非有限值归 `0.0`，有限值钳制到 `f32::MAX / 4.0`，负零归正零。缩放继续遵循现有归一化：非有限值归 `1.0`，有限值钳制到 `±1_000_000.0`，负零归正零。`translateX`/`translateY` 不改变线性部分；`scaleX(0)`/`scaleY(0)` 或与任意函数、列表、祖先组合后导致行列式为零、低于相对奇异阈值、映射溢出或退化时，复用 `Affine2D::inverse()` 与现有可见性规则：公开几何有限确定、`visible = false`、无显示命令、不可命中、无 panic，重复布局逐项一致。

非奇异结果复用既有精确 `border_polygon`/`content_polygon`/`clip_polygon`；`border_box`/`content_box` 与 `clip_rect` 仅作保守 AABB/scissor。`overflow-clip-margin` 先本地扩展再随完整仿射映射。显示命令保留局部几何与单一最终 `Affine2D`，圆角/描边由局部逆仿射 SDF 变形；命中按 `stacking_order` 逆序执行精确裁剪检查、逆仿射与本地边框盒判断。CPU/GPU 与无窗口交互消费同一真值，不新增后端特定分支、GPU uniform/storage 字段或 shader 布局变化。

### 7. 测试策略与旧夹具事实

初始检查 `rgui-lang/tests/ui/` 未发现可确认的 `translateX`/`translateY`/`scaleX`/`scaleY` 旧失效夹具；现有 `style_transform_list_invalid_function` 使用 `skewZ`。实现阶段先复查再决定是否迁移，只有确认存在把新合法函数断言为非法的夹具时才修改其 `.rs`/`.stderr`，不得在规格、任务或最终报告中虚构三组轴函数夹具迁移。

测试先失败后实现，覆盖：四个函数单函数与 1/2/8 项混合列表；大小写、空白、参数、单位、百分比、表达式、指数、非有限、括号、分隔、额外 token 与第 9 项完整拒绝矩阵；映射字段逐项相等；与 `translate`/`scale` 的等价关系及单参数 `scale(a)` 不变；顺序敏感组合、缺省/显式原点、祖先 `parent ∘ own`；`transform_list` 与旧字段投影、显式零和有效身份、布局输入快照不变；非有限/极端归一、`scaleX(0)`/`scaleY(0)` 与其他奇异组合、精确多边形/裁剪/AABB、逆仿射命中、局部 SDF 与 CPU/GPU 既有容差一致。

### 8. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 覆盖完整 CSS 变换与打包流程，超出受限单函数范围并扩大构建/依赖面，无法替代过程宏内强类型展开 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 不是 CSS 函数解析器，通用变换类型也不能替代现有 `Affine2D` 的有限钳制、奇异与凸几何契约，仍需适配 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，曲线/路径库使用广 | 本轮只扩展轴函数语法，完全复用既有仿射与几何路径，引入只会扩大依赖和 API 面 | 不引入 |

项目已有 `Affine2D`、精确凸裁剪与 `rgui-macros` 编译期解析器。本轮只需在固定白名单增加四个单参数函数，复用现有坐标/缩放解析与 `TransformSpec::Translate`/`Scale`，自研范围极小、无 `unsafe`、无新依赖，直接满足编译期展开、许可证审计与现有布局/几何契约，因此不引入上述库。

## Risks / Trade-offs

- [通用 `translate`/`scale` 前缀误吞轴函数或宽泛大小写分支产生误导诊断] -> 先精确匹配 `translateX(`/`translateY(`/`scaleX(`/`scaleY(`，再处理通用函数与错误大小写，并用完整拒绝矩阵锁定行为。
- [`translateY` 被错误等价为单参数 `translate(b)`，或 `scaleY` 被错误等价为单参数 `scale(b)`] -> 用精确映射表和跨函数等价测试锁定 `translateY(b) == translate(0,b)`、`scaleY(b) == scale(1,b)`，并明确单参数 `scale(a)` 保持 `(a,a)`。
- [显式 `scaleX(0)`/`scaleY(0)` 或单位值被折叠，导致存在性、层叠上下文或奇异行为变化] -> 宏只生成既有显式值，不折叠列表、不省略函数，并验证 `Some` 身份、无命令、不可见与不可命中。
- [轴函数绕过通用列表、原点或祖先路径导致两套几何语义] -> 四个函数只产生既有 `Translate`/`Scale` 值与列表项，复用同一 `F1 ∘ ... ∘ Fn`、单次原点、`parent ∘ own`、精确几何和双后端路径。
- [缺少可确认旧夹具却按模板虚报迁移] -> 规格与任务要求实现前复查，仅确认存在时迁移；测试报告只记录实际发现的夹具。
- [GPU 与 CPU 因语法糖出现不同路径] -> 宏只生成既有 `Translate`/`Scale`，双后端继续读取同一显示契约与最终 `Affine2D`，不新增 uniform/storage 或 shader 分支。
