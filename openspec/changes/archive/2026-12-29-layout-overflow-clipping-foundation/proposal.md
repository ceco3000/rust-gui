# Change: 建立溢出裁剪与嵌套裁剪区基础

## Why

当前布局系统已经具备独立 `LayoutTree` 几何真值、像素兼容盒模型、百分比长度、独立行列间距、多行 flex、视口裁剪与共享命中测试。但 `clip_rect` 始终等于目标视口，样式层也没有任何溢出控制；容器无法声明“只显示边框盒内的后代”，绘制与命中都无法表达嵌套裁剪区。

蓝图第 6.4 节要求最终覆盖溢出裁剪与滚动视口。本轮不尝试一次完成滚动系统，而是在现有布局树与静态样式子集之上交付下一组独立、可验证的基础契约：`overflow: visible|hidden`、后代裁剪、嵌套裁剪区交集、被裁掉节点的可见性与命中收敛，以及绘制/命中共用的有效裁剪几何。缺省行为必须保持既有布局坐标、显示列表、命中、组件与 CPU/GPU 像素基线不变。

## What Changes

- 在 `rgui_lang` 公开新增 `Overflow::{Visible, Hidden}`，并由根模块重导出；在 `Style` 新增 `overflow: Option<Overflow>`，缺省 `None`，保持 `Default + Clone + PartialEq`。
- 保持 `Style::apply_over` 逐字段级联：显式 `Some(Overflow::Visible)` 与 `Some(Overflow::Hidden)` 可覆盖前值，`None` 保留前值。
- 扩展 `style!` 编译期静态语法：接受 `overflow: visible` 与 `overflow: hidden` 并展开为公开枚举字面量；空值、未知关键字、带单位值以及 `overflow-x`/`overflow-y` 等在编译期失败，不引入运行期解析。
- 定义 `overflow` 的布局语义：`Visible` 与缺省值不增加祖先裁剪；`Hidden` 只裁剪后代节点，不裁剪节点自身的背景、边框、可见性或命中。后代有效裁剪区等于目标视口与路径上全部隐藏祖先 `border_box` 的交集。
- 明确本轮裁剪盒采用 `border_box` 近似：`padding` 不缩小裁剪边界，`border_width` 仍只是绘制属性；`overflow` 不改变任何节点的 `border_box`、`content_box`、父子关系、来源路径、层叠顺序或布局求解。
- 定义空裁剪与数值安全：`clip_rect` 始终有限、坐标合法、宽高非负；没有正面积交集时归一化为确定空矩形。完全被裁掉的节点保留完整布局几何，但 `visible = false`，不生成绘制命令且不参与命中。
- 保持 `LayoutTree::display_list` 与 `LayoutTree::hit_test` 消费同一份有效裁剪几何，不新增第二套祖先裁剪推算；CPU 与 GPU 后端继续消费同一显示列表。
- 覆盖公开类型/级联/宏通过失败/单层与嵌套裁剪/空裁剪/视口组合/布局几何保留/显示列表与命中一致/缺省回归/CPU-GPU 一致性测试，并更新布局、语言、架构、蓝图第 6.1/6.4 节与验证文档。

明确不纳入本轮：滚动偏移、滚动容器、滚动条、`overflow-x`/`overflow-y`、`overflow: auto|scroll|clip` 等其他值、`clip-path`、遮罩、`z-index`/层叠上下文、定位、grid、文本测量、增量布局、稳定节点身份、输入路由与焦点系统。

## Capabilities

### New Capabilities

- `layout-overflow-clipping`: 定义 `Overflow` 公开类型与 `Style` 级联、`style!` 静态语法、隐藏节点只裁剪后代的语义、嵌套隐藏祖先的裁剪区交集、边框盒近似、空裁剪归一化、被裁掉节点的可见性与命中，以及绘制与命中共享有效裁剪几何的契约。

### Modified Capabilities

- `layout-tree-foundation`: 修订“有效裁剪、可见性与层叠顺序由布局树统一表达”要求，使 `clip_rect` 由目标视口与隐藏祖先边框盒计算，并明确空交集、可见性与既有层叠顺序规则。

## Impact

- `rgui-lang`: `style.rs` 新增 `Overflow` 与 `Style.overflow` 并更新级联；`lib.rs` 重导出 `Overflow`；`layout.rs` 传递祖先有效裁剪、归一化空裁剪，并保持 `display_list`/`hit_test` 共享布局树几何。`compute_layout`、`LayoutTree` 公共入口签名保持不变。
- `rgui-macros`: 扩展 `StyleSpec`、属性分派与宏展开以支持 `overflow: visible|hidden`，并为非法值提供编译期诊断；不引入运行期解析。
- 测试与组件: 新增样式模型、宏通过/失败、布局树、命中与双后端兼容测试；现有缺省样式与 `320 x 200` 场景不得发生几何、命令或像素回归。
- 文档与治理: 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`；依赖 DAG、组件边界与安全红线保持不变。
