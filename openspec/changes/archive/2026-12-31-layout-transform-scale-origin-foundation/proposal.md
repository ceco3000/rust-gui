# Change: 建立受限静态 scale 与 transform-origin 基础

## Why

版本 `1.14` 已让有效 `Style.transform` 参与原子层叠上下文和绝对/固定定位包含块，并保留受限静态 `translate(...)`。但公开模型仍只有平移，无法表达元素围绕指定原点缩放；`transform-origin`、`scale(...)`、缩放后的最终几何传播、裁剪边距缩放与命中边界均缺少明确契约。

本轮在既有正常流、滚动、粘性、相对/绝对/固定定位、层叠与单个 `Rect` 型裁剪模型上补齐受限静态 2D 缩放基础：新增 `Transform::Scale { x, y }`、`Style.transform_origin`、`LayoutNode.scale`/`transform_origin`、编译期 `scale(...)` 与 `transform-origin: <x> <y>` 语法，并定义缩放围绕原点的最终视觉传播、轴对齐归一化、裁剪、显示与命中规则。该能力不引入完整仿射绘制管线或运行期 CSS 解析器，CPU 与 GPU 继续消费同一 `DisplayList`。

## What Changes

- 将公开 `Transform` 扩展为 `Translate { x, y }` 与 `Scale { x, y }`；`rgui_lang` 根模块重导出 `Point`。
- 为 `Style` 新增 `transform_origin: Option<Point>`，`Style::apply_over` 独立执行 `other.transform_origin.or(self.transform_origin)`；缺省原点和非有限/极值程序化值按有限安全规则解析。
- 为 `LayoutNode` 新增公开归一化字段 `translate: Point`、`scale: Point` 与 `transform_origin: Point`：`translate` 只记录自身 `Translate` 贡献，`scale` 只记录自身 `Scale` 贡献，`transform_origin` 是节点本地边框盒坐标系中的已解析原点。
- 扩展 `style!` 编译期语法：`transform: scale(s)` / `transform: scale(sx, sy)` 与 `transform-origin: <x> <y>`；只接受无单位有限 `f32` 缩放值和两个 ASCII 空白分隔的像素/裸数字原点坐标，拒绝百分比、关键字、`calc()`、表达式、科学计数法、非有限值与非法 token。
- 保持“有效 `transform` 严格由原始 `Style.transform.is_some()` 判定”：`scale(0)`、负缩放与显式 `translate(0, 0)` 均有效；`transform_origin` 单独声明不触发有效 transform、包含块或层叠上下文。
- 缩放围绕解析后的节点本地边框盒原点执行：缺省 `transform_origin` 为边框盒中心 `(width / 2, height / 2)`；`Translate` 不受原点影响；子节点先完成自身变换，再按根到父的逆序消费祖先变换链。
- 父级缩放影响后代最终位置、尺寸、自身变换、相对定位、粘性位移与滚动后的视觉位置，但不写回正常流几何、布局尺寸、滚动范围/偏移、粘性求解输入或未缩放包含块求解。
- 缩放后的轴对齐矩形端点归一化且宽高非负；`scale(0)` 对应轴宽高为零、节点不可见且不可命中；负缩放按轴反射并归一化边界。
- `clip_rect` 使用缩放后的祖先最终边框盒逐层求交；`overflow-clip-margin` 先扩展本地裁剪几何，再随节点与祖先缩放；显示列表与命中测试仅消费同一份最终 `LayoutNode` 几何和 `stacking_order`。
- 保持 `Scale` 与 `Translate` 一样参与包含块候选与原子层叠上下文，包含块求解使用未缩放布局几何；CPU/GPU 继续消费同一 `DisplayList`，不增加通用 `Affine` 绘制命令。
- 更新 1.14 受影响的 14 个能力规格至 `1.15`，补充宏、样式、布局、裁剪、滚动、粘性、定位、层叠、树查询、交互运行时、数值安全、确定性与双后端测试，并更新语言、几何、架构、蓝图与验证文档。

明确不纳入本轮：`rotate`、`skew`、多函数 `transform` 列表、百分比/`calc` transform、三维变换、非轴对齐矩阵、`transform-origin` 关键字/百分比、边框宽度/圆角半径/文本/描边各向异性缩放、`clip-path`、完整 CSS 包含块/变换规则、grid、文本测量、增量布局、运行期 CSS 解析器、新 crate/第三方依赖、反向依赖、`unsafe`、JIT 与 tracing GC。

## Capabilities

### New Capabilities

- `layout-transform-scale-origin`: 定义 `Scale`、`transform_origin` 的公开 API、编译期语法、原点解析、轴对齐缩放组合、传播与归一化、裁剪/命中、数值安全、布局不变量和 `1.15` 验证证据。

### Modified Capabilities

- `layout-transform-containment`: 将 `scale` 纳入有效 transform 候选与原子层叠上下文，明确包含块仍使用未缩放布局几何。
- `layout-transform-translate`: 将 `translate` 与 `scale` 统一为受限静态 transform 子集，保持 `translate` 不受原点影响并更新传播、裁剪、数值边界。
- `layout-stacking-contexts`: 有效 `scale`（包括零缩放和负缩放）与有效 `translate` 同样建立层叠上下文，保持先序基线、原子排序和布局不变量。
- `layout-fixed-positioning`: 固定边界与几何传播消费缩放后结果；无有效 transform 祖先时仍重置祖先缩放链，有候选祖先时按缩放后的祖先包含块路径求交裁剪。
- `layout-absolute-positioning`: 绝对包含块继续采用最近定位/有效 transform 祖先的未缩放 `content_box`，最终视觉几何消费祖先缩放链。
- `layout-relative-positioning`: 相对偏移先进入未缩放视觉位置，再受自身缩放与祖先缩放链影响，不回写正常流或包含块输入。
- `layout-overflow-clipping`、`layout-overflow-clip`、`layout-per-axis-overflow`: 裁剪盒与 `overflow-clip-margin` 按缩放后的最终边框和本地先扩展再缩放规则合成唯一 `clip_rect`。
- `layout-scroll-container`、`layout-sticky-positioning`: 滚动范围/偏移与粘性求解输入保持未缩放，滚动与粘性视觉位移在最终变换链中按固定顺序消费。
- `layout-tree-foundation`: 布局树公开新增字段与归一化最终几何，显示列表和命中共享缩放/原点结果。
- `compile-time-language`: `style!` 增加 `scale(...)` 与 `transform-origin` 静态语法与诊断，保持无运行期解析器。
- `headless-interaction-runtime`: 指针命中、焦点可见性与重放统一消费缩放/负缩放/零缩放后的最终几何。

## Impact

- `rgui-lang`: 扩展 `Transform`、`Style`、`LayoutNode` 与布局最终视觉阶段；保持既有布局入口、五变体定位/溢出、`Clip`、`ScrollOffset` 与 `ZIndex` 兼容。
- `rgui-macros`: 扩展 `style!` 声明解析与编译期诊断，不新增运行期解析路径。
- `rgui-runtime` 与双后端: 继续消费同一最终布局树与 `DisplayList`，不增加独立仿射命令或后端分支。
- 测试与文档: 新增宏/样式/缩放传播/原点/负零缩放/裁剪边距/定位/滚动/粘性/层叠/查询/交互/数值和 CPU/GPU 测试；更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.15`。
