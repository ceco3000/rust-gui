# Change: 建立布局约束与单行弹性分配基础

## Why

当前布局引擎已经具备独立的 `LayoutTree`、可查询几何、视口裁剪和命中测试闭环，但布局规则仍停留在固定像素尺寸与简单的无收缩行/列排布：子节点没有外边距，无法声明最小/最大尺寸，也不能按剩余空间增长、收缩或对齐。真实界面中的工具栏、按钮组、侧栏与内容区已经需要这些基本约束，而当前 API 只能靠预先写死坐标绕过。

蓝图第 6.4 节要求完整 flex 与盒模型约束。本轮不尝试一次补齐完整布局系统，而是沿当前 `rgui-lang` 布局管线交付下一个可验证子集：像素 `margin`、`min-width`/`max-width`/`min-height`/`max-height`、`flex-grow`/`flex-shrink`/`flex-basis`、`justify-content` 与 `align-items`。所有新属性缺省时必须保持现有布局坐标、显示列表、命中测试、CPU/GPU 像素与组件行为完全兼容。

## What Changes

- 扩展公开 `Style` 模型以及 `style!` 编译期解析器，加入统一四边像素 `margin`、四个 `min/max` 尺寸约束、`flex-grow`/`flex-shrink`/`flex-basis`、`justify-content` 与 `align-items`。新增类型化枚举 `FlexBasis`、`JustifyContent`、`AlignItems`；宏继续只接受静态合法子集，非法关键字、负数、百分比、`calc()` 与未知属性在编译期失败。
- 在 `rgui-lang/src/layout.rs` 建立确定性的约束求解：`margin` 占用边框盒外侧空间并参与自由空间计算；`min/max` 对主轴与交叉轴尺寸钳制，冲突时 `min` 优先；根节点与普通布局节点采用一致的尺寸约束。
- 实现单行 flex 主轴分配：`flex-basis: auto` 按显式主轴尺寸或固有尺寸取基础值，显式像素 `flex-basis` 覆盖主轴尺寸；正自由空间按 `flex-grow` 加权增长，负自由空间仅对显式 `flex-shrink` 大于零的子项按缩放权重收缩；尺寸命中 `min/max` 后冻结并把剩余自由空间继续分配给未冻结项。为兼容当前“允许溢出、不自动收缩”的行为，`flex-shrink` 缺省值为 `0`，显式设置后才启用收缩。
- 实现 `justify-content` 的 `flex-start`、`flex-end`、`center`、`space-between`、`space-around`、`space-evenly`，在主轴上按最终自由空间放置子项；实现 `align-items` 的 `stretch`、`flex-start`、`flex-end`、`center`，其中 `stretch` 为缺省值并只拉伸未显式设置交叉轴尺寸的子项。
- 延续现有数值安全边界：程序化样式传入的负数或非有限长度与权重按 `0.0` 归一化，极大有限值钳制到当前 `MAX_LAYOUT_EXTENT`，所有和、差、乘、比例分配使用受控有限运算，保证布局矩形坐标有限、宽高非负、约束与分配循环必然终止。
- 保持布局树作为唯一几何真值：`padding` 仍只在边框盒内部收缩为 `content_box`，`border_width` 仍不参与布局计算，`clip_rect` 仍为视口；显示列表与命中测试继续只消费同一份树，不新增父容器溢出裁剪。
- 更新 `rgui-lang` 与 `rgui-macros` 的通过/失败测试、布局集成测试、组件与垂直切片回归、布局/语言/架构/验证文档以及蓝图第 6.1 与 6.4 节的成熟度和差距说明。只有实际验证通过后才允许同步规格。

明确不纳入本轮：百分比与相对单位、换行（`flex-wrap`）、`grid`、绝对/固定/粘性定位、`overflow` 与滚动、嵌套裁剪、RTL/逻辑属性、宽高比、文本或图片固有尺寸、`order`/`align-self`/`align-content`、增量布局、跨修订稳定节点身份、像素网格取整、窗口平台集成、运行期解析器、JIT、GC 或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-constraints-flex`: 定义像素外边距、主轴/交叉轴尺寸约束、单行 flex 的增长/收缩/基准尺寸求解、主轴分布、交叉轴对齐，以及在现有布局树、绘制、命中与编译期样式子集中保持兼容和数值安全的契约。

### Modified Capabilities

无。现有 `layout-tree-foundation` 的布局树结构、视口裁剪、层叠顺序、半开命中与非法值有限性保证继续成立；本轮只扩展送入布局求解的样式属性与几何结果，不改变显示列表或命中 API 契约。

## Impact

- `rgui-lang`: `style.rs` 扩展 `Style` 与公开枚举，`lib.rs` 重导出新类型；`layout.rs` 增加约束、固有尺寸、单行 flex 分配与对齐求解。不改变 `compute_layout`、`LayoutTree`、`display_list`、`hit_test`、`build_display_list` 签名。
- `rgui-macros`: 扩展 `StyleSpec`、声明解析和 `expand_style`，继续生成现有 `rgui_lang::Style` 字面量；不改变宏调用形式或引入运行期解析。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、组件与 `rgui-vertical-slice`: 不新增布局逻辑。CPU/GPU 继续消费同一显示列表，组件与垂直切片通过回归测试确认默认布局和像素输出不变。
- 测试与文档: 新增宏通过与失败样例、约束/flex/对齐/数值边界测试以及默认行为回归；更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`。
- 依赖与安全治理: workspace 仍为 11 个 package，不增加第三方依赖、反向依赖、`unsafe`、运行期解释器、JIT 或 tracing GC；组件 DAG 与渲染后端隔离保持不变。
