# Change: 建立盒模型、独立间距与百分比长度基础

## Why

当前布局系统已经具备 `LayoutTree` 几何真值、统一 `margin`/`padding`、像素 `min/max`、单行与多行 flex、`align-content`、`align-self` 与 `order`，但尺寸与间距仍受两项基础限制：`width`/`height`/`min/max`/`gap` 只能表达像素值，并且单一 `gap` 同时承担主轴项间距与行盒交叉间距。框架无法用相对父容器的百分比声明尺寸，也无法分别控制行距和列距；设置 `padding` 时也不能明确区分显式宽高定义的是边框盒还是内容盒。

蓝图第 6.4 节要求最终覆盖盒模型（`margin`/`padding`/`border`/`box-sizing`）与百分比尺寸。本轮不尝试一次完成完整布局系统，而是在现有像素布局和 `LayoutTree` 共享几何之上交付下一组独立、可验证的基础契约：`box-sizing`、`Length` 百分比尺寸、独立 `row-gap`/`column-gap` 及 `gap` 回退语义。所有缺省路径必须保持现有像素布局坐标、显示列表、命中、组件与 CPU/GPU 像素基线不变。

## What Changes

- 在 `rgui_lang` 公开新增 `Length::{Px(f32), Percent(f32)}` 与 `BoxSizing::{BorderBox, ContentBox}`，并通过 `rgui_lang` 根模块重导出。
- 将 `Style` 的 `gap`、`width`、`height`、`min_width`、`max_width`、`min_height`、`max_height` 改为 `Option<Length>`；新增 `row_gap: Option<Length>`、`column_gap: Option<Length>` 与 `box_sizing: Option<BoxSizing>`。`padding`、`margin`、`border_width`、`border_radius` 继续保持 `Option<f32>`，`flex_basis` 继续保持 `Option<FlexBasis>`。这是程序化构造 `Style` 的公开 API 迁移：Rust 调用方需要以 `Length::Px(...)` 表达旧尺寸；`style!` 中的裸数字与 `px` 语法保持兼容。
- 保持 `Style::apply_over` 逐字段级联：显式 `Some(...)` 覆盖前值，`None` 保留前值，`gap` 与 `row_gap`/`column_gap` 互不清除；布局解析时具体轴间距优先，未声明时回退到 `gap`。
- 扩展 `style!` 编译期静态语法：`box-sizing` 接受 `border-box` 与 `content-box`；`width`、`height`、`min-width`、`max-width`、`min-height`、`max-height`、`gap`、`row-gap`、`column-gap` 接受既有裸数字/`px` 像素值以及非负 ASCII 十进制百分比如 `50%`。`padding`、`margin`、`flex-basis`、`border-width`、`border-radius` 的百分比声明继续在编译期拒绝。宏仍直接展开为公开 Rust 类型，不引入运行期解析。
- 定义百分比长度解析：尺寸与约束的百分比相对包含块同一物理轴的内容盒，根节点相对目标视口；`row-gap` 百分比相对容器内容高度，`column-gap` 百分比相对容器内容宽度，`gap` 百分比按对应物理轴解析。在无确定包含块尺寸的固有尺寸测量阶段，百分比宽高、百分比 `min-*` 与百分比间距贡献按 `0` 处理，百分比 `max-*` 不施加约束。
- 定义 `box-sizing`：缺省 `BorderBox` 保持现有行为；`ContentBox` 时显式 `width`/`height` 先定义内容盒，再以 `2 * padding` 得到边框盒。`min/max` 始终约束最终边框盒，自动尺寸仍由固有内容加 padding 得到边框盒；最终 `content_box` 通过既有 padding 内缩规则派生，不得越出边框盒。
- 将独立间距接入全部 flex 求解路径：行方向主轴使用 `column-gap`、折行行间使用 `row-gap`；列方向主轴使用 `row-gap`、折行行间使用 `column-gap`。行分组、每行 grow/shrink、`justify-content`、`align-content`、光标推进与端点规则均消费解析后的对应轴间距。
- 保持数值安全与确定性：负值、`NaN` 与无穷在解析前归一化为 `0`，百分比与像素相加/相乘使用受控中间精度并钳制到 `MAX_LAYOUT_EXTENT`；空容器、零尺寸包含块、超大百分比与过量 `padding` 均须有限终止，不 panic、不产生负宽高或非有限坐标。
- 保持 `LayoutTree` 为唯一几何真值：最终 `border_box` 进入既有建树链路，`content_box`、`visible`、`clip_rect`、`stacking_order` 与 `source_path` 规则不变；`display_list` 与 `hit_test` 继续共享同一份几何，CPU/GPU 消费同一显示列表。
- 更新宏通过/失败测试、样式模型与级联测试、布局几何与数值边界测试、组件与垂直切片回归、语言/布局/架构文档、蓝图第 6.1 与 6.4 节及验证记录。只有实际验证通过后才允许同步规格与归档。

明确不纳入本轮：`auto` margin/约束、`calc()`、`em`/`rem`/视口单位、宽高比、基线对齐、wrap-aware 固有尺寸、`padding`/`margin`/`flex-basis` 的百分比、grid、绝对/固定/粘性定位、`overflow`/滚动、嵌套裁剪、`z-index`/层叠上下文、RTL/逻辑属性、文本与图片固有尺寸、增量布局、稳定节点身份、DPI 与像素网格取整、原生窗口集成、运行期 CSS/HTML/JS 解析器、JIT、tracing GC、`unsafe` 或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-box-model`: 定义公开长度与盒模型类型、`style!` 静态语法、百分比包含块解析、`box-sizing` 转换、独立 `row-gap`/`column-gap` 与 `gap` 回退、固有尺寸无包含块规则、数值安全以及布局树和渲染后端共享几何的契约。

### Modified Capabilities

- `layout-flex-wrap`: 将原有统一 `gap` 规则更新为解析后的主轴/交叉轴间距，明确 `row-gap`/`column-gap` 的物理轴映射、`gap` 回退、固有尺寸中的百分比处理与文档边界；保留既有换行、每行求解、`align-content`、`align-self`、`order` 与 `wrap-reverse` 语义。
- `layout-constraints-flex`: 更新 `style!` 长度值域、根尺寸与百分比包含块、固有尺寸、主轴基准、自由空间与 `justify-content` 规则，使四向 `min/max` 支持 `Length` 百分比，同时保持 `margin`/`flex-basis` 的像素与 `auto` 子集。
- `layout-tree-foundation`: 将当前仅像素盒模型的要求扩展为像素兼容的 `Length` 与 `box-sizing` 盒模型，并保持 `border_box`/`content_box`、共享几何与命中绘制不变量。

## Impact

- `rgui-lang`: `style.rs` 新增公开类型并调整 `Style` 长度字段；`lib.rs` 重导出 `Length` 与 `BoxSizing`；`layout.rs` 增加长度/百分比解析、`box-sizing` 转换、独立间距选择、包含块传递与固有尺寸无包含块规则。`compute_layout`、`LayoutTree`、`display_list`、`hit_test` 与 `build_display_list` 的公开签名保持不变。
- `rgui-macros`: 扩展 `StyleSpec`、声明分派与 `expand_style`，接受新静态值与百分比长度，拒绝非法值并继续生成公开枚举/结构体字面量；不引入运行期解析。
- 组件、`rgui-runtime`、`rgui-vertical-slice` 与现有测试: 直接构造 `Style` 长度字段的代码迁移到 `Length::Px`；`style!` 源码保持兼容。缺省几何与像素基线不得改变。
- 图形层: `rgui-graphics-core`、`rgui-graphics-cpu` 与 `rgui-graphics-gpu` 不新增布局逻辑；显示列表与 CPU/GPU 逐像素一致性继续作为兼容门禁。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`；workspace 依赖 DAG、组件边界与安全红线保持不变。
