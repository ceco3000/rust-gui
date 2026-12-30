# Change: 建立有效 transform 的包含块与层叠上下文基础

## Why

版本 `1.13` 已提供受限静态 `transform: translate(...)`，但其语义只影响最终视觉几何：`transform` 不创建层叠上下文，也不参与绝对或固定定位包含块选择，固定节点始终以视口为包含块并重置祖先视觉累计与裁剪。该行为与已有 `StackingContext`、定位包含块和固定隔离模型之间缺少明确的 1.14 组合边界，并且层级排序没有把有效 `translate(0, 0)` 与缺省 `transform` 区分开。

本轮在不扩展 `transform` 语法、不改变正常流求解与滚动/粘性输入的前提下，补齐有效 `Style.transform` 的包含块与层叠上下文语义：非根节点的有效 `transform` 在 `z-index: auto` 下也建立原子层叠上下文；有效 `transform` 祖先成为绝对与固定定位的包含块候选；固定节点仅在不存在有效 `transform` 祖先时保留视口包含块与既有隔离规则。明确区分缺省 `transform: None` 与显式 `translate(0, 0)`，并让 CPU/GPU 继续消费同一 `DisplayList`。

## What Changes

- 将“有效 `transform`”严格定义为 `Style.transform.is_some()`，包括显式 `Transform::Translate { x: 0.0, y: 0.0 }`；布局内部不得仅凭 `LayoutNode.translate == (0, 0)` 判断是否存在有效 `transform`，必须在遍历原始样式时传递最近有效 `transform` 祖先信息。
- 根节点始终建立层叠上下文；非根节点在归一化 `z_index` 为 `ZIndex::Integer(_)` 或存在有效 `Style.transform` 时建立独立层叠上下文。由有效 `transform` 建立的 `ZIndex::Auto` 上下文 SHALL 作为正常流组中的原子上下文，其内部节点不得逃逸到外层上下文重新排序，并修正当前 `apply_stacking_order` 将 `Auto` 上下文视为非原子的问题。
- 绝对定位包含块候选祖先统一为归一化 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先；仍取最近候选祖先的 `content_box`，不迁移到 padding box，候选节点自身不因自己的 `transform` 成为自己的包含块。
- 固定定位存在最近有效 `transform` 祖先时，以该祖先的 `content_box` 为包含块，不再无条件是视为目标视口并重置祖先视觉累计和裁剪；不存在有效 `transform` 祖先时继续以目标视口为包含块并保持 `1.13` 的隔离规则。根节点或固定节点自身存在有效 `transform` 时，也作为其后代的包含块候选。
- 保持 `transform` 不改变正常流、尺寸、flex、margin、padding、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围、滚动偏移或粘性求解输入；仅改变包含块选择、层叠上下文判定、原子排序以及既定的最终视觉累计与裁剪。
- 更新 `layout-transform-translate`、`layout-stacking-contexts`、`layout-fixed-positioning`、`layout-absolute-positioning` 以及溢出、滚动、粘性、相对定位、布局树、语言与交互运行时的规格，移除“`transform` 不创建包含块或层叠上下文”“固定始终视口隔离”“零平移与缺省完全一致”等过期表述。
- 补充测试与文档：覆盖原始 `Style.transform` 有效性传递、零平移差异、`Auto` 原子上下文、绝对/固定包含块 `content_box`、根/自身 `transform` 候选、裁剪与层叠排序、数值安全、重复布局确定性与 CPU/GPU 一致性，并更新语言、几何、架构、蓝图与验证文档至版本 `1.14`。

明确不纳入本轮：`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 变换、三维变换、完整 CSS 包含块规则、`clip-path`、grid、文本测量、增量布局、运行期 CSS 解析器、新 crate/第三方依赖、反向依赖、`unsafe`、JIT 与 tracing GC。

## Capabilities

### New Capabilities

- `layout-transform-containment`: 定义有效 `Style.transform` 判定、层叠上下文与 `Auto` 原子化、绝对/固定包含块候选及其 `content_box` 语义、固定节点条件隔离、视觉累计与裁剪边界、布局不变量、数值安全和 `1.14` 验证证据。

### Modified Capabilities

- `layout-transform-translate`: 将有效 `transform` 从只影响最终视觉几何扩展到同时参与层叠上下文与定位包含块，同时保持正常流、滚动、粘性和布局求解不变量；更新固定边界语义与版本边界。
- `layout-stacking-contexts`: 让有效 `Style.transform` 建立层叠上下文，`Auto` 上下文原子化，明确 `translate(0, 0)` 与缺省 `transform` 的差异并更新文档边界。
- `layout-fixed-positioning`: 将固定包含块改为“最近有效 `transform` 祖先存在时取其 `content_box`，否则取目标视口”，并调整视觉累计、裁剪、嵌套固定与层叠说明。
- `layout-absolute-positioning`: 将有效 `transform` 祖先纳入绝对包含块候选，保持最近定位祖先判定顺序与 `content_box`，更新固定嵌套和层叠组合。
- `layout-overflow-clipping`、`layout-overflow-clip`、`layout-per-axis-overflow`、`layout-scroll-container`、`layout-sticky-positioning`、`layout-relative-positioning`、`layout-tree-foundation`、`compile-time-language` 与 `headless-interaction-runtime`: 更新与有效 `transform` 包含块、固定条件隔离、`Auto` 层叠原子性、最终几何及版本 `1.14` 相关的条款和验证边界。

## Impact

- `rgui-lang`: 布局内部样式遍历需要保留并传递原始 `Style.transform` 的有效性，区分 `None` 与显式零平移；`LayoutNode` 公开字段与布局入口签名保持兼容。
- `rgui-runtime`: 消费布局树最终几何与 `stacking_order`，无需重新解析 `transform` 或重算包含块/裁剪。
- 测试与文档: 扩展宏/样式、层叠、绝对/固定、裁剪、滚动、粘性、布局树、显示/命中与双后端测试；更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.14`。
