# Design

## Context

版本 `1.13` 的静态 `transform: translate(...)` 只修改最终视觉几何，不创建层叠上下文或定位包含块。随着显式零平移、层叠上下文原子性和固定定位隔离规则组合出现，系统需要明确有效的 `Style.transform` 如何影响包含块与层叠结构，同时避免把 `translate` 写回正常流求解或让 `Auto` 上下文中的后代逃逸排序。

本轮以 `Style.transform.is_some()` 作为唯一有效性判据，在布局遍历中把原始样式信息与几何求解分离：正常流、尺寸、flex、margin、padding、节点关系和滚动/粘性输入保持原有计算；包含块候选、层叠上下文判定和最终视觉累计/裁剪消费新的上下文信息。输出仍为单一 `DisplayList`，CPU/GPU 不引入第二套布局语义。

## Goals / Non-Goals

**Goals:**

- 明确缺省 `transform: None` 与显式 `translate(0, 0)` 的不同语义：后者仍作为有效 `transform` 触发层叠上下文和包含块候选。
- 让根节点始终为层叠上下文，非根节点在显式整数 `z-index` 或有效 `Style.transform` 时建立上下文；修正 `Auto` 上下文原子性，使内部节点不逃逸到外层排序。
- 让有效 `transform` 祖先进入绝对定位包含块候选，并让固定定位在存在最近有效 `transform` 祖先时使用其 `content_box`，不存在时维持视口包含块和原有隔离规则。
- 保持所有包含块为 `content_box`，`transform` 不改变正常流、尺寸、flex、margin、padding、树身份、`source_path`、`z_index`、滚动范围/偏移与粘性求解输入。
- 统一裁剪、可见性、显示列表与命中测试的最终几何消费，保证确定、有限、无 panic 与 CPU/GPU 一致，并将文档更新至 `1.14`。

**Non-Goals:**

- 不实现新的 `transform` 函数、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc`、三维变换或完整 CSS transform 规范。
- 不改变五变体 `Position`/`Overflow` 的公开 API、不引入新的布局入口签名或新 crate/依赖。
- 不实现 grid、文本测量、增量布局、`clip-path`、运行期 CSS 解析器、JIT、tracing GC、`unsafe` 或反向依赖。

## Decisions

### 1. 有效 `transform` 判定与原始样式传递

系统 SHALL 使用 `Style.transform.is_some()` 判断有效 `transform`，包括 `Transform::Translate { x: 0.0, y: 0.0 }`。布局遍历 SHALL 在原始 `Style` 上读取该事实，并把最近有效 `transform` 祖先信息向子树传递；不得用 `LayoutNode.translate == (0.0, 0.0)` 推断 `transform` 缺省。`LayoutNode.translate` 仍只记录自身归一化平移，公开字段与查询兼容。

### 2. 层叠上下文与 `Auto` 原子化

根节点始终为层叠上下文；非根节点在 `z_index` 为 `ZIndex::Integer(_)` 或有效 `Style.transform` 时建立上下文。仅由有效 `transform` 触发且 `z_index == ZIndex::Auto` 的上下文 SHALL 留在正常流组，但作为原子上下文整体参与父层排序，内部负/正常/正分组只在该上下文内部排序，不向外层收集或逃逸。`apply_stacking_order` 必须把 `stacking_context == true` 的 `Auto` 节点当作原子边界；显式整数上下文的既有原子性、源树先序和负/正常/正分组顺序不变。

### 3. 绝对与固定包含块

绝对包含块候选祖先为归一化 `Position != Static` 或具有有效 `transform` 的祖先，取最近候选祖先的 `content_box`；候选节点自身的 `transform` 不使其成为自己的包含块。固定定位在存在最近有效 `transform` 祖先时，以该祖先的 `content_box` 为求解包含块，并沿用该包含块内的视觉累计与裁剪；不存在有效 `transform` 祖先时继续使用目标视口包含块并在固定边界重置祖先滚动、相对/粘性视觉位移、继承 `translate` 和裁剪基准。根节点自身具有有效 `transform` 时也作为其后代的候选；固定节点自身具有有效 `transform` 时成为其内部后代的候选。

### 4. 固定条件隔离与最终视觉

固定节点只在不存在有效 `transform` 祖先时执行视口隔离重置。存在有效 `transform` 祖先时，固定节点不再无条件重置该祖先及其内部路径的视觉累计和裁剪基准，其最终 `border_box`/`content_box` 与有效 `clip_rect` 按普通过程累计祖先滚动、相对、粘性、`translate` 和祖先裁剪后参与可见性、显示与命中。固定节点始终脱离正常流；其自身有效 `transform` 对其后代成为包含块候选，嵌套固定节点按最近候选重复判定。所有包含块仍使用 `content_box`，不迁移到 padding box。

### 5. 不变量、数值与后端

有效 `transform` SHALL 不改变正常流、尺寸、flex、margin、padding、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围、滚动偏移或粘性求解输入。所有累计使用 `f64` 中间精度、既有归一化/钳制与 `MAX_LAYOUT_EXTENT`，公开值保持有限、负零归零、宽高非负；重复布局逐项确定。CPU 与 GPU SHALL 只消费同一 `DisplayList` 并在既有容差内一致。

### 6. 测试、文档与治理

实现必须覆盖：原始样式零平移判定、层叠上下文与 `Auto` 原子性、绝对/固定 `content_box`、根与节点自身 `transform` 候选、条件固定隔离、裁剪/可见性/显示/命中、正常流/滚动/粘性不变量、非有限数值、确定性及 CPU/GPU。实现后更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档至 `1.14`；首次修改 Rust 源前加载 ECC `rust-patterns` 与 `rust-testing`，完成后执行代码审查、安全审查与完整质量门禁。

## Risks / Trade-offs

- [将 `translate(0, 0)` 视为有效 `transform` 会改变旧层叠结果] -> 在 delta 规格、测试与文档中显式区分 `None` 与零平移，避免以几何零值代替样式存在性。
- [`Auto` 上下文仍被当作非原子节点会造成后代逃逸] -> 用 `stacking_context` 作为排序边界而非仅判断 `ZIndex::Integer`，并加入负/正后代跨层测试。
- [固定节点条件隔离容易在多层 transform 祖先和嵌套固定间泄漏] -> 在布局遍历中传递最近有效 `transform` 祖先，分别测试有/无候选祖先、根候选、自身候选与嵌套固定。
- [包含块切换误写回正常流或滚动/粘性输入] -> 保持求解输入与最终视觉/包含块候选分层，并以不变量测试锁定。
- [文档继续保留 1.13 的旧边界导致验收冲突] -> 所有受影响能力规格与文档证据统一更新到 `1.14`，明确剩余非目标。
