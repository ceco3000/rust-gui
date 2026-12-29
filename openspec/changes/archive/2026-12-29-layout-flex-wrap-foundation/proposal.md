# Change: 建立多行弹性布局（flex-wrap）基础

## Why

当前布局引擎在 `layout-constraints-flex` 之后已经支持 `margin`、`min/max`、单行 flex 的增长/收缩与主轴/交叉轴对齐，但所有子项都强制排在同一行或同一列：没有换行与多行行间分布，也无法让单个子项独立覆盖交叉轴对齐或按 `order` 调整视觉顺序。真实界面中的标签流、卡片网格、响应式工具栏与多列内容区在主轴空间受限时需要按行换行并独立分配每行空间；框架若只能单行排布，只能靠手工计算坐标或拆成固定容器绕过。

蓝图第 6.4 节要求完整 flex 与几何闭环。本轮不尝试一次补齐完整布局系统，而是在现有 `rgui-lang` 布局管线与单行 flex 求解上交付下一个可验证子集：`flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、`align-content`、`align-self` 与 `order`，并保持统一 `gap` 同时作为主轴项间距与行间距。所有新属性缺省时必须保持现有布局坐标、显示列表、命中测试、CPU/GPU 像素与组件行为完全兼容。

## What Changes

- 扩展公开 `Style` 模型与 `style!` 编译期解析器，新增 `FlexWrap`、`AlignContent`、`AlignSelf` 枚举和 `flex_wrap`、`align_content`、`align_self`、`order` 字段；`order` 支持有符号十进制整数，其余关键字保持静态白名单，非法值继续在编译期失败。
- 扩展 `rgui-lang/src/layout.rs` 的 flex 求解：按 `order` 稳定排序决定定位顺序，按初始外框主轴尺寸与 `gap` 进行行分组；每行独立执行现有 grow/shrink 与 `justify-content` 求解；行盒按行内最大外框交叉尺寸确定并由 `align-content` 分布或拉伸；行内按 `align-self`（回退 `align-items`）交叉对齐；`wrap-reverse` 反转行堆叠与交叉轴对齐方向。
- 保持缺省兼容：`flex-wrap: nowrap` 沿用现有单行路径并忽略 `align-content`；当所有子项 `order` 为 `0` 且 `align-self` 为 `auto` 时，默认几何与旧实现逐项一致。
- 保持 `LayoutTree` 为唯一几何真值：`order` 只改变视觉定位顺序，不改变 `children`、`stacking_order`、`source_path` 与节点插入顺序；`clip_rect` 仍为视口，显示列表与命中测试继续共享同一份 `border_box`。
- 延续数值安全边界：行分组、行内主轴分配、行间分布与负自由空间回退均使用受控有限运算；空子项、超宽单项、零尺寸容器、极端 `order` 与巨大 `gap` 必须确定终止并产生有限非负尺寸结果。
- 更新宏通过/失败测试、布局集成测试、样式级联测试、组件/垂直切片回归、语言与布局文档、蓝图第 6.1 与 6.4 节以及验证记录。只有实际验证通过后才允许同步规格。

明确不纳入本轮：百分比、`em`/`rem`/`calc()`、`auto` margin/约束、独立的 `row-gap`/`column-gap` 属性、`grid`、绝对/固定/粘性定位、`overflow` 与滚动、嵌套裁剪、`z-index`、RTL/逻辑属性、宽高比、文本/图片固有尺寸、基于换行的固有尺寸推断、增量布局、稳定节点身份、像素网格取整、窗口平台集成、运行期解析器、JIT、GC 或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-flex-wrap`: 定义 `flex-wrap` 换行分组、每行独立主轴弹性求解、`align-content` 行间分布与拉伸、`align-self` 子项交叉对齐、`order` 稳定重排与 `wrap-reverse` 交叉轴反转的契约，以及在现有布局树、绘制、命中与编译期样式子集中的兼容和数值安全边界。

### Modified Capabilities

无。现有 `layout-constraints-flex` 的像素约束、单行 flex 分配与对齐继续成立；本轮在缺省新属性时保持其结果，在显式声明新属性时扩展多行语义。

## Impact

- `rgui-lang`: `style.rs` 扩展 `Style` 与公开枚举，`lib.rs` 重导出新类型；`layout.rs` 增加 `order` 排序、换行分组、多行行盒与 `align-self`/`align-content`/`wrap-reverse` 求解。不改变 `compute_layout`、`LayoutTree`、`display_list`、`hit_test`、`build_display_list` 签名。
- `rgui-macros`: 扩展 `StyleSpec`、声明解析与 `expand_style`，继续生成现有 `rgui_lang::Style` 字面量；不改变宏调用形式或引入运行期解析。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、组件与 `rgui-vertical-slice`: 不新增布局逻辑。CPU/GPU 继续消费同一显示列表，组件与垂直切片通过回归测试与示例确认默认布局、像素输出与多行视口渲染一致。
- 文档与测试: 新增宏通过与失败样例、级联、排序、换行、行分布、对齐与数值边界测试；更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`。
- 依赖与安全治理: workspace 仍为 11 个 package，不增加第三方依赖、反向依赖、`unsafe`、运行期解释器、JIT 或 tracing GC；组件 DAG 与渲染后端隔离保持不变。
