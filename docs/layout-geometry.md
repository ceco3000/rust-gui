# 布局与几何查询基础契约

> 文档定位：说明当前布局树、几何查询、命中测试与多行像素 flex 约束求解的基础闭环，含盒模型、百分比长度、独立间距、五变体逐轴溢出裁剪（含静态 `Overflow::Clip` 与基础 `overflow-clip-margin`）、逐轴滚动容器与确定性滚动偏移、静态 `z-index`/层叠上下文、相对定位/inset 偏移、绝对定位、固定定位、逐轴滚动感知粘性定位、受限静态 2D `transform` 单函数（含 1.20 `skewX(...)`/`skewY(...)`、1.21 `translateX(...)`/`translateY(...)`/`scaleX(...)`/`scaleY(...)`、1.22 百分比 `translate(10%, 20%)`/`translateX(-50%)`、1.23 百分比 `transform-origin`（如 `transform-origin: -12.5% +4px;`）、1.24 百分比 `scale(50%)`/`scaleX(-25%)`/`scaleY(-100%)` 与 1.25 四角度单位 `deg`/`rad`/`grad`/`turn`）、受限静态二维 `matrix(a, b, c, d, tx, ty)` 仿射矩阵及 1–8 项列表（`translate(...)`/`translateX(...)`/`translateY(...)`/`scale(...)`/`scaleX(...)`/`scaleY(...)`/`rotate(...)`/`skew(...)`/`skewX(...)`/`skewY(...)`/`matrix(...)`）、`transform-origin`、通用二维仿射 `Affine2D`（含 `skew_degrees`）与 `parent ∘ own` 最终传播、精确凸多边形 `ConvexPolygon` 裁剪、有效 `transform` 包含块/层叠上下文基础与 CPU/GPU 局部空间渲染，供框架迭代与验收对照。本文不把当前局部实现描述为完整布局系统。
> 前置阅读：[架构说明](architecture.md)、[框架开发蓝图](framework-blueprint.md) 第 6.4 节。
> 对应规格：本轮变更 `layout-transform-angle-units-foundation` 已归档至 `openspec/changes/archive/2027-01-02-layout-transform-angle-units-foundation/`，主规格已同步至 `openspec/specs/`，活动变更列表为空；上一轮 `layout-transform-scale-percentage-foundation` 已归档至 `openspec/changes/archive/2027-01-02-layout-transform-scale-percentage-foundation/`，`layout-transform-origin-percentage-foundation` 已归档至 `openspec/changes/archive/2027-01-02-layout-transform-origin-percentage-foundation/`，`layout-transform-translate-percentage-foundation` 已归档至 `openspec/changes/archive/2027-01-02-layout-transform-translate-percentage-foundation/`，`layout-transform-axis-functions-foundation` 已归档至 `openspec/changes/archive/2027-01-01-layout-transform-axis-functions-foundation/`，`layout-transform-skew-axis-foundation`、`layout-transform-matrix-foundation`、`layout-transform-list-foundation`、`layout-transform-skew-foundation` 已归档至 `openspec/changes/archive/`，主规格已同步至 `openspec/specs/`；更早的 `layout-transform-rotate-affine-foundation`、`layout-transform-scale-origin-foundation`、`layout-transform-containment-foundation`、静态 `translate`、`Overflow::Clip`、滚动容器、粘性定位、固定与绝对定位变更均已归档至 `openspec/changes/archive/`；既有主规格见 `openspec/specs/layout-relative-positioning/spec.md`、`openspec/specs/layout-tree-foundation/spec.md`、`openspec/specs/layout-stacking-contexts/spec.md` 与 `openspec/specs/layout-overflow-clipping/spec.md`。
> 版本状态：2027-01-02，版本 `1.25` 在 `1.24` 受限编译期百分比缩放、`1.23` 受限百分比原点、`1.22` 受限百分比平移、`1.21` 单轴函数、`1.20` 单轴切变、`1.19` 受限静态二维矩阵仿射、`1.18` 受限静态二维 `transform` 列表、`1.17` 受限静态单函数二维变换与 `1.16` 通用仿射基础上，新增受限编译期角度单位基础：`rotate`、`skew`、`skewX`、`skewY` 的角度参数独立接受紧邻且严格小写的 `deg`、`rad`、`grad`、`turn`，执行 `严格语法`（可选符号、至多一个小数点、外围 ASCII 空白；拒绝裸数字、`%`、其他单位、错误大小写、数字与单位间空白、表达式、`calc()`、指数与非有限值）与完整 `拒绝矩阵`；编译期以 `f64` 换算并按 `f64 → f32` 折算为有限 `f32` 度值，检查原始值、换算结果与最终 `f32` 的 `有限性`、将 `负零` 归 `+0.0`，直接展开既有 `Transform::Rotate`/`Transform::Skew` 与 `TransformFunction::Rotate`/`TransformFunction::Skew` 的 `f32` 字段；`公开模型不变`，不新增 `Angle`/`AngleUnit` 类型、字段或枚举变体，也不保留源码词法身份。`rotate` 换算后复用既有 `normalize_rotate_degrees` 的 `(-180, 180]` `归一`，`skew`/`skewX`/`skewY` 保持 `非周期` 存储语义，`未指定轴` 与 `skewX`/`skewY` 缺省轴精确为 `+0.0`，保持 `单轴等价`；列表、原点、仿射、裁剪、命中与 CPU/GPU/runtime 契约不变；`无运行期` CSS/几何解析器，无 `新依赖` 或 `unsafe`，经过 `成熟库评估`（`cssparser`、`lightningcss`、`euclid`、`kurbo`）后均 `不引入`。原 1.24 能力继续保留：`scale(50%)` 等 `scale`/`scaleX`/`scaleY` 百分比在编译期折算为有限 `f32` 并归一负零，`公开模型不变` 且 `不保留源码词法身份`；原 1.23 百分比 `transform-origin`、1.22 百分比 `translate`、1.21 单轴函数、1.20 单轴切变与 1.19 矩阵、1.18 列表保持原契约。`transform-origin` 关键字/单值/三值简写、`calc()`、四角度单位之外的其他 transform 单位、`rotate`/`skew`/`matrix` 百分比、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe`、JIT/GC 仍未覆盖。
> `1.22` 历史基线：2027-01-01，版本 `1.22` 在 `1.21` 单轴函数、`1.20` 单轴切变、`1.19` 受限静态二维矩阵仿射、`1.18` 受限静态二维 `transform` 列表、`1.17` 受限静态单函数二维变换、`1.16` 通用仿射与精确凸裁剪基础上，新增受限编译期百分比平移基础：`translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)` 接受可选符号和紧邻小写 `px` 或 `%` 的有限十进制坐标，裸数字/像素生成 `Length::Px`、`%` 生成 `Length::Percent`，支持按轴混合（如 `translate(10%, 20%)`、`translateX(-50%)`）；公开 `Transform::Translate`/`TransformFunction::Translate` 的 `x`/`y` 迁移为既有 `Length`，未指定轴生成 `Length::Px(0.0)`，显式零保持有效身份，signed 归一保留单位身份、非有限归 `0.0`、有限钳制 `±(f32::MAX / 4.0)`、负零归零。百分比仅在布局视觉阶段、节点最终本地 border_box 与 `transform_origin` 已知后，按同轴宽/高以 `f64` 计算 `base * percent / 100.0` 并做相同有限钳制；单 `Translate` 保留直接平移路径，完整列表继续按 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`）折叠、整表一次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 传播，`LayoutNode.transform_list` 保序，单元素列表旧 `translate: Point` 投影为解析后的像素值。精确凸多边形、逆仿射命中、局部 SDF 与 CPU/GPU/无窗口运行时继续共享同一最终仿射与显示契约，无 GPU 专用百分比平移分支、无新增 uniform/storage、`UNIFORM_SIZE = 112` 不变。`scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期 CSS 解析器、新依赖、`unsafe`、JIT/GC 仍不在当前静态子集内。
> `1.20` 历史基线：2027-01-01，版本 `1.20` 在 `1.19` 的受限静态二维矩阵仿射、`1.18` 的受限静态二维 `transform` 列表、`1.16` 的通用仿射与精确凸裁剪、`1.17` 的受限静态单函数二维变换基础上，新增受限静态二维 `skewX`/`skewY` 单轴切变基础：`style!` 在编译期严格区分大小写解析单参数 `skewX(<angle>deg)`/`skewY(<angle>deg)`，恰好一个无逗号有限十进制角度参数并允许可选符号/小数与参数外围 ASCII 空白，映射为既有 `Transform::Skew { x_degrees: a, y_degrees: 0.0 }` / `Transform::Skew { x_degrees: 0.0, y_degrees: b }`；列表中生成既有 `TransformFunction::Skew`，保持 `skewX(a) == skew(a) == skew(a, 0)` 与 `skewY(b) == skew(0, b)`，不新增变体、字段或运行期 CSS 解析器。复用 `Affine2D::skew_degrees`（含 `180°` 周期、精确系数与 90° 正向钳制）、列表 `acc.after(function)` 保序折叠 `F1 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 与精确凸多边形/逆仿射命中/局部 SDF；数值继续执行非有限归零、有限钳制（矩阵与仿射边界 `f32::MAX / 4.0`）、负零归 `+0.0`。显式 `skewX(0deg)/skewY(0deg)` 保持有效 `transform` 身份并建立非根原子层叠上下文与包含块候选；`LayoutNode.transform_list` 保留单轴项顺序，单轴单函数旧标量字段按既有 `skew_x_degrees`/`skew_y_degrees` 投影且多函数列表回退默认值。裁剪、命中、无窗口运行时与 CPU/GPU 复用单一最终仿射与精确凸多边形，无 GPU 专用 skewX/skewY 分支、无 uniform/storage 布局变化；奇异或溢出组合使节点 `visible = false`、显示列表跳过且不可命中，`UNIFORM_SIZE = 112` 不变。百分比、`calc()`、rad/turn/grad/%、三维变换、独立 perspective、`matrix3d`、`clip-path`、动画与过渡、完整 CSS transform、运行期 CSS 解析器、新依赖、`unsafe`、JIT/GC 仍不在当前静态子集内。
> `1.19` 历史基线：版本 `1.19` 在 `1.18` 列表与 `1.17` 单函数基础上，新增受限静态二维 `matrix(a, b, c, d, tx, ty)` 仿射矩阵基础：公开 `Transform::Matrix { a, b, c, d, tx, ty }` 与 `TransformFunction::Matrix { a, b, c, d, tx, ty }`；编译期严格解析六参数小写矩阵并映射为 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`，分量归一为有限值钳制到 `±(f32::MAX / 4.0)`、`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`、负零归正零。显式单位矩阵与零矩阵仍保持有效 `transform` 身份；单矩阵与列表一次 `T(origin) ∘ M ∘ T(-origin)`，列表按 `F1 ∘ ... ∘ Fn` 与 `parent ∘ own` 传播；单矩阵及全部 `Transform::List` 旧标量字段回退默认投影，奇异/溢出不可见且不可命中，无 GPU 专用矩阵分支且 `UNIFORM_SIZE = 112` 不变。
> `1.18` 历史基线：版本 `1.18` 在 `1.16` 通用仿射与 `1.17` 单函数基础上，新增受限静态二维 `transform` 列表基础：公开 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError` 与 `Transform::List(TransformList)`；编译期接受 1 至 8 个 ASCII 空白分隔的 `translate`/`scale`/`rotate`/`skew`，单函数保留旧 `Transform` 变体、多函数生成 `Transform::List`。列表按 `acc.after(function)` 保序折叠为 `F1 ∘ ... ∘ Fn`，只应用一次 `T(origin) ∘ list ∘ T(-origin)`，最终沿 `parent ∘ own` 生成 `local_to_final`；`LayoutNode.transform_list` 仅记录节点自身规范化列表，单元素沿用 1.17 投影、多函数回退 `(0,0)`/`(1,1)`/`0`/`0`/`0`。显式零值或单位值列表保持有效 `transform` 身份；无 GPU 专用列表分支或 uniform/storage 变化，奇异/不可逆列表使节点不可见、无命令且不可命中。

## 1. 当前基础闭环

当前流程以布局结果为统一几何真值：

```text
ViewNode + StyleSheet + RenderTarget
                  |
                  v
  compute_layout / compute_layout_with_scroll_offsets
                  |
                  v
              LayoutTree
             /          \
            v            v
   LayoutTree::    LayoutTree::
   display_list       hit_test
```

- `LayoutTree` 保存节点正常流与最终视觉几何、裁剪区域、可见性、层叠顺序、定位与溢出元数据、实际生效的滚动偏移与绘制属性快照。
- `LayoutTree::display_list` 和 `LayoutTree::hit_test` 都只消费同一份布局树，不再各自推算几何。
- `build_display_list` 保留原有函数签名，作为 `compute_layout(...).display_list()` 的兼容包装。
- 当前闭环覆盖固定像素与百分比长度、行/列排列、统一 `margin`/`padding`、`gap`/`row-gap`/`column-gap`、`Length` 宽高与四向 `min/max` 约束、`box-sizing`（`border-box`/`content-box`）、`flex-basis`/`flex-grow`/`flex-shrink`、`justify-content`、`align-items`、`flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、行盒 `align-content`、`align-self`、稳定视觉排序 `order`、视口裁剪、`overflow: visible|clip|hidden|scroll|auto` 简写及 `overflow-x`/`overflow-y` 逐轴后代裁剪与确定性逐轴滚动偏移（仅 `Scroll`/`Auto` 可滚动，`Clip` 支持基础 `overflow-clip-margin` 静态裁剪边距扩展）、静态 `z-index` 与层叠上下文基础（根节点、显式整数或有效 `transform` 建立上下文，三组稳定排序、`Auto` 的 transform 子上下文原子化与不逃逸）、相对定位与 inset 偏移基础（正常流不变、视觉累计平移、最终几何裁剪与查询）、绝对定位与最近定位或有效 `transform` 祖先包含块基础（脱离 flex 正常流、简化轴求解、结束于统一最终几何）、固定定位与条件包含块基础（存在有效 `transform` 祖先时使用其正常流 `content_box` 并累计祖先视觉/裁剪，否则锚定目标视口并隔离两轴祖先累计与裁剪，始终脱离父级正常流，固定节点可作为绝对定位祖先）、逐轴滚动感知粘性定位与最终视觉累计基础（正常流参与、逐轴独立寻找最近同轴可滚动祖先并按该轴滚动后视口或无同轴祖先时的目标视口求解、祖先滚动与视觉位移传播、条件固定隔离、未移位绝对包含块）、受限静态 2D `transform: translate(...)`/`scale(...)`、`transform-origin` 与有限轴对齐变换链基础（公开 `Point`/`Transform::{Translate, Scale}`/`Style.transform_origin`/`LayoutNode.translate`/`scale`/`transform_origin`、编译期受限解析与独立级联、原始 `Style.transform.is_some()` 有效身份、自身变换先于最近祖先到根祖先链、负/零缩放端点归一化、未缩放正常流/滚动/粘性/包含块、本地先扩展再缩放裁剪边距、最终几何与 CPU/GPU 统一消费）、确定性逐轴滚轮输入与运行时滚动状态同步（`Clip` 不参与滚动键保留）以及基础命中测试；不代表完整 CSS 布局、完整滚动系统或完整交互运行时已经完成。

## 2. 公开 API

所有无副作用查询和构造入口均标注 `#[must_use]`。

| API | 所属 crate | 当前语义 |
|---|---|---|
| `Point`、`Point::new(x, y)`、`Point::is_finite()` | `rgui-graphics-core` | 表示逻辑坐标点；`is_finite` 同时检查 `x` 与 `y` 是否为有限浮点值。 |
| `Rect::contains(Point)` | `rgui-graphics-core` | 按左/上包含、右/下不包含的半开区间 `[x, x + width) × [y, y + height)` 判断点是否在矩形内；非有限点或非正面积矩形返回 `false`。 |
| `Rect::intersection(Rect)` | `rgui-graphics-core` | 返回两个有限正面积矩形的交集；仅边界接触或零面积结果返回 `None`。 |
| `Rect::intersects(Rect)` | `rgui-graphics-core` | 复用 `intersection`，仅当交集具有正面积时返回 `true`。 |
| `Affine2D`、`Affine2D::IDENTITY`、`translation(x, y)`、`scaling(x, y)`、`rotation_degrees(degrees)`、`skew_degrees(x_degrees, y_degrees)`、`map_point(Point)`、`after(inner)`、`inverse()` | `rgui-graphics-core`（`rgui-lang` 根模块重导出） | 公开 2×3 仿射矩阵（`a`/`b`/`c`/`d`/`tx`/`ty` 为 `f32` 分量，`Debug + Clone + Copy + PartialEq`），内部使用 `f64` 中间计算并在写出前做有限性与 `-0.0` 归一；`outer.after(inner)` 先应用 `inner` 再应用 `outer`；`map_point` 对非有限矩阵或非有限点返回 `None`；`inverse` 以相对行列式阈值 `SINGULAR_REL_EPSILON = f32::EPSILON as f64` 判定奇异，奇异或结果非有限时返回 `None`；`rotation_degrees` 将有限角度归一到 `(-180, 180]`，非有限角度归为零旋转，`0`/`±90`/`±180` 使用精确矩阵值；`skew_degrees` 构造 `a = 1`、`d = 1`、`b = skew_component(y_degrees)`、`c = skew_component(x_degrees)` 的斜切矩阵，角度按 `180°` 周期求值、非有限角归零、`0`/`45`/`90`/`135` 使用精确系数且 `90` 正向钳制到 `MAX_AFFINE_COMPONENT`。 |
| `ConvexPolygon`、`new(vertices)`、`from_rect(rect)`、`vertices()`、`bounds()`、`contains(Point)`、`area()`、`transformed(Affine2D)`、`intersection(&Self)`、`half_planes()` | `rgui-graphics-core` | 公开规范绕序的凸多边形（`Debug + Clone + PartialEq`，非 `Copy`）；`new` 拒绝非有限顶点并规范化绕序、去除退化点；`bounds` 返回保守 AABB；`contains` 按边半平面与相对容差 `POLYGON_REL_EPSILON = 1e-7` 判定；`area` 为带符号面积（规范绕序下非负）；`transformed` 逐顶点映射；`intersection` 以精确半平面裁剪求凸交集，无正面积交集返回空多边形；`half_planes` 输出与 CPU/GPU 着色器共享的 `[a, b, c, d]` 半平面。 |
| `Clip { rect, polygon }`、`Clip::new(rect)`、`Clip::from_polygon(rect, polygon)`、`Clip::conservative_rect()` | `rgui-graphics-core` | 公开裁剪契约，仅派生 `Debug + Clone + PartialEq`（有意不再 `Copy`）；`polygon` 是最终空间中的精确凸裁剪多边形，`rect` 与其保守 AABB/scissor 保持一致；`new(rect)` 以矩形构造多边形，`from_polygon` 保存显式精确多边形并保守收紧 `rect`；显示、命中与 CPU/GPU 裁剪以 `polygon` 精确判定，`rect` 仅用于保守快速路径与 scissor。 |
| `Length::{Px(f32), Percent(f32)}` | `rgui-lang` | 公开长度类型（`Debug + Clone + Copy + PartialEq`）；用于 `gap`/`row-gap`/`column-gap`、`width`/`height` 与四向 `min/max`，1.22 起用于 `Transform`/`TransformFunction` 的 `Translate` 两轴，1.23 起也用于 `transform_origin` 两轴 `TransformOrigin { x: Length, y: Length }`；`style!` 裸数字与 `px` 展开为 `Length::Px`，`%` 展开为 `Length::Percent`，`%` 在最终本地 `border_box` 上以 `f64` 解析。 |
| `BoxSizing::{BorderBox, ContentBox}` | `rgui-lang` | 公开盒模型枚举（`Debug + Clone + Copy + PartialEq + Eq`）；缺省 `BorderBox`；`ContentBox` 的显式宽高按内容盒解释。 |
| `Overflow::{Visible, Clip, Hidden, Scroll, Auto}` | `rgui-lang` | 公开逐轴溢出与滚动容器枚举（`Debug + Clone + Copy + PartialEq + Eq`）；缺省 `Visible`；`Clip` 仅在对应轴静态裁剪非固定后代而不建立滚动容器，`Hidden`/`Scroll`/`Auto` 仅在对应轴按最终 `border_box` 裁剪后代而不裁剪自身，`Scroll`/`Auto` 额外把该轴作为可滚动轴接收确定性偏移；`Visible`/`Clip`/`Hidden` 滚动范围恒为零；两轴分别归一化。 |
| `ScrollOffset { x, y }` | `rgui-lang` | 公开滚动偏移值（`Debug + Clone + Copy + PartialEq + Default`），字段为 `f32`，缺省 `(0.0, 0.0)`；由根模块重导出，作为 `compute_layout_with_scroll_offsets` 的有序路径映射值。 |
| `ZIndex::{Auto, Integer(i32)}` | `rgui-lang` | 公开静态层叠枚举（`Debug + Clone + Copy + PartialEq + Eq`）；非根节点在显式整数或有效 `Style.transform` 时建立独立层叠上下文，`Auto` 本身不建立；`Integer(_)` 含负数、`0`、正数均建立上下文；由根模块重导出。 |
| `Position::{Static, Relative, Absolute, Fixed, Sticky}` | `rgui-lang` | 公开定位枚举（`Debug + Clone + Copy + PartialEq + Eq`）；缺省 `Static`；`Relative` 解析本地视觉偏移，`Absolute` 脱离正常流并相对最近 `Position != Static` 或有效 `transform` 祖先的 `content_box` 求解，`Fixed` 脱离父级正常流并相对最近有效 `transform` 祖先的 `content_box` 求解，无有效 `transform` 祖先时回退目标视口并隔离祖先累计/裁剪，`Sticky` 参与正常流并在最终视觉阶段逐轴独立寻找最近同轴可滚动祖先（无同轴滚动祖先时该轴回退目标视口）并按父正常流 `content_box` 逐轴求解位移；由根模块重导出。 |
| `Inset::{Auto, Px(f32), Percent(f32)}` | `rgui-lang` | 公开有符号 inset 枚举（`Debug + Clone + Copy + PartialEq`）；`Auto` 视为未指定，`Px` 为逻辑像素、`Percent` 相对包含块同物理轴尺寸；由根模块重导出；不复用非负 `Length` 契约。 |
| `Transform::{Translate { x, y }, Scale { x, y }, Rotate { degrees }, Skew { x_degrees, y_degrees }, Matrix { a, b, c, d, tx, ty }, List(TransformList)}` | `rgui-lang` | 公开静态 2D 变换枚举（`Debug + Clone + Copy + PartialEq`）；`Translate` 两轴为 `Length`（`Length::Px`/`Length::Percent`），其余字段为 `f32`，由根模块重导出；`Translate` 不读取 `transform-origin`（百分比在最终本地 `border_box` 上以 `f64` 解析），`Scale`、`Rotate`、`Skew` 围绕解析后的未缩放本地 `transform-origin` 生效；`Matrix` 以 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty` 映射为单一 `Affine2D`，与全部 `Transform::List`（含程序化单项列表）一样只应用一次 `T(origin) ∘ M ∘ T(-origin)`；`List` 保存 1–8 项有序函数；角度归一化到 `(-180, 180]`，非有限角度归零；`Style.transform.is_some()` 即有效 `transform` 身份，显式平移零值、单位缩放、零缩放、负缩放、`rotate(0deg)`、显式单位/零矩阵与非有限分量归一化后仍保留有效身份；编译期 `style!` 直接展开该类型字面量，不生成运行期解析路径。 |
| `TransformOrigin { x: Length, y: Length }` | `rgui-lang` | 公开 `transform-origin` 值（`Debug + Clone + Copy + PartialEq`），两轴为既有 `Length`（`Length::Px`/`Length::Percent`），由根模块重导出；两轴经 `normalize_signed_length` 做 signed 归一，保留单位身份、非有限归 `0.0`、有限钳制 `±(f32::MAX / 4.0)`、负零归 `+0.0`，规范化阶段不提前折算百分比；百分比仅在最终本地 `border_box` 上以 `f64` 解析，缺省解析为未缩放本地边界盒中心，显式零/显式 `50% 50%` 保留 `Some` 身份，仅原点不构成 transform 身份。 |
| `TransformFunction::{Translate { x, y }, Scale { x, y }, Rotate { degrees }, Skew { x_degrees, y_degrees }, Matrix { a, b, c, d, tx, ty }}` | `rgui-lang` | 公开列表项枚举（`Debug + Clone + Copy + PartialEq`）；`Matrix` 项与单矩阵共享同一分量归一与 `Affine2D` 映射，在列表中作为普通仿射项参与 `acc.after(function)` 折叠，无特殊重排或捷径。 |
| `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformList`、`TransformListError`、`TransformList::{new, len, is_empty, as_slice}` | `rgui-lang` | 固定内联列表（无堆分配，`Debug + Clone + Copy + PartialEq`）；`new` 拒绝空切片（`TransformListError::Empty`）与超过 8 项（`TransformListError::TooMany`），接受 1–8 项含 `matrix` 的任意受限函数并保序、不折叠、不去重、不删除显式单位/零矩阵；单项列表与单矩阵在布局中走同一映射、原点与奇异语义。 |
| `style! transform: matrix(a, b, c, d, tx, ty)` | `rgui-macros` | 编译期严格解析小写 `matrix(a, b, c, d, tx, ty)`：恰好六个有限十进制参数，允许可选符号/小数与参数外围 ASCII 空白；拒绝单位、百分比、`calc()`、指数、`NaN`/`inf`、错误逗号与括号、额外 token、大写、`matrix3d` 及列表第 9 项；与列表函数同样以 ASCII 空白分隔，单矩阵展开 `Transform::Matrix`，列表中的矩阵项展开 `TransformFunction::Matrix`，无运行期 CSS 解析器或部分样式降级。 |
| `Style` | `rgui-lang` | 样式字段集合；`gap`、`row_gap`、`column_gap`、`width`、`height` 与四向 `min/max` 为 `Option<Length>`，`padding`、`margin`、`border_width`、`border_radius`、`overflow_clip_margin` 为 `Option<f32>`，`flex_basis` 为 `Option<FlexBasis>`，`box_sizing` 为 `Option<BoxSizing>`，`overflow`、`overflow_x`、`overflow_y` 均为 `Option<Overflow>`，`z_index` 为 `Option<ZIndex>`，`position` 为 `Option<Position>`，`top`/`right`/`bottom`/`left` 为 `Option<Inset>`，`transform` 为 `Option<Transform>`，`transform_origin` 为 `Option<TransformOrigin>`，且缺省均为 `None`（逐轴归一化为 `overflow_x`/`overflow_y` → `overflow` → `Visible`，`overflow_clip_margin` 解析为 `0.0`，`ZIndex::Auto`、`Position::Static`、`Inset::Auto`，有效 `transform` 以原始 `Option::is_some()` 判定）；`apply_over` 使后出现的 `overflow` 简写重置并同时设定两轴，后出现的 `overflow-x`/`overflow-y` 只覆盖对应轴，`overflow_clip_margin`、`transform` 与 `transform_origin` 均独立执行 `other.or(self)` 且不被其他属性重置，其余字段执行 `other.or(self)`，显式零值、枚举、定位与变换值均可覆盖前值。 |
| `compute_layout(root, sheet, target)` | `rgui-lang` | 解析样式并计算完整 `LayoutTree`；相同输入产生确定结果。 |
| `compute_layout_with_scroll_offsets(root, sheet, target, offsets)` | `rgui-lang` | 以 `&BTreeMap<Vec<usize>, ScrollOffset>` 按稳定 `source_path` 接收候选滚动偏移，对任一轴为 `Scroll`/`Auto` 的有效容器逐轴归一化并钳制后计算整棵树；`compute_layout` 等价于传入空映射的零偏移兼容入口。 |
| `LayoutTree::target()` / `root()` / `nodes()` | `rgui-lang` | 查询目标视口、根节点 ID 和按先序插入顺序保存的扁平节点表。 |
| `LayoutTree::node(id)` / `parent(id)` / `children(id)` | `rgui-lang` | 按 ID 查询节点、父节点和直接子节点；未知 ID 返回 `None`。 |
| `LayoutTree::applied_scroll_offset(source_path)` | `rgui-lang` | 对任一轴为 `Scroll`/`Auto` 的有效节点返回该路径逐轴归一化并钳制后的实际生效偏移，未提供偏移时为 `(0.0, 0.0)`；未知路径或两轴均不可滚动的节点返回 `None`。 |
| `LayoutTree::is_fixed_viewport_isolated(id)` | `rgui-lang` | 仅当节点为 `Position::Fixed` 且不存在有效 `transform` 祖先时返回 `true`；有效 `transform` 祖先使其参与祖先视觉与裁剪累计并返回 `false`；非固定节点或未知 ID 返回 `false`。 |
| `LayoutTree::display_list()` | `rgui-lang` | 按最终 `stacking_order` 升序仅遍历可见节点，从布局快照生成绘制列表；每条命令携带局部未缩放 `rect`、圆角/描边宽度、`local_to_final` 仿射与精确 `Clip { rect, polygon }`，CPU/GPU 在局部空间计算圆角/描边 SDF 并以半平面精确裁剪。 |
| `LayoutTree::hit_test(point)` | `rgui-lang` | 对有限点按最终 `stacking_order` 降序查找首个满足可见、`clip_polygon.contains(point)`、`local_to_final.inverse()` 存在且映射后的本地点落在 `local_border_box` 内的节点；无命中或矩阵不可逆返回 `None`。 |
| `LayoutNode` | `rgui-lang` | 公开 `id`、`parent`、`children`、`tag`、`source_id`、`source_path`、`position`、`overflow`、`overflow_x`、`overflow_y`、`overflow_clip_margin`、`relative_offset`、`translate`、`scale`、`rotate`、`skew_x_degrees`、`skew_y_degrees`、`transform_list`、`transform_origin`、`local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、`border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order`、`z_index` 与 `stacking_context`；`position` 为归一化定位（缺省 `Position::Static`），`overflow_x`/`overflow_y` 为逐轴归一化溢出模式（缺省 `Visible`），`overflow_clip_margin` 为归一化非负有限裁剪边距（缺省 `0.0`），`overflow` 是保守聚合投影（`Visible < Clip < Hidden < Auto < Scroll`）而非内部布局权威来源；`relative_offset`、`translate`、`scale`、`rotate`、`skew_x_degrees`、`skew_y_degrees` 与 `transform_list` 均只记录节点自身贡献且不含祖先累计：`transform_list: Option<TransformList>` 无 `transform` 时为 `None`、单旧函数或单矩阵为单元素 `Some`、多函数保序；仅恰有一项且为旧四函数时旧标量字段沿用 1.17 规则，单个 `Transform::Matrix` 及所有 `Transform::List`（含程序化单项列表与含矩阵列表）时 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 全部回退默认投影 `(0.0, 0.0)`、`(1.0, 1.0)`、`0.0`、`0.0`、`0.0` 且不从矩阵分量反推；静态、绝对、固定与粘性节点的 `relative_offset` 恒为零，且 `translate == (0.0, 0.0)`、`scale == (1.0, 1.0)`、`rotate == 0.0`、`skew_x_degrees == 0.0` 或 `skew_y_degrees == 0.0` 不能用于推断缺省 `transform`；`transform_origin` 为未缩放本地边框盒坐标系中的已解析原点（缺省 `(width / 2.0, height / 2.0)`），仅 `Style.transform.is_some()` 决定有效身份（显式单位/零矩阵与含矩阵列表仍有效）；`local_border_box`/`local_content_box` 保存未缩放局部几何，`local_to_final` 是自身与祖先按 `parent ∘ own` 复合的最终仿射，`border_polygon`/`content_polygon`/`clip_polygon` 为最终空间精确凸多边形，`border_box`/`content_box`/`clip_rect` 为对应精确多边形的保守 AABB/scissor，`visible` 以精确多边形正面积交集判定；`Clip` 仅在对应轴将本地先扩展的裁剪边距随节点仿射变换后裁剪非固定后代且不建立滚动容器；固定节点按 4.14 条件使用有效 `transform` 祖先 `content_box` 或回退视口，仅在无有效 `transform` 祖先时隔离两轴祖先裁剪（含 `Clip`、裁剪边距、精确多边形与仿射）、滚动、相对/粘性位移与继承变换，否则参与祖先累计与裁剪并保留自身变换；滚动容器自身不因自身溢出移动，粘性节点保持正常流身份并逐轴消费最近同轴可滚动祖先的滚动后几何与视觉阶段位移累计（仅在无有效 `transform` 祖先的固定边界停止搜索）；`z_index` 为归一化值（缺省 `ZIndex::Auto`），`stacking_context` 在根节点恒为 `true`，非根节点等于显式整数 `z_index` 或有效 `transform`；绘制属性为内部快照。 |
| `LayoutNodeId::index()` | `rgui-lang` | 返回当前节点表的密集 `usize` 下标，便于诊断与索引；不是跨树持久身份。 |
| `build_display_list(root, sheet, target)` | `rgui-lang` | 兼容入口，等价于 `compute_layout(root, sheet, target).display_list()`。 |

## 3. `320 x 200` 示例坐标

使用以下节点与样式：

```rust
let sheet = style! { "
    .root { padding: 16px; background-color: #0f172a; }
    .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
    .value { height: 24px; background-color: #e5e7eb; }
    .action { width: 180px; height: 44px; background-color: #2563eb; }
" };
let view_node: ViewNode<()> = view! {
    <Column class="root">
        <Panel class="panel">
            <Label class="value" label="Count: 0" />
            <Button class="action" label="Increment" />
        </Panel>
    </Column>
};

let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
```

对应几何结果：

| 节点 | `border_box` | `content_box` | `clip_rect` | `stacking_order` |
|---|---|---|---|---|
| 根 `Column` | `Rect::new(0.0, 0.0, 320.0, 200.0)` | `Rect::new(16.0, 16.0, 288.0, 168.0)` | `Rect::new(0.0, 0.0, 320.0, 200.0)` | `0` |
| `Panel` | `Rect::new(16.0, 16.0, 288.0, 168.0)` | `Rect::new(32.0, 32.0, 256.0, 136.0)` | 同上 | `1` |
| `Label` | `Rect::new(32.0, 32.0, 256.0, 24.0)` | 与边框盒相同 | 同上 | `2` |
| `Button` | `Rect::new(32.0, 68.0, 180.0, 44.0)` | 与边框盒相同 | 同上 | `3` |

其中 `Label` 在列布局中自动占满父内容宽度并采用固有高度 `24px`；相邻子节点之间插入 `12px` 间距，因此 `Button` 的顶部为 `32 + 24 + 12 = 68`。

## 4. 盒模型与布局语义

- 坐标原点在左上角，`x` 向右递增，`y` 向下递增；`Px` 单位当前为逻辑像素，`Percent` 按包含块解析。
- `border_box` 是布局、绘制与命中共同使用的统一边界；绘制命令矩形与命中测试都直接读取该字段。
- `content_box` 最终由 `clamped_content_box` 将 `border_box` 按四边相同的 `padding` 向内收缩并钳制在边框盒内部；`border_width` 仍只参与绘制，不缩小内容盒。

### 4.1 外边距、外框与根节点

- `margin` 是统一四边外边距，位于边框盒之外：`outer_size = border_size + 2 * margin`；`margin` 不进入 `content_box`，也不参与 grow/shrink 权重。
- 正常流包含块规则：根节点的包含块是目标视口；正常流子项的包含块是直接父容器同物理轴的 `content_box`，不因 `Row`/`Column` 主轴方向交换物理轴。绝对定位子项改用独立的绝对包含块规则（见 4.13），固定定位子项改用条件固定包含块规则（见 4.14），三者不得混用。
- `gap` 是统一间距回退值；`row-gap`/`column-gap` 是独立物理轴间距，优先于 `gap`。间距位于相邻子项外框之间，行首、行尾、容器端点与末尾不追加；相邻项间的距离是基础间距与主轴分布额外间距之和。
- 根节点 `margin = m` 时，根边框原点为 `(m, m)`；未显式设置宽高时，自动尺寸为 `max(0, target_axis - 2 * m)` 后再应用该轴 `min/max`；显式尺寸直接应用 `min/max`，不再扣减 `margin`。
- 根的 `clip_rect` 始终保持完整视口 `Rect::new(0.0, 0.0, target.width, target.height)`，不随根 `margin` 收缩。

### 4.2 尺寸约束与固有尺寸

- 每个轴的有效约束是闭区间 `[min, max]`；`max` 缺省时有效上界为 `MAX_LAYOUT_EXTENT`；当 `max < min` 时以 `min` 优先，令有效上界不小于下界，结果等于 `min`。
- `Length::Px` 直接作为逻辑像素长度；`Length::Percent` 按物理轴相对包含块解析，百分比 `width`/`height`/`min-*`/`max-*` 与百分比间距均遵循该规则，超过 `100%` 允许但结果保持有限钳制。
- `BoxSizing::BorderBox`（缺省）下显式 `width`/`height` 直接作为边框盒候选；`BoxSizing::ContentBox` 下显式尺寸先加上 `2 * padding` 得到边框盒候选，再应用边框盒的该轴 `min/max`；`max < min` 时 `min` 优先；自动尺寸在两种盒模型下走一致路径。
- 约束统一作用于根尺寸、显式尺寸、固有尺寸与 flex 候选尺寸（含 `flex-basis` 与主轴/交叉轴分配结果）；`flex-basis: Px` 仍按既有边框盒基值语义处理，不因 `ContentBox` 改变。
- 当前叶节点固有尺寸只包含自身 `padding`，不测量文本或图片；无确定包含块时，`intrinsic_size` 中的百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束。容器主轴累加子项外框贡献与 `(n - 1) * 主轴间距`，交叉轴取最大子项外框贡献且不计间距，两轴再统一加 `2 * padding` 并应用 `min/max`；显式宽高直接钳制返回。
- 子项外框贡献包含 `margin`：`border_size + 2 * margin`；主轴方向优先使用 `flex-basis: Px`，其次显式主轴尺寸，再次递归固有尺寸，最后应用主轴 `min/max`。
- `320 x 200` 示例在未声明任何新属性时坐标保持不变，仍与第 3 节表格一致。

### 4.3 主轴基准、自由空间与 grow/shrink

- 主轴基础边框尺寸优先级：`flex-basis: Px` 最高，其次是显式主轴尺寸，其次递归固有主轴尺寸；候选值随后应用主轴 `min/max`。
- 单行容器或换行后的每个非空行独立求解：初始自由空间为 `container_content_main - main_gap * (line_item_count - 1) - sum(child_outer_main)`，其中 `child_outer_main = initial_main + 2 * margin`，`main_gap` 按方向取 `Row` 的 `column-gap` 或 `Column` 的 `row-gap`（未声明时回退 `gap`，均未设置时为 `0`），容量取容器内容主轴尺寸。
- 正自由空间按 `flex-grow` 权重分配给未冻结子项；子项命中 `min`/`max` 后冻结在边界值，剩余空间继续按权重分配给未冻结项，迭代上限为子项数量；全部增长权重为 `0` 时保留初始尺寸与溢出。
- 负自由空间仅对 `flex-shrink > 0` 且初始主轴边框尺寸为正的项收缩，权重为 `flex-shrink * initial_main`；命中 `min`/`max` 后冻结，迭代上限为子项数量；全部收缩权重为 `0` 或全部被 `min` 冻结时保留有限溢出。
- `flex-shrink` 缺省值为 `0`（不同于 CSS 缺省 `1`），因此未声明收缩的旧场景不会自动缩小；显式收缩才会消耗负自由空间。
- 换行容器中一行的 grow/shrink 结果与自由空间不会泄漏到其他行；分组发生在 grow/shrink 之前，依据初始外框主轴尺寸（见 4.7）。

### 4.4 `justify-content` 主轴分布

- `flex-start`：首项贴内容主轴起点；`flex-end`：余量移向首端，尾项贴内容主轴终点；`center`：余量左右各半。
- `space-between`：首尾贴边，剩余空间均分到相邻项之间；`space-around`：每项两侧各得半分槽位余量；`space-evenly`：首端、项间与末端均分全部余量。
- 自由空间为正时，`space-between` 单子项等价 `flex-start`，`space-around`/`space-evenly` 单子项等价居中；零子项无偏移。
- 自由空间小于等于零时：`flex-start`/`space-between` 使用零偏移，`flex-end` 使用原始自由空间，`center`/`space-around`/`space-evenly` 使用一半自由空间（可能产生有限负坐标与首端溢出）。
- 单行容器与多行中的每一行独立复用同一套 `justify_offsets` 规则，额外间距叠加在该行基础主轴间距上，行首与行尾不注入间距。
- **算例与规格笔误说明：** 容器内容主轴宽 `300px`、三个外框宽各 `50px`、`gap: 10px` 时，初始自由空间为 `300 - 150 - 20 = 130px`。`space-between` 每对相邻外框的额外间距为 `130 / (3 - 1) = 65px`；`space-evenly` 的首端/项间/末端额外间距均为 `130 / (3 + 1) = 32.5px`，基础 `gap: 10px` 始终保留。已批准规格中该场景的 `35px`/`12.5px` 为算术笔误，实现与测试按 `65px`/`32.5px` 执行；为保持已批准规格摘要不变，未修改 `spec.md`。

### 4.5 `align-items` 交叉轴对齐与拉伸

- 本节描述单行容器，以及换行容器内每个行盒中的交叉轴对齐；换行容器中的 `container_content_cross` 替换为所在行盒的最终交叉尺寸（见 4.8 与 4.9）。
- 交叉轴显式尺寸直接应用交叉轴 `min/max`，不参与拉伸；未显式设置交叉尺寸且 `align-items: stretch` 时，边框交叉尺寸取 `max(0, container_content_cross - 2 * margin)` 后再应用交叉轴 `min/max`。
- 被 `max` 钳小的 `stretch` 子项保持交叉轴起点对齐，不会因剩余空间自动居中。
- 非 `stretch` 子项及 `stretch` 下的显式尺寸子项按外框定位：`flex-start` 的边框起点为内容起点加 `margin`；`flex-end` 使外框终点贴合内容终点；`center` 使用 `(content_cross - outer_cross) / 2` 的偏移后再加 `margin`。
- `FlexDirection::Column` 中主轴为高度、交叉轴为宽度；`FlexDirection::Row` 中主轴为宽度、交叉轴为高度，两方向共用同一套求解规则。
- 超尺寸子项允许有限负坐标溢出，不产生负宽高；未设置隐藏溢出祖先时不额外裁剪，`Overflow::Hidden` 才按隐藏祖先的 `border_box` 裁剪后代。

### 4.6 `order` 稳定视觉排序

- `Style::order` 为 `Option<i32>`，布局缺省值为 `0`；仅改变子项视觉定位顺序，不改变 `LayoutTree::children`、`source_path`、节点插入顺序或源先序；`stacking_order` 与同值 `z-index` 决胜始终按原树先序派生，不因 `order` 重排，绘制与命中层叠不受 `order` 本身影响。
- 布局按 `(order, source_index)` 对子项做稳定排序：`order` 小者先定位，相等 `order` 保持原始子项顺序；比较直接使用 `i32` 的字典序，不执行 `i32` 减法，因此 `i32::MIN` 与 `i32::MAX` 不会溢出。
- 求解完成后按原始 `source_index` 写回 `border_box`，递归建树仍按原始子项顺序进行；`order` 不改变层叠顺序。

### 4.7 换行分组与每行主轴求解

- `nowrap` 始终生成单行并忽略 `align-content`；`wrap` 与 `wrap-reverse` 按稳定视觉顺序对子项做单次前向贪心扫描分组。
- 分组前先计算每个子项的初始主轴边框尺寸（`flex-basis: Px` → 显式主轴尺寸 → 递归固有尺寸，再应用主轴 `min/max`）与外框主轴尺寸 `border_main + 2 * margin`；分组依据初始外框尺寸与解析后的主轴间距（`Row` 使用 `column-gap`，`Column` 使用 `row-gap`，具体轴优先，否则回退 `gap`），不受后续 grow/shrink 影响。
- 当前行非空且 `current_outer + main_gap + item_outer > content_main_size` 时换行；相等（精确贴合）不换行。结果为空容器不建行；首个超宽子项无条件进入空行，后续同尺寸项各自新行；零尺寸容器中每个非空项独占一行，不产生空行或死循环。
- 每个非空行独立调用 `resolve_flex_main` 与 `justify_offsets`：以容器内容主轴尺寸与解析后的主轴间距计算该行自由空间、grow/shrink 冻结迭代与六种 `justify-content` 分布。行内相邻项之间保留基础主轴间距并叠加分布余量，行首/行尾不注入间距。

### 4.8 `align-content` 行盒交叉尺寸与分布

- `align-content` 仅在 `wrap`/`wrap-reverse` 下生效；`nowrap` 忽略它并保持既有单行几何。空容器没有行盒，不产生偏移。
- 每行初始交叉尺寸取该行子项假设外框交叉尺寸的最大值；假设交叉尺寸来自显式交叉尺寸或递归固有交叉尺寸，外框尺寸为 `border_cross + 2 * margin`。交叉轴自由空间为 `free = content_cross - sum(initial_line_cross) - cross_gap * (line_count - 1)`，其中 `cross_gap` 在 `Row` 下取 `row-gap`、在 `Column` 下取 `column-gap`，未声明时回退 `gap`；行首、行尾与容器端点不注入间距。
- `stretch`：`free > 0` 时把 `free / line_count` 平均加到每行最终交叉尺寸，不增加额外行间距；`free <= 0` 时保持初始行高并回退起点对齐。
- 其余六种模式保持初始行高并定位行盒：`flex-start` 起点偏移 `0`；`flex-end` 起点偏移 `free`；`center` 起点偏移 `free / 2`；`space-between` 行间额外间距 `free / (line_count - 1)`（单行退化为 `0`）；`space-around` 首端偏移 `free / (2 * line_count)`、行间额外间距 `free / line_count`；`space-evenly` 首端与行间额外间距均为 `free / (line_count + 1)`。
- 非正自由空间回退：`stretch`/`flex-start`/`space-between` 起点偏移 `0`；`flex-end` 起点偏移 `free`；`center`/`space-around`/`space-evenly` 起点偏移 `free / 2`，可能产生有限的负坐标或首端溢出。
- 单行容器启用 `wrap` 时仍按行盒语义处理：`space-between` 等价 `flex-start`，`space-around`/`space-evenly` 等价 `center`，`stretch` 将正自由空间分配给唯一行盒。
- 相邻行盒的基础交叉间距使用解析后的交叉间距；行盒分布的额外余量叠加在基础交叉间距上，不改变 `row-gap`/`column-gap` 对 `gap` 的优先关系。

### 4.9 `align-self` 行内交叉轴对齐与行级拉伸

- `AlignSelf::Auto` 回退父级 `align-items`；`Stretch`/`FlexStart`/`FlexEnd`/`Center` 分别映射到对应 `AlignItems` 行为并覆盖父级默认值。
- 显式交叉尺寸项直接应用交叉轴 `min/max`，不参与拉伸；未显式设置交叉尺寸且有效对齐为 `stretch` 时，边框交叉尺寸取 `max(0, final_line_cross - 2 * margin)` 后再应用交叉轴 `min/max`，拉伸相对所在行盒的最终尺寸而非容器高度。
- `stretch`/`flex-start` 在行内以交叉轴流向起点对齐；`flex-end` 使外框终点贴合行盒流向终点；`center` 使用 `(final_line_cross - outer_cross_actual) / 2`。被 `max` 钳小或显式交叉尺寸的 `stretch` 项保持流向起点对齐，不会自动居中。
- **算例与规格笔误说明：** 已批准规格的“多行下 stretch 使用所在行高度而非容器高度”场景中，第一行最终行高为 `30px`，子项 `A` 高 `30px`、`align-self: flex-end` 且 `margin` 为 `0`，其相对行起点的偏移为 `30 - 30 = 0px`；规格文本写成 `10px` 为笔误。实现、测试与文档按 `0px` 执行；为保持已批准规格摘要不变，未修改 `spec.md`。

### 4.10 `wrap-reverse` 反向交叉轴

- `wrap-reverse` 保持 `order`、换行分组、行内主轴顺序与 `justify-content` 不变，把交叉轴流向定义为从物理交叉轴终点指向起点：`Row` 中首行靠近内容盒物理底部、后续行向上堆叠；`Column` 中首行靠近内容盒物理右侧、后续行向左堆叠。
- 物理映射：`line_start = content_cross_start + content_cross_size - flow_start - final_line_cross`，其中 `flow_start` 从 `align-content` 流向起点偏移开始，并在每行后增加 `final_line_cross + cross_gap + cross_extra_between`。`align-content` 的 `flex-start`/`flex-end`/`center`/`stretch` 与分布余量均按反转后的流向解释，`direction: row-reverse` 不在本轮范围内。
- 行内子项同样按反转流向解释：`flex-start`/`stretch` 贴行盒物理终点侧（Row 为底部、Column 为右侧），`flex-end` 贴物理起点侧（Row 为顶部、Column 为左侧），`center` 在行盒范围内居中。
- 规格算例：Row 内容盒 `180 x 100`、`gap: 10px`、`wrap-reverse`、`align-content: flex-start`、`align-items: flex-start`，三个宽 `60px` 子项高依次 `30px`、`10px`、`10px`；首行两项位于物理纵坐标 `70..100`（高 `30px` 项 `y = 70`、高 `10px` 项 `y = 90`），第二行位于 `50..60`，剩余 `50px` 留在物理顶部。Column 下方向对称映射到物理右侧向左堆叠。

### 4.11 独立间距、`gap` 回退与固有尺寸边界

- `gap` 作为统一回退间距；`row-gap` 与 `column-gap` 是物理轴独立间距，分别优先于 `gap`，未声明时才回退 `gap`，两者均未声明时为 `0`。该优先级不受样式规则声明顺序影响，`gap` 与具体轴字段互不清除；行首、行尾及容器端点不注入间距。`justify-content` 的额外主轴余量叠加在行内基础主轴间距上，`align-content` 的额外交叉余量叠加在行间基础交叉间距上。
- 物理轴映射：`Row` 的主轴间距取 `column-gap`、相邻行盒的交叉间距取 `row-gap`；`Column` 的主轴间距取 `row-gap`、相邻行盒的交叉间距取 `column-gap`；具体轴未声明时均回退 `gap`。百分比间距与百分比尺寸相同，相对包含块同物理轴解析。
- `intrinsic_size` 保持单行公式且不感知换行，且在没有确定包含块时：百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束。主轴累加各子项外框贡献并加上 `(n - 1) * 主轴间距`；交叉轴取最大子项外框贡献且**不计间距**；两轴再统一加 `2 * padding` 并应用 `min/max`；显式宽高直接钳制返回。物理轴宽度使用 `column_gap.or(gap)`，高度使用 `row_gap.or(gap)`；`flex-wrap`、`align-content`、`align-self` 与 `order` 不改变固有尺寸推断。
- 自动尺寸容器在获得有限内容主轴尺寸前不会按父级可用宽度宣称完成换行拟合；只有实际布局容器拥有有限内容主轴尺寸后才按 4.7 分组。例如无内边距、`gap: 10px`、三个外框 `60 x 20` 子项的自动尺寸 `wrap` Row，固有尺寸为 `200 x 20`（主宽 `60 * 3 + 10 * 2 = 200`，交叉轴取最大子项高度 `20` 且不计行间距），其 `border_box` 为 `200 x 20`。

### 4.12 相对定位与 inset 偏移

- 生效条件：归一化定位缺省为 `Position::Static`；仅 `Position::Relative` 解析四边 inset，`Static` 忽略全部 inset，并输出 `position = Position::Static`、`relative_offset = Point::new(0.0, 0.0)`。`Inset::Auto` 与字段缺省 `None` 在该轴视为未指定，不产生偏移。
- 方向与符号：`top` 正值向下、负值向上；`bottom` 正值向上、负值向下；`left` 正值向右、负值向左；`right` 正值向左、负值向右。横轴偏移为 `left` 或 `-right`，纵轴偏移为 `top` 或 `-bottom`。
- 同轴优先级与回退：`left` 优先于 `right`，`top` 优先于 `bottom`；一侧为 `Auto`/缺省时回退同轴另一侧，两侧均无效时该轴偏移为零。显式非有限 inset 先归一化为数值零，但仍视为已指定侧参与同轴优先级，不误当作 `Auto`。
- 百分比包含块：非根节点横轴参照直接父节点正常流 `content_box` 宽度、纵轴参照其高度；根节点参照目标视口宽高；零尺寸包含块下百分比偏移解析为零；父节点自身相对偏移不改变子节点百分比解析基准。百分比换算使用 `f64` 中间精度，保留 inset 符号。
- 正常流不变量：本地偏移解析发生在正常流求解中但不回写正常流几何；节点尺寸、兄弟位置、父容器尺寸、flex 换行分组、`flex-grow`/`flex-shrink` 分配、对齐、`order`、节点 ID、父子关系、`source_path`、`source_children` 与 `stacking_order` 均不因相对定位改变。
- 本地元数据与累计平移：`LayoutNode.relative_offset` 只记录节点自身解析后的本地偏移（不含祖先）；视觉阶段自根向下累计自身与全部祖先偏移，并据此平移最终 `border_box`，再由最终 `border_box` 按 `padding` 推导最终 `content_box`。根节点相对偏移平移整棵树，但目标视口保持固定。
- 最终视觉几何：后代正常流排布与百分比包含块始终使用未平移的父级正常流 `content_box`，而不是已平移的最终几何；`border_box`/`content_box` 对外提供累计偏移后的最终视觉几何，且最终坐标允许为负但保持有限，宽高非负，`content_box` 不越出 `border_box`。
- 固定视口裁剪：`clip_rect` 以固定目标视口为起点，按轴与路径上所有非 `Visible` 祖先的最终视觉 `border_box` 求正面积交集；裁剪祖先只裁剪后代，不裁剪自身；裁剪祖先自身移出视口时仍可按其最终 `border_box` 裁剪视口内后代。
- 可见性复算：节点仅在最终视觉 `border_box` 与有效 `clip_rect` 均有正面积且正面积相交时 `visible = true`；完全移出视口或隐藏祖先裁剪区的节点保留完整最终视觉几何与树关系，但不绘制、不命中；移回后按最终几何恢复可见。
- 显示与命中统一：`display_list` 继续按最终 `stacking_order` 升序使用最终 `border_box` 与 `clip_rect` 输出可见节点；`hit_test` 继续按最终 `stacking_order` 降序同时检查最终 `clip_rect` 与 `border_box`；二者不重新解析样式、inset 或偏移，也不自行累计祖先偏移。
- 与层叠独立：`position: relative` 不创建层叠上下文，不改变 `z_index`、`stacking_context` 或 `stacking_order`；相对偏移与正负/正常 `z-index` 规则独立组合，可同时影响最终几何与最终层叠顺序。
- 未实现的完整定位能力：不含完整 CSS 包含块与包含块逃逸（完整 CSS `transform`/`filter`/`contain` 与完整滚动包含块规则）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（百分比/`calc()`/三维变换/动画等；1.18 已覆盖单节点 1–8 项受限静态列表，1.19 已覆盖受限静态二维 `matrix(...)` 仿射矩阵，1.20 已覆盖受限 `skewX`/`skewY` 单轴切变，1.21 已覆盖受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数）、逻辑属性与 RTL；`relative` 只是正常流外的视觉平移，不触发布局重排，也不自动建立层叠上下文；静态 `translate`/`scale`/`rotate`/`skew` 单函数、`transform-origin`、有效 `transform` 包含块/层叠上下文与通用仿射/精确凸裁剪基础见 4.17、4.18，受限列表见 4.19，单轴切变见 4.21，四轴函数见 4.22，固定定位条件包含块见 4.14，粘性定位与滚动组合见 4.15、4.16。

### 4.13 绝对定位与最近定位祖先包含块

- 生效范围：归一化 `Position::Absolute` 节点脱离父级 flex 正常流，按包含块分别求解横纵轴 `border_box`；`Position::Static` 忽略 inset，`Position::Relative` 继续使用 4.12 的本地视觉偏移。绝对节点自身 `relative_offset` 恒为 `Point::new(0.0, 0.0)`。
- 包含块选择：从直接父节点向根回溯，选择最近的 `Position != Position::Static` 或有效 `Style.transform.is_some()` 祖先，以其**正常流** `content_box` 作为绝对包含块；纯 `Position::Static` 且无有效 `transform` 的祖先被跳过。节点自身 `transform` 不作为自己的包含块，只对其后代生效；根节点有效 `transform`、无候选时回退目标视口，隐藏或视口外祖先不改变选择，零尺寸候选仍作为包含块。固定节点自身包含块按 4.14 条件选择，粘性祖先使用其未移位内容盒（见 4.15）。
- 脱离正常流与树身份：绝对子节点不进入父级 flex 行分组、游标、gap 计数、`flex-grow`/`flex-shrink`、`align-self` 交叉轴拉伸或父级尺寸与固有尺寸贡献；其唯一 `children` 顺序、`source_path`、`source_children`、节点 ID 和源先序保持不变。绝对节点的正常流后代以该节点求解后的 `content_box` 排布，百分比尺寸、inset 与 gap 参照该内容盒；内嵌绝对节点继续按最近定位祖先选择规则解析。
- 简化轴求解：每轴以包含块同物理轴尺寸解析百分比 inset。两侧指定且自身该轴尺寸自动时，边框尺寸为 `max(0, cb_size - start - end - 2 * margin)` 后再应用 `min/max`；两侧指定且尺寸明确时起始侧优先；仅终点侧指定时以终点边锚定；两侧均未指定时落在包含块起点加非负 `margin`。`Auto` 与缺省视为未指定；显式尺寸、`box-sizing: content-box`、`min/max` 与零尺寸包含块沿用既有边框尺寸约束路径。
- 方向与原点：`left`/`top` 是起始侧锚定，`right`/`bottom` 是终点侧锚定；起始侧原点为 `cb_start + inset + margin`，终点侧原点为 `cb_end - inset - margin - border_size`，无侧锚定为 `cb_start + margin`。有限负坐标与包含块外位置允许保留；最终宽高保持非负且有限。
- 与相对偏移和最终几何分离：绝对轴求解先产生未叠加相对偏移的正常流几何，再由统一视觉阶段累计路径上仅 `Relative` 节点的本地偏移一次，生成最终 `border_box` 与按 padding 内缩的 `content_box`；祖先相对偏移可带动正常流和绝对后代，但不得在求解和视觉阶段重复累计。后代百分比与 inset 始终依据未平移的正常流内容盒。
- 最终查询与层叠：`clip_rect`、`visible`、`display_list` 与 `hit_test` 全部消费绝对轴求解及相对偏移累计后的最终几何；隐藏祖先仍按最终视觉 `border_box` 裁剪绝对后代，目标视口保持固定。`position: absolute` 自身不自动创建层叠上下文，不改变 `z_index`，但显式整数 `z-index` 或有效 `transform`（含显式零平移）会建立非根上下文并参与原子排序。
- 数值安全：非有限绝对 inset 归一化为数值零但保留“已指定”语义并参与起始/终点判断；百分比乘法、拉伸空间、坐标、padding 内缩和祖先累计使用 `f64` 中间值并钳制到 `MAX_LAYOUT_EXTENT`。所有最终矩形保持有限、宽高非负，`content_box` 不越出 `border_box`，重复布局结果确定一致。
- 边界：当前绝对定位只是上述简化 axis 子集，不实现完整 CSS 包含块逃逸、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（百分比/`calc()`/三维变换/动画等；1.18 列表、1.19 矩阵、1.20 `skewX`/`skewY` 及 1.21 四轴函数见 4.19、4.20、4.21、4.22）、完整 CSS 滚动包含块、`filter`/`contain` 等其余包含块条件、`clip-path`、RTL/grid、文本/图片固有尺寸、增量布局或稳定跨修订节点身份；静态 `translate`/`scale`/`rotate`/`skew` 单函数、`transform-origin`、有效 `transform` 包含块/层叠上下文与通用仿射/精确凸裁剪基础见 4.17、4.18，受限列表见 4.19，四轴函数见 4.22，固定定位见 4.14，滚动与定位的组合见 4.16。

### 4.14 固定定位与条件包含块/视口隔离

- 生效范围与包含块：归一化 `Position::Fixed` 节点脱离父级 flex 正常流；若存在最近的有效 `Style.transform.is_some()` 祖先，则以该祖先的**正常流** `content_box` 作为横纵轴包含块，否则以目标视口 `Rect::new(0.0, 0.0, target.width, target.height)` 为包含块。节点自身有效 `transform` 只对其后代生效，不作为自己的包含块；根节点有效 `transform` 可为后代固定节点提供候选。`Static`/`Relative`/`Absolute`/`Fixed` 定位本身不改变固定节点参照。固定节点自身 `relative_offset` 恒为 `Point::new(0.0, 0.0)`。
- 脱离正常流与树身份：固定子节点不参与父级 flex 行分组、游标、gap 计数、`flex-grow`/`flex-shrink`、`align-self` 交叉轴拉伸、`order` 或父级/固有尺寸贡献；其直接父子关系、`children` 顺序、`source_path`、`source_children`、节点 ID 与源先序保持不变。固定节点的正常流后代以该节点求解后的 `content_box` 排布；固定节点自身是定位祖先，其绝对定位后代按最近定位祖先规则使用该内容盒作为包含块。
- 简化轴求解：固定节点与 4.13 绝对定位复用同一确定性单轴 inset 求解，百分比 inset 相对所选包含块同物理轴尺寸；支持两侧自动拉伸、两侧明确尺寸起始侧优先、单侧锚定、无侧默认、`Auto` 回退、`margin`、`min/max` 与 `box-sizing`。零尺寸或单轴为零的包含块在归一化时保留另一非零轴尺寸，但空面积裁剪仍归一化为 `(0,0,0,0)`，因此固定节点几何可保持有限、可见性为 `false`。
- 祖先视觉累计与裁剪：存在有效 `transform` 祖先时，固定节点参与祖先滚动、相对偏移、粘性位移与祖先/自身 `translate` 的视觉累计，并继承路径上的祖先裁剪区间；祖先 `transform` 的 `content_box` 是包含块但祖先自身视觉平移仍按视觉阶段累计，节点自身 `translate` 保留。不存在有效 `transform` 祖先时，固定节点处于视口隔离状态：视觉阶段在固定节点处重置祖先两轴滚动、相对偏移、粘性位移、继承 `translate` 与继承裁剪基准，祖先任何 `overflow_x`/`overflow_y` 裁剪均不裁剪该固定节点及其固定子树。嵌套固定按各自最近有效 `transform` 祖先重新判定，不继承外层模式。
- 固定后代裁剪：固定节点自身的非 `Visible` 轴以最终 `border_box` 裁剪对应轴上的正常流后代和绝对定位后代，但不裁剪后续固定定位后代；固定节点有效 `transform` 祖先决定其自身是否跳过祖先裁剪，后续固定后代按其自身条件判定。`clip_rect`、`visible`、`display_list` 与 `hit_test` 继续统一由最终几何派生，`LayoutTree::is_fixed_viewport_isolated(id)` 精确暴露“固定节点且无有效 `transform` 祖先”的视口隔离状态。
- 最终视觉几何：固定节点求解后的正常流 `border_box` 在视觉阶段生成最终 `border_box` 与按 padding 内缩的最终 `content_box`；`clip_rect` 与 `visible` 在最终几何上重算，节点移出/移回视口时保持同一棵树与源身份，越界部分不可绘制且不可命中。
- 层叠独立：`position: fixed` 自身不自动创建层叠上下文，不改变 `z_index`；显式整数 `z-index` 或有效 `transform` 建立非根上下文。负整数、正常流、正整数分组与同值源先序规则不变；有效 `transform` 且 `ZIndex::Auto` 的固定节点保留正常流组身份并作为原子成员参与父级排序。
- 数值安全：非有限 `Inset::Px`/`Inset::Percent` 归一化为数值零但保留“已指定”语义；固定定位百分比换算、拉伸、margin、坐标、padding 内缩、裁剪交集与视觉累计使用 `f64` 中间值并钳制到 `MAX_LAYOUT_EXTENT`。零视口、单轴零视口、极端 inset、极大祖先偏移、嵌套固定与连续两次布局均确定有限且不 panic；最终宽高非负，`content_box` 不越出 `border_box`。
- 边界：当前固定定位只实现有效 `transform` 祖先与目标视口回退的条件包含块基础，不实现 `filter`/`contain`/完整滚动容器等其余完整 CSS 固定包含块条件、完整 CSS 滚动包含块与滚动条、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（1.21 已覆盖受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数，其余见 4.22）、grid、逻辑属性/RTL、文本/图片固有尺寸、增量布局或稳定跨修订节点身份；静态 `translate`/`scale`/`rotate`/`skew` 单函数、`transform-origin`、有效 `transform` 包含块/层叠上下文与通用仿射/精确凸裁剪基础见 4.17、4.18，受限列表见 4.19，四轴函数见 4.22，粘性定位基础见 4.15，逐轴滚动容器与固定隔离见 4.16。

### 4.15 粘性定位与最终视觉累计

- 生效范围与正常流身份：归一化 `Position::Sticky` 节点完整参与父级正常流与 flex 行分组、`gap`、`flex-grow`/`flex-shrink`、对齐、`order`、固有尺寸及父级尺寸贡献，结果与 `Static` 等价；其 `relative_offset` 恒为 `Point::new(0.0, 0.0)`，节点 ID、父子关系、`children` 顺序、`source_path`、`source_children` 与源先序保持不变。粘性位移只进入最终视觉阶段，不回写正常流几何。
- 活动 inset 与百分比参照：每个物理轴仅取一个活动 inset，起始侧 `top`/`left` 优先于终点侧 `bottom`/`right`；`Auto` 或缺省视为未指定并回退同轴另一侧，两侧均未指定时位移为零。百分比 inset 始终参照目标视口同物理轴尺寸，`f64` 中间换算后按既有有符号 inset 安全规则钳制；显式非有限 inset 归一化为数值零但保留“已指定”身份。
- 父内容盒与视口约束：非根粘性节点同时受直接父节点**正常流** `content_box` 与对应轴视口约束；每轴独立寻找最近同轴可滚动祖先并取其滚动后的基础几何，无同轴滚动祖先时该轴回退固定目标视口，横纵轴允许命中不同祖先。根或无父节点时将父约束视为该轴视口。正常流排布、百分比基数与绝对包含块均使用未移位内容盒，不受祖先滚动、相对偏移或自身粘性位移影响。
- 逐轴区间求解：对轴视口起点 `vs`、视口尺寸 `vp`、父内容盒起点 `ps`、父尺寸 `pp`、节点未移位正常流起点 `ns`、节点尺寸 `nsize` 与活动 inset `i`，定义 `viewport_end = vs + vp`、`parent_end = ps + pp`、`contained_end = parent_end - nsize`。起始侧下界为 `max(ps, vs + i)`，上界为 `contained_end`；终点侧下界为 `ps`，上界为 `min(contained_end, viewport_end - i - nsize)`。区间非空时将 `ns` 夹紧到 `[lower, upper]` 并取与 `ns` 的差为本地位移；区间为空时位移为零。
- 滚动后基础快照与确定性顺序：最终视觉阶段修改任何矩形之前，先基于未滚动正常流基础 `border_box` 逐轴叠加祖先滚动平移得到滚动后基础几何，再以滚动后节点基础几何、父正常流 `content_box` 与逐轴最近同轴可滚动祖先的滚动后视口（无同轴滚动祖先时回退目标视口）为所有粘性节点预计算本地二维位移；计算顺序不依赖视觉阶段写回值，嵌套粘性节点阈值、后代与祖先的位移累计均不会产生重复或顺序漂移。
- 祖先传播与条件固定隔离：视觉阶段自根向下依次累计本地相对偏移与本地粘性位移；粘性节点位移随后代子节点累计传播到正常流、相对定位与绝对定位后代。仅当 `Fixed` 节点无有效 `transform` 祖先时，清零祖先相对偏移与粘性位移累计，使其自身及固定子树不受外部粘性/相对祖先移动影响；存在有效 `transform` 祖先时按 4.14 参与祖先视觉累计。固定子树内部新的粘性节点按所在子树几何与对应滚动/视口参照求解。
- 绝对包含块与最终几何：粘性节点被纳入最近定位祖先集合，后代绝对节点以该粘性节点**未移位**正常流 `content_box` 为包含块求解；随后视觉阶段将粘性位移随祖先累计施加到最终 `border_box`。最终 `content_box` 始终由最终 `border_box` 按 padding 内缩得到，最终坐标允许为负但保持有限，宽高非负且 `content_box` 不越出 `border_box`。
- 裁剪、可见性、层叠与查询：粘性节点不重置祖先两轴有效裁剪，其自身 `clip_rect` 继续由逐轴继承裁剪与目标视口路径合成；粘性节点自身的非 `Visible` 轴以**最终** `border_box` 裁剪该轴普通后代与绝对后代，固定后代按 4.14 的条件规则决定是否逃逸祖先裁剪及是否以视口为基准。`visible`、`display_list` 与 `hit_test` 全部消费最终粘性几何；`position: sticky` 自身不自动创建层叠上下文，`z-index` 与有效 `transform` 独立决定非根上下文。
- 数值安全与确定性：非有限/极端 inset、零视口、单轴为零视口、超大正常流坐标或位移累计均使用 `f64` 中间值并钳制到 `MAX_LAYOUT_EXTENT`；任一轴区间无有效解时该轴位移归零，不产生 `NaN`/无穷或 panic。所有矩形保持有限、宽高非负；相同输入重复 `compute_layout` 产生逐项一致的几何、裁剪、可见性、层叠与命中结果。
- 边界：当前粘性定位是静态整树重算中的上述滚动感知视觉位移基础，不含滚动条、惯性/吸附、滚动事件消息或完整 CSS sticky 滚动包含块规则；也不包含 `filter`/`contain` 等其余包含块条件对粘性参照的影响、自动对齐/自动外边距、完整 shrink-to-fit、BFC、grid、增量布局或稳定跨修订节点身份。

### 4.16 逐轴溢出策略与确定性逐轴滚动偏移

- 逐轴溢出模式：`Style.overflow` 一次性设定两轴，`Style.overflow_x`/`overflow_y` 分别覆盖横纵轴，解析优先级为轴字段 → 简写 → `Visible`；`style!` 对三种属性均在编译期接受精确小写的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`。每轴独立解析，其中仅 `Scroll`/`Auto` 是可滚动轴，`Clip` 是仅裁剪、不滚动的静态模式；`Visible`/`Clip`/`Hidden` 忽略该轴偏移输入且滚动范围恒为零。`Style.overflow_clip_margin` 独立级联，`overflow`/`overflow-x`/`overflow-y` 均不得重置该字段，布局归一化后写入 `LayoutNode.overflow_clip_margin`。`LayoutNode.overflow_x`/`overflow_y` 是布局、裁剪、滚动与粘性的权威值，`LayoutNode.overflow` 仅按 `Visible < Clip < Hidden < Auto < Scroll` 取保守聚合投影。
- 逐轴滚动范围：每个 `Scroll`/`Auto` 轴从**未滚动正常流**基础 `border_box` 独立计算内容范围，得到该轴 `[0, max_scroll]`；`Visible`/`Clip`/`Hidden` 或另一轴不可滚动时该轴范围为零。脱离正常流的 `Absolute`/`Fixed` 子树不贡献滚动范围，相对与粘性视觉偏移也不扩大范围。零视口、无溢出内容、空范围与未知路径都保持确定零偏移。
- 逐轴偏移归一化与钳制：`compute_layout_with_scroll_offsets` 通过有序 `BTreeMap<Vec<usize>, ScrollOffset>` 按稳定 `source_path` 接收候选偏移。每轴非有限值归零、负值归零，再经 `f64` 中间精度钳制到 `MAX_LAYOUT_EXTENT` 与该轴 `[0, max_scroll]`；仅 `Scroll`/`Auto` 轴可保留实际生效偏移，`Visible`/`Clip`/`Hidden` 轴归零，两轴均不可滚动或未知路径返回 `None`。
- 兼容与结构不变量：`compute_layout` 等价于空映射零偏移，空偏移的显式入口与 `compute_layout` 逐项一致。滚动不修改正常流布局、父子关系、`children` 顺序、节点 ID、`source_path`、`source_children`、`stacking_order` 或绘制属性；重复计算逐项确定一致。
- 逐轴嵌套累计与条件固定隔离：祖先滚动平移沿后代逐轴累计，容器自身不因自身偏移移动；相对、绝对与粘性后代继承祖先对应轴的有效滚动。仅无有效 `transform` 祖先的 `Fixed` 节点及其固定子树清空外层两轴滚动累计并重置两轴裁剪基准（含祖先 `Clip` 与裁剪边距隔离）；存在有效 `transform` 祖先时固定节点按 4.14 参与祖先累计与裁剪。固定子树内部自己的 `Clip`/`Scroll`/`Auto` 容器独立生效。
- 逐轴滚动感知粘性：`Sticky` 节点逐轴独立寻找最近同轴可滚动祖先（仅 `Scroll`/`Auto` 可滚动，`Clip` 不建立滚动参考），并以该轴滚动后节点基础几何、父正常流 `content_box` 与该轴滚动后视口求解位移，两轴允许参照不同容器；滚动祖先搜索仅在无有效 `transform` 祖先的固定边界停止，因此存在有效 `transform` 祖先的固定子树可跨越该固定节点继续搜索外层同轴滚动容器，否则回退目标视口或内部同轴滚动容器。
- 逐轴裁剪与可见性：`Clip`/`Hidden`/`Scroll`/`Auto` 仅在对应非 `Visible` 轴影响普通后代；`Clip` 轴先以归一化 `overflow_clip_margin` 向两端安全扩展当前节点最终 `border_box` 同轴区间，再与继承区间求交，其他模式不因裁剪边距扩展。容器自身不因自身溢出被裁剪；嵌套容器逐轴逐层求交并合成单一 `clip_rect`，仅视口隔离的固定后代跳过两轴祖先裁剪（包括 `Clip` 与边距扩展），结果随最终几何派生。任一轴交集为空会归一化整体裁剪区，完全越界后代保留树结构但 `visible = false`。
- 显示与命中：`display_list` 与 `hit_test` 不重新推算滚动，只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`；绘制命令裁剪区与命中裁剪边界一致，越界区域既不可见也不可命中。
- 数值安全与边界：逐轴滚动范围扫描、偏移归纳、嵌套累计与精确凸裁剪交集均使用 `f64` 中间值并钳制到安全范围；非有限或负裁剪边距归为 `0.0`，正有限值钳制到 `MAX_LAYOUT_EXTENT`；`clip_polygon` 以精确半平面求交，空交集或无正面积统一收敛为空多边形且 `clip_rect` 归一化为 `(0.0, 0.0, 0.0, 0.0)`，最终矩形有限、宽高非负且 `content_box` 不越出 `border_box`。当前不包含滚动条、惯性/吸附、滚动事件协议、`clip-path`、圆角裁剪、完整 CSS `overflow-clip-margin` 语法、完整 CSS 滚动包含块或增量滚动优化。

### 4.17 受限静态 rotate、通用二维仿射与精确凸裁剪基础

- 公开模型与有效身份：`rgui_graphics_core` 公开 `Affine2D`（2×3 矩阵 `a/b/c/d/tx/ty`、`IDENTITY`、平移/缩放/旋转/`skew_degrees` 构造、`map_point`、`outer.after(inner)` 组合与 `inverse`）、`ConvexPolygon`（规范化顶点、`bounds`、`contains`、`area`、`transformed`、半平面精确 `intersection`）与 `Clip { rect, polygon }`（保守 `rect` 加精确凸 `polygon`，仅派生 `Debug + Clone + PartialEq`，不再 `Copy`）；`rgui_lang::Point` 继续从 crate 根重导出，同时重导出 `Affine2D`。`Transform` 扩展为 `Translate { x: f32, y: f32 }`、`Scale { x: f32, y: f32 }`、`Rotate { degrees: f32 }` 与 `Skew { x_degrees: f32, y_degrees: f32 }`，派生 `Debug + Clone + Copy + PartialEq`；`Style.transform: Option<Transform>` 与 `Style.transform_origin: Option<Point>` 均缺省为 `None` 并保持独立级联。有效 `transform` 始终按原始 `Style.transform.is_some()` 判定：显式 `translate(0, 0)`、`rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`scale(0)`、负缩放、单位缩放及非有限分量归一化后仍保留有效身份；仅设置 `transform_origin` 不构成有效 `transform`。`LayoutNode` 公开 `rotate`、`skew_x_degrees`、`skew_y_degrees`、`local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon` 与 `clip_polygon`，各变换字段只记录节点自身归一化视觉贡献（不含祖先累计），`transform_origin` 使用未缩放本地边框盒坐标且缺省解析为 `(width / 2.0, height / 2.0)`；既有布局入口签名保持不变。
- 编译期受限语法：1.17 时点，`style!` 在编译期解析精确小写的单函数 `rotate(<angle>deg)`、`skew(<angle>deg)` 与 `skew(<angle>deg, <angle>deg)` 静态语法；角度支持可选正负号、ASCII 数字、至多一个小数点且必须紧跟小写 `deg`，skew 双参数以一个逗号分隔并依次对应 X/Y 角，单参数将 Y 角设为 `0.0`。1.17 时点大写 `DEG`/`Rotate`/`Skew`、当时尚未覆盖的 `skewX`/`skewY` 与四轴函数、其他角度单位（`rad`/`turn`/`grad`）、裸数字、缺失或重复单位、数值与单位不邻接、科学计数法、百分比、`calc()`、表达式、`NaN`/`infinite`、空参数、尾随或重复逗号、过多参数、额外 token 与畸形括号均在编译期拒绝，诊断包含属性语境；无运行期 CSS 解析路径。`translate`/`scale`/`transform-origin` 既有受限语法与拒绝矩阵保持，`rotate` 解析后在编译期归一化到 `(-180, 180]` 并映射到精确 `Affine2D::rotation_degrees`，`skew` 保留原始角度语义并映射到 `Transform::Skew`；1.18 起 `translate`/`scale`/`rotate`/`skew` 的 1–8 项空白分隔列表语法见 4.19，1.20 起 `skewX`/`skewY` 单轴切变见 4.21，1.21 起 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数见 4.22。当前剩余非目标包括错误大小写、其他单位、百分比、`calc()`、`matrix3d`、三维变换、perspective、`clip-path`、动画与完整 CSS transform；无运行期 CSS 解析路径。
- 布局不变量与 `parent ∘ own`：平移、缩放、旋转与 skew 仍只进入唯一最终视觉阶段，不回写正常流、尺寸、兄弟位置、父尺寸、flex 换行/分配/对齐、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块或布局树关系；包含块候选、层叠上下文资格、`Auto` 原子层叠与固定隔离判定继续使用未缩放数据。最终视觉以未缩放基准开始（含正常流、祖先滚动、相对偏移与粘性位移），先由 `own_visual_affine` 生成自身单函数仿射，最终 `local_to_final = parent_affine.after(translation(baseline.top_left)).after(own_affine)`，即父级已累计仿射与节点自身贡献按 `parent ∘ own` 组合；同步生成 `border_polygon` 与 `content_polygon`，`border_box`/`content_box` 为对应多边形的保守 AABB，`clip_rect` 为 `clip_polygon.bounds()` 的保守 scissor。
- 原点、单函数与奇异：`Translate` 不读取 `transform_origin`，`Scale`、`Rotate` 与 `Skew` 围绕解析后的未缩放本地原点 `baseline.top_left + transform_origin` 变换，因此缺省围绕边框盒中心；单函数仍按本段规则围绕原点变换（1.18 起单节点也可声明 1–8 项列表，整表只应用一次原点，见 4.19），祖先链继续复合平移、缩放、旋转与 skew。`rotate(0deg)`、`skew(0deg)` 与 `skew(0deg, 0deg)` 是有效身份且其仿射为单位矩阵；负缩放、任意角度旋转与双轴 skew 由精确多边形与逆仿射统一处理，不再做轴对齐端点归一化近似。零缩放轴、不可逆仿射、双轴 skew 组合产生退化矩阵或行列式低于相对阈值时 `Affine2D::inverse` 返回 `None`，该节点及其沿退化轴的后代最终不可见、显示列表跳过且不可命中，但保留结构与未缩放布局关系。
- 精确裁剪、边距与可见性：继承裁剪改为精确凸多边形 `clip_polygon`，每个非 `Visible` 轴以本地轴带与逆仿射映射后的继承多边形做精确半平面求交，再映射回最终空间；`Overflow::Clip` 的 `overflow-clip-margin` 先在未缩放本地轴上向两端安全扩展，再随 `local_to_final` 变换参与交集，`Hidden`/`Scroll`/`Auto` 不扩展。`clip_rect` 仅是精确多边形的保守 AABB；节点仅在本地边框盒宽高正有限、`local_to_final.inverse()` 存在、本地内容盒有限非负且 `border_polygon.intersection(&clip_polygon).area() > 0.0` 时 `visible = true`。无有效 `transform` 祖先的固定节点及其固定子树保持视口隔离与祖先裁剪/仿射重置，存在有效 `transform` 祖先时继续参与祖先仿射与精确裁剪。
- 显示、命中与双后端统一：`display_list` 跳过 `!visible` 或奇异节点，`FillRect`/`StrokeRect` 携带未缩放局部 `rect`、`affine = local_to_final` 与精确 `Clip { rect, polygon }`，局部圆角半径与描边宽度随仿射自然变形；CPU 以保守 AABB 扫描、半平面精确裁剪与共享逆仿射到局部空间计算圆角/描边 SDF，GPU 以 7 个 `vec4`（`UNIFORM_SIZE = 112`）uniform、只读 storage buffer 半平面与同一逆仿射/局部 SDF 渲染，scissor 仅作保守优化。`hit_test` 按最终 `stacking_order` 降序，先判定 `clip_polygon.contains(point)`，再以 `local_to_final.inverse()` 映射到局部并检查半开的 `local_border_box.contains(local)`；奇异节点不可命中。`display_list`、`hit_test` 与无窗口运行时只消费最终字段，不重新读取样式、变换链或重算层叠。
- 数值归一化与确定性：旋转角度非有限值归 `0.0`，有限值经 `rem_euclid(360.0)` 后在 `> 180.0` 时减 `360.0`，统一归一到 `(-180, 180]` 并将 `-0.0` 归零；`0`/`90`/`-90`/`180`/`-180` 使用精确 `(sin, cos)` 矩阵值，其余角度使用 `to_radians().sin_cos()`。skew 存储角同样将非有限值归 `0.0`、有限值钳制到 `±MAX_LAYOUT_EXTENT` 且 `-0.0` 归零，但不按 `180°` 改写存储值、不累计祖先；`Affine2D::skew_degrees` 以 `180°` 周期求值并使用精确 `0`/`45`/`90`/`135` 系数。`Affine2D` 构造与组合以 `f64` 中间精度计算并限制到 `MAX_AFFINE_COMPONENT = (f32::MAX / 4.0) as f64`，不可表示结果使逆变换返回 `None`；奇异性使用相对行列式阈值 `SINGULAR_REL_EPSILON = f32::EPSILON as f64`，`ConvexPolygon` 以 `POLYGON_REL_EPSILON = 1e-7` 处理面积阈值、去重/闭合点、逆时针绕序、凸性与半平面求交，非有限输入归为空多边形。零视口、极端角度、非有限分量、奇异矩阵、十六层嵌套与重复布局均保持有限、确定、无 panic。
- 非目标边界：本轮实现受限静态 2D `rotate(<angle>deg)` 与 `skew(<angle>deg[, <angle>deg])`、通用二维仿射传播、精确凸裁剪与局部空间渲染基础，不实现完整 CSS transform 模型（1.17 时点 `skewX`/`skewY` 尚未覆盖，1.18 列表、1.19 矩阵与 1.20 单轴切变分别见 4.19、4.20、4.21；百分比/`calc()`/三维变换/动画仍属后续）、运行期 CSS 解析器、路径/变换栈/嵌套裁剪栈、圆角或 `clip-path` 精确裁剪；`transform` 不建立滚动容器也不触发布局重排；`filter`/`contain`/完整滚动容器等其余完整 CSS 固定包含块条件仍属后续迭代。

### 4.18 受限静态 2D skew 变换基础

- 公开模型与编译语法：`Affine2D::skew_degrees(x_degrees, y_degrees)` 构造 `a = 1`、`b = skew_component(y_degrees)`、`c = skew_component(x_degrees)`、`d = 1` 的 2×3 矩阵；`Transform::Skew { x_degrees, y_degrees }` 与 `Style.transform` 一一对应；`LayoutNode.skew_x_degrees`/`skew_y_degrees` 只记录节点自身规范化角度，缺省为 `0.0`。`style!` 仅接受严格小写 `skew(<angle>deg)` 与 `skew(<angle>deg, <angle>deg)`，单参数 Y 角为 `0.0`，双参数依次为 X/Y 角；不接受 `skewX`/`skewY`、百分比、`calc()`、科学计数法或错误大小写；作为列表项时由 4.19 的顶层列表规则统一解析。
- 原点与组合：自身变换围绕解析后的未缩放本地 `transform_origin` 构造为 `T(origin) ∘ Skew(x, y) ∘ T(-origin)`，随后沿祖先链严格按 `parent ∘ own` 与未缩放基准复合为 `local_to_final`，并同步驱动精确 `border_polygon`、`content_polygon` 与 `clip_polygon`；正常流、尺寸、滚动、粘性与未缩放包含块不读取 skew 仿射。
- 角度归一化与数值：`LayoutNode.skew_x_degrees`/`skew_y_degrees` 将非有限值归 `0.0`、有限值钳制到 `±MAX_LAYOUT_EXTENT`、`-0.0` 归零，不做 `180°` 取模且不累计祖先。`Affine2D::skew_degrees` 对非有限角归零、按 `180°` 取模，`0`/`45`/`90`/`135` 使用精确系数，`90` 正向钳制到 `MAX_AFFINE_COMPONENT`，其余使用 `f64` 的 `tan` 并在写出前做有限性与 `-0.0` 归一；奇异阈值统一为 `SINGULAR_REL_EPSILON = f32::EPSILON as f64`。
- 奇异与交互：双轴 skew 及其与祖先仿射组合后若矩阵奇异或相对行列式不超过阈值，`Affine2D::inverse()` 返回 `None`；该节点 `visible = false`、`display_list` 跳过且 `hit_test` 不可命中，但树结构与未缩放布局关系保留。`skew(0deg)`/`skew(0deg, 0deg)` 仍建立有效 `transform` 身份、原子层叠上下文与包含块候选，自身仿射为单位矩阵。
- 边界与非目标：1.17 时点 `skewX`/`skewY` 尚未覆盖（1.20 已覆盖，见 4.21），1.21 已覆盖受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数（见 4.22）；百分比、`calc()`、三维变换（1.18 受限列表见 4.19）、`matrix3d`、perspective、变换栈、动画、`clip-path`、遮罩与圆角裁剪均不在本子集内；无新增依赖、`unsafe`、运行期 CSS 解析器或 GPU 专用 skew 分支。

### 4.19 受限静态二维 transform 列表基础

- 公开模型与兼容性：`rgui-lang` 公开 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction::{Translate, Scale, Rotate, Skew}`、固定内联 `TransformList`（`new`/`len`/`is_empty`/`as_slice`）与 `TransformListError::{Empty, TooMany}`，`Transform` 扩展 `List(TransformList)` 并保持 `Debug + Clone + Copy + PartialEq`。`TransformList::new` 拒绝空切片与超过 8 项，合法项保序且不折叠、不去重、不删除显式零或单位项，复用 1.17 单函数归一化规则；`style!` 在编译期接受 1 至 8 个精确小写 `translate(...)`/`scale(...)`/`rotate(...)`/`skew(...)`，顶层函数之间必须由至少一个 ASCII 空白分隔，函数名与 `(` 间不得有空白，且不提供运行期 CSS 解析路径。1.18 时点空列表、逗号或相邻括号分隔、第 9 项、嵌套/畸形括号、额外 token、`none`、`calc()`、百分比、科学计数法、非有限值、错误大小写与 `skewX`/`skewY`（1.20 已接受后者）均在编译期拒绝，诊断包含 `transform` 与对应函数或列表语境；1.20 保留全部其他拒绝边界。单函数仍展开旧 `Transform` 变体并保持 1.17 的所有行为；2 至 8 项展开 `Transform::List`。
- 顺序与单次原点：列表自身矩阵固定为 `M_list = F1 ∘ F2 ∘ ... ∘ Fn`，从 `Affine2D::IDENTITY` 开始按顺序执行 `acc = acc.after(Fi)`（等价 `F1 ∘ ... ∘ Fn`），最右侧函数先作用于点；因此 `translate(...) rotate(...)` 与 `rotate(...) translate(...)` 改变应用顺序与结果。整个列表只应用一次原点：`M_own = T(origin) ∘ M_list ∘ T(-origin)`，缺省 `origin` 仍为解析后的未缩放本地边框盒中心；单函数 `Translate` 不读取原点，但其结果与只含 `Translate` 的列表 `T(origin) ∘ Translate ∘ T(-origin)` 等价。`M_own` 继续以 `local_to_final = parent ∘ own` 沿祖先链复合，并驱动 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB；`transform_list` 只记录节点自身规范化列表，不累计祖先。
- 元数据投影与有效身份：`LayoutNode` 新增 `transform_list: Option<TransformList>`：无 `transform` 时为 `None`，单函数为单元素 `Some`；恰有一项时旧标量字段 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 沿用 1.17 规则，2 至 8 项时回退默认投影 `(0.0, 0.0)`、`(1.0, 1.0)`、`0.0`、`0.0`、`0.0`，不把首项或合成结果写入旧字段。有效 `transform`、非根原子层叠上下文、绝对/固定包含块候选与条件固定隔离判定仍严格由原始 `Style.transform.is_some()` 决定，覆盖 `Transform::List` 及显式零值（如 `translate(0, 0)`、`scale(0)`、`rotate(0deg)`、`skew(0deg)`）或单位值列表；列表不写回正常流、尺寸、flex、滚动范围/偏移、粘性求解、相对偏移或未缩放包含块。
- 精确几何、奇异与交互：非奇异列表与 1.17 一致输出有限、确定的精确多边形与保守 AABB，`overflow-clip-margin` 先在本地空间扩展再随完整列表变换，`visible` 只接受正本地尺寸、可逆最终仿射与精确正面积交集。列表任一项奇异、组合后奇异或近奇异（`inverse() == None`）、零缩放轴、非有限映射或退化多边形时，节点 `visible = false`、`display_list` 跳过且 `hit_test` 不可命中，公开几何有限且无 panic；不存在 AABB 回退。正常列表命中仍按 `stacking_order` 降序执行“精确 `clip_polygon` → 逆仿射 → 本地 `local_border_box`”，显示命令继续携带局部矩形与单一 `local_to_final`，局部圆角/描边 SDF 随完整列表变形。
- 双后端、成熟库评估与自研边界：CPU、GPU 与无窗口运行时继续消费同一显示列表、逆仿射与精确凸半平面，无 GPU 专用列表分支，GPU 仍为 `UNIFORM_SIZE = 112` 的 7 个 `vec4` uniform 与只读 storage buffer 半平面，shader 布局与 scissor 仅作保守优化不变。实现前评估了 `euclid`（MPL-2.0）、`kurbo`（Apache-2.0 OR MIT）、`glam`（MIT OR Apache-2.0 OR Zlib）、`nalgebra`（Apache-2.0）与 `cssparser`（MPL-2.0）：前四者虽活跃且成熟，但通用矩阵/曲线 API 与现有 `Affine2D` 的 `f64` 中间精度、有限钳制、相对奇异阈值、精确凸裁剪及 `LayoutNode` 契约不匹配，引入会扩大 API 与依赖面；`cssparser` 是运行期 CSS token 解析器，违反编译期展开红线。因此仅自研固定内联列表模型与顶层组合层，复用现有 `Affine2D`、精确凸裁剪与过程宏参数解析器；无新增依赖、`unsafe`、运行期 CSS 解析器、JIT/VM/GC 或反向 DAG 边。
- 夹具迁移与剩余非目标：原 fail 夹具 `style_transform_list`、`style_transform_rotate_multi_function`、`style_transform_skew_multi_function` 拆分为合法 pass 样例（`style_transform_list_two`、`style_transform_list_eight`、`style_transform_list_units`）与具体非法 fail 矩阵，三个旧夹具分别迁移为缺少右括号、列表第二项使用非法 `rad` 单位、列表末尾函数参数过多，未直接删除。1.19 保留全部既有 1.18 pass/fail 基线并新增 `style_transform_matrix_single`、`style_transform_matrix_list`、`style_transform_matrix_eight` 三个 pass 样例与 `style_transform_matrix_*`、`style_transform_list_matrix_{comma,ninth,no_whitespace}` 共 22 个 fail 夹具。1.18 时点尚未包含 `skewX`/`skewY`（1.20 已覆盖，见 4.21），也尚未包含百分比参数、`calc()`、三维变换、独立 perspective、`matrix3d`、`clip-path`、变换栈、动画与过渡及完整 CSS transform 语义；1.21 已覆盖受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数，当前剩余边界见 4.22。

### 4.20 受限静态二维矩阵基础

- 公开模型与编译期语法：`rgui-lang` 为 `Transform` 与 `TransformFunction` 新增 `Matrix { a, b, c, d, tx, ty }`，保持既有变体、字段与 `Debug + Clone + Copy + PartialEq`；`style!` 在编译期严格解析小写 `matrix(a, b, c, d, tx, ty)`，恰好六个有限十进制参数，允许可选符号/小数与参数外围 ASCII 空白，拒绝单位、百分比、`calc()`、指数、非有限值、错误逗号/括号、额外 token、大写、`matrix3d` 及列表第 9 项；单矩阵展开 `Transform::Matrix`，列表中矩阵项展开 `TransformFunction::Matrix`，与旧四函数规则一致以至少一个 ASCII 空白分隔且不折叠、不去重、不删除显式单位或零矩阵，无运行期 CSS 解析器。
- 分量归一与映射公式：有限分量钳制到 `±(f32::MAX / 4.0)`，非有限时 `a`/`d` 回退 `1.0`、`b`/`c`/`tx`/`ty` 回退 `0.0`，所有负零归正零；`TransformList::new` 与布局层直接构造的 `Transform::Matrix` 共享同一归一。矩阵映射为 `Affine2D { a, b, c, d, tx, ty }` 并按 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty` 作用于点，内部 `f64` 中间精度，不转置、不改写列主序。
- 顺序、单次原点与祖先传播：列表继续按 `acc.after(function)` 从恒等矩阵折叠为 `F1 ∘ ... ∘ Fn`（最右函数先作用于点），矩阵是普通仿射项，位于列表首、中、尾均无特殊重排；单个 `Transform::Matrix` 与全部 `Transform::List`（含程序化单项列表与含矩阵列表）只应用一次 `T(origin) ∘ M ∘ T(-origin)`，仅单 `Translate` 保留直接平移等价路径；最终沿祖先链严格按 `parent ∘ own` 复合为 `local_to_final`，祖先矩阵、旋转、缩放、skew 与反射以通用二维仿射作用于后代。
- 元数据投影与有效身份：`LayoutNode.transform_list` 保留单矩阵（单元素 `Some`）与列表中矩阵项的原顺序，不累计祖先；单个 `Transform::Matrix` 及所有 `Transform::List` 的旧标量字段 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 全部回退默认投影 `(0,0)`/`(1,1)`/`0`/`0`/`0` 且不从矩阵分量反推，仅单旧函数时沿用 1.17 投影。有效 `transform`、非根原子层叠上下文、绝对/固定包含块候选与条件固定隔离判定严格由原始 `Style.transform.is_some()` 决定，覆盖 `Transform::Matrix`、含矩阵列表与显式单位/零矩阵；矩阵不写回正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块。
- 精确几何、奇异与交互：非奇异矩阵输出有限确定的精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，`overflow-clip-margin` 先在本地空间扩展再随矩阵变换，`visible` 只接受正本地尺寸、可逆最终仿射与精确凸正面积交集。零行列式、近奇异阈值、极端映射溢出、列表组合奇异或与祖先组合后不可逆时，公开几何有限、宽高非负、`inverse()` 为 `None`、`visible = false`、无 panic，显示列表跳过命令且 `hit_test` 不命中；正常命中按 `stacking_order` 降序执行“精确 `clip_polygon` → 逆仿射 → 本地半开边框盒”，显示命令继续携带局部矩形与单一 `local_to_final`，局部圆角/描边 SDF 随矩阵变形。
- 双后端、成熟库评估与自研边界：CPU、GPU 与无窗口运行时继续消费同一显示列表、逆仿射与精确凸半平面，无 GPU 专用矩阵分支，GPU 仍为 `UNIFORM_SIZE = 112` 的 7 个 `vec4` uniform 与只读 storage buffer 半平面，shader 布局与 scissor 仅作保守优化不变。实现前评估了 `euclid`（MPL-2.0）、`kurbo`（Apache-2.0 OR MIT）、`glam`（MIT OR Apache-2.0 OR Zlib）、`nalgebra`（Apache-2.0）与 `cssparser`（MPL-2.0）：前四者虽活跃且成熟，但通用矩阵/曲线 API 与现有 `Affine2D` 的 `f64` 中间精度、有限钳制、相对奇异阈值、精确凸裁剪及 `LayoutNode` 契约不匹配，引入会扩大 API 与依赖；`cssparser` 仅解决字符串解析且需要运行期解析器与令牌化，违背编译期展开红线。结论是复用现有 `Affine2D`、精确凸裁剪与 `rgui-macros` 过程宏，在现有组合层自研，不新增依赖、`unsafe`、JIT/GC 或运行期 CSS 解析器。
- 夹具迁移与剩余非目标：保留 1.18 旧四函数与列表 pass/fail 夹具及其基线，新增 `style_transform_matrix_single`、`style_transform_matrix_list`、`style_transform_matrix_eight` 三个 pass 样例与 `style_transform_matrix_*`、`style_transform_list_matrix_{comma,ninth,no_whitespace}` 共 22 个 fail 夹具，1.19 时点不删除或放宽旧 `skewX`/`skewY`、大写函数与错误分隔拒绝用例；1.20 已将失效别名迁移为非法小写 `skewx`/`skewy` 与 `skewZ`（见 4.21），1.21 已覆盖受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数（见 4.22）。1.19 时点尚未包含 `skewX`/`skewY`（1.20 已覆盖，见 4.21），也尚未包含百分比参数、`calc()`、三维变换与 `matrix3d`、独立 perspective、`clip-path`、变换栈、动画与过渡及完整 CSS transform 语义。

### 4.21 受限静态二维 skewX/skewY 单轴切变基础

- 编译期语法与映射：`style!` 在 `rgui-macros/src/css.rs` 的编译期解析白名单加入精确大小写 `skewX`/`skewY`，只接受单参数 `skewX(<angle>deg)`/`skewY(<angle>deg)`，函数名紧邻 `(`、允许参数外围 ASCII 空白、只允许可选符号/小数和一个紧邻小写 `deg` 的有限十进制角度；`skewX(a)` 展开既有 `Transform::Skew { x_degrees: a, y_degrees: 0.0 }`，`skewY(b)` 展开既有 `Transform::Skew { x_degrees: 0.0, y_degrees: b }`，列表项分别生成既有 `TransformFunction::Skew`，保持 `skewX(a) == skew(a) == skew(a, 0)` 与 `skewY(b) == skew(0, b)`，不新增变体、字段或运行期 CSS 解析器。
- 仿射构造与组合顺序：单轴切变继续复用 `Affine2D::skew_degrees`（`a = 1`、`b = tan(y)`、`c = tan(x)`、`d = 1`，`f64` 中间精度、`180°` 周期、`0`/`45`/`90`/`135` 精确系数与 90° 正向钳制到 `MAX_AFFINE_COMPONENT`）。列表按 `acc.after(function)` 保序折叠为 `F1 ∘ ... ∘ Fn`（最右函数先作用于点）；单个 `Transform::Skew` 与全部 `Transform::List`（含程序化单项列表）只应用一次 `T(origin) ∘ M ∘ T(-origin)`，仅单 `Translate` 保留直接路径，最终视觉严格沿 `parent ∘ own` 生成 `local_to_final` 并同步更新精确多边形；单轴项可与 translate/scale/rotate/skew/matrix 混合且顺序影响结果。
- 元数据投影与有效身份：`LayoutNode.transform_list` 保留单轴切变在列表首/中/尾的原顺序且不累计祖先；单 `skewX`/`skewY` 的旧标量字段按规范化 `skew_x_degrees`/`skew_y_degrees` 投影，多函数列表及单矩阵/列表旧字段按既有默认投影回退；显式 skewX(0deg)/skewY(0deg) 仍保持 `Some` 与有效 transform 身份，建立非根原子层叠上下文与包含块候选，仅 `transform_origin` 不构成有效身份；单轴切变不写回正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块。
- 数值安全、奇异与交互边界：存储角对非有限归 `0.0`、有限角钳制到安全范围、`-0.0` 归 `+0.0`，不按 `180°` 改写存储角；仿射与矩阵分量按 `f32::MAX / 4.0` 有限钳制，非有限归零或回退并保持 `-0.0` 归正零。有限单轴切变保持非奇异；与双轴/缩放/矩阵/列表/祖先组合后零行列式、相对阈值 `SINGULAR_REL_EPSILON` 近奇异、映射溢出或几何退化时，`Affine2D::inverse()` 返回 `None`，节点 `visible = false`、显示列表跳过、不可命中且几何有限确定、无 panic。非奇异时精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB、逆仿射半开本地边框盒命中、局部圆角/描边 SDF 与裁剪一致。
- CPU/GPU、成熟库评估与自研边界：CPU、GPU 与无窗口运行时继续消费同一显示契约、最终仿射、逆仿射与精确凸半平面，无 GPU 专用 skewX/skewY 分支、无新增 uniform/storage 布局或 shader 字段，`UNIFORM_SIZE = 112` 不变。实现前成熟库评估了 `cssparser`（MPL-2.0）、`lightningcss`（MPL-2.0）、`euclid`（MPL-2.0）与 `kurbo`（Apache-2.0 OR MIT）：`cssparser` 偏运行期 token 解析、`lightningcss` 覆盖完整 CSS 工具链且超出编译期受限子集、`euclid`/`kurbo` 的通用几何/曲线 API 不能承载现有 `Affine2D` 有限钳制与奇异契约，四者均不引入。结论是复用现有 `Affine2D::skew_degrees`、精确凸裁剪与 `rgui-macros` 编译期解析器，自研范围仅是两个单参数语法分支，无 `unsafe`、无新依赖、无运行期解析器。
- 夹具迁移与剩余非目标：1.20 新增 `style_transform_skew_axis_valid` pass 样例与 `style_transform_skew_axis_{arguments,case,list,numeric,syntax,units}` fail 矩阵，并将 `style_transform_skew_x_alias`/`style_transform_skew_y_alias` 从旧非法 `skewX`/`skewY` 迁移为非法小写 `skewx`/`skewy`，将 `style_transform_list_invalid_function` 迁移为非法 `skewZ`，不删除或放宽 1.18/1.19 夹具边界。仍拒绝错误大小写（如 `skewx`/`skewy`）、非 `deg` 单位、百分比参数、`calc()`、rad/turn/grad/%、三维变换、独立 perspective、`matrix3d`、`clip-path`、变换栈、动画与过渡及完整 CSS transform 语义；1.21 新增单轴函数与当前剩余非目标见 4.22。

### 4.22 受限静态二维 translateX/translateY/scaleX/scaleY 单轴函数基础

- 编译期语法与映射：`style!` 在 `rgui-macros/src/css.rs` 的编译期白名单与分派中严格区分大小写接受 `translateX(<x>)`、`translateY(<y>)`、`scaleX(<s>)`、`scaleY(<s>)`，函数名紧邻 `(`、允许参数外围 ASCII 空白、恰好一个无逗号有限参数；`translateX`/`translateY` 复用 `parse_translate_coordinate` 的像素/裸数字规则，`scaleX`/`scaleY` 复用 `parse_plain_decimal` 的有限十进制规则。单函数分别展开既有 `Transform::Translate { x: a, y: 0.0 }`、`Transform::Translate { x: 0.0, y: b }`、`Transform::Scale { x: a, y: 1.0 }`、`Transform::Scale { x: 1.0, y: b }`，列表项分别展开既有 `TransformFunction::Translate`/`TransformFunction::Scale`，多函数生成 `Transform::List`，不新增公开变体、字段、依赖或运行期 CSS 解析器。等价关系精确保持 `translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`（不是 `translate(b)`）、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`（不是 `scale(0, b)`），单参数 `scale(a)` 仍为 `(a, a)`。
- 列表、原点与祖先传播：列表项在首/中/尾均按原顺序保留，沿 `acc.after(function)` 从恒等仿射折叠为 `F1 ∘ ... ∘ Fn`，最右函数先作用于点；单个 `Transform::Translate` 保留不读取原点的直接平移路径，单个 `Transform::Scale` 与所有 `Transform::List`（含程序化单项列表）只应用一次 `T(origin) ∘ M ∘ T(-origin)`，缺省原点为未缩放本地边框盒中心；最终沿祖先链严格按 `parent ∘ own` 生成 `local_to_final` 并同步更新精确多边形，单轴函数可与 translate/scale/rotate/skew/skewX/skewY/matrix 混合且顺序影响结果。
- 元数据投影与有效身份：`LayoutNode.transform_list` 保留四轴函数在首/中/尾的原顺序，不累计祖先；单函数 `translateX`/`translateY` 的旧标量字段投影到 `translate`，单函数 `scaleX`/`scaleY` 投影到 `scale`，多函数列表及其他单矩阵/列表按既有规则回退默认投影。显式 `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 保持有效 `transform` 身份与层叠上下文/包含块候选；仅设置 `transform_origin` 不构成有效身份；变换不写回正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块。
- 数值归一、奇异与交互：平移分量非有限归 `0.0`、有限钳制 `f32::MAX / 4.0`、负零归 `+0.0`；缩放分量非有限归 `1.0`、有限钳制 `±1_000_000.0`、负零归 `+0.0`。`scaleX(0)`/`scaleY(0)` 与任意项或祖先组合后零行列式、近奇异（相对阈值 `SINGULAR_REL_EPSILON`）、映射溢出或退化时，公开几何有限确定、`Affine2D::inverse()` 为 `None`、`visible = false`、无显示命令、不可命中且无 panic；非奇异时精确输出 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB、逆仿射命中及局部圆角/描边 SDF。
- 几何与后端：CPU、GPU 与无窗口运行时共用同一最终仿射、精确凸裁剪和显示契约，无 GPU 专用 `translateX`/`translateY`/`scaleX`/`scaleY` 分支，无新增 uniform/storage 字段或 shader 布局变化，`UNIFORM_SIZE = 112` 不变；无新增依赖、`unsafe`、运行期 CSS 解析器、JIT/VM/GC 或反向 DAG 边。
- 成熟库评估与自研边界：实现前评估了 `cssparser`（MPL-2.0，Servo 生态活跃、CSS token 解析使用广，但与编译期展开、无运行期 CSS 解析器红线冲突，不引入）、`lightningcss`（MPL-2.0，维护活跃、完整 CSS 解析/转换使用广，但范围与构建依赖过重，不引入）、`euclid`（MPL-2.0，Servo 生态活跃、二维几何使用广，但不是函数解析器，通用类型无法替代 `Affine2D` 的有限钳制、奇异阈值与精确凸几何契约，不引入）与 `kurbo`（Apache-2.0 OR MIT，Linebender 生态活跃、曲线/路径库使用广，但本轮完全复用既有仿射，引入只扩大依赖，不引入）。自研边界仅为复用过程宏、坐标/十进制解析、`Affine2D` 与凸裁剪并新增四个编译期单参数分派，无 `unsafe`、无新依赖、无运行期 CSS 解析器。
- 夹具复查与剩余非目标：新增 `style_transform_axis_functions_valid` pass 与六组 `style_transform_axis_functions_{arguments,case,list,numeric,syntax,units}` fail 矩阵，覆盖错误大小写、函数名与 `(` 间空白、参数数量/逗号、非 `px` 单位、百分比、`calc()`、表达式、指数、非有限值、括号与第 9 项；旧夹具 `style_transform_list_extra_token`、`style_transform_list_invalid_function`、`style_transform_skew_axis_syntax` 仅同步诊断合法白名单，未迁移、删除或放宽旧边界。剩余非目标包括错误大小写、其他单位、百分比、`calc()`、`matrix3d`、三维变换、perspective、`clip-path`、动画与过渡、完整 CSS transform 与运行期 CSS 解析器。

### 4.23 受限静态二维百分比平移基础

- 编译期语法与模型迁移：`style!` 严格区分大小写解析 `translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)`，坐标支持可选符号、至多一个小数点的有限十进制并接受无单位/紧邻小写 `px`/紧邻 `%`，`px` 或无单位生成 `Length::Px`、`%` 生成 `Length::Percent`，例如 `translate(10%, 20%)` 与 `translateX(-50%)`，允许按轴混合；未指定轴与 `translateX`/`translateY` 的缺省轴生成 `Length::Px(0.0)`，显式零保持有效 `transform` 身份；拒绝 `scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、`em`/`rem` 等其他单位、表达式、指数、非有限字面量、畸形括号、错误大小写与列表边界。公开 `Transform::Translate`/`TransformFunction::Translate` 的 `x`/`y` 迁移为 `Length`，signed 归一保留 `Px`/`Percent` 身份、非有限归 `0.0`、有限钳制 `±(f32::MAX / 4.0)`、负零归 `+0.0`，不在列表构造阶段解析百分比。
- 最终边框盒解析与列表顺序：布局视觉阶段在节点最终本地 `border_box` 与 `transform_origin` 已知后，以 `local_border_box` 的同轴宽/高为基准，用 `f64` 计算 `base * percent / 100.0` 并做同样有限钳制与非有限/负零归一；不读取 `content_box`、祖先、包含块或中间变换盒。单 `Translate` 继续走直接平移等价路径；完整列表每项在原始位置解析并按 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`）保序，整表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，后代沿 `parent ∘ own` 复合；`translateX`/`translateY` 等价关系与混合 px/% 列表保持。`LayoutNode.transform_list` 保序，单元素列表与单 `Translate` 的旧 `translate: Point` 投影为解析后的像素值，多函数与矩阵回退默认投影；显式 `translate(0%, 0%)`/`translateX(0%)` 等保持 `Some` 与有效身份。
- 数值、几何与交互：负百分比、零宽/零高、极端有限值、非有限程序化值、重复布局、混合 px/% 列表、祖先旋转/缩放均保持有限确定；精确凸 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、圆角/描边局部 SDF、无窗口运行时与 CPU/GPU 显示一致；奇异或溢出使节点不可见、无显示命令且不可命中，无新增后端字段、shader 布局、`unsafe` 或依赖；添加/移除/重排百分比平移不改变正常流、flex、滚动范围/偏移、粘性输入、包含块尺寸或 `source_path`。
- 成熟库评估与自研边界：评估 `cssparser`（MPL-2.0）、`lightningcss`（MPL-2.0）、`euclid`（MPL-2.0）与 `kurbo`（Apache-2.0 OR MIT）：前两者违反无运行期 CSS 解析器红线，后两者的通用几何/曲线 API 不能替代既有 `Affine2D` 的 `f64` 中间精度、有限钳制、相对奇异阈值与精确凸几何契约，四者均不引入；自研仅限既有过程宏坐标后缀解析、`Length` 字段复用与最终本地 `border_box` 上的 `f64` 解析，无运行期 CSS/几何解析器、无新依赖、无 `unsafe`、无 GPU 专用百分比平移分支。
- 夹具迁移与剩余非目标：新增 `style_transform_translate_percent` pass 样例与三组拒绝矩阵，迁移旧 `style_transform_percent` 与 `style_transform_axis_functions_units` 中的合法百分比平移并保留非法单位拒绝；剩余非目标包括 `scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe`、JIT/GC。

### 4.24 受限静态二维百分比原点基础

- 编译期语法与拒绝矩阵：`style!` 在 `rgui-macros/src/css.rs` 中要求 `transform-origin` 恰好两个 ASCII 空白分隔坐标，每轴接受可选符号、至多一个小数点的有限十进制并允许裸数字、紧邻小写 `px` 或紧邻 `%`，例如 `transform-origin: 10% 20%;`、`transform-origin: -12.5% +4px;`；裸数字与 `px` 生成 `Length::Px`、`%` 生成 `Length::Percent`，两轴独立混合。拒绝 `center`/`top`/`left` 等关键字、空值、单值、三值及以上、`calc()`、其他单位、表达式、科学计数法、非有限字面量、错误大小写/单位（`PX`/`Px`/`%%`）、数字与单位间空白、缺失第二坐标及畸形标点，诊断保留 `transform-origin` 属性语境与既有参数/坐标类别；不生成运行期 CSS/几何解析器。
- 公开模型与迁移：`rgui-lang/src/style.rs` 新增并派生 `#[derive(Debug, Clone, Copy, PartialEq)] pub struct TransformOrigin { pub x: Length, pub y: Length }`，从 `rgui-lang` 根模块重导出；`Style.transform_origin` 从 `Option<Point>` 迁移为 `Option<TransformOrigin>`，`style!` 展开 `rgui_lang::TransformOrigin { x: Length::Px(...)/Percent(...), y: ... }`，不再沿用 `Point` 展开；级联保持独立 `other.or(self)` 与最后声明整体覆盖，不新增专用百分比枚举或重复坐标类型。
- signed 归一与单位身份：布局规范化阶段对 `TransformOrigin` 两轴经 `normalize_signed_length` 执行 signed 归一：`Px`/`Percent` 身份保留，非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，规范化阶段不提前折算百分比；`NormalizedStyle.transform_origin` 仍为 `Option<TransformOrigin>`。
- 最终本地 border_box 解析：`append_node` 在节点最终本地 `border_box` 与规范化样式已知后，用纯函数将原点解析为 `LayoutNode.transform_origin: Point`；x 以 `border_box.width`、y 以 `border_box.height` 为基准，`Percent` 用 `f64` 计算 `base * percent / 100.0` 后做与平移相同的有限钳制、非有限归零与负零归正零。基准包含元素自身 border 与 padding，不使用 `content_box`、祖先、包含块、滚动偏移或中间变换结果；允许负百分比与越界原点。
- 显式零/缺省中心与身份：未声明 `transform-origin` 时解析为未缩放本地边界盒中心 `(border_box.width / 2.0, border_box.height / 2.0)`；显式零（如 `0% 0%`、`0px 0px`）与显式 `50% 50%` 保留 `Some(TransformOrigin)` 身份，数值等价但不折叠；仅原点不构成 transform 身份，不建立 `has_transform`、层叠上下文或包含块候选。
- 单 Translate、单次原点与列表/祖先：单个 `Transform::Translate` 不读取原点并保持直接平移路径；单个 `Scale`/`Rotate`/`Skew`/`Matrix` 与完整 `Transform::List`（含程序化单项列表）仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表仍按 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`）折叠、祖先仍按 `parent ∘ own` 传播；混合 px/% 平移、单元素列表与 `translateX`/`translateY` 等价关系保持。给节点或祖先添加、移除、改变百分比/像素原点或切换单位时，正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订结果不变，仅最终仿射、精确多边形、裁剪、显示与命中变化。
- 数值、精确几何与双后端：负百分比、零宽/零高、极端有限值、非有限程序化值、负零、重复布局、border/padding 基准与祖先旋转/缩放均保持有限确定；精确凸裁剪/命中/CPU/GPU 与无窗口交互共享同一最终 `Affine2D` 与显示契约，复用精确凸 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、圆角/描边局部 SDF，组合奇异或不可逆时不可见、无显示命令且不可命中；无 GPU 专用原点分支、无新增 uniform/storage 字段或 shader 布局变化、`UNIFORM_SIZE = 112` 不变、无 `unsafe`、无新依赖。
- 成熟库评估与自研边界：评估 `cssparser`（MPL-2.0）、`lightningcss`（MPL-2.0）、`euclid`（MPL-2.0）与 `kurbo`（Apache-2.0 OR MIT）：前两者违反无运行期 CSS 解析器红线，后两者的通用几何/曲线 API 不能替代既有 `Length` 的 signed 归一、最终本地 `border_box` 上 `f64` 解析与 `Affine2D`/精确凸几何契约，四者均不引入；自研仅限复用既有过程宏十进制/单位后缀解析、`Length` 字段、`normalize_signed_length` 与最终本地 `border_box` 解析，无运行期 CSS/几何解析器、无新依赖、无 `unsafe`。
- 夹具迁移与剩余非目标：删除并迁移原 `style_transform_origin_percent.rs/.stderr`（`10% 20px` 已合法）为通过样例 `style_transform_origin_percentage_valid`，新增 `script_transform_origin_valid`、`script_transform_origin_type_mismatch` 与 10 个 `style_transform_origin_*` 拒绝夹具（合计 17 个相关 fail 样例）；既有 `style_transform_origin_property`、`style_transform_origin_single_value`、`style_transform_origin_three_values`、`style_transform_origin_exponent`、`style_transform_origin_expression` 与 `style_transform_origin_unit` 继续失败。剩余非目标包括 `transform-origin` 关键字、单值/三值简写、`calc()`、其他单位、三维原点、`scale`/`rotate`/`skew`/`matrix` 百分比、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe`、JIT/GC。

### 4.25 受限静态二维百分比缩放基础

- 编译期语法与拒绝矩阵：`style!` 对 `scale`、`scaleX`、`scaleY` 的每个参数独立接受可选符号、至多一个小数点的有限十进制无单位值或紧邻小写 `%` 的百分比，参数外围允许 ASCII 空白但数字与 `%` 之间不得有空白；例如 `scale(50%)`、`scale(50%, 2)`、`scale(2, -25%)`、`scaleX(-25%)`、`scaleY(-100%)`。保留 `scale(a)` 双轴同值、`scale(a, b)` 分轴、`scaleX` 未指定 y 为 `1.0`、`scaleY` 未指定 x 为 `1.0` 的映射；继续拒绝 `scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(50 % )`、`scale(%50)`、`scale(50%%)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、空/尾随/额外/逗号/双逗号参数、嵌套括号、错误大小写、函数间无空白、逗号分隔列表与第 9 项，并保持 `transform`/函数语境诊断；不生成运行期 CSS 解析器。
- 编译期折算与公开模型不变：百分比在过程宏内以 `f64` 计算 `percent / 100.0` 后转为有限 `f32` 比例，溢出或非有限结果在编译期拒绝，`-0.0` 归 `+0.0`，宏不提前钳制 `±1_000_000.0` 上限；直接展开既有 `Transform::Scale { x: f32, y: f32 }` / `TransformFunction::Scale { x: f32, y: f32 }`，不新增 `ScaleValue`、枚举变体、字段或依赖。`scale(50%)` 与 `scale(0.5)`、`scaleX(-25%)` 与 `scaleX(-0.25)` 具有相同公开值与最终几何，不保留源码词法身份；显式 `scale(100%)`、`scale(0%)` 等仍输出 `Some` 并保留有效 `transform` 身份。
- 归一顺序与安全边界：百分比先在宏阶段折算为 `f32`，布局规范化/视觉阶段再沿用既有无单位缩放归一，将有限值钳制到 `[-MAX_TRANSFORM_SCALE, MAX_TRANSFORM_SCALE]`（`MAX_TRANSFORM_SCALE = 1_000_000.0`）、非有限程序化载荷回退 `1.0`、`-0.0` 归 `+0.0`；宏阶段不提前钳制，不将源码 `%` 身份带入布局或 GPU uniform/storage。公开 `Transform::Scale`/`TransformFunction::Scale` 与 `Style` 级联、最后声明覆盖、`TransformList` 容量和顺序保持不变。
- 原点、列表、祖先与双后端：单个 `Scale` 与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`），单 `Translate` 直接路径与祖先 `parent ∘ own` 传播不变；百分比缩放与缺省/像素/百分比/混合 `transform-origin`、px/% 平移、旋转、切变、矩阵组合时共享既有最终 `Affine2D`。精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF、显示列表与无窗口运行时一致；`0%` 零缩放轴、负百分比反射、极端有限值与非有限程序化载荷保持有限确定，奇异/不可逆不可见、无显示命令且不可命中。正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 隔离；无 GPU 专用缩放百分比分支、无新增 uniform/storage 或 shader 布局变化、`UNIFORM_SIZE = 112` 不变。
- 成熟库评估与自研边界：评估 `cssparser`（MPL-2.0）、`lightningcss`（MPL-2.0）、`euclid`（MPL-2.0）与 `kurbo`（Apache-2.0 OR MIT）：前两者违反无运行期 CSS 解析器红线，后两者的通用几何/曲线 API 不能替代既有 `Affine2D`、精确凸几何与双后端契约，四者均不引入；自研仅复用既有过程宏十进制后缀解析、`f32` 模型与布局缩放归一，无运行期 CSS/几何解析器、无新依赖、无 `unsafe`。
- 夹具迁移与剩余非目标：删除原 `style_transform_scale_percent.rs/.stderr`（`scale(50%)` 已合法），新增 `style_transform_scale_percentage_valid` pass 样例与 6 组 `style_transform_scale_percent_*` 拒绝矩阵；迁移 `style_transform_axis_functions_units.rs/.stderr` 与 `style_transform_translate_percent_invalid_units.rs/.stderr` 中的合法 `scaleY(50%)`/`scale(50%)` 并同步行号，保留 `style_transform_scale_unit` 以及 `scale(1px)`、其他单位、`rotate`/`skew`/`matrix` 百分比继续失败。剩余非目标包括 `rotate`/`skew`/`matrix` 百分比、`ScaleValue` 源码词法身份、`px` 缩放单位、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe`、JIT/GC。

### 4.26 受限编译期角度单位基础

- 编译期语法与拒绝矩阵：`style!` 的 `rotate`、`skew`、`skewX`、`skewY` 每个角度参数接受可选符号、至多一个小数点的有限十进制值紧跟严格小写 `deg`、`rad`、`grad`、`turn`，参数外围允许 ASCII 空白但数字与单位间不得有空白；例如 `rotate(0.5turn)`、`skew(50grad, 50grad)`、`skewX(-90deg)`、`skewY(0.25turn)`。`严格语法` 拒绝裸数字、`%`、其他单位、错误大小写、数字与单位间空白、表达式、`calc()`、指数、非有限值、溢出及不可表示为有限 `f32` 的结果；完整 `拒绝矩阵` 还覆盖 `rotate`/`skew`/`skewX`/`skewY` 的空/多余/尾随/双逗号参数、嵌套括号、相邻函数无空白、逗号分隔列表与第 9 项，并保持 `transform`/函数语境诊断；`scale`/`translate`/`matrix`/`transform-origin` 不接收角度单位。
- 编译期折算、模型兼容与归一顺序：宏内先校验原始 `f64`，再按 `deg = n`、`rad = n * 180 / PI`、`grad = n * 0.9`、`turn = n * 360` 换算，执行 `f64 → f32` 折算并检查原始值、换算结果及最终 `f32` 的 `有限性`，将 `负零` 归 `+0.0`；直接展开既有 `Transform::Rotate { degrees }`/`Transform::Skew { x_degrees, y_degrees }` 与 `TransformFunction::Rotate`/`TransformFunction::Skew` 的 `f32` 度字面量。`公开模型不变`，不新增 `Angle`/`AngleUnit` 类型、字段或变体，`rotate(1rad)` 与等价 `deg` 写法在公开值与最终几何上等价且 `不保留源码词法身份`。`rotate` 换算后复用既有 `normalize_rotate_degrees` 的 `(-180, 180]` `归一`（因此 `rotate(0.5turn)` 为 `180.0`、`rotate(1turn)` 为 `0.0`、`rotate(-0.25turn)` 为 `-90.0`，与等价 `deg` 完全一致），布局阶段继续执行幂等归一而不二次改写；`skew`/`skewX`/`skewY` 保持 `非周期` 存储角（布局沿用既有有限钳制，不按 `180°` 取模），`skewX(a)` 与 `skew(a, 0)`、`skewY(b)` 与 `skew(0, b)` 保持 `单轴等价`，`未指定轴` 精确生成 `+0.0`。
- 列表、原点、祖先与双后端：单个旋转/切变与完整列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`（`acc.after`），单 `Translate` 直接路径与祖先 `parent ∘ own` 不变；角度单位写法切换不改变正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path`、级联覆盖、最后声明优先或布局修订。精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF、显示列表与无窗口 runtime 共享同一最终 `Affine2D`；接近奇异、零缩放、奇异/不可逆矩阵、双轴 skew 退化及极端有限角映射保持有限、确定、不可见且不可命中。CPU 与 GPU 使用同一显示列表，无 GPU 专用角度分支、无新增 uniform/storage、shader 布局或 `UNIFORM_SIZE = 112` 变化。
- 成熟库评估与自研边界：评估 `cssparser`（MPL-2.0）、`lightningcss`（MPL-2.0）、`euclid`（MPL-2.0）与 `kurbo`（Apache-2.0 OR MIT）：前两者引入运行期 CSS 解析器，违反编译期展开红线；后两者的通用几何/曲线 API 不能替代既有受限角度诊断、`f32` 度模型与双后端契约，四者均 `不引入`。自研仅复用既有过程宏十进制解析、`Affine2D` 与布局归一，无运行期 CSS/几何解析器、无新依赖、无 `unsafe`。
- 夹具迁移与剩余非目标：删除原 `style_transform_rotate_rad.rs/.stderr`、`style_transform_rotate_turn.rs/.stderr`、`style_transform_skew_rad.rs/.stderr`、`style_transform_skew_turn.rs/.stderr` 与 `style_transform_skew_grad.rs/.stderr`，新增 `style_transform_rotate_units_valid`、`style_transform_skew_units_valid`、`style_transform_skew_axis_units_valid` pass 样例以及 `style_transform_angle_units_{non_angle,rotate_invalid,skew_invalid}` 拒绝矩阵；迁移 `style_transform_skew_axis_units.rs/.stderr` 与 `style_transform_rotate_multi_function.rs/.stderr` 并同步诊断。`剩余非目标` 包括裸数字、`%`、错误大小写、单位前空白、`calc()`、表达式/指数、四角度单位之外的单位、`rotate`/`skew`/`matrix` 百分比、`Angle`/`AngleUnit` 源码词法身份、三维变换、独立 perspective、`matrix3d`、`clip-path`、动画与过渡、完整 CSS transform、运行期解析器、新依赖、`unsafe` 与 JIT/GC。

## 5. 裁剪与可见性

- 有效裁剪继承：根节点以固定目标视口 `Rect::new(0.0, 0.0, target.width, target.height)` 经 `ConvexPolygon::from_rect` 作为初始 `clip_polygon`，子节点默认继承父节点 `clip_polygon`；根节点自身不因自身溢出被裁剪，但其 `overflow_x`/`overflow_y` 的 `Clip`/`Hidden`/`Scroll`/`Auto` 会按对应轴影响非固定后代与参与累计的固定后代。对每个非 `Visible` 轴，先以该轴本地轴带与逆仿射映射后的继承多边形求精确凸交集，再经 `local_to_final` 映射回最终空间；`Clip` 轴先把本地 `border_box` 同轴区间按归一化 `overflow_clip_margin` 向两端安全扩展，`Hidden`/`Scroll`/`Auto` 不扩展。`clip_rect` 只保存 `clip_polygon.bounds()` 的保守 AABB，不再作为精确裁剪真值。裁剪在最终仿射几何上重算，视口不随根偏移或滚动移动。仅无有效 `transform` 祖先的固定节点及其固定子树把两轴裁剪基准重置为目标视口，并隔离祖先裁剪（含 `Clip` 与裁剪边距）、滚动平移及祖先仿射链；存在有效 `transform` 祖先的固定节点继承祖先裁剪与仿射。
- `Overflow::Visible`：仅在对应轴不改变继承到的有效裁剪，并把该轴当前多边形原样传给后代；某轴字段缺省与显式 `Visible` 在该轴布局、显示列表与命中上等价，另一轴仍独立生效。
- `Overflow::Clip`/`Hidden`/`Scroll`/`Auto`：当前节点自身 `clip_polygon` 仍保留继承到的祖先裁剪，因此容器自身不因自身溢出被裁剪；该轴普通后代有效裁剪改为继承 `clip_polygon` 与当前节点本地轴带经仿射映射后的精确凸交集，其中 `Clip` 轴先在未缩放本地 `border_box` 上按归一化 `overflow_clip_margin` 向两端安全扩展再参与交集，仅 `Clip` 轴允许扩展，`Hidden`/`Scroll`/`Auto` 不扩展；仅 `Scroll`/`Auto` 建立可滚动身份，另一轴不因此被裁剪，视口隔离的固定定位后代及其固定子树跳过两轴交集并重新以目标视口为裁剪基准，存在有效 `transform` 祖先的固定后代继续参与仿射链与精确交集。
- 嵌套裁剪祖先逐层交集：多个 `Clip`/`Hidden`/`Scroll`/`Auto` 祖先按从根到叶的顺序逐层对 `ConvexPolygon` 做精确凸半平面求交，普通后代最终得到单一 `clip_polygon` 与其保守 `clip_rect`；仅视口隔离的固定定位后代从固定节点重新开始计算，祖先任一轴裁剪框与 `Clip` 边距扩展都不参与交集，存在有效 `transform` 祖先的固定节点继续参与交集。
- 粘性节点的裁剪：`Position::Sticky` 不重置祖先任一轴的有效裁剪（含 `Clip` 与边距扩展），其自身 `clip_polygon` 继续由继承多边形与目标视口路径求交；粘性位移在最终视觉阶段作为未缩放基准的一部分生效，随后与自身及祖先仿射复合，并按最终 `border_polygon` 重算裁剪。粘性节点自身非 `Visible` 轴对普通后代与绝对后代施加本地轴半平面约束（`Clip` 轴先在未缩放本地盒子扩展再随仿射变换），固定后代按上述条件规则决定是否逃逸祖先裁剪；粘性节点只把 `Scroll`/`Auto` 视为同轴滚动参考，`Clip` 不参与其滚动祖先选择。
- 盒模型近似：裁剪多边形使用当前节点未缩放本地 `border_box` 与其轴带构造，再经 `local_to_final` 映射到最终视觉空间，`padding` 与 `border_width` 不改变本地裁剪盒；`overflow_clip_margin` 仅在有效 `Clip` 轴先扩展本地裁剪区间再随仿射变换，不改变 `border_box`/`content_box`；本轮不实现基于圆角、`clip-path` 或 `content-box`/`padding-box` 关键字的精确裁剪。
- 空裁剪归一化：`ConvexPolygon::intersection` 对无正面积、边界接触、零面积盒子、零面积视口、非有限或非法输入统一收敛为空多边形；空 `clip_polygon` 对应的 `clip_rect` 归一化为 `Rect::new(0.0, 0.0, 0.0, 0.0)`，所有 `clip_rect` 保持有限且宽高非负。
- 可见性判定：节点本地边框盒必须具有正有限宽高、`local_to_final.inverse()` 存在、本地内容盒有限且非负，并且 `border_polygon.intersection(&clip_polygon).area() > 0.0`，才会标记为 `visible = true`。
- 完全被裁掉的后代：仍保留完整 `border_box`、`content_box`、局部几何、多边形、父子关系、`source_path`、层叠顺序与布局几何，但 `visible = false`，不产生绘制命令，也不参与命中。
- 部分越界的后代：保持完整原始几何与保守 `border_box`，绘制使用精确 `clip_polygon` 对应的半平面裁剪、命中同时检查 `clip_polygon`、逆仿射与本地 `local_border_box`，因此裁剪区外的部分既不可见也不可命中。
- 唯一真值源：`LayoutTree` 是绘制、命中与后续查询的唯一裁剪几何真值源；`display_list` 与 `hit_test` 直接消费节点的 `clip_polygon`、`clip_rect`、`local_to_final`、`local_border_box` 与 `visible`，不自行读取样式或重新推算祖先裁剪。
- 本轮未实现：滚动条、惯性/吸附、滚动事件协议、`clip-path`、遮罩、圆角裁剪、剪切栈与完整 CSS `overflow-clip-margin` 语法；固定定位只提供有效 `transform` 祖先与视口回退的条件裁剪/累计基础，不代表完整 CSS 包含块或完整滚动系统。

## 6. 层叠顺序与命中测试

- 层叠上下文资格：根节点始终建立根层叠上下文；非根节点当归一化 `z_index` 为 `ZIndex::Integer(_)`（含负数、`0`、正数）或原始 `Style.transform.is_some()` 时建立独立层叠上下文；仅 `ZIndex::Auto`/缺省且无有效 `transform` 时不创建上下文。`Integer(0)` 仍为显式上下文，有效 `transform`（含显式零平移、`scale(0)`、负缩放、单位缩放、`rotate(0deg)`、角度回绕到 `0` 的旋转及非有限归一化）独立触发上下文，仅设置 `transform_origin` 不触发。
- 归属规则：每个上下文的成员为最近祖先层叠上下文之下的内容。无上下文的普通节点不阻断外层排序；子上下文作为其父上下文的一个原子成员参与排序。有效 `transform` 且 `ZIndex::Auto` 的上下文保留正常流组身份，但内部后代不得逃逸。
- 三组稳定排序：每个层叠上下文固定先输出上下文节点自身，再输出负整数子上下文（`z-index` 升序）、正常流成员（`Auto` 非上下文节点与 `Integer(0)` 子上下文统一按原树先序）、正整数子上下文（`z-index` 升序）；同 `z-index` 子上下文按原树先序决胜。
- 原子性与不逃逸：显式整数或有效 `transform` 子上下文内部所有节点连续输出，其内部任意 `z-index` 不得越出该上下文与外部成员交错；`Integer(0)` 与 `Auto + transform` 上下文在正常流位置同样作为原子层输出。
- 根上下文与根值：根节点的 `z-index` 仅保留为 `LayoutNode.z_index` 元数据，不参与父级排序，不改变其子节点顺序；根节点始终最先输出。
- 缺省等价：没有任何显式整数 `z-index` 时，最终 `stacking_order` 与建树先序逐项一致（根为 `0`，其余按先序递增），保持既有兼容基线。
- 最终顺序不变量：建树完成后一次性派生最终 `stacking_order`，其值为 `0..node_count` 的连续唯一递增序列；`z-index` 与有效 `transform` 的旋转/仿射参数、`transform_origin` 不改变正常流几何、父子关系、来源路径、节点 ID、flex 几何或 `order` 结果；相对、绝对、固定与粘性定位本身均不创建层叠上下文，但可与显式 `z-index` 或节点自身有效 `transform` 独立组合，绘制与命中均使用最终仿射几何、精确多边形和最终层叠顺序；裁剪上下文与层叠上下文相互独立。
- 绘制与命中共享顺序：绘制列表按最终 `stacking_order` 升序生成，后绘制的节点覆盖先绘制的节点；命中测试按同一最终顺序降序扫描，因此重叠时高层节点胜出，子节点覆盖父节点时由子节点胜出。二者只消费最终 `local_to_final`、`local_border_box`、`local_content_box`、`border_polygon`、`content_polygon`、`clip_polygon`、`clip_rect`、`visible` 与 `stacking_order`，不重新读取样式、变换链或重算层叠；奇异或不可逆仿射、零缩放轴或空裁剪区域不产生绘制命令且不可命中。
- 命中条件为：查询点有限、节点 `visible` 为真、`clip_polygon.contains(point)` 为真、`local_to_final.inverse()` 成功、逆映射得到的本地查询点有限，且该点落在半开 `local_border_box` 内；奇异或不可逆仿射与零缩放轴因逆映射失败不可命中。
- 左右边界按半开语义处理：恰好位于左边界或上边界可以命中，恰好位于右边界或下边界不命中。
- 是否设置背景色、边框或透明度不影响命中资格；透明节点仍可命中。
- 命中只返回单个 `LayoutNodeId`，当前不执行事件冒泡、祖先回退、捕获、禁用判定或焦点处理。

## 7. 标识与确定性

- `LayoutNodeId` 仅在单次 `LayoutTree` 内唯一，类型表示当前节点表中的密集下标。
- `LayoutNode::source_path` 是从视图根到该节点的子节点下标路径；`source_id` 可以重复，不能单独作为节点身份。
- 相同 `ViewNode`、`StyleSheet` 与 `RenderTarget` 重复执行 `compute_layout`，产生相同的节点顺序、几何、可见性与层叠顺序。
- `LayoutNodeId` 不承诺跨重算、跨重排或跨状态更新稳定；稳定业务身份与增量复用留待后续迭代。

## 8. 数值归一化与安全行为

- 非有限（`NaN`、正负无穷）或负的长度值统一归一化为 `0.0`；百分比同样先经包含块换算并归一化，超百分比保持有限钳制，零尺寸包含块下得到 `0.0`。
- 有符号 inset 不走非负长度归一化：`Inset::Px`/`Inset::Percent` 的非有限值归一化为数值零（`Auto` 保持 `Auto`），有限值钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`；`Style` 中显式非有限 inset 仍保留“已指定”身份，以维持相对定位同轴优先级或在绝对/固定定位轴求解中作为已指定的数值零，不误回退到另一侧。
- 单项长度上限为 `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`；百分比换算、约束应用、间距乘加、坐标累加与内容盒收缩先提升到 `f64` 再钳制到 `[0, MAX_LAYOUT_EXTENT]`，避免有限输入溢出成无穷。
- 绝对与固定定位百分比 inset、拉伸空间、坐标求解、相对祖先偏移累计与最终视觉坐标同样使用 `f64` 中间值并钳制到安全范围；最终坐标可为负但保持有限，宽高非负，`content_box` 始终由最终 `border_box` 按 padding 内缩且不越出边框盒；重复布局结果逐项确定一致。
- 滚动偏移每轴先归零非有限值与负值，再钳制到 `MAX_LAYOUT_EXTENT` 与对应轴滚动范围；任一样式轴为 `Visible`/`Clip`/`Hidden` 时该轴范围为零。范围扫描与嵌套滚动的正负累计使用 `f64` 中间值，最终坐标保持有限且 `content_box` 不越出最终 `border_box`。未知路径、两轴均不可滚动与零范围均不回显非零偏移。
- 粘性定位的百分比 inset、父正常流 `content_box`、逐轴最近同轴可滚动祖先的滚动后视口约束区间、逐轴位移求解、祖先滚动与粘性累计、最终视觉坐标同样使用 `f64` 中间值并钳制到安全范围；空区间或非有限输入回退为零位移，最终坐标可为负但保持有限，宽高非负，`content_box` 始终由最终 `border_box` 按 padding 内缩且不越出边框盒；重复布局结果逐项确定一致。
- 过量 `padding` 时，内容盒左右、上下边界分别钳制在边框盒内部，必要时宽高收缩为 `0.0`。
- 结果中的所有布局矩形保持有限，宽高非负，`content_box` 不越出 `border_box`。
- `Rect::contains` 与 `Rect::intersection` 对非法矩形或非有限值返回 `false` / `None`；`hit_test` 对非有限查询点返回 `None`，不 panic。
- 精确凸裁剪与空交集归一化：`ConvexPolygon` 以规范化凸多边形保存有效裁剪，祖先逐层与本地轴带经仿射映射后的半平面做精确凸求交（逐边半平面裁剪），点包含判定使用相对容差 `POLYGON_REL_EPSILON = 1e-7`；无正面积、边界接触、零面积盒子、零面积视口、非有限或非法输入统一收敛为空多边形，空 `clip_polygon` 对应的 `clip_rect` 归一化为 `(0.0, 0.0, 0.0, 0.0)`；非空 `clip_rect` 始终是 `clip_polygon.bounds()` 的保守 AABB，保持有限且宽高非负，只用于扫描与 scissor，不承担精确裁剪真值。
- 裁剪边距归一化与本地扩展：`Style.overflow_clip_margin` 与 `LayoutNode.overflow_clip_margin` 将 `NaN`、正负无穷与负有限值归为 `0.0`，正有限值钳制到 `MAX_LAYOUT_EXTENT`；`overflow-clip-margin` 仅在有效 `Clip` 轴先把未缩放本地 `local_border_box` 的该轴区间向两端安全扩展，再经节点 `local_to_final` 映射为轴带半平面并与继承 `clip_polygon` 精确求交，扩展使用 `f64` 中间值、拒绝非有限或非正边距并钳制到安全上限；`Hidden`/`Scroll`/`Auto` 不扩展。
- 变换数值归一化：`Translate` 的 `Length` 分量（`Px`/`Percent`）保留单位身份，非有限归 `0.0`、有符号钳制到 `±(f32::MAX / 4.0)` 且 `-0.0` 归 `+0.0`；百分比在最终本地 `border_box` 上以 `f64` 解析 `base * percent / 100.0` 后做相同钳制；`transform_origin` 两轴为 `Length`（`TransformOrigin { x, y }`），经 `normalize_signed_length` 保留 `Px`/`Percent` 身份、非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)` 且 `-0.0` 归 `+0.0`，`Percent` 在最终本地 `border_box` 上以 `f64` 解析为 `LayoutNode.transform_origin: Point`，缺省保持中心解析，显式零保留 `Some`；`Scale`/`scaleX`/`scaleY` 百分比先在宏编译期以 `f64` 将百分比点数除以 `100.0` 折算为有限 `f32` 比例并归一负零（不提前钳制上限），布局阶段再将 `Scale` 分量的非有限值归一化为 `1.0`，有限值钳制到 `[-MAX_TRANSFORM_SCALE, MAX_TRANSFORM_SCALE]`（`MAX_TRANSFORM_SCALE = 1_000_000.0`），`-0.0` 归零；`Rotate { degrees }` 将非有限角度归一化为 `0.0`，有限角度以 `f64` 归一到 `(-180, 180]` 且 `-0.0` 归零；`Skew { x_degrees, y_degrees }` 将非有限角归 `0.0`、有限角钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]` 且 `-0.0` 归零，不按 `180°` 改写存储角、不累计祖先；`Matrix { a, b, c, d, tx, ty }` 与 `TransformFunction::Matrix` 分量将有限值钳制到 `±(f32::MAX / 4.0)`，非有限时 `a`/`d` 回退 `1.0`、`b`/`c`/`tx`/`ty` 回退 `0.0`，所有 `-0.0` 归正零；`TransformList::new` 与布局直接构造 `Transform::Matrix` 共享同一归一。`Affine2D::rotation_degrees` 对 `0`/`90`/`-90`/`180`/`-180` 使用精确 `(sin, cos)` 值，非有限角度返回单位矩阵；`Affine2D::skew_degrees` 非有限角归零、按 `180°` 周期求值，`0`/`45`/`90`/`135` 使用精确系数，`90` 正向钳制到 `MAX_AFFINE_COMPONENT`。
- 角度单位数值路径：`rotate`/`skew`/`skewX`/`skewY` 的 `deg`/`rad`/`grad`/`turn` 参数在宏编译期执行严格语法校验、`f64` 换算与 `f64 → f32` 有限性检查并把负零归 `+0.0`；`rotate` 复用 `normalize_rotate_degrees` 落入 `(-180, 180]`，布局阶段对公开 `f32` 度值的归一为幂等操作，`skew` 保持非周期存储且布局沿用既有钳制，未指定轴为 `+0.0`。程序化构造的公开 `f32` 度值继续走既有非有限回退、有限钳制与负零归一，因此宏写出值与布局消费值之间无隐藏单位或词法状态。
- 仿射传播安全：最终视觉阶段把未缩放基准、解析后的未缩放本地 `transform_origin` 锚定、受限 1–8 项自身变换列表（百分比 `Translate` 与 `transform_origin` 百分比均在最终本地 `border_box` 已知后用 `f64` 解析，百分比 `Scale` 已在宏阶段完成 `f64 → f32` 编译期折算但不改变传播规则；单 `Translate` 不读取原点并保留直接平移路径，显式零/缺省中心与仅原点不构成 transform 身份规则保持；`Scale`/`Rotate`/`Skew`、单个 `Transform::Matrix` 与全部 `Transform::List`（含程序化单项列表与含矩阵列表）均按 `T(origin) ∘ M_list ∘ T(-origin)` 只应用一次原点，其中 `M_list = F1 ∘ ... ∘ Fn` 由 `acc.after(Fi)` 折叠，单矩阵映射为 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`）组合为节点自身 `Affine2D`，再沿祖先链严格按 `parent ∘ own` 复合为 `local_to_final`，祖先矩阵、旋转、缩放、skew、非均匀缩放与反射因此以通用二维仿射作用于后代；`Affine2D` 以 2×3 的 `f32` 分量（`a`/`b`/`c`/`d`/`tx`/`ty`）存储、内部用 `f64` 中间计算并在写出前做有限性与 `-0.0` 归一，分量按 `MAX_AFFINE_COMPONENT = (f32::MAX / 4.0) as f64` 钳制；`inverse` 以相对行列式阈值 `SINGULAR_REL_EPSILON = f32::EPSILON as f64` 判定奇异。矩阵、列表或祖先组合后奇异/不可逆、近奇异、零缩放轴、双轴 skew 退化与非有限映射使节点不可见、显示列表跳过且不可命中；负缩放、反射、旋转、skew 与矩阵的多边形按顶点映射保持守恒，极端嵌套与零视口下精确多边形、保守 AABB 与最终几何保持有限、宽高非负且 `content_box` 不越出 `border_box`，重复计算确定一致。

## 9. 尚未实现的完整布局能力

当前明确未实现：`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、`auto` 外边距/自动对齐与约束、宽高比、完整 `flex` 的剩余能力（基线对齐、wrap-aware 固有尺寸、`direction`/书写模式等）、`grid`、完整 CSS sticky 与完整滚动包含块语义、完整 CSS 固定包含块规则（`filter`/`contain`/完整滚动容器等剩余条件）、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（`transform-origin` 关键字/单值或三值简写/三维原点、`rotate`/`skew`/`matrix` 百分比、`calc()`、四角度单位之外的其他 transform 单位、三维变换（含 `matrix3d`）、独立 perspective/动画；1.18 已覆盖单节点 1–8 项受限静态列表、1.19 已覆盖受限静态二维 matrix 仿射矩阵基础、1.20 已覆盖受限 `skewX`/`skewY` 单轴切变、1.21 已覆盖受限 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数、1.22 已覆盖受限 `translate` 百分比平移、1.23 已覆盖受限 `transform-origin` 百分比与 px/% 混合原点、1.24 已覆盖受限 `scale`/`scaleX`/`scaleY` 百分比缩放、1.25 已覆盖受限编译期 `deg`/`rad`/`grad`/`turn` 角度单位且余下百分比拒绝仅为 `rotate`/`skew`/`matrix`）、滚动条、惯性/吸附、滚动事件协议、`clip-path`、遮罩与圆角裁剪、完整 CSS 绘制阶段层叠（定位元素、浮动、块级背景/边框、行内内容与替换元素阶段）、其余完整 CSS 层叠上下文条件（`opacity`/`filter`/`isolation`）、RTL/逻辑属性、DPI 与像素网格对齐、文本测量、图片固有尺寸、增量布局与稳定节点身份（当前滚动、定位、`z-index` 与有效 `transform` 仅在静态整树重算中生效）、平台输入路由与 IME，以及无障碍几何桥接。

这些能力的目标、契约和迭代判据见 [框架开发蓝图](framework-blueprint.md) 第 6.4 节；本轮实际验证证据见 [验证记录](verification.md) 第 38 节。
