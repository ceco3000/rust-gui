# headless-interaction-runtime Specification

## Purpose
定义 rgui 无窗口交互运行时基础契约：以当前布局修订为唯一目标几何真值，提供规范化输入事件、命中气泡、点击状态机、按钮焦点、键盘激活、类型化消息与确定重放，并让滚轮与同步只把 `Scroll`/`Auto` 视为可滚动容器，排除静态 `Clip`。

## MODIFIED Requirements

### Requirement: 独立且后端无关的交互运行时边界

系统 SHALL 提供独立 workspace crate `rgui-runtime`，以 `rgui-lang` 与 `rgui-graphics-core` 为直接 GUI 依赖，公开持有当前视图与布局修订的 `InteractionRuntime<M>` 及其创建、同步、派发、布局查询与焦点查询入口。运行时 SHALL 以显式所有权保存按下次态、焦点状态和按稳定 `source_path` 索引的确定有序滚动状态。滚动状态 SHALL 仅由 `Scroll` 与 `Auto` 轴产生或保留，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 建立可滚动身份。运行时 SHALL NOT 修改调用方视图或样式，不得依赖全局可变状态、具体 CPU/GPU 后端、组件、平台适配或运行期动态引擎。

#### Scenario: 运行时依赖方向保持向下

- **WHEN** 对 workspace 执行依赖元数据与运行期依赖闭包审计
- **THEN** `rgui-runtime` 的直接 GUI 依赖包含 `rgui-lang` 与 `rgui-graphics-core`，不包含具体后端、组件、平台或宏解析依赖，组件不依赖运行时

#### Scenario: 运行时显式消费视图与布局输入

- **WHEN** 调用方使用 `ViewNode<M>`、`StyleSheet` 与 `RenderTarget` 构造或同步 `InteractionRuntime<M>`，随后派发指针、键盘或有效 `Wheel` 事件
- **THEN** 运行时从当前视图计算并持有当前 `LayoutTree` 与滚动状态，返回类型化消息 `Vec<M>` 供调用方处理，不需要访问全局状态或调用绘制后端

#### Scenario: Clip 不建立运行时滚动状态

- **WHEN** 调用方构造或同步仅含 `Clip`、`Hidden` 与 `Visible` 溢出模式的视图并派发滚轮事件
- **THEN** 运行时不保存或更新这些 `source_path` 的滚动键，布局与输入状态保持不变

### Requirement: 类型化消息输出与确定性事件重放

系统 SHALL 由 `dispatch` 返回按确定顺序排列的类型化消息 `Vec<M>`，且不得依赖随机性、时钟、线程调度或无序容器迭代。`Wheel` SHALL 始终返回空消息，其唯一可观察副作用是按 `delta.x` 与 `delta.y` 分别更新最近同轴 `Scroll`/`Auto` 祖先对应 `source_path` 的钳制偏移并重算布局。`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 被查找或更新，一个轴无滚动祖先不得阻止另一轴更新。对于相同初始输入、同步边界、滚动状态与事件序列，运行时 SHALL 产生完全相同的消息、焦点、滚动偏移与布局结果。

#### Scenario: 相同输入脚本重复执行得到一致结果

- **WHEN** 使用相同视图、样式、视口与同步边界，对两个独立运行时实例重放包含 `Clip` 路径、`Scroll`/`Auto` 滚动、无效滚轮、指针与键盘事件的相同脚本
- **THEN** 每一步消息、焦点、滚动偏移与布局节点、最终几何、裁剪和可见性逐项一致

#### Scenario: 同节点多绑定顺序稳定

- **WHEN** 某节点按顺序拥有多个 `name == "click"` 的绑定，并对该节点触发点击或键盘激活；另派发若干有效或无效 `Wheel`
- **THEN** 每次点击或键盘激活严格保持绑定的原始声明顺序，所有 `Wheel` 均返回空消息且不产生点击输出，重复执行不发生顺序或偏移漂移

#### Scenario: 无关输入产生稳定空输出

- **WHEN** 派发不触发任何点击、焦点转移、键盘激活或滚动状态变化的无效、移动、无命中或无滚动祖先输入
- **THEN** 返回空消息，并保持所有可观察状态与重放前一致

#### Scenario: 混合轴滚轮与同步边界重放确定一致

- **WHEN** 对两个独立运行时实例使用相同视图、样式、视口与同步边界，重放包含有限 x/y 滚轮命中不同容器、无滚动祖先、非有限 `Wheel` 以及改变单轴可滚动性的 `sync` 的相同脚本
- **THEN** 每一步的消息列表、焦点、每个 `source_path` 的 x/y 偏移、当前布局节点、最终几何、裁剪与可见性逐项一致，不因轴顺序、容器迭代或运行次数产生漂移

#### Scenario: Clip 路径滚轮与同步确定无副作用

- **WHEN** 目标父链只含 `Clip`、`Hidden` 与 `Visible`，派发有限或非有限 `Wheel`，随后同步移除或改为仅 `Clip` 的旧可滚动容器
- **THEN** 滚轮返回空消息且不改变任何状态，同步清理不再可滚动的 `source_path` 键且不产生消息

### Requirement: 兼容性、安全治理与文档证据

本轮改造 SHALL 保持既有单值 `overflow`、四变体行为、零偏移布局、命中语义、`style!` 既有语法、组件职责、CPU/GPU 输出与无环向下依赖拓扑不变，同时公开五变体 `Overflow`、`overflow_clip_margin`、逐轴权威字段与兼容聚合投影、单个 `clip_rect` 及既有布局入口签名。工作区 SHALL 继续禁止 `unsafe`、运行动态引擎、JIT、tracing GC 与运行期 HTML/CSS/JS 解析器。系统 SHALL 更新语言、几何、架构、蓝图与验证文档，记录 `Clip` 静态非滚动身份、裁剪边距基础子集、固定逃逸、滚轮与同步规则、版本 `1.12`、实际命令与结果，并且不得再把 `overflow: clip` 列为未实现能力。

#### Scenario: 自动化依赖与安全门禁通过

- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与 Rust 静态检查
- **THEN** 依赖拓扑保持向下无环，组件不依赖运行时或具体后端，运行动态引擎闭包不含禁用项，源码无 `unsafe`，格式、Clippy、测试与 CPU/GPU 基线门禁通过

#### Scenario: 文档准确说明基础能力与边界

- **WHEN** 开发者阅读交互运行时、语言、几何、架构与蓝图文档
- **THEN** 能确认滚轮和同步只识别 `Scroll`/`Auto`，`Clip` 不建立滚动状态，裁剪边距只扩展 `Clip` 轴，版本为 `1.12`，并明确滚动条、惯性/吸附、滚动事件消息、完整 CSS 裁剪边距与 scroll coupling、transform、grid、增量布局、原生窗口、IME、pointer capture 与完整无障碍仍属后续能力

#### Scenario: 蓝图记录可复现验证证据

- **WHEN** 本轮验证完成后检查架构、框架蓝图第 6.1、6.4、6.8 节、成熟度/版本表与验证记录
- **THEN** 已覆盖能力、剩余差距、版本 `1.12`、验证命令与结果与实际执行一致，不包含未经验证的“已完成完整运行时”或“已完成完整滚动系统”声明

#### Scenario: 文档不再遗留分轴溢出未实现声明

- **WHEN** 完成本轮实现后检查 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档记录 `overflow_x`/`overflow_y`、级联顺序、兼容投影、逐轴裁剪/滚动/滚轮、`Clip` 与裁剪边距、版本 `1.12` 与真实验证结果，且不再把分轴 `overflow`、单 `clip_rect`、逐轴滚轮基础或 `overflow: clip` 列为未实现或 active 过期变更；仍明确保留完整 CSS 滚动耦合、滚动条、惯性/吸附、transform 与完整裁剪边距等非目标边界
