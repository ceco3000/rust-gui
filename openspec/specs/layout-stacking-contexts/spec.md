# layout-stacking-contexts Specification

## Purpose
定义静态 `z-index` 与层叠上下文基础：公开 `ZIndex` 类型与 `Style.z_index` 级联，扩展 `style!` 编译期语法，明确根与显式整数节点创建层叠上下文、上下文内负/正常/正三组稳定排序、子上下文原子性与不逃逸、`LayoutNode` 可查询元数据，以及显示列表与命中测试共享最终 `stacking_order` 的契约。

## Requirements

### Requirement: ZIndex 类型与 Style 字段公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `ZIndex::{Auto, Integer(i32)}` 并由根模块重导出，`ZIndex` SHALL 支持 `Debug`、`Clone`、`Copy`、`PartialEq` 与 `Eq`。`Style` SHALL 新增 `z_index: Option<ZIndex>` 且缺省为 `None`，并继续保持 `Default + Clone + PartialEq`；`Style::apply_over` SHALL 使用 `other.z_index.or(self.z_index)` 逐字段覆盖。

#### Scenario: 从根模块构造与匹配 ZIndex

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `ZIndex`，并构造 `ZIndex::Auto`、`ZIndex::Integer(-1)`、`ZIndex::Integer(0)`、`ZIndex::Integer(1)` 及 `i32::MIN`/`i32::MAX`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default().z_index` 为 `None`

#### Scenario: 显式 Auto 与 Integer 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `z_index: Some(ZIndex::Integer(3))`，覆盖规则分别设置 `Some(ZIndex::Auto)`、`Some(ZIndex::Integer(-2))` 与 `None`，再反向以 `Some(ZIndex::Integer(5))` 覆盖基础 `Some(ZIndex::Auto)`
- **THEN** 显式 `Auto` 合并为 `Some(ZIndex::Auto)`，显式整数合并为对应 `Some(ZIndex::Integer(_))`，`None` 保留原值，且级联不改变其他样式字段

### Requirement: style! 编译期接受 z-index auto 与有符号整数

`style!` SHALL 在编译期接受 `z-index: auto` 与十进制有符号整数，分别展开为 `Some(rgui_lang::ZIndex::Auto)` 与 `Some(rgui_lang::ZIndex::Integer(_))`。整数 SHALL 允许可选的前导 `+` 或 `-`，后接一个或多个 ASCII 十进制数字，并完整落在 `i32` 范围内；`+0` 与 `-0` SHALL 归一化为 `ZIndex::Integer(0)`，允许前导零。同规则内重复声明 SHALL 以最后一次为准。宏 SHALL 直接展开公开枚举字面量，不得引入运行期解析。

#### Scenario: 展开合法 z-index 声明

- **WHEN** 在 `style!` 中分别声明 `z-index: auto`、`z-index: -1`、`z-index: 0`、`z-index: +10`、`z-index: -0`、`z-index: 007`、`z-index: -2147483648` 与 `z-index: 2147483647`，并在同一规则中连续声明两个合法值
- **THEN** 宏成功展开为对应的 `Some(ZIndex::...)` 字面量，`+0` 与 `-0` 展开为 `Integer(0)`，重复声明以最后一次为准

#### Scenario: 非法 z-index 值编译失败

- **WHEN** `style!` 收到 `z-index:`、`z-index: `、`z-index: 1.5`、`z-index: 1e2`、`z-index: 1px`、`z-index: 10%`、`z-index: 0x10`、`z-index: 1_000`、`z-index: + 1`、`z-index: AUTO`、`z-index: none`、`z-index: initial`、`z-index: inherit`、`z-index: unset`、`z-index: 2147483648` 或 `z-index: -2147483649` 之一
- **THEN** 编译失败并给出包含 `z-index` 语境的声明错误，不生成可执行样式规则

### Requirement: 层叠排序保持 CPU/GPU 一致与架构红线

含 `z-index`、层叠上下文、粘性位移与受限 `translate` 的场景 SHALL 继续产生单一 `DisplayList` 并被 CPU 与 GPU 后端共同消费，两个后端的目标尺寸、命令与重叠像素结果 SHALL 保持现有 CPU/GPU 一致性契约与容差。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 CSS/HTML/JS 解释器、JIT 或 tracing GC。

#### Scenario: 重叠 z-index 场景双后端一致

- **WHEN** 运行含负整数、正常流、正整数、嵌套层叠上下文、粘性视觉位移与受限 `translate` 的垂直切片或集成渲染场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的重叠像素结果，同时既有缺省场景基线不回归

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑仍向下无环，组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 层叠上下文内部按负、正常、正三组稳定排序与 Auto 原子化
每个层叠上下文 SHALL 在内部按负整数 `z-index`、正常流组、正整数 `z-index` 的顺序排列后代。同组同值成员 SHALL 按源树先序稳定决胜；有效 `transform` 的 `Auto` 上下文 SHALL 作为正常流组中的单个原子成员参与父上下文排序。显式整数子上下文 SHALL 按其整数所属组参与父级排序，内部成员顺序不泄漏到父级。

#### Scenario: 三组内部稳定排序

- **WHEN** 一个上下文包含负整数、正常流与正整数后代，其中同组存在相同 `z-index` 的多个兄弟
- **THEN** `stacking_order` 依次排列负组、正常组、正组，同组同值按源树先序稳定决胜，重复布局结果一致

#### Scenario: Auto transform 上下文在正常流组中排序

- **WHEN** 根节点下同时存在带有效 `transform` 的 `Auto` 节点、普通正常流节点、负整数节点与正整数节点
- **THEN** 有效 `transform` 的 `Auto` 节点整体位于正常流组，其内部排序不把它移动到负组或正组，也不改变外部兄弟的稳定先序

### Requirement: 子层叠上下文与 Auto 上下文均原子化且后代不逃逸
任何子层叠上下文 SHALL 作为父级排序的原子单元，父级 SHALL NOT 收集或重排其内部成员。仅由有效 `transform` 触发且 `z-index: auto` 的上下文 SHALL 与显式整数子上下文一样成为原子边界：其内部负整数、正常流与正整数后代只在内部排序，不得逃逸到外层与外部兄弟重新排序。`apply_stacking_order` SHALL 以 `stacking_context == true` 识别原子边界，而不是只检查显式整数 `z-index`。

#### Scenario: Auto transform 内部后不向外逃逸

- **WHEN** 带有效 `transform` 且 `z-index: auto` 的节点包含负整数和正整数后代，外层另有重叠兄弟节点
- **THEN** 这些内部后代只在该上下文内部按负、正常、正排序，不进入根上下文的负组或正组，外层兄弟不能插入原子上下文内部

#### Scenario: 嵌套整数上下文保持原子性

- **WHEN** 父子节点均具有显式整数 `z-index`，子上下文包含与父级兄弟冲突的内部负数或正数后代
- **THEN** 子上下文整体按父级可见的整数排序，内部后代不参与父级层叠分布，`stacking_order` 与旧基线一致

### Requirement: 根节点、显式整数或有效 transform/Scale 节点建立层叠上下文（版本 1.15）
根节点 SHALL 始终建立层叠上下文。非根节点在归一化 `z_index == ZIndex::Integer(_)` 或原始 `Style.transform.is_some()` 时建立上下文，后者包含 `Translate`、`Scale`、显式零值、负缩放和零缩放。仅设置 `Style.transform_origin`、`Position::Sticky` 或任意 `overflow` 不建立层叠上下文；缩放是否可见不改变上下文判定。

#### Scenario: 零缩放和负缩放建立上下文

- **WHEN** 两个 `z-index: auto` 非根节点分别声明 `scale(0)` 与 `scale(-2, 1)`，另一个只声明 `transform-origin`
- **THEN** 前两者 `stacking_context = true`，后者 `stacking_context = false`；三者 `z_index` 均保持 `Auto`

#### Scenario: 有效 Scale 与整数 z-index 组合

- **WHEN** 缩放节点同时声明整数 `z-index` 并与同值兄弟重叠
- **THEN** 上下文按该整数进入负/正常/正组，同值按源树先序，缩放不改变组别或决胜顺序

### Requirement: z-index 与有效 transform/Scale 不改变未缩放布局求解（版本 1.15）
`z_index` 与有效 Translate/Scale SHALL NOT 改变正常流、尺寸、flex、margin、padding、节点关系、`children` 顺序、`source_path`、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块或布局入口。缩放只改变最终视觉几何与裁剪，包含块仍取未缩放 `content_box`；`transform_origin` 单独存在不得改变层叠或布局。

#### Scenario: 缩放与层叠变化不扰动未缩放输入

- **WHEN** 仅修改节点的 `z-index`、`transform` 为 Scale 或改变 `transform_origin`
- **THEN** 正常流、布局尺寸、滚动/粘性求解输入和包含块逐项不变，层叠与最终缩放结果按规则更新

#### Scenario: 原点声明基线保持普通流

- **WHEN** 非根节点只添加 `transform-origin` 且无其他层叠上下文条件
- **THEN** 上下文、布局、滚动、粘性和树关系均与缺省一致

### Requirement: 显示列表与命中测试共享缩放后最终 stacking_order 与最终几何（版本 1.15）
`display_list` 与 `hit_test` SHALL 只消费最终 `stacking_order`、缩放/原点归一化后的 `border_box`/`content_box`、缩放祖先求交后的 `clip_rect` 与 `visible`。零缩放轴节点不可见且不可命中；负缩放按归一化覆盖区参与；裁剪边距按先本地扩展再缩放消费。两查询不得重新解析 transform/origin 或重算祖先链。

#### Scenario: 负缩放原子上下文内显示与命中一致

- **WHEN** 一个负缩放 `Auto` 原子上下文包含正负 z-index 后代与裁剪区，外层有重叠兄弟
- **THEN** 显示顺序与命中优先级共同遵循最终 `stacking_order`，覆盖区使用归一化缩放几何，内部后代不逃逸

#### Scenario: 零缩放节点不参与显示和命中

- **WHEN** 后代节点自身或父级具有零缩放轴
- **THEN** 对应节点最终 `visible = false`、无可见显示命令且命中测试跳过，不因零面积产生 panic 或错误命中

### Requirement: 缺省 transform 与显式零平移/零缩放保持可区分基线（版本 1.15）
`Style.transform = None` 与显式 `Translate { x: 0.0, y: 0.0 }`、`Scale { x: 0.0, y: 0.0 }`、负缩放及非单位缩放 SHALL 保持可区分内部语义；仅前者的 `z-index: auto` 不触发上下文，后四者按有效 transform 处理。缺省节点源码先序与既有负/正常/正稳定排序不得回归。

#### Scenario: 显式零缩放区别于缺省

- **WHEN** 两个重叠兄弟结构相同，其中一方 `scale(0)`，另一方 `transform: None`
- **THEN** 二者正常流相同，但零缩放节点建立原子上下文、无可见面积且不命中，缺省节点保持普通先序基线

#### Scenario: 负缩放改变覆盖区但不改变先序决胜

- **WHEN** 两个同 z-index 兄弟分别缺省与负缩放并重叠
- **THEN** 排序决胜仍依据源树先序，命中仅在缩放后有效覆盖区按该顺序返回最上层可见节点

### Requirement: 文档与蓝图记录版本 1.15 层叠上下文迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档，记录 Scale 与零/负缩放进入层叠上下文、`transform_origin` 不触发上下文、缺省与显式零值差异、缩放后显示/命中一致与版本 `1.15` 的真实结果，并保留完整 CSS transform 等非目标。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对层叠、几何与验证文档
- **THEN** 文档一致说明 1.15 上下文判定、缩放查询与实测结果，无过期的“Scale 未实现”声明
