# rgui 编译期语言子集

本文完整描述 `rgui-lang` 重导出的三个过程宏 `view!`、`style!`、`script!` 的能力边界与拒绝项。它们只接受静态子集，由 `rgui-macros` 在编译期解析并展开为原生 Rust 代码；运行期不存在 HTML/CSS/JavaScript 解析器、解释器、脚本引擎或 JIT。

> 版本状态：2027-01-02，版本 `1.25` 在 `1.24` 受限编译期百分比缩放、`1.23` 受限百分比原点、`1.22` 受限百分比平移、`1.21` 单轴平移/缩放函数、`1.20` 单轴切变、`1.19` 受限静态二维矩阵仿射与 `1.18` 受限静态二维 `transform` 列表基础上，新增受限编译期角度单位基础：`rotate`、`skew`、`skewX`、`skewY` 的角度参数接受紧邻且严格小写的 `deg`、`rad`、`grad`、`turn`，执行 `严格语法`（可选单个符号、至多一个小数点、外围 ASCII 空白；拒绝裸数字、百分比、其他单位、错误大小写、数字与单位间空白、表达式、`calc()`、指数与非有限值）与完整 `拒绝矩阵`；编译期以 `f64` 换算并按 `f64 → f32` 折算为有限 `f32` 度值，检查原始值、换算结果与最终 `f32` 的 `有限性` 并将 `负零` 归 `+0.0`，直接展开既有 `Transform`/`TransformFunction` 的 `f32` 度字段；`公开模型不变`，不新增 `Angle`/`AngleUnit` 类型、字段或枚举变体，也不保留源码词法身份。`rotate` 换算后复用既有 `(-180, 180]` `归一`，`skew`/`skewX`/`skewY` 保持 `非周期` 存储语义，`未指定轴` 与 `skewX`/`skewY` 的缺省轴精确为 `+0.0`，保持 `单轴等价`；列表、原点、仿射、裁剪、命中与 CPU/GPU/runtime 契约不变；`无运行期` CSS/几何解析器、无 `新依赖` 或 `unsafe`，经过 `成熟库评估`（`cssparser`、`lightningcss`、`euclid`、`kurbo`）后均 `不引入`。1.24 历史能力继续保留：`scale`/`scaleX`/`scaleY` 每个参数独立接受有限十进制无单位值或紧邻小写 `%` 的百分比（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），编译期以 `f64` 折算为有限 `f32` 比例、负零归 `+0.0`，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份；`rotate`/`skew`/`matrix` 百分比继续拒绝。1.23 至 1.16 历史能力继续保留：百分比原点、百分比平移、单轴函数、单轴切变、矩阵、列表、单函数二维变换与通用仿射、精确凸裁剪。当前仍不在静态子集内的项包括 `transform-origin` 关键字、单值简写、`calc()`、其他单位、三维原点；`rotate`/`skew`/`matrix` 百分比、`calc()`、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期 CSS 解析器、新依赖、`unsafe`、JIT/GC。

## 1. 编译期展开机制

> 兼容性备注：1.22 起 `Transform::Translate`/`TransformFunction::Translate` 的 `x`/`y` 为 `Length`；旧调用方从 `f32` 迁移为 `Length::Px(...)`，单参数 scale(a) 仍表示 `(a, a)`，`scaleX`/`scaleY` 不改变既有 `scale(...)` 语义。未指定平移轴生成显式 `Length::Px(0.0)`，显式 translateX(0px)、translateY(0px)、translate(0%, 0%) 与显式零/单位保留有效 transform 身份，不折叠为缺省值。列表继续以 `acc.after` 按 `F1 ∘ ... ∘ Fn` 保序，整表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，祖先传播保持 `parent ∘ own`。1.23 起 `TransformOrigin { x: Length, y: Length }` 成为公开类型并从 `rgui_lang` 重导出，`Style.transform_origin` 为 `Option<TransformOrigin>`，直接构造 `Style` 的旧 `Option<Point>` 调用方需迁移为 `Length::Px`/`Length::Percent`；两轴 signed 归一保留单位身份，百分比在最终本地 border_box 以 `f64` 解析，显式零/缺省中心与显式 `50% 50%` 的数值等价但 `Style` 身份保留，仅原点不构成 transform 身份，`LayoutNode.transform_origin` 仍是解析后的本地像素 `Point`。无 GPU 专用原点分支，无新增 uniform/storage 或依赖，无 `unsafe`。1.24 起 `scale`/`scaleX`/`scaleY` 支持无单位或紧邻 `%`，公开 `f32` 模型不变，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份，显式零/单位与 `scale(100%)`/`scaleX(1)` 等显式 `Some` 身份保留，列表、单次原点与祖先传播不变；无 GPU 专用缩放百分比分支，无运行期解析器、无新增依赖或 `unsafe`。 1.25 角度单位继续复用并扩展编译期参数解析：`rotate`/`skew`/`skewX`/`skewY` 接受紧邻且严格小写的 `deg`/`rad`/`grad`/`turn`，执行严格语法与拒绝矩阵，以 `f64` 换算后执行 `f64 → f32` 有限性检查、负零归 `+0.0`；公开 `Transform`/`TransformFunction` 的 `f32` 度字段不变，不新增 `Angle`/`AngleUnit` 类型，不保留源码词法身份；`rotate` 继续归一，`skew` 非周期、未指定轴精确 `+0.0` 且保持单轴等价；无运行期解析器、无新依赖、无 `unsafe`。

> 历史版本基线：1.25 继续保留 1.24 百分比缩放、 1.23 百分比原点、1.22 百分比平移、1.21 单轴函数、1.20 单轴切变、1.19 矩阵、1.18 列表、1.17 受限静态单函数二维变换与 1.16 旋转仿射及精确凸裁剪能力。

- `rgui-macros` 是 workspace 中唯一的 `proc-macro = true` crate，实现 `view!`、`style!`、`script!` 三个过程宏。
- `rgui-lang` 通过 `pub use rgui_macros::{script, style, view};` 重导出这些宏，并从 `rgui-graphics-core` 重导出 `Affine2D` 与 `Point`（不重导出 `Clip`），同时提供展开结果引用的普通 Rust 数据结构（`ViewNode`、`StyleSheet`、`Style`、`Selector` 等）与布局函数 `build_display_list`。
- `syn`、`quote`、`proc-macro2` 只声明在 `rgui-macros/Cargo.toml` 中，属于编译期依赖；运行期目标依赖闭包不包含它们。
- 宏展开结果直接进入 Rust 编译器的类型检查与借用检查：未声明标识符、类型不匹配、借用错误均由 Rust 编译器在宏调用位置报告。
- `script!` 不是 JavaScript 解析器或执行器：它以 Rust token 流接收输入，经 `syn` 解析为 Rust `Block`，再按白名单校验语句与表达式后**直接展开为原生 Rust 语句块**。生成状态与数据完全由 Rust 所有权、借用和普通 Rust 分配管理，不依赖 tracing GC 或外部 VM 堆。

## 2. `view!` 静态视图宏

### 2.1 支持的标签与属性

- 标签白名单：`Column`、`Row`、`Panel`、`Label`、`Button`。
- 属性白名单：`class`、`id`、`label`、`on-click`。
- 属性必须写成 `name=value`，值只能是字符串字面量或 `{...}` Rust 表达式。
- 整个输入只允许一个根标签；空输入或出现多个根标签会报错。
- `Label` 与 `Button` 不允许包含子节点，且必须提供 `label` 属性。
- 只有 `Column`、`Row`、`Panel` 允许子节点；子节点只能是嵌套标签或 `{...}` 表达式。
- `{...}` 子节点必须实现 `IntoViewChildren<M>`；当前支持单个 `ViewNode<M>` 或 `Vec<ViewNode<M>>`。
- 标签支持自闭合 `<Tag ... />` 与成对闭合；闭合标签名必须与开启标签一致，缺失或错配会在编译期报错。

### 2.2 生成语义

- 标签展开为 `rgui_lang::ViewNode::new(rgui_lang::Tag::<Tag>)`。
- `class` 静态/动态值按空白拆分成类名列表；`id`、`label` 设置对应字段。
- `on-click` 生成 `EventBinding { name: "click", message: <expr 或字符串> }` 并附加到事件列表。
- 属性按书写顺序链式应用，子节点通过 `extend_child` 依次加入。

### 2.3 拒绝项

- 未知标签或未知属性。
- 属性缺少 `=`、缺少值、值既不是字符串字面量也不是 `{...}` 表达式。
- 多根标签、空输入、标签缺少 `>`、缺少闭合标签、闭合标签不匹配。
- `Label`/`Button` 带子节点，或缺少 `label`。
- `Column`/`Row`/`Panel` 下出现除标签和 `{...}` 之外的子节点 token。

## 3. `style!` 静态样式宏

### 3.1 输入与选择器

- `style!` 只接受单个字符串字面量；传入其他 token 会在编译期报错。
- 样式表由若干 `selector { property: value; ... }` 规则组成；缺少 `{`、`}`、`:`、`;` 或属性名为空都会报错。
- `selector` 支持：
  - 标签选择器：仅 `Column`、`Row`、`Panel`、`Label`、`Button`；
  - 类选择器：`.name`；
  - ID 选择器：`#name`；
  - 同一段内可组合标签、类、ID（需同时匹配）；
  - 空白分隔多段表示后代关系，例如 `Column .active`。
- 名称字符仅允许 ASCII 字母、数字、`-`、`_`；标签必须以 ASCII 字母开头。
- 显式拒绝包含 `>`、`+`、`~`、`*`、`[`、`]`、`:`、`,`、`(`、`)`、`'`、`"`、`\` 的选择器；不支持伪类、属性选择器、子选择器、兄弟选择器、通配符、分组、转义与引号。

### 3.2 支持的属性与值

| 属性 | 允许值 | 说明 |
|---|---|---|
| `display` | `flex` | 仅此一个值，展开为 `display_flex = Some(true)` |
| `flex-direction` | `row`、`column` | 行列方向 |
| `gap` | 非负长度（裸数字、`px` 或百分比） | 统一子项与行间间距；具体轴字段优先 |
| `row-gap` | 非负长度（裸数字、`px` 或百分比） | 物理行间距；未声明时回退 `gap` |
| `column-gap` | 非负长度（裸数字、`px` 或百分比） | 物理列间距；未声明时回退 `gap` |
| `padding` | 非负数字或带 `px` 的非负数字 | 四边内边距；编译期拒绝百分比 |
| `margin` | 非负数字或带 `px` 的非负数字 | 四边外边距；编译期拒绝百分比 |
| `width` | 非负长度（裸数字、`px` 或百分比） | 宽度 |
| `height` | 非负长度（裸数字、`px` 或百分比） | 高度 |
| `min-width` | 非负长度（裸数字、`px` 或百分比） | 最小宽度约束 |
| `max-width` | 非负长度（裸数字、`px` 或百分比） | 最大宽度约束 |
| `min-height` | 非负长度（裸数字、`px` 或百分比） | 最小高度约束 |
| `max-height` | 非负长度（裸数字、`px` 或百分比） | 最大高度约束 |
| `box-sizing` | `border-box`、`content-box` | 显式尺寸解释方式；缺省 `border-box` |
| `overflow` | `visible`、`clip`、`hidden`、`scroll`、`auto` | 两轴溢出简写；缺省同时为两轴取 `visible`，`clip` 仅静态裁剪对应轴非固定后代且不建立滚动容器，`hidden` 仅裁剪对应轴后代，`scroll`/`auto` 建立对应轴可滚动容器并参与最终裁剪 |
| `overflow-x` | `visible`、`clip`、`hidden`、`scroll`、`auto` | 横向溢出策略；仅覆盖横向轴 |
| `overflow-y` | `visible`、`clip`、`hidden`、`scroll`、`auto` | 纵向溢出策略；仅覆盖纵向轴 |
| `overflow-clip-margin` | 非负有限像素长度（ASCII 数字与至多一个小数点，可选小写 `px`） | 仅扩展有效 `clip` 轴的最终后代裁剪区间；缺省 `0px`，裸数字按像素 |
| `flex-grow` | 非负有限无单位数字 | 主轴正自由空间增长权重 |
| `flex-shrink` | 非负有限无单位数字 | 主轴负自由空间收缩权重；缺省 `0` |
| `flex-basis` | `auto` 或非负像素长度 | 主轴基准尺寸；编译期拒绝百分比 |
| `justify-content` | `flex-start`、`flex-end`、`center`、`space-between`、`space-around`、`space-evenly` | 主轴分布 |
| `align-items` | `stretch`、`flex-start`、`flex-end`、`center` | 交叉轴对齐 |
| `flex-wrap` | `nowrap`、`wrap`、`wrap-reverse` | 单行、换行或反向换行 |
| `align-content` | `stretch`、`flex-start`、`flex-end`、`center`、`space-between`、`space-around`、`space-evenly` | 仅 `wrap`/`wrap-reverse` 生效的行盒交叉轴分布与拉伸 |
| `align-self` | `auto`、`stretch`、`flex-start`、`flex-end`、`center` | 子项交叉轴对齐；`auto` 回退父级 `align-items` |
| `order` | 可选 `+`/`-` 加 ASCII 十进制整数，解析为 `i32` | 视觉定位顺序；不重排布局树 |
| `z-index` | `auto`，或可选 `+`/`-` 加 ASCII 十进制 `i32` 整数 | 静态层叠顺序与层叠上下文；非根节点在显式整数或有效 `transform` 时建立层叠上下文，当前不包含完整 CSS 层叠阶段 |
| `position` | `static`、`relative`、`absolute`、`fixed`、`sticky` | 静态、相对、绝对、固定与粘性定位基础；缺省 `static`；`relative` 启用本地视觉偏移，`absolute` 启用到最近定位或有效 `transform` 祖先包含块的轴求解，`fixed` 存在最近有效 `transform` 祖先时以其 `content_box` 为包含块、否则以目标视口为包含块并条件隔离祖先累计，始终脱离父级正常流，`sticky` 继续参与正常流，仅在最终视觉阶段逐轴独立寻找最近同轴可滚动祖先（无同轴滚动祖先时该轴回退目标视口）并按父正常流 `content_box` 逐轴求解位移 |
| `top` | `auto`，或可选 `+`/`-` 的有符号 `px`/百分比/裸数字 | 上侧 inset：`relative` 正值向下、负值反向；`absolute`/`fixed` 作为上边界锚定；`sticky` 作为纵向起始侧视觉边界；裸数字按 `px` |
| `right` | `auto`，或可选 `+`/`-` 的有符号 `px`/百分比/裸数字 | 右侧 inset：`relative` 正值向左、负值反向；`absolute`/`fixed` 作为右边界锚定；`sticky` 作为横向终点侧视觉边界；裸数字按 `px` |
| `bottom` | `auto`，或可选 `+`/`-` 的有符号 `px`/百分比/裸数字 | 下侧 inset：`relative` 正值向上、负值反向；`absolute`/`fixed` 作为下边界锚定；`sticky` 作为纵向终点侧视觉边界；裸数字按 `px` |
| `left` | `auto`，或可选 `+`/`-` 的有符号 `px`/百分比/裸数字 | 左侧 inset：`relative` 正值向右、负值反向；`absolute`/`fixed` 作为左边界锚定；`sticky` 作为横向起始侧视觉边界；裸数字按 `px` |
| `transform` | 1 至 8 个精确大小写变换函数，以至少一个 ASCII 空白分隔：`translate(x)` / `translate(x, y)`、`translateX(x)`、`translateY(y)`、`scale(s)` / `scale(sx, sy)`、`scaleX(sx)`、`scaleY(sy)`、`rotate(<angle>)`、`skew(<angle>)` / `skew(<angle>, <angle>)`、`skewX(<angle>)`、`skewY(<angle>)`、`matrix(a, b, c, d, tx, ty)`；`translate`/`translateX`/`translateY` 坐标接受无单位、`px` 或 `%`，`scale`/`scaleX`/`scaleY` 参数接受无单位有限十进制或紧邻 `%` 并在编译期折算为 `f32` 比例；`rotate`/`skew`/`skewX`/`skewY` 的角度接受紧邻且严格小写的 `deg`/`rad`/`grad`/`turn`，经严格语法、拒绝矩阵、`f64 → f32` 有限性检查与负零归一后只展开既有 `f32` 度字段，仅 `rotate`/`skew`/`matrix` 仍拒绝百分比 | 编译期展开为固定内联 `TransformList`：单函数保留旧 `Transform` 变体，多函数生成 `Transform::List`；`translate(10%, 20%)`、`translateX(-50%)` 等展开为既有 `Transform::Translate`/`TransformFunction::Translate`，坐标为 `Length::Px` 或 `Length::Percent`，未指定轴生成 `Length::Px(0.0)`；`scale(50%)` 编译期折算为 `0.5_f32`，`scaleX(a)`/`scaleY(b)` 分别映射到 `Transform::Scale { x: a, y: 1.0 }`/`Transform::Scale { x: 1.0, y: b }`，列表项展开既有 `TransformFunction::Scale`，不保留百分比源码词法身份；`rotate`/`skew`/`skewX`/`skewY` 的四种角度单位编译期换算为度并执行 `f64 → f32` 有限性与负零检查，公开模型不变且不保留源码词法身份，`Angle`/`AngleUnit` 不引入；`rotate` 复用 `(-180, 180]` 归一，`skew` 非周期、未指定轴精确 `+0.0` 并保持单轴等价；`skewX(a)`/`skewY(b)` 映射到既有 `TransformFunction::Skew`，显式 skewX(0deg)/skewY(0deg) 保持有效 transform 身份，`matrix` 映射到既有 `TransformFunction::Matrix`；函数名与 `(` 间无空白，列表顺序保留且不折叠、不去重、不删除显式零或单位项；平移与原点百分比仅在布局视觉阶段按元素最终本地 border_box 同轴宽高以 `f64` 解析；有效 `Style.transform`（含显式零/单位轴函数、矩阵与列表）建立非根原子层叠上下文并作为后代绝对/固定包含块候选，同时参与一次 `transform-origin` 的最终局部仿射、精确裁剪与奇异降级 |
| `transform-origin` | 恰好两个 ASCII 空白分隔坐标，每轴接受裸数字、紧邻小写 `px`（含 `-12.5% +4px` 等按轴混合）或紧邻 `%` | 编译期展开为 `TransformOrigin { x: Length, y: Length }`，裸数字/`px` 生成 `Length::Px`，`%` 生成 `Length::Percent`；拒绝关键字（如 `center`/`top`/`left`）、空值、单值、三值、`calc()`、表达式、科学计数法、非有限字面量、其他单位、错误大小写、数字与单位间空白及额外 token；缺省按未缩放最终本地 border_box 中心解析，显式零保留；百分比以 `f64` 在最终本地 border_box 解析；仅原点不构成 transform 身份 |
| `border-width` | 非负数字或带 `px` 的非负数字 | 边框宽度；仅绘制，编译期拒绝百分比 |
| `border-radius` | 非负数字或带 `px` 的非负数字 | 圆角半径；编译期拒绝百分比 |
| `background-color` | `transparent`、`#rrggbb`、`#rrggbbaa` | 背景色 |
| `border-color` | `transparent`、`#rrggbb`、`#rrggbbaa` | 边框色 |

- `gap`、`row-gap`、`column-gap`、`width`、`height` 与四向 `min/max` 接受裸数字、`px` 与 `%` 三种长度写法；数字部分必须只含 ASCII 数字和至多一个小数点、至少含一个数字，且解析后为有限非负数；裸数字按逻辑像素处理。`width`/`height`/`min-*`/`max-*` 在 `Style` 中为 `Option<Length>`，间距同样为 `Option<Length>`。
- `padding`、`margin`、`border-width`、`border-radius` 仍只接受裸数字或 `px` 的非负有限长度，不接受百分比；`flex-basis` 仍只接受关键字 `auto` 或非负像素长度，编译期拒绝百分比、函数与其他关键字。
- `box-sizing` 仅接受 `border-box` 与 `content-box` 两个静态关键字，未知值在编译期报错。
- `overflow`、`overflow-x` 与 `overflow-y` 均仅接受精确小写的 `visible`、`clip`、`hidden`、`scroll` 与 `auto` 五个静态关键字，分别展开为 `rgui_lang::Overflow::{Visible, Clip, Hidden, Scroll, Auto}`；`overflow` 同时填充 `Style.overflow`、`Style.overflow_x` 与 `Style.overflow_y`，两个轴长属性只填充对应轴字段。空值、错误大小写、带单位值、额外 token 以及任何未知关键字都在编译期报错，不生成运行期解析路径。
- `overflow-clip-margin` 仅接受 ASCII 数字与至多一个小数点（至少含一位数字）、可选小写 `px` 后缀的静态非负有限数值，裸数字按像素解释并展开为 `Option<f32>` 字面量；拒绝符号、百分比、指数、`NaN`/`infinite`、错误单位或大小写、`content-box`/`padding-box`、内部空白、多小数点与额外 token，不生成运行期解析路径。
- `flex-grow`/`flex-shrink` 的值必须是非负有限无单位数字，禁止附带 `px`、`%` 等单位。
- `justify-content` 与 `align-items` 只接受表中列出的静态关键字；未知关键字、非法枚举值在编译期报错。
- `flex-wrap`、`align-content` 与 `align-self` 只接受表中列出的静态关键字，未知关键字在编译期报错。
- `order` 只接受可选 `+` 或 `-` 前缀加至少一位 ASCII 十进制数字，整数值必须落在 `i32` 范围；小数、单位、空值、额外 token、非法符号组合与超出 `i32` 的正负整数均在编译期报错，展开为 `Option<i32>` 字面量，不生成运行期解析路径。
- `transform` 接受 1 至 8 个精确大小写 `translate(...)`、`translateX(...)`、`translateY(...)`、`scale(...)`、`scaleX(...)`、`scaleY(...)`、`rotate(...)`、`skew(...)`、`skewX(...)`、`skewY(...)` 或 `matrix(...)`，顶层函数之间必须由至少一个 ASCII 空白分隔，函数名与 `(` 间不得有空白；空列表、相邻括号、前导/尾随或重复空白以外的分隔符、逗号作函数分隔符、第 9 项、嵌套/畸形括号、空参数、缺失/尾随/双逗号、额外 token、`none`、`calc()`、科学计数法、`NaN`/`infinite`、错误大小写（如 `translatex`/`translatey`/`scalex`/`scaley`/`skewx`/`skewy`/`SKEWX`/`SKEWY`）、`matrix3d` 与各函数非法参数均在编译期报错，诊断包含 `transform` 与对应函数语境。1.22 起 `translate` 坐标复用同一有符号有限十进制规则并支持可选小写 `px` 或紧邻 `%` 后缀：裸数字/`px` 生成 `Length::Px`、`%` 生成 `Length::Percent`，允许按轴混合（`translate(10%, 20%)`、`translateX(-50%)`、`translate(25%)`），单参数 `y` 与 `translateX`/`translateY` 未指定轴生成 `Length::Px(0.0)`，显式零保留有效身份；`rotate`/`skew`/`matrix` 仍拒绝百分比。`translateX(a)`/`translateY(b)` 仅接受一个无逗号坐标并复用同一 `px`/`%` 规则，保持 `translateX(a) == translate(a) == translate(a, 0)` 与 `translateY(b) == translate(0, b)`，拒绝 `em`/`rem`/`calc()`、逗号、空参数与错误大小写。1.24 起 `scale`/`scaleX`/`scaleY` 每个参数独立接受无单位有限小数或紧邻小写 `%` 的有限百分比（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），在过程宏编译期以 `f64` 将点数除以 `100.0` 后折算为有限 `f32` 比例并归正负零，不保留源码词法身份，直接生成 `Transform::Scale`/`TransformFunction::Scale` 的 `f32` 字面量；单参数 `sx = sy`，`scaleX(a)`/`scaleY(b)` 保持 `scaleX(a) == scale(a, 1)` 与 `scaleY(b) == scale(1, b)`，单参数 `scale(a)` 继续为 `(a, a)`，拒绝 `px`、`em`/`rem`/`pt`、`calc()`、指数、`NaN`/`inf`、逗号、空参数、数字中或数字与 `%` 间空白、`%` 错位/重复与错误大小写。单函数展开旧 `Transform::Translate`/`Transform::Scale`，列表项展开既有 `TransformFunction::Translate`/`TransformFunction::Scale`。`rotate` 只接受紧邻小写 `deg` 的十进制角，归一化到 `(-180, 180]`，90/180 使用精确矩阵；`skew` 接受 1 或 2 个逗号分隔的十进制 `deg` 角，单参数 Y 为 `0`，宏保留原始角语义而不按 `180deg` 取模；`skewX(<angle>deg)` 与 `skewY(<angle>deg)` 仅接受恰好一个无逗号的十进制 `deg` 角，允许参数外围 ASCII 空白，拒绝 `rad/turn/grad/%`、`calc()`、表达式、指数、非有限值、逗号、空参数、括号/额外 token 与错误大小写，分别保持 `skewX(a) == skew(a) == skew(a, 0)` 与 `skewY(b) == skew(0, b)`。`matrix(a, b, c, d, tx, ty)` 必须恰好有六个逗号分隔的有限十进制参数，每个参数允许可选单个 `+`/`-`、ASCII 数字、至多一个小数点及参数外围 ASCII 空白，拒绝单位、百分比、`calc()`、指数、`NaN`/`inf`、参数数量错误、空项、括号错误、额外 token、大写与 `matrix3d`；矩阵单函数展开 `Transform::Matrix { a, b, c, d, tx, ty }`，列表项展开 `TransformFunction::Matrix { a, b, c, d, tx, ty }`。`TransformList::new` 拒绝空切片与超过 8 项，合法项保序且不折叠/去重/删除显式零或单位项；复用归一化规则（`Translate` 的 `Length::Px`/`Length::Percent` 非有限分量归 `0.0`、有限分量按符号钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0` 且不提前解析百分比；Scale 非有限归 `1`、有限分量钳制到 `±1_000_000.0`；Rotate 非有限归 `0` 并规范化；Skew 非有限归 `0`；Matrix 的有限分量钳制到 `±(f32::MAX / 4.0)`、非有限回退 `1.0`/`0.0`），无运行期解析器；单 `Translate` 在布局视觉阶段保留直接平移路径，百分比以最终本地 border_box 同轴宽高为基准以 `f64` 解析后做同样有限钳制，完整列表按 `F1 ∘ F2` 保序、整表一次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 传播。
> **1.25 语义澄清**：上一条保留 1.16/1.20 的历史语法名 `rotate(<angle>deg)`、`skew(<angle>deg)`、`skew(<angle>deg, <angle>deg)`、`skewX(<angle>deg)`、`skewY(<angle>deg)`，其中“只接受 `deg`”与“拒绝 `rad/turn/grad`”的历史措辞均已被本页 1.25 的四单位规则取代；当前仅紧邻且严格小写的 `deg`/`rad`/`grad`/`turn` 合法，百分比继续拒绝。

- `position` 只接受精确小写的 `static`、`relative`、`absolute`、`fixed` 与 `sticky`，展开为 `Option<Position>` 字面量；空值、错误大小写（如 `STICKY`、`FIXED`）、额外 token 与任何未知关键字均在编译期报错，诊断包含 `position` 语境。
- `top`/`right`/`bottom`/`left` 只接受精确小写的 `auto`，或可选单个 `+`/`-` 前缀加至少一位 ASCII 数字、至多一个小数点、可选 `px`/`%` 后缀的有符号数值；裸数字按 `px` 解释，`+0`/`-0` 归一化为数值零，允许前导零与 `.5` 形式，展开为 `Option<Inset>` 字面量。该独立 inset 解析不复用、也不放宽既有非负 `Length` 契约：空值、`AUTO` 等错误大小写、`calc()`、`em`/`rem`/`vw` 等单位、指数、十六进制、下划线、多小数点、符号或单位前空白、`NaN`/`infinite`、溢出 `f32` 的数值与额外 token 均在编译期报错，诊断包含对应属性语境。
- `transform` 接受 1 至 8 个精确大小写 `translate(...)`、`translateX(...)`、`translateY(...)`、`scale(...)`、`scaleX(...)`、`scaleY(...)`、`rotate(...)`、`skew(...)`、`skewX(...)`、`skewY(...)` 或 `matrix(...)`，顶层函数之间必须由至少一个 ASCII 空白分隔，函数名与 `(` 间不得有空白；空列表、相邻括号、前导/尾随或重复空白以外的分隔符、逗号作函数分隔符、第 9 项、嵌套/畸形括号、空参数、缺失/尾随/双逗号、额外 token、`none`、`calc()`、科学计数法、`NaN`/`infinite`、错误大小写（如 `translatex`/`translatey`/`scalex`/`scaley`/`skewx`/`skewy`/`SKEWX`/`SKEWY`）、`matrix3d` 与各函数非法参数均在编译期报错，诊断包含 `transform` 与对应函数语境。1.22 起 `translate` 坐标支持可选单个 `+`/`-`、ASCII 数字、至多一个小数点及无单位/紧邻小写 `px`/紧邻 `%` 后缀：裸数字与 `px` 生成 `Length::Px`、`%` 生成 `Length::Percent`，允许按轴混合（如 `translate(10%, 20%)`、`translateX(-50%)`），单参数 `translate(x)` 的 `y = Length::Px(0.0)`；`translateX(a)`/`translateY(b)` 仅接受一个无逗号坐标并复用同一 `px`/`%` 规则，保持 `translateX(a) == translate(a) == translate(a, 0)` 与 `translateY(b) == translate(0, b)`，拒绝 `em`/`rem`/`calc()` 等非目标单位、逗号与空参数；百分比仅在最终本地 border_box 上以 `f64` 解析。1.24 起 `scale`/`scaleX`/`scaleY` 每个参数独立接受无单位有限小数或紧邻小写 `%` 的有限百分比（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），在过程宏编译期以 `f64` 将点数除以 `100.0` 后折算为有限 `f32` 比例并归正负零，不保留源码词法身份，直接生成 `Transform::Scale`/`TransformFunction::Scale` 的 `f32` 字面量；单参数 `sx = sy`，保持 `scaleX(a) == scale(a, 1)` 与 `scaleY(b) == scale(1, b)`，拒绝 `px`、`em`/`rem`/`pt`、`calc()`、指数、`NaN`/`inf`、逗号、空参数、数字与 `%` 间空白、`%` 错位/重复与错误大小写。1.25 起 `rotate`、`skew`、`skewX`、`skewY` 的角度参数执行严格语法：可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点，数字与单位必须紧邻，单位严格小写且匹配 `deg`、`rad`、`grad`、`turn`（先匹配 `grad` 再匹配 `deg`/`rad`/`turn`）；编译期以 `f64` 按 `rad = n * 180 / PI`、`grad = n * 0.9`、`turn = n * 360` 换算后执行 `f64 → f32`，对原始值、换算结果和最终 `f32` 做有限性检查，负零归 `+0.0`；完整拒绝矩阵覆盖裸数字、百分比、`px`/`em`/`rem`/`pt`、错误大小写、数字与单位间空白、表达式、`calc()`、指数、`NaN`/`inf`、溢出、空参数、逗号错误、额外 token、畸形括号与列表边界。`rotate` 继续复用 `normalize_rotate_degrees` 归一至 `(-180, 180]`（`rotate(0.5turn) == 180.0`、`rotate(1turn) == 0.0`、`rotate(-0.25turn) == -90.0`）；`skew` 接受 1 或 2 个逗号分隔角度，单参数 Y 与未指定轴精确为 `+0.0`，保持非周期存储语义、不按 `180deg` 取模；`skewX(a)` 与 `skewY(b)` 仅接受一个无逗号角度并保持单轴等价 `skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`。公开模型不变，不新增 `Angle`/`AngleUnit` 类型、字段或变体，不保留源码词法身份；1.20 历史拒绝列表中的 `rad/turn/grad/%` 已有三类单位迁移为合法角度单位而百分比继续拒绝。`matrix(a, b, c, d, tx, ty)` 必须恰好有六个逗号分隔的有限十进制参数，拒绝单位、百分比、`calc()`、指数、`NaN`/`inf`、参数数量错误、空项、括号错误、额外 token、大写与 `matrix3d`；矩阵单函数展开 `Transform::Matrix { a, b, c, d, tx, ty }`，列表项展开 `TransformFunction::Matrix { a, b, c, d, tx, ty }`。`TransformList::new` 拒绝空切片与超过 8 项，合法项保序且不折叠/去重/删除显式零或单位项；复用归一化规则（Translate 的 `Length::Px`/`Length::Percent` 非有限分量归 `0.0`、有限分量按符号钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0` 且不提前解析百分比；Scale 非有限归 `1.0`、有限分量钳制到 `±1_000_000.0`；Rotate 非有限归 `0.0` 并规范化；Skew 非有限归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)` 且不周期改写；Matrix 的有限分量钳制到 `±(f32::MAX / 4.0)`、`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`；全部负零归 `+0.0`）。单函数仍展开旧 `Transform` 变体，多函数展开 `Transform::List`；同一规则重复声明以最后一条为准，保持 `Option<Transform>`/`Style.transform` 独立级联与有效身份，显式 `translate(0%, 0%)`/`translateX(0%)`/`translateX(0px)`/`translateY(0px)`/`scaleX(0)`/`scaleY(0)`/`scaleX(1)`/`scaleY(1)`、显式 `skewX(0deg)`/`skewY(0deg)`、显式单位/零矩阵仍有效，不生成运行期解析路径。
- 成熟库评估与自研边界：评估 `cssparser`（MPL-2.0，Servo 生态活跃、CSS token 解析使用广）、`lightningcss`（MPL-2.0，维护活跃、完整 CSS 解析/转换使用广）、`euclid`（MPL-2.0，Servo 生态活跃、二维几何使用广）与 `kurbo`（Apache-2.0 OR MIT，Linebender 生态活跃、曲线/路径库使用广）。`cssparser` 与 `lightningcss` 面向运行期 CSS 分词或完整解析转换，和 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突；`euclid` 不是函数解析器，`euclid` 与 `kurbo` 的通用二维几何/曲线 API 无法替代既有 `Affine2D` 的 `f64` 中间精度、`f32::MAX / 4.0` 有限钳制、`±1_000_000.0` 缩放钳制、负零归一、相对奇异阈值与精确凸几何契约；本轮完全复用既有仿射，引入只会扩大依赖。四者均不引入，项目仅在既有过程宏参数解析、坐标/十进制解析与编译期单参数分派中自研，无 unsafe、无新依赖，符合 workspace 审计和许可证门禁。1.22 百分比平移复用同一评估结论：`cssparser`/`lightningcss` 仍因运行期 CSS 解析红线不引入，`euclid`/`kurbo` 的通用几何 API 仍不能替代既有 `Affine2D` 的 `f64` 中间精度、有限钳制、奇异阈值与精确凸几何契约，四者均不引入；自研范围仅为既有过程宏坐标后缀解析、`Length` 字段复用与最终本地 border_box 的 `f64` 解析。1.23 百分比原点继续复用该结论：四者均不引入；公开模型复用 `Length` 并重导出 `TransformOrigin`，自研仅限过程宏两轴坐标解析、signed 归一与最终本地 `border_box` 的 `f64` 解析，无运行期 CSS/几何解析器、新依赖或 `unsafe`。1.24 百分比缩放继续复用该结论：四者均不引入；缩放百分比是无量纲比例，无成熟库能在不引入运行期解析器、不改变公开 `f32` 模型且不新增依赖的前提下替代既有过程宏解析，自研仅限 `parse_scale_argument` 的 `%` 后缀校验与一次 `f64 → f32` 折算，完全复用既有归一、列表、原点、仿射、裁剪、命中与双后端管线，无运行期 CSS/几何解析器、新依赖或 `unsafe`。 1.25 角度单位继续复用该结论：四者均不引入；`cssparser`/`lightningcss` 违反无运行期解析器红线，`euclid`/`kurbo` 不能替代既有 `Affine2D`、精确凸几何与双后端契约，自研仅限既有过程宏角度后缀严格解析与一次编译期 `f64 → f32` 换算，无运行期 CSS/几何解析器、无新依赖或 `unsafe`。
- `transform-origin` 只接受恰好两个 ASCII 空白分隔坐标；每轴由可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点及可选紧邻小写 `px` 或 `%` 后缀组成，裸数字/`px` 生成 `Length::Px`、`%` 生成 `Length::Percent`，`-0.0` 归一化为 `0.0`，例如 `transform-origin: -12.5% +4px;`，编译期展开为 `TransformOrigin { x: Length, y: Length }`，`Style.transform_origin` 为 `Option<TransformOrigin>`。同一规则重复声明时以最后一条为准；关键字（如 `center`/`left`/`top`）、空值、单值、三值、`calc(...)`、表达式、科学计数法、`NaN`/`infinite`、其他单位或错误大小写、数字与单位间空白、双百分号、畸形标点及额外 token 均在编译期报错，诊断包含 `transform-origin` 语境，不生成运行期解析路径。两轴 signed 归一（`normalize_signed_length`）保留 `Px`/`Percent` 身份、非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，不提前折算百分比；百分比仅在节点最终本地 border_box 已知后以 `f64` 解析，x 用 `border_box.width`、y 用 `border_box.height` 并做相同钳制/归零；缺省解析为未缩放本地边界盒中心，显式零保留 `Some`，仅原点不构成 transform 身份，`LayoutNode.transform_origin` 保持解析后的本地像素 `Point`。单 `Translate` 不读取原点；其余单函数、矩阵与完整列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`、祖先保持 `parent ∘ own`，精确凸裁剪/命中/CPU/GPU 使用同一最终仿射。
- 同一规则内按源码顺序折叠重复声明：后声明的 `overflow` 简写同时覆盖两轴，后声明的 `overflow-x`/`overflow-y` 只覆盖对应轴；`overflow`/`overflow-x`/`overflow-y` 的任何声明都不重置独立的 `overflow-clip-margin`；其他重复声明同一属性时以最后一条声明为准，展开为单个字段值。
- `transparent` 展开为 `Color::rgba(0, 0, 0, 0)`；十六进制颜色必须为 6 位或 8 位十六进制数字。
- 未知属性、未知值、非法颜色、非法长度、负数、溢出、畸形数字、未知单位（如 `em`/`rem`）、`calc()` 等函数、受限属性上的百分比、缺少值、额外 token 都会在编译期报错，不生成任何运行期解析路径。

### 3.3 生成语义与级联

- 生成 `rgui_lang::StyleSheet::new(vec![StyleRule { selector, style }])`，规则保持书写顺序。
- `StyleSheet::resolve` 按声明顺序遍历规则，经 `Style::apply_over` 合并：后出现的 `overflow` 简写同时重置并设定两轴，后出现的 `overflow-x`/`overflow-y` 只覆盖对应轴；`overflow_clip_margin` 通过 `other.or(self)` 独立级联，溢出简写与轴属性永不重置该字段；`transform` 与 `transform_origin` 分别通过 `other.transform.or(self.transform)` 与 `other.transform_origin.or(self.transform_origin)` 独立级联，不受定位、溢出等字段重置；其他字段由后匹配规则的已声明值覆盖先前值，未声明字段保持原值。显式 `Length::Px(0)`、`Length::Percent(0)`、`BoxSizing::ContentBox`、`BoxSizing::BorderBox`、`Overflow::Visible`、`Overflow::Clip`、`Overflow::Hidden`、`Overflow::Scroll`、`Overflow::Auto`、`FlexBasis::Auto`、显式 `order: Some(0)`、`align_self: Some(AlignSelf::Auto)`、`ZIndex::Auto`、`ZIndex::Integer(_)`、`Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky`、`Inset::Auto`/`Inset::Px(_)`/`Inset::Percent(_)`、`Transform::Translate { .. }`、`Transform::Scale { .. }`、`Transform::Rotate { .. }`、`Transform::Skew { .. }`、`Transform::Matrix { .. }`、`Transform::List(_)`、`TransformOrigin { .. }` 与 `Point` 都可以覆盖先前的具体值。`gap` 与 `row_gap` / `column_gap` 分属不同字段，声明其中一个不会清除另一个；`overflow_clip_margin` 同样与溢出属性分属独立字段，`position` 与四边 inset、`transform` 与 `transform_origin` 也分别属于独立字段。有效 `transform` 以原始 `Style.transform.is_some()` 判定：显式 `Transform::Translate { x: Length::Px(0.0), y: Length::Px(0.0) }`、`Transform::Scale { x: 1.0, y: 1.0 }`、`Transform::Rotate { degrees: 0.0 }`（含编译期 `rotate(0deg)` 与整圈回绕）、`Transform::Skew { x_degrees: 0.0, y_degrees: 0.0 }`（含编译期 `skew(0deg)` 与 `skew(0deg, 0deg)`）、显式单位/零 `Transform::Matrix` 或 `Transform::List` 与缺省 `None` 不等价，前者仍建立层叠上下文并作为包含块候选，后者不参与；非有限平移、缩放、skew 角度或矩阵分量在归一化后仍保留有效 `transform` 身份；仅设置 `transform-origin` 不会触发有效 `transform`。
- `StyleSheet::merge` 按传入顺序拼接规则，用于复合组件组合多个组件的样式表。

直接构造 `Style` 的旧调用方需要把长度字段从 `Option<f32>` 迁移为 `Option<Length>`，例如把 `width: Some(120.0)` 改为 `width: Some(Length::Px(120.0))`，或使用 `Length::Percent(...)`；`Style.transform_origin` 的旧 `Option<Point>` 调用方需迁移为 `Option<TransformOrigin>` 并使用 `Length::Px`/`Length::Percent`。`Point`、`Length`（1.22 起同时作为 `Transform::Translate`/`TransformFunction::Translate` 的 `x`/`y` 字段类型，1.23 起同时作为 `TransformOrigin` 的两轴类型，百分比在最终本地 border_box 上解析）、`TransformOrigin`、`BoxSizing`、`Overflow::{Visible, Clip, Hidden, Scroll, Auto}`、`ScrollOffset { x, y }`、`ZIndex`、`Position::{Static, Relative, Absolute, Fixed, Sticky}`、`Inset`、`Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`、`TransformFunction`、`TransformList`、`TransformListError`、`MAX_TRANSFORM_FUNCTIONS = 8` 与 `Affine2D` 由 `rgui_lang` 重导出；`Clip` 不从 `rgui_lang` 重导出且有意仅为 `Debug + Clone + PartialEq`（非 `Copy`）。`Style.overflow`、`Style.overflow_x` 与 `Style.overflow_y` 缺省均为 `None`，布局逐轴按 `overflow_x`/`overflow_y` → `overflow` 简写 → `Overflow::Visible` 的顺序解析；`Style.overflow_clip_margin` 缺省为 `None`，布局将其解释为 `0px` 并对非有限与负值安全归一化；`Style.transform` 缺省为 `None`，布局将缺省自身视觉贡献解释为 `Translate { x: Length::Px(0.0), y: Length::Px(0.0) }`、缩放 `(1.0, 1.0)`、旋转 `0.0`、skew 角度 `(0.0, 0.0)` 与单位矩阵，非有限平移归零、非有限缩放分量归 `1.0`、非有限旋转角度归 `0.0`、非有限 skew 角度归 `0.0`、矩阵 `a`/`d` 非有限回退 `1.0` 且 `b`/`c`/`tx`/`ty` 回退 `0.0`、有限矩阵分量钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`、有限平移/缩放分量与 skew 角度安全钳制（skew 有限值钳制到 `±MAX_LAYOUT_EXTENT`）；`Style.transform_origin` 为 `Option<TransformOrigin>` 且缺省 `None`，两轴经 `normalize_signed_length` 保留 `Px`/`Percent`、非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，在最终本地 `border_box` 上以 `f64` 解析，缺省为未缩放本地边界盒中心，显式零保留 `Some`；`Style.z_index` 缺省为 `None`，布局将其解释为 `ZIndex::Auto`；`Style.position` 与 `top`/`right`/`bottom`/`left` 缺省为 `None`，布局分别解释为 `Position::Static` 与 `Inset::Auto`。`LayoutNode` 公开 `transform_list`、归一化 `translate`、`scale`、`rotate`、`skew_x_degrees`、`skew_y_degrees` 与解析后的本地像素 `transform_origin: Point` 字段，以及 `local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon` 与 `clip_polygon`；单矩阵或列表的 `transform_list` 记录自身规范化项，旧标量字段在单函数时兼容投影、单矩阵与多函数列表时回退默认值且均不累计祖先；`border_box`、`content_box` 与 `clip_rect` 保留为精确多边形的保守 AABB。`Overflow` 保持 `Debug + Clone + Copy + PartialEq + Eq`，`ScrollOffset` 保持 `Debug + Clone + Copy + PartialEq + Default` 且默认值为 `(0.0, 0.0)`，两者均可从根模块构造与匹配。`ZIndex` 保持 `Debug + Clone + Copy + PartialEq + Eq`，`Position` 保持 `Debug + Clone + Copy + PartialEq + Eq`，`Inset`、`Transform`、`TransformFunction`、`TransformOrigin` 与 `TransformList` 保持 `Debug + Clone + Copy + PartialEq`。`style!` 中既有的裸数字与 `px` 写法保持兼容，不需要改写。

新增属性的缺省语义如下：

| 属性 | 缺省值 |
|---|---|
| `gap` | `0` |
| `row-gap` / `column-gap` | 未声明，解析时回退 `gap` |
| `margin` | `0px` |
| `min-width` / `min-height` | `0px` |
| `max-width` / `max-height` | 无上限（内部按 `MAX_LAYOUT_EXTENT` 钳制） |
| `box-sizing` | `border-box` |
| `overflow` 简写 / `overflow-x` / `overflow-y` | `visible`（三个字段缺省均为 `None`；逐轴按轴字段 → 简写 → `visible` 解析） |
| `flex-grow` | `0` |
| `flex-shrink` | `0`（**故意不同于 CSS 缺省 `1`**，用于保持既有允许溢出、不自动收缩的兼容行为） |
| `flex-basis` | `auto` |
| `justify-content` | `flex-start` |
| `align-items` | `stretch` |
| `flex-wrap` | `nowrap` |
| `align-content` | `stretch`（仅在 `wrap`/`wrap-reverse` 下生效；`nowrap` 忽略） |
| `align-self` | `auto`（回退父级 `align-items`） |
| `order` | `0` |
| `z-index` | `auto`（`Style.z_index` 缺省 `None`） |
| `position` | `static`（`Style.position` 缺省 `None`） |
| `top` / `right` / `bottom` / `left` | `auto`（`Style` 对应字段缺省 `None`；`position: relative` 解析视觉偏移，`position: absolute` 与 `position: fixed` 参与轴求解，`position: sticky` 参与最终视觉位移求解） |
| `transform` | 缺省（`Style.transform` 为 `None`，不建立层叠上下文、不作为包含块候选且视觉位移为零）；显式 `Translate { x: Length::Px(0.0), y: Length::Px(0.0) }`/`translate(0%, 0%)` 与缺省不等价，仍建立层叠上下文并作为包含块候选 |

- `rgui-lang::compute_layout`、`compute_layout_with_scroll_offsets` 与 `build_display_list` 根据 `Tag`、类、ID 与祖先链解析样式，生成行/列 flex 布局、逐轴滚动范围与偏移钳制、相对定位视觉平移、绝对/固定定位轴求解、粘性逐轴位移累计、受限二维通用仿射最终视觉传播（`parent ∘ own`）、精确凸多边形裁剪、局部空间圆角/描边与矩形绘制命令；CPU 与 GPU 共享同一份逆仿射与半平面定义。
- 当前实现多行盒模型与约束基础子集：`margin`、`padding`、`gap`/`row-gap`/`column-gap`、`Length::Px` 与 `Length::Percent` 宽高及 `min/max` 约束、`box-sizing`（`border-box`/`content-box`）、像素 `flex-basis`、`flex-grow`/`flex-shrink` 每行独立分配、六种 `justify-content`、四种 `align-items`、`flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、七种 `align-content`、五种 `align-self`、稳定视觉排序 `order`、`overflow: visible|clip|hidden|scroll|auto` 简写与 `overflow-x`/`overflow-y` 逐轴策略的 `border_box` 后代静态或滚动裁剪、`overflow-clip-margin` 仅扩展有效 `clip` 轴本地裁剪区间后再随仿射变换、静态 `z-index` 与层叠上下文基础（根始终建立层叠上下文，非根在显式整数或有效 `transform` 时建立上下文，按负整数、正常流、正整数三组稳定排序，所有上下文原子化且内部 `z-index` 不逃逸，`Auto` 的 `transform` 上下文保留正常流组身份），以及定位基础：`position: static|relative|absolute|fixed|sticky`；`relative` 按方向与同轴优先级解析本地视觉偏移，正常流不重排；`absolute` 使用最近 `Position != Static` 或有效 `transform` 祖先的正常流内容盒或目标视口，脱离 flex 正常流并保留源树关系，按起始/终点锚定、自动尺寸拉伸、`margin`、`box-sizing` 与 `min/max` 求解轴几何；`fixed` 存在最近有效 `transform` 祖先时以该祖先 `content_box` 为包含块并随祖先累计视觉位移与裁剪，否则以目标视口为包含块并保持固定子树两轴祖先相对偏移、滚动、`translate`/缩放累计与裁剪的隔离，始终脱离父级正常流，嵌套固定按条件重新锚定，固定节点求解后的内容盒继续作为后代绝对定位的最近定位祖先；`sticky` 参与正常流与 flex 分配，在未移位正常流快照上逐轴独立寻找最近同轴可滚动祖先（无同轴滚动祖先时该轴回退目标视口；仅在无有效 `transform` 祖先的固定边界停止搜索），并按该轴滚动后视口与父正常流 `content_box` 逐轴求解位移，视觉阶段累计到自身及后代并在固定节点处隔离祖先累计，作为绝对包含块时保持未移位内容盒；`sticky` 不重置祖先裁剪、不自动创建层叠上下文；受限静态 `transform: translate(...)`/`scale(...)`/`rotate(...)`/`skew(...)` 与 `transform-origin` 在最终视觉阶段按局部仿射复合；有效 `transform`（含 `Scale`/`Rotate`/`Skew`/`rotate(0deg)`/`skew(0deg)`/`skew(0deg, 0deg)`）同时改变包含块选择与层叠上下文判定，但不改变正常流、尺寸、flex、百分比包含块、滚动范围、粘性输入或包含块选择，最终视觉阶段以 `Affine2D` 统一表达受限二维通用仿射：未缩放基准 → 本地 `transform_origin` 解析 → 单函数自身变换 → `parent ∘ own` 祖先链，生成 `local_to_final`、`border_polygon`、`content_polygon` 与继承 `clip_polygon`；`rotate` 围绕解析后的本地原点旋转，正角度在屏幕坐标中顺时针，角度归一化到 `(-180, 180]` 且 90/180 精确；`Translate` 不读取原点；`Scale`、`Rotate` 与 `Skew` 围绕本地原点；`Skew` 自身矩阵为 `T(origin) ∘ Affine2D::skew_degrees(x_degrees, y_degrees) ∘ T(-origin)`（`a = 1`、`b = tan(y_degrees)`、`c = tan(x_degrees)`、`d = 1`），角度不按 `180deg` 周期改写存储但矩阵按 `180deg` 周期求值，0/45/135 使用精确系数、90 正向钳制到有限上限，非有限角归零；裁剪以精确凸多边形逐层求交，`overflow-clip-margin` 先在本地轴扩展再随仿射变换，`clip_rect`、`border_box`、`content_box` 仅作为保守 AABB；`hit_test` 按精确 `clip_polygon` → 逆仿射 → 本地 `local_border_box` 判定，奇异矩阵或零缩放轴不可命中；显示命令携带局部边框盒、`affine` 与精确 `Clip { rect, polygon }`，CPU/GPU 以保守 AABB 扫描、共享逆仿射映射到局部空间计算局部圆角/描边 SDF 并逐半平面精确裁剪，奇异命令跳过；最终几何统一驱动裁剪、可见性、显示与命中。任一轴为 `scroll`/`auto` 即建立对应轴可滚动容器，按稳定 `source_path` 接收偏移并逐轴归一化/钳制，嵌套累计、空交集归一化与固定子树隔离逐轴执行，滚动后重算粘性与最终裁剪；`clip` 只裁剪非固定后代且滚动范围恒为零，不建立滚动容器、不参与滚轮或同步滚动键保留，也不作为粘性同轴滚动参考。
- 百分比宽高、`min/max` 与间距相对于包含块解析：根节点使用目标视口，子项使用直接父容器同物理轴的 `content_box`；`row-gap`/`column-gap` 优先于 `gap`，未声明时回退 `gap`。`box-sizing: content-box` 的显式尺寸先加 `2 * padding` 得到边框盒候选，再应用边框盒 `min/max`；`border-width` 仍仅用于绘制，`flex-basis: Px` 仍按边框盒基值处理。
- 无确定包含块时，`intrinsic_size` 中的百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束；主轴累加子项外框贡献并计入 `(n - 1) * 主轴间距`，交叉轴取最大子项贡献且不计间距。`flex-wrap`、`align-content`、`align-self` 与 `order` 不改变固有尺寸推断。
- 本轮仍不代表完整 CSS flex、overflow、定位、transform 或层叠系统：百分比支持宽高、四向 `min/max`、间距、inset 偏移、1.22 `translate` 家族与 1.23 `transform-origin`，`padding`、`margin`、`border-width`、`border-radius` 与 `flex-basis` 仍只接受像素；`overflow` 支持 `visible`/`clip`/`hidden`/`scroll`/`auto` 简写及逐轴策略、精确凸裁剪、静态 `clip`、受限 `overflow-clip-margin` 与确定性滚动偏移，但不支持完整 CSS `overflow-clip-margin`、滚动条、惯性/吸附、滚动事件、`clip-path` 或遮罩；不支持 `em`/`rem`/`calc()`、`auto` 外边距/约束、宽高比、基线对齐、wrap-aware 固有尺寸、`direction`/书写模式或 `grid`；定位支持五值静态基础，但仍不支持完整 CSS sticky、完整固定包含块条件（`filter`/`contain`/滚动容器）、自动对齐/外边距、完整 shrink-to-fit、BFC 或 RTL/逻辑属性；`transform` 支持 1 至 8 项静态二维列表（含受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数、`skewX`/`skewY` 单轴切变项）、`translate` 家族基于最终本地 border_box 的受限百分比平移、受限 `matrix(...)` 六参数矩阵、受限两值 `transform-origin`（已支持百分比原点与 px/% 混合）、局部 `Affine2D` 传播与精确凸裁剪，但不支持 `transform-origin` 关键字/单值简写、`scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、三维变换、独立 perspective、`matrix3d`、`clip-path`、动画/过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe`、JIT/GC；`z-index` 仍只在非增量静态树中生效，不支持完整 CSS 层叠阶段及 `opacity`/`filter`/`isolation` 等剩余上下文。

## 4. `script!` 静态行为宏

### 4.1 输入与展开方式

- 输入必须是符合 Rust `Block` 语法的 token 流，即 Rust 风格语句子集，而非完整 JavaScript。`var`、`function`、`===`、JS 对象字面量、模板字符串等 JavaScript 特有语法无法通过语法解析。
- 校验通过后，`script!` 直接展开为同一原生 Rust 语句块；它不会在运行期解析或执行任何脚本文本。

### 4.2 支持的结构

- 语句：`let` 绑定（可带类型标注，支持 `mut`）、表达式语句。
- 变量模式：标识符绑定、`_`、括号模式、引用模式、元组模式、带类型模式（含子模式）。
- 表达式：
  - 赋值 `=`，复合赋值 `+=`、`-=`、`*=`、`/=`；
  - 算术 `+`、`-`、`*`、`/`、`%`；
  - 比较 `==`、`!=`、`<`、`<=`、`>`、`>=`；
  - 逻辑 `&&`、`||`，一元 `!`、`-`；
  - `if` / `else`、代码块；
  - 路径调用、字段访问、索引访问、方法调用；
  - 引用 `&`、`&mut`、字面量、括号表达式、分组表达式；
  - 路径泛型参数中的类型、生命周期、常量，以及函数式返回类型。
- 类型标注允许：路径类型（含限定路径与泛型参数）、引用类型、元组类型、数组类型、切片类型、括号/分组类型。
- 方法调用与路径调用本身由 Rust 类型系统检查；方法名不在宏层白名单内，但只能作用于 Rust 原生值，不能借此调用动态执行能力（`eval`、`Function`、`import`、`require` 标识符会在任何位置被拒绝）。

### 4.3 拒绝项

- 循环：`while`、`loop`、`for`（统一报“不支持循环语句，行为必须是静态有限代码”）。
- 动态执行标识符：`eval`、`Function`、`import`、`require`，在任意路径、成员或标识符位置出现均拒绝（包括 `r#` 原始标识符形式）。
- 属性（`#[...]` / `#![...]`）。
- 项定义（`struct`、`enum`、`fn`、`impl`、`use` 等）。
- 宏调用（包括 `println!` 等），防止绕过白名单。
- `match` 表达式、闭包、`async` 块、`await`。
- `unsafe` 块。
- 结构体字面量、数组/重复数组表达式、元组表达式。
- `return`、`break`、`continue`。
- 类型转换 `as`、范围 `..`、`?` 运算符、`const` 块、裸指针取地址、带标签的代码块、`let-else`。
- 不在白名单中的一元运算（如解引用 `*`）、二元运算（位运算、位移、`%=` 等）、变量模式或类型。

## 5. 诊断与测试

- `rgui-lang/tests/compile_fail.rs` 使用 `trybuild` 同时运行合法编译通过与非法编译失败用例。
- 合法通过样例：`view_valid.rs`、`style_valid.rs`、`script_valid.rs`、`style_transform_valid.rs`、`style_transform_scale_valid.rs`、`style_transform_rotate_valid.rs` 与 `style_transform_skew_valid.rs`。
- 非法失败样例覆盖：未知标签、未知属性、非法嵌套、闭合标签不匹配、非法颜色、未知样式属性、不支持的选择器、新增布局属性的负数/百分比/非法单位/未知关键字/缺少值/额外 token、`overflow`、`overflow-x` 与 `overflow-y` 的合法五值精确小写展开及非法夹具——`style_invalid_overflow_empty`、`style_invalid_overflow_clip_case`、`style_invalid_overflow_uppercase`、`style_invalid_overflow_extra_token`、`style_invalid_overflow_auto_case`、`style_invalid_overflow_scroll_extra_token`、`style_invalid_overflow_scroll_uppercase`、`style_invalid_overflow_x_clip_case`、`style_invalid_overflow_x_scroll`（`overflow-x: scroll extra`）、`style_invalid_overflow_y`（`overflow-y: Auto`）、`style_invalid_overflow_y_auto`（`overflow-y: hidden extra`）与 `style_invalid_overflow_y_clip_token`，以及 `overflow-clip-margin` 的 `style_invalid_overflow_clip_margin_content_box`、`style_invalid_overflow_clip_margin_empty`、`style_invalid_overflow_clip_margin_exponent`、`style_invalid_overflow_clip_margin_extra_token`、`style_invalid_overflow_clip_margin_infinite`、`style_invalid_overflow_clip_margin_inner_space`、`style_invalid_overflow_clip_margin_multiple_dots`、`style_invalid_overflow_clip_margin_nan`、`style_invalid_overflow_clip_margin_negative`、`style_invalid_overflow_clip_margin_padding_box`、`style_invalid_overflow_clip_margin_percent`、`style_invalid_overflow_clip_margin_plus` 与 `style_invalid_overflow_clip_margin_uppercase_unit`、`z-index` 的空值/小数/指数/单位/百分比/十六进制/下划线/错误大小写/全局关键字/正负溢出/非法属性名、`position` 的空值/错误大小写（`style_invalid_position_sticky_title_case`、`style_invalid_position_fixed_case`、`style_invalid_position_absolute_case`）/额外 token（`style_invalid_position_sticky_extra_token`、`style_invalid_position_fixed_extra_token`、`style_invalid_position_absolute_extra_token`）/未知值（`style_invalid_position_sticky_case`、`style_invalid_position_sticky_custom`、`style_invalid_position_stickyx`、`style_invalid_position_fixedx`、`style_invalid_position_unknown`）、`transform` 的 `style_transform_calc`、`style_transform_empty_argument`、`style_transform_expression`、`style_transform_extra_comma`、`style_transform_extra_token`、`style_transform_function_space`、`style_transform_infinite`、`style_transform_list`、`style_transform_nan`、`style_transform_none`、`style_transform_number_unit_space`、`style_transform_overflow`、`style_transform_percent`、`style_transform_scientific`、`style_transform_sign_space`、`style_transform_unclosed` 与 `style_transform_uppercase`，`rotate(...)` 夹具 `style_transform_rotate_bare_number`、`style_transform_rotate_calc`、`style_transform_rotate_exponent`、`style_transform_rotate_expression`、`style_transform_rotate_extra_token`、`style_transform_rotate_malformed`、`style_transform_rotate_multi_function`、`style_transform_rotate_non_finite`、`style_transform_rotate_percent`、`style_transform_rotate_rad`、`style_transform_rotate_turn` 与 `style_transform_rotate_uppercase`，`skew(...)` 夹具 `style_transform_skew_bare_number`、`style_transform_skew_calc`、`style_transform_skew_double_comma`、`style_transform_skew_empty_argument`、`style_transform_skew_expression`、`style_transform_skew_extra_token`、`style_transform_skew_function_space`、`style_transform_skew_grad`、`style_transform_skew_malformed`、`style_transform_skew_missing_comma`、`style_transform_skew_multi_function`、`style_transform_skew_non_finite_inf`、`style_transform_skew_non_finite_nan`、`style_transform_skew_overflow`、`style_transform_skew_percent`、`style_transform_skew_rad`、`style_transform_skew_scientific`、`style_transform_skew_too_many`、`style_transform_skew_trailing_comma`、`style_transform_skew_turn`、`style_transform_skew_unclosed`、`style_transform_skew_unit_space`、`style_transform_skew_uppercase_function`、`style_transform_skew_uppercase_unit`、`style_transform_skew_x_alias` 与 `style_transform_skew_y_alias`，以及 `Clip` 非 `Copy` 的 API 编译失败夹具 `clip_not_copy`；新增 `scale(...)` 夹具 `style_transform_scale_empty_argument`、`style_transform_scale_exponent`、`style_transform_scale_expression`、`style_transform_scale_extra_token`、`style_transform_scale_non_finite`、`style_transform_scale_overflow`、`style_transform_scale_percent` 与 `style_transform_scale_unit`，以及 `transform-origin` 夹具 `style_transform_origin_exponent`、`style_transform_origin_expression`、`style_transform_origin_percent`、`style_transform_origin_property`（`transform-origin: center;`，诊断包含 `非法 transform-origin 参数 'center'`）、`style_transform_origin_single_value`、`style_transform_origin_three_values` 与 `style_transform_origin_unit`；合法通过样例 `style_transform_valid`、`style_transform_scale_valid`、`style_transform_rotate_valid` 与 `style_transform_skew_valid` 覆盖 `translate`/`scale`/`rotate`/`skew` 单函数、`transform-origin` 以及从根模块导入 `Point`/`Transform`/`Affine2D`；还包括 `top`/`right`/`bottom`/`left` inset 的空值/错误大小写 `AUTO`/`calc()`/`em`/`rem`/`vw`/指数/十六进制/下划线/多小数点/符号或单位前空白/`NaN`/`infinite`/溢出 `f32`/额外 token，以及 `script!` 中 `eval`/循环/未声明标识符/类型不匹配。
- 单元测试额外验证 `script!` 拒绝全部循环、动态标识符、`match`、闭包、`unsafe`、宏调用、本地项定义，以及允许本地绑定与索引访问。
- 宏单元测试位于 `rgui-macros/src/script.rs` 与各宏模块，宏诊断由 Rust 编译器直接输出并指向源码位置。

## 6. 运行期禁令与依赖隔离

- 禁止运行期 HTML/CSS/JavaScript 解释器、脚本引擎、动态执行器、JIT 与运行期语法解析器。
- 禁止 UI 或行为状态依赖 tracing GC、GC 托管对象图或外部 VM 堆。
- 权威审计：`rgui-macros/Cargo.toml` 是唯一声明 `syn`、`quote`、`proc-macro2` 的 workspace manifest；`tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 对 `rgui-lang`、全部组件与 `rgui-vertical-slice` 的正常依赖闭包按目标 kind 剪枝过程宏子树，断言不存在 `quick-js`、`quickjs`、`rquickjs`、`boa_engine`、`boa_gc`、`rhai`、`v8`、`deno_core`、`mlua`、`wasmtime`、`cranelift`、`gc`、`gc-arena`、`html5ever`、`cssparser`、`swc_ecma_parser`、`oxc_parser`、`syn`、`quote`、`proc-macro2` 等禁用依赖。
- 1.18 列表夹具：合法通过样例为 `style_transform_list_two`、`style_transform_list_eight` 与 `style_transform_list_units`；新增拒绝矩阵 `style_transform_list_calc`、`style_transform_list_comma`、`style_transform_list_double_comma`、`style_transform_list_empty`、`style_transform_list_extra_token`、`style_transform_list_invalid_arguments`、`style_transform_list_invalid_function`、`style_transform_list_malformed_brackets`、`style_transform_list_nine`、`style_transform_list_no_whitespace` 与 `style_transform_list_trailing_comma`。原 `style_transform_list` 夹具迁移为缺少右括号的非法列表，`style_transform_rotate_multi_function` 迁移为列表第二项使用非法 `rad` 单位，`style_transform_skew_multi_function` 迁移为列表末尾函数参数过多；因此是“拆分迁移为合法 pass 与具体非法 fail 矩阵”，不是直接删除。
- 1.19 矩阵夹具：合法通过样例为 `style_transform_matrix_single`、`style_transform_matrix_list` 与 `style_transform_matrix_eight`；新增拒绝矩阵 `style_transform_matrix_3d`、`style_transform_matrix_calc`、`style_transform_matrix_double_comma`、`style_transform_matrix_empty_argument`、`style_transform_matrix_empty_arguments`、`style_transform_matrix_exponent`、`style_transform_matrix_extra_token`、`style_transform_matrix_five_arguments`、`style_transform_matrix_infinity`、`style_transform_matrix_missing_comma`、`style_transform_matrix_nan`、`style_transform_matrix_nested_parens`、`style_transform_matrix_one_argument`、`style_transform_matrix_percent`、`style_transform_matrix_seven_arguments`、`style_transform_matrix_trailing_comma`、`style_transform_matrix_unclosed`、`style_transform_matrix_unit`、`style_transform_matrix_uppercase`，以及列表边界 `style_transform_list_matrix_comma`、`style_transform_list_matrix_ninth` 与 `style_transform_list_matrix_no_whitespace`。这些夹具在编译期验证单矩阵与列表项展开及全部拒绝路径，保留 1.18 列表夹具与迁移语义。
- 1.20 单轴切变夹具：合法通过样例为 `style_transform_skew_axis_valid`，覆盖单轴切变、带外围空白参数、负零、单函数与 1 至 8 项混合列表；新增六组拒绝矩阵 `style_transform_skew_axis_arguments`、`style_transform_skew_axis_case`、`style_transform_skew_axis_list`、`style_transform_skew_axis_numeric`、`style_transform_skew_axis_syntax` 与 `style_transform_skew_axis_units`，覆盖参数数量/逗号、大小写、列表分隔与容量、非有限/指数/表达式、畸形括号与错误单位。原 `style_transform_skew_x_alias`/`style_transform_skew_y_alias` 分别迁移为非法小写 `skewx`/`skewy`，`style_transform_list_invalid_function` 迁移为非法 `skewZ` 列表项，保留 1.18/1.19 列表、矩阵夹具与迁移语义，不删除旧拒绝边界。
- 1.21 单轴函数夹具：合法通过样例 `style_transform_axis_functions_valid` 覆盖四个函数在单函数、显式零/单位、负零、外围空白、混合 1 至 8 项列表中的编译期展开；新增六组拒绝矩阵 `style_transform_axis_functions_arguments`、`style_transform_axis_functions_case`、`style_transform_axis_functions_list`、`style_transform_axis_functions_numeric`、`style_transform_axis_functions_syntax` 与 `style_transform_axis_functions_units`，覆盖参数数量/逗号、大小写、列表第 9 项与无空白分隔、非有限/指数/表达式、括号与错误单位。夹具复查确认旧 `style_transform_list_extra_token`、`style_transform_list_invalid_function` 与 `style_transform_skew_axis_syntax` 只同步了诊断中的合法函数白名单列表，未删除、放宽或伪造旧夹具迁移；仍保留错误大小写、百分比、`calc()`、`matrix3d`、三维变换、独立 perspective、`clip-path`、动画/过渡、完整 CSS transform、运行期解析器、新依赖、`无 unsafe` 与 JIT/GC 拒绝边界。
- 1.22 百分比平移夹具：合法通过样例为 `style_transform_translate_percent`，覆盖 `translate(10%, 20%)`、单参数 `translate(25%)`、`translateX(-50%)`、`translateY(-25%)`、px/% 混合、显式 `0%`/`0px` 与外围空白；原 `style_transform_percent` 中 `translate(10%, 20%)` 迁移为合法 pass 样例，原 `style_transform_axis_functions_units` 中 `translateX(10%)` 迁移为合法样例并保留 `translateY(10em)`、`scaleX(2px)`、`scaleY(50%)` 等非法单位继续失败；新增 `style_transform_translate_percent_invalid_units`、`style_transform_translate_percent_invalid_syntax` 与 `style_transform_translate_percent_list_boundaries` 拒绝矩阵，覆盖 `scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、表达式、指数、非有限字面量、空/逗号/额外/尾随/双逗号参数、畸形括号、错误大小写、函数名与 `(` 间空白、数字与单位间空白、相邻函数无空白、逗号分隔函数与第 9 项；不删除旧非法边界。
- 1.23 百分比原点夹具：删除并迁移旧 `style_transform_origin_percent.rs/.stderr` 的 `10% 20px` 为合法通过样例 `style_transform_origin_percentage_valid`，并新增 `script_transform_origin_valid` 覆盖 `TransformOrigin` 宏展开、类型访问与重复声明；17 个 fail 夹具覆盖关键字对（`style_transform_origin_keyword_pair`）、旧拒绝单值/三值/空值、缺失第二坐标、`calc()`、表达式、科学计数法、非有限值、错误单位/大小写、数字与单位间空白、双百分号、畸形标点，以及 `script_transform_origin_type_mismatch` 的公开类型不匹配；既有 `style_transform_origin_property`、`style_transform_origin_single_value`、`style_transform_origin_three_values`、`style_transform_origin_exponent`、`style_transform_origin_expression` 与 `style_transform_origin_unit` 继续失败，不虚构迁移，也不删除旧拒绝边界。
- 1.24 百分比缩放夹具：删除原 `style_transform_scale_percent.rs/.stderr`（`scale(50%)` 已合法），新增 pass 样例 `style_transform_scale_percentage_valid` 覆盖 `scale(50%)`、`scale(50%, 2)`、`scale(2, -25%)`、`scaleX(+50%)`、`scaleY(-100%)`、`scale(-0%)`、外围空白、显式 `100%`/`0%`、重复声明、2 项与 8 项列表；从 `style_transform_axis_functions_units` 移除 `scaleY(50%)`、从 `style_transform_translate_percent_invalid_units` 移除 `scale(50%)`/`scaleY(50%)` 并同步 `.stderr`，保留 `scale(1px)`、`scaleX(2px)`、`scaleX(2em)`、`scaleY(-1.5deg)` 与非法平移单位继续失败；新增六组拒绝夹具 `style_transform_scale_percent_arguments`（空/尾随/多参数、嵌套括号、错误大小写）、`style_transform_scale_percent_invalid_spacing`（数字与 `%` 间空白）、`style_transform_scale_percent_invalid_units`（`px`/`em`/`rem`/`pt`）、`style_transform_scale_percent_list_and_adjacent`（相邻函数、逗号分隔与第 9 项）、`style_transform_scale_percent_malformed`（`%` 错位/重复/混合单位）、`style_transform_scale_percent_numeric_syntax`（指数、`calc()`、`NaN`/`inf`、多小数点、多符号、数字间空白与溢出百分比），保留既有 `style_transform_scale_unit`、`style_transform_scale_exponent`、`style_transform_scale_expression`、`style_transform_scale_extra_token`、`style_transform_scale_non_finite`、`style_transform_scale_overflow`、`style_transform_scale_empty_argument` 与 `rotate`/`skew`/`matrix` 百分比继续失败，不虚构迁移、不删除旧拒绝边界。
- 1.25 角度单位夹具迁移：删除已合法的旧 fail 夹具 `style_transform_rotate_rad`、`style_transform_rotate_turn`、`style_transform_skew_rad`、`style_transform_skew_turn`、`style_transform_skew_grad`，新增 pass 样例 `style_transform_rotate_units_valid`、`style_transform_skew_units_valid`、`style_transform_skew_axis_units_valid`，更新 `style_transform_skew_axis_units` 与 `style_transform_rotate_multi_function` 并同步 `.stderr`；新增三组 `style_transform_angle_units_*` 拒绝矩阵覆盖非角度单位/百分比/裸数字/错误大小写/间距/表达式/非有限/溢出与轴参数边界，trybuild 最终 24 pass / 238 fail。保留 `夹具复查` 历史迁移证据、`显式 skewX(0deg)/skewY(0deg)`、`rad/turn/grad/%` 迁移说明、`matrix3d`、`calc()`、`clip-path`、`无 unsafe` 与全部旧拒绝边界；剩余非目标包括其他角度单位、`calc()`、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe`、JIT/GC。
