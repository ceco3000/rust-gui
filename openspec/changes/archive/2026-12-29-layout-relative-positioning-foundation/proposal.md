# Change: 建立相对定位与 inset 偏移基础

## Why

当前布局系统已经具备独立 `LayoutTree`、像素兼容盒模型、多行 flex、`overflow: hidden` 裁剪与嵌套裁剪区、静态 `z-index` 与层叠上下文。但样式层仍只有正常流布局，没有 `position`，也没有 `top`/`right`/`bottom`/`left` 偏移；节点无法在不影响兄弟位置、容器尺寸和 flex 分配的前提下，对自身及其后代做相对视觉平移。

蓝图第 6.4 节把定位与包含块列为布局闭环中的未完成能力。本轮不试图一次实现绝对、固定、粘性定位或完整 CSS 定位系统，而是在现有布局树、裁剪、显示列表与命中链路上交付下一组独立、可验证的基础契约：公开 `Position` 与 `Inset` 类型、`Style` 与 `style!` 的静态相对定位语法、相对偏移的方向与覆盖规则、百分比包含块参照、自身与祖先偏移的视觉累计，以及偏移后最终几何与裁剪、可见性、绘制、命中和 `z-index` 的统一。缺省无 `position` 或无 inset 时，现有几何、裁剪、显示列表、命中、组件与 CPU/GPU 像素基线必须完全保持。

## What Changes

- 在 `rgui_lang` 公开新增 `Position::{Static, Relative}` 与 `Inset::{Auto, Px(f32), Percent(f32)}`，并由根模块重导出；在 `Style` 新增 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>`，全部缺省为 `None`，保持 `Default + Clone + PartialEq`。
- 保持 `Style::apply_over` 逐字段级联：显式 `Some(Position::Static)` 可覆盖旧 `Relative`，显式 `Some(Inset::Auto)` 可覆盖旧 `Px`/`Percent`，`None` 保留前值，各轴字段互不串扰；布局归一化缺省 `position` 为 `Position::Static`。
- 扩展 `style!` 编译期静态语法：接受 `position: static|relative`，以及 `top`/`right`/`bottom`/`left` 的 `auto`、带可选 `+`/`-` 的 `px`/百分比/裸数字偏移；非法值、未支持的定位关键字与单位在编译期失败并给出对应语义诊断，不引入运行期解析。
- 保持 `Length` 的非负既有契约，不把可能为负的相对偏移塞进 `Length`；新增独立 `Inset` 表达有符号偏移，`Auto` 表示未指定。
- 定义相对偏移解析：仅 `Position::Relative` 生效；`top` 正值向下、`bottom` 正值向上、`left` 正值向右、`right` 正值向左，负值反向；同一轴同时指定时 `top` 优先于 `bottom`、`left` 优先于 `right`。百分比横轴参照包含块宽度、纵轴参照包含块高度；普通节点参照父节点正常流 `content_box`，根节点参照目标视口。
- 定义正常流与视觉几何分离：相对定位不改变节点尺寸、兄弟位置、父容器尺寸、flex 行分配、`order`、节点关系或 `stacking_order`；节点最终 `border_box`/`content_box` 平移自身及全部祖先相对偏移的累计，后代正常流排布仍基于未平移的父级内容盒并继承祖先视觉偏移。
- 在 `LayoutNode` 公开归一化 `position: Position` 与本地 `relative_offset: Point`；后者只包含节点自身 inset 解析结果，不包含祖先累计偏移，`Position::Static` 时恒为零。
- 明确最终视觉几何是裁剪、可见性、显示列表与命中的唯一真值：目标视口保持固定，`overflow: hidden` 使用隐藏祖先相对偏移后的最终 `border_box` 裁剪后代，完全移出视口或隐藏祖先裁剪区的节点保留完整视觉几何但 `visible = false`。
- 明确 `position: relative` 不自动创建层叠上下文，也不改变既有 `z-index` 与层叠排序规则；相对平移与 `z-index` 可独立组合，显示列表与命中继续消费同一份最终 `stacking_order` 与最终视觉几何。
- 覆盖公开类型/级联/宏通过失败/方向与覆盖/百分比参照/正常流不变/祖先累计/裁剪与可见性/显示与命中/`z-index` 组合/极端数值安全/缺省回归/CPU-GPU 一致性测试，并更新语言、布局、架构、蓝图第 6.1/6.4 节与验证文档。

明确不纳入本轮：绝对定位、固定定位、粘性定位、完整包含块选择规则、inset 自动对中/自动拉伸求解、`transform`/`translate`、滚动偏移、滚动条、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本与图片固有尺寸、增量布局、稳定节点身份、输入路由与焦点系统；不引入运行期 HTML/CSS/JS 解析器、JIT、tracing GC、`unsafe` 或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-relative-positioning`: 定义 `Position`/`Inset` 公开类型与 `Style` 级联、`style!` 静态语法与诊断、相对偏移方向/覆盖/百分比参照、视觉平移与正常流不变量、`LayoutNode` 可查询元数据、偏移后裁剪/可见性/显示/命中统一，以及数值安全与双后端一致契约。

### Modified Capabilities

- `layout-tree-foundation`: 修订盒模型、有效裁剪与极端数值要求，使最终 `border_box`/`content_box` 表达包含累计相对偏移的视觉几何，隐藏祖先裁剪基于其最终视觉边框盒，并保持视口固定、层叠顺序不受相对偏移影响且所有最终矩形有限合法。

## Impact

- `rgui-lang`: `style.rs` 新增 `Position`、`Inset` 与对应 `Style` 字段并更新级联；`lib.rs` 重导出两个类型；`layout.rs` 归一化定位样式、解析本地偏移、计算祖先累计后的最终视觉几何，并在最终几何上重算裁剪/可见性；`compute_layout`、`LayoutTree` 公共入口、`display_list` 与 `hit_test` 签名保持不变。
- `rgui-macros`: 扩展 `StyleSpec`、属性分派与宏展开以支持 `position` 与四个 inset 属性；新增独立有符号偏移解析与编译期诊断，不改变非负 `Length` 解析契约，不引入运行期解析。
- 测试与组件: 新增样式模型、宏通过/失败、布局偏移、裁剪、命中与双后端渲染测试；现有缺省样式、`320 x 200` 场景、溢出裁剪与层叠上下文场景不得发生几何、命令或像素回归。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`；依赖 DAG、组件边界与安全红线保持不变。
