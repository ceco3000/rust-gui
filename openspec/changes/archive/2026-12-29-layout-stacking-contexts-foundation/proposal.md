# Change: 建立 z-index 与层叠上下文基础

## Why

当前布局系统已经具备独立 `LayoutTree`、像素兼容盒模型、多行 flex、`overflow: hidden` 裁剪与嵌套裁剪区、共享显示列表和命中测试。但节点的 `stacking_order` 仍固定等于建树先序，样式层没有 `z-index`，因此无法表达“覆盖顺序不由树顺序决定”的基础层叠需求：后声明节点不能通过负数下移，先声明节点也不能通过正数上移，更不存在把子树作为原子图层参与排序的层叠上下文。

蓝图第 6.4 节把 `z-index`/层叠上下文列在布局与几何查询的未完成能力中。本轮不试图一次实现定位或完整 CSS 绘制顺序，而是在现有树、裁剪与命中链路上交付下一组独立、可验证的基础契约：公开 `ZIndex` 类型与 `Style.z_index`、`style!` 静态语法、根与显式整数节点的层叠上下文、按负/正常/正分组且上下文原子化的最终 `stacking_order`，以及显示列表与命中测试对同一最终顺序的共享。缺省无 `z-index` 时，现有几何、裁剪、显示列表、命中、组件与 CPU/GPU 像素基线必须完全保持。

## What Changes

- 在 `rgui_lang` 公开新增 `ZIndex::{Auto, Integer(i32)}` 并由根模块重导出；在 `Style` 新增 `z_index: Option<ZIndex>`，缺省 `None`，保持 `Default + Clone + PartialEq`。
- 保持 `Style::apply_over` 逐字段级联：显式 `Some(ZIndex::Auto)` 可覆盖旧整数，`Some(ZIndex::Integer(_))` 可覆盖旧 `Auto`，`None` 保留前值，且不影响其他样式字段。
- 扩展 `style!` 编译期静态语法：接受 `z-index: auto` 与可选 `+`/`-` 的 `i32` 十进制整数；非法值在编译期失败并给出 `z-index` 语义诊断，不引入运行期解析。
- 定义层叠上下文：根节点始终是根层叠上下文；根本身之外的节点仅在解析为显式 `ZIndex::Integer(_)`（包括负整数、`0` 与正整数）时创建独立层叠上下文，`ZIndex::Auto` 不创建。根节点的 `z-index` 不向上逃逸，也不改变父级排序。
- 在 `LayoutNode` 公开归一化后的 `z_index: ZIndex` 与 `stacking_context: bool`，用于查询节点有效层叠值和上下文资格；不改变节点 ID、父子关系与来源路径。
- 定义最终 `stacking_order`：每个层叠上下文先绘制上下文节点自身，再按“负整数子上下文 → 正常流（`Auto` 与 `Integer(0)`）→ 正整数子上下文”排序；负/正整数组按 `z-index` 升序、同值按节点先序，正常流统一按节点先序。显式整数节点作为原子层整体参与最近祖先上下文排序，内部后代不得逃逸；`Auto` 节点不阻断外层排序，其显式整数后代参与最近祖先上下文分组。
- 明确 `z-index` 只影响最终 `stacking_order` 及其决定的绘制/命中顺序，不改变布局几何、裁剪区、可见性、父子关系、来源路径、节点 ID、flex `order` 或布局求解。
- 保持 `LayoutTree::display_list` 与 `LayoutTree::hit_test` 消费同一份最终 `stacking_order`：显示列表升序绘制可见节点，命中测试降序检查可见节点。
- 覆盖公开类型/级联/宏通过失败/根与显式上下文/三组排序/同值稳定/原子性与不逃逸/几何裁剪不变/显示与命中一致/缺省兼容/CPU-GPU 一致性测试，并更新语言、布局、架构、蓝图第 6.1/6.4 节与验证文档。

明确不纳入本轮：绝对/固定/粘性定位、滚动偏移与滚动条、分轴 `overflow`、完整 CSS 绘制阶段与 z-index 规则、`isolation`、`opacity` 分组、`transform`/`filter`/`mix-blend-mode`、伪元素、grid、文本与图片固有尺寸、增量布局、稳定节点身份、输入路由与焦点系统；不引入运行期 CSS/HTML/JS 解析器、JIT、tracing GC、`unsafe` 或新第三方依赖。

## Capabilities

### New Capabilities

- `layout-stacking-contexts`: 定义 `ZIndex` 类型与 `Style.z_index` 级联、`style!` 静态语法与诊断、根与显式整数的层叠上下文判断、负/正常/正三组排序与稳定先序、上下文原子性与不逃逸、`LayoutNode` 可查询元数据、布局/裁剪不变量，以及显示列表与命中测试共享最终排序的契约。

### Modified Capabilities

- `layout-tree-foundation`: 修订“有效裁剪、可见性与层叠顺序由布局树统一表达”要求，使 `stacking_order` 在缺省无 `z-index` 时保持原建树先序，并在存在显式 `z-index` 时由层叠上下文分组排序统一决定，同时保留现有视口/隐藏祖先裁剪与可见性规则。

## Impact

- `rgui-lang`: `style.rs` 新增 `ZIndex` 与 `Style.z_index` 并更新级联；`lib.rs` 重导出 `ZIndex`；`layout.rs` 归一化 `z-index`、在 `LayoutNode` 写入 `z_index`/`stacking_context`，并在建树后按层叠上下文计算最终 `stacking_order`；`compute_layout`、`LayoutTree` 公共入口与显示列表/命中签名保持不变。
- `rgui-macros`: 扩展 `StyleSpec`、属性分派与宏展开以支持 `z-index: auto` 与有符号 `i32`，并为非法值提供编译期诊断；不引入运行期解析。
- 测试与组件: 新增样式模型、宏通过/失败、布局层叠、命中与双后端渲染测试；现有缺省样式、`320 x 200` 场景、溢出裁剪与 CPU/GPU 像素基线不得发生回归。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`；依赖 DAG、组件边界与安全红线保持不变。
