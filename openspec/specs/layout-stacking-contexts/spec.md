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

### Requirement: 根节点、显式整数或有效 transform 节点建立层叠上下文
根节点 SHALL 始终建立根层叠上下文，且自身 `z-index` 不参与父级排序。非根节点 SHALL 在归一化 `z_index` 为 `ZIndex::Integer(_)` 或 `Style.transform.is_some()` 时建立独立层叠上下文；`ZIndex::Auto`、缺省 `z-index` 且无有效 `transform` 的节点 SHALL NOT 仅因定位或溢出裁剪建立上下文。`Position::Fixed` 与 `Position::Sticky` 本身不创建上下文，`overflow` 也不创建上下文；由有效 `transform` 触发且 `z_index == ZIndex::Auto` 的上下文 SHALL 留在正常流组并作为原子成员参与父级排序。`LayoutNode.stacking_context` SHALL 公开反映该归一化判定。

#### Scenario: 根节点与显式整数保持上下文

- **WHEN** 根节点分别使用缺省 `z-index`、`auto` 与显式整数，非根节点设置不同显式整数 `z-index`
- **THEN** 根节点 `stacking_context` 始终为 `true` 且自身值不改变子级排序；每个显式整数非根节点建立独立上下文并按其整数分组

#### Scenario: Auto transform 建立原子上下文

- **WHEN** 两个非根节点均使用 `z-index: auto`，其中一个使用显式 `translate(0, 0)` 或非零有效 `transform`，另一个未声明 `transform`
- **THEN** 有效 `transform` 节点 `stacking_context = true` 且成为正常流组中的原子上下文，缺省节点保持 `stacking_context = false`

#### Scenario: 固定、粘性与 overflow 本身不建上下文

- **WHEN** 非根节点仅设置 `position: fixed`、`position: sticky` 或 `overflow: clip|hidden|scroll|auto`，且没有显式整数 `z-index` 或有效 `transform`
- **THEN** 其 `stacking_context` 为 `false`，不因定位或溢出模式额外创建层叠上下文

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

### Requirement: z-index 与有效 transform 不改变布局、滚动、粘性、裁剪和树关系
`z-index`、有效 `transform` 及其触发的层叠上下文 SHALL NOT 改变正常流、节点尺寸、flex 分配、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动范围、滚动偏移或粘性求解输入。有效 `transform` 可改变包含块候选、祖先视觉累计、裁剪与层叠元数据，但 SHALL 继续通过最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 表达结果；裁剪上下文与层叠上下文保持独立。

#### Scenario: 层叠与 transform 保持布局和滚动不变量

- **WHEN** 对同一视图分别调整 `z-index`、添加有效 `transform` 或显式零平移，并包含滚动、粘性与 flex 布局
- **THEN** 除允许的包含块/最终视觉/裁剪/层叠结果外，正常流几何、树关系、`source_path`、`z_index`、滚动范围与偏移和粘性求解输入逐项保持不变

#### Scenario: 裁剪上下文不替代层叠上下文

- **WHEN** 节点仅设置 `overflow: hidden|clip|scroll|auto` 与有效 `transform` 但没有整数 `z-index`
- **THEN** 其层叠上下文仅由有效 `transform` 触发，裁剪规则独立计算，不因 `overflow` 生成额外层叠边界

### Requirement: 显示列表与命中测试共享最终 stacking_order 与最终几何
`display_list` 与 `hit_test` SHALL 仅消费布局树已确定的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，不得重新读取样式或重算层叠上下文、包含块、裁剪与平移。显示命令顺序与命中优先级 SHALL 共同遵循最终 `stacking_order`；被裁剪或不可见的节点 SHALL 无命令且不可命中，同层叠优先级命中规则与既有契约一致。

#### Scenario: 原子上下文显示与命中一致

- **WHEN** 一个有效 `transform` 的 `Auto` 原子上下文包含重叠的正负整数后代与裁剪后代，外部存在重叠兄弟，并调用 `display_list` 与 `hit_test`
- **THEN** 显示与命中均遵循最终 `stacking_order` 与最终有效几何，外部兄弟不能抢占原子上下文内部顺序，不可见后代无命令且不可命中

#### Scenario: 视觉移动不改变层叠决策

- **WHEN** 节点通过显式零平移、非零平移、固定定位或粘性视觉位移改变最终视觉位置，但没有改变 `z-index` 或上下文身份
- **THEN** 显示列表与命中只按布局树写入的最终顺序和几何消费，不根据视觉位置重新排序或重新累计位移

### Requirement: 缺省 transform 与显式零平移保持可区分的先序基线
在中性 `z-index` 且无定位隔离场景下，缺省 `Style.transform = None` SHALL 保持既有源树先序与渲染基线。显式 `Transform::Translate { x: 0.0, y: 0.0 }` SHALL 保持正常流与最终视觉位置不变，但因 `Style.transform.is_some()` 建立原子层叠上下文并改变组合排序边界。缺省 `z-index` 与显式 `ZIndex::Auto` 在相同 `transform` 状态下 SHALL 保持等价。

#### Scenario: 缺省与显式 Auto 等价

- **WHEN** 在无有效 `transform` 的既有垂直切片中分别使用缺省 `z-index` 与显式 `z-index: auto`
- **THEN** 两次布局的 `stacking_context`、`stacking_order`、裁剪、可见性、显示、命中与 CPU/GPU 像素基线完全一致

#### Scenario: 零平移保持几何但改变原子边界

- **WHEN** 对比缺省 `transform` 与显式 `translate(0, 0)` 的节点及其负/正后代，节点视觉几何不变
- **THEN** 缺省节点保持非上下文并按旧先序参与排序；显式零平移节点作为原子正常流上下文保护内部后代不逃逸，二者上下文与组合排序结果明确不同

### Requirement: 文档与蓝图记录版本 1.14 层叠上下文迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录根节点、显式整数与有效 `transform` 的上下文条件、`Auto` 原子化、负/正常/正三组排序、缺省与零平移差异、固定/粘性定位自身不建上下文、`overflow` 不建上下文、显示/命中共用、版本 `1.14` 及真实命令结果。文档 SHALL 移除“`translate` 不创建层叠上下文”“完整 transform 触发层叠上下文尚未实现”等过期条款，并保留完整 CSS 绘制阶段、`opacity`/`isolation`/`filter`/`contain`、完整 `transform` 与平台能力等非目标。

#### Scenario: 文档与 1.14 层叠证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图、成熟度/版本表与验证记录
- **THEN** 文档一致说明有效 `transform` 上下文、`Auto` 原子性、整数排序、固定/粘性与溢出边界、版本 `1.14` 和真实双后端证据，且无过期未实现声明
