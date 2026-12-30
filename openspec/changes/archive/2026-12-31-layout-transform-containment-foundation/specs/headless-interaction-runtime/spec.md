## REMOVED Requirements

### Requirement: 兼容性、安全治理与文档证据
**Reason**: 旧条款把受限 `translate` 描述为只改变最终视觉几何且不改变包含块或层叠元数据，并把固定隔离与 `1.13` 文档设为无条件基线；这些表述与版本 `1.14` 冲突。
**Migration**: 改用下方“兼容性、安全治理与版本 1.14 文档证据”，并补充有效 transform 的组合交互要求。

## ADDED Requirements

### Requirement: 有效 transform 上下文与固定条件隔离统一进入命中、显示和重放
系统 SHALL 仅通过布局树已确定的最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order` 与层叠上下文结果执行指针命中、显示列表消费、滚轮目标解析、焦点复核和事件重放。有效 `Style.transform` SHALL 改变层叠上下文与包含块候选的规则由布局树内部完成，交互运行时 SHALL NOT 重新读取样式、推断零平移、重算包含块或原子层叠顺序。仅当固定节点路径上不存在有效 `transform` 祖先时，固定边界才重置祖先滚动、视觉累计与裁剪；存在有效 `transform` 祖先时，其最终几何、裁剪与命中按普通累计路径进入运行时。缺省 `transform` 与显式 `translate(0, 0)` 的层叠差异 SHALL 通过当前布局修订的最终 `stacking_order` 体现，相同输入脚本须确定重放相同结果。

#### Scenario: Auto transform 原子上下文决定交互目标

- **WHEN** 一个显式 `translate(0, 0)` 且 `z-index: auto` 的原子上下文与外部重叠节点同时覆盖查询点，并分别派发点击与滚轮事件
- **THEN** 运行时使用布局树写入的最终 `stacking_order` 与裁剪结果选择精确目标和滚动祖先，不把零平移视为缺省 `transform`，也不在命中时重排内部后代

#### Scenario: 固定节点按 transform 祖先条件消费裁剪与点击

- **WHEN** 两个结构相同的固定按钮分别位于有、无有效 `transform` 祖先的滚动裁剪路径中，其中一个按钮位于祖先裁剪区外但视口内
- **THEN** 无有效 `transform` 祖先的固定按钮按视口隔离规则仍可命中；有有效 `transform` 祖先的固定按钮受祖先最终裁剪约束，位于裁剪区外时不命中，移入有效裁剪区后恢复点击且消息顺序稳定

#### Scenario: 含零平移与条件固定隔离的脚本重放一致

- **WHEN** 对两个独立运行时实例重放包含缺省 `transform`、显式 `translate(0, 0)`、有效 transform 祖先、条件固定裁剪、滚动与同步边界的相同事件脚本
- **THEN** 每一步消息、焦点、滚动偏移、布局修订、最终几何、`clip_rect`、`visible`、`stacking_order`、显示列表与命中目标逐项一致

### Requirement: 兼容性、安全治理与版本 1.14 文档证据
本轮改造 SHALL 保持既有单值 `overflow`、五变体兼容语义、无 `transform` 时的零偏移零平移视觉基线、`style!` 既有语法、组件职责、CPU/GPU 输出与无环向下依赖拓扑不变，同时公开五变体 `Overflow`、`overflow_clip_margin`、逐轴权威字段与兼容聚合投影、单个 `clip_rect`、受限静态 `Transform::Translate` 及既有布局入口签名。有效 `Style.transform` SHALL 通过布局树参与层叠上下文、原子排序、绝对与固定包含块候选、根与节点自身后代候选及固定条件隔离，并由最终裁剪、显示列表、命中与事件重放统一消费；正常流、滚动身份/范围/偏移与粘性求解输入仍保持不变。显式 `translate(0, 0)` 与缺省 `transform` SHALL 保持可区分。工作区 SHALL 继续禁止 `unsafe`、运行动态引擎、JIT、tracing GC 与运行期 HTML/CSS/JS 解析器。系统 SHALL 更新语言、几何、架构、蓝图与验证文档至版本 `1.14`，记录有效 transform 判定、`Auto` 原子上下文、包含块候选、固定条件隔离、最终几何消费、实际命令与结果，并移除过期未实现声明。

#### Scenario: 自动化依赖与安全门禁通过

- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与 Rust 静态检查
- **THEN** 依赖拓扑保持向下无环，组件不依赖运行时或具体后端，运行动态引擎闭包不含禁用项，源码无 `unsafe`，格式、Clippy、测试、包含块/层叠最终几何一致性与 CPU/GPU 基线门禁全部通过

#### Scenario: 文档准确说明 1.14 能力与边界

- **WHEN** 开发者阅读交互运行时、语言、几何、架构与蓝图文档
- **THEN** 能确认滚轮和同步只识别 `Scroll`/`Auto`，`Clip` 不建立滚动状态，`overflow_clip_margin` 只扩展 `Clip` 轴，有效 `Style.transform.is_some()`（含零平移）触发上下文并参与包含块，固定隔离只在无有效 transform 祖先时发生，显示、命中与重放只消费布局树最终结果，版本为 `1.14`，且明确完整 CSS `transform`、完整裁剪边距、滚动条、惯性/吸附、grid、增量布局与完整无障碍等非目标

#### Scenario: 蓝图记录可复现 1.14 验证证据

- **WHEN** 本轮验证完成后检查架构、框架蓝图第 6.1、6.4、6.8 节、成熟度/版本表与验证记录
- **THEN** 已覆盖能力、剩余差距、版本 `1.14`、验证命令与结果与实际执行一致，不包含未经运行验证的完成声明
