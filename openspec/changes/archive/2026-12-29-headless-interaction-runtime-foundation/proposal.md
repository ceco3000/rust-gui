# Change: 建立无窗口交互运行时基础闭环

## Why

上一阶段已经建立独立 `LayoutTree`、统一几何真值与 `LayoutTree::hit_test`，但垂直切片仍由应用手工调用 `VerticalSlice::dispatch`，没有输入事件模型、指针目标路由、点击判定、焦点遍历或键盘激活，也没有可重复重放的交互输出。蓝图第 6.8 节要求的“状态、事件与调度运行时”目前仍停留在 L0–L1，布局命中结果尚未转化为可验证的交互行为。

本轮迭代不尝试一次补齐完整 GUI 运行时，而是承接布局真值层，建立无窗口、后端无关、可确定性重放的交互运行时基础：把规范输入与当前布局修订交给运行时，由运行时完成命中、冒泡、点击判定、焦点与键盘激活，并输出有序的类型化消息。原生窗口、平台事件循环、IME、异步任务、动画与帧调度仍留给后续迭代。

## What Changes

- 新增独立 workspace crate `rgui-runtime`，依赖 `rgui-lang` 与 `rgui-graphics-core`，不依赖 CPU/GPU 后端、组件、平台适配或运行期动态引擎。运行时显式持有当前视图、布局修订、焦点与指针按下状态，不依赖全局可变状态。
- 定义可比较、可调试的规范输入事件：指针移动、按下、释放（逻辑视口坐标），以及 `Tab`、`Shift+Tab`、`Enter`、`Space` 的键盘按下与释放。非有限坐标按无效输入处理，不命中、不输出消息，也不污染点击或焦点状态。
- 通过 `LayoutTree::hit_test` 解析指针目标。按下与释放必须命中同一布局修订中的同一节点，才形成一次 `click`；释放到其他节点、无命中、未按下先释放或在两次事件之间同步了新布局，均不得产生点击，不引入 pointer capture。
- `click` 从目标节点沿父链冒泡到根节点；同一节点内按 `ViewNode.events` 的原始绑定顺序收集匹配事件，输出确定的有序类型化消息 `Vec<M>`。无命中、不可见或视口外目标不产生消息。
- 定义可见 `Button` 的焦点模型：按布局树先序顺序遍历，`Tab` 前进并在末尾回绕，`Shift+Tab` 后退并在首端回绕；无焦点时分别落到首/尾候选，无可见按钮时保持无焦点。焦点身份只在当前布局修订内稳定，重新同步布局时依据 `source_path` 与 `source_id` 重新校验，目标消失或不再可见时清除焦点。
- 焦点按钮收到 `KeyDown` 的 `Enter` 或 `Space` 时，从该按钮沿父链执行与 `click` 相同的冒泡路由并输出消息；`KeyUp` 不重复激活。成功点击可见按钮时把焦点转移到目标到根路径上最近的可见 `Button`，点击非按钮目标不擅自改变焦点。
- 提供确定性事件序列重放与稳定输出能力，并在 `rgui-vertical-slice` 新增无窗口交互会话：根据真实布局几何点击按钮，将类型化消息交给既有 `CounterCardEvent`/`update` 更新状态，再重新生成视图并同步布局，证明输入可以驱动状态与显示列表变化，同时保留原有 `VerticalSlice` 接口与渲染行为。
- 更新 workspace 成员、运行期依赖审计根集合与依赖拓扑检查；补充交互运行时文档、架构说明、蓝图成熟度和验证记录，明确本轮仅实现无窗口交互基础，不将其描述为完整运行时。

明确不纳入本轮：原生窗口、表面呈现、平台适配层、系统事件循环、输入设备抽象、IME、剪贴板、拖放、系统对话框；pointer capture、hover/enter/leave、禁用状态、双击/右键、多点触控、快捷键优先级与焦点陷阱；异步任务、取消、定时器、动画调度、失效传播与帧合并；无障碍语义树与屏幕阅读器桥接；运行期 CSS 解析器、焦点/按压样式或 `view!` 宏语法扩展；布局算法变更、文本测量、滚动、嵌套裁剪、z-index 与增量布局。

## Capabilities

### New Capabilities

- `headless-interaction-runtime`: 无窗口交互运行时基础，以当前布局修订为准，提供规范输入事件、命中目标与祖先冒泡、按下/释放点击判定、可见按钮焦点遍历、Enter/Space 键盘激活、类型化消息输出与确定性事件重放，并通过垂直切片证明输入可驱动组件状态更新。

### Modified Capabilities

无。现有 `layout-tree-foundation`、`rendering-foundation`、`compile-time-language` 与 `component-packages` 的公开行为不改变；新增交互运行时仅消费既有布局、视图与几何契约，不修改布局算法、绘制命令或组件依赖方向。

## Impact

- `rgui-runtime`（新增）: 提供 `InputEvent`、`Key`、`Modifiers`、`InteractionRuntime<M>` 及焦点/路由/重放所需公开 API；无 CPU/GPU、平台或组件依赖。
- `rgui-lang` 与 `rgui-graphics-core`: 不改变现有布局、命中、几何与宏语义；运行时直接复用 `ViewNode`、`EventBinding`、`LayoutTree`、`LayoutNode`、`Point` 与 `Rect`，仅在有真实需求时增加保持兼容的只读查询辅助。
- `components/*`: 不新增对运行时的依赖，组件仍为向下无环 DAG 中的叶子或复合组件；按钮与计数器组件继续只暴露现有状态、事件和视图接口。
- `apps/rgui-vertical-slice`: 新增使用 `rgui-runtime` 的无窗口交互会话与集成测试；保留既有 `VerticalSlice::state`、`display_list`、`dispatch` 与 CPU/GPU 渲染输出。
- 工作区与工具链: 根 `Cargo.toml` 增加 `rgui-runtime` 成员与 workspace 依赖；`tools/rgui-workspace-checks` 把 `rgui-runtime` 纳入运行期依赖根并验证其不含动态引擎、JIT、tracing GC、宏解析器或具体后端依赖。
- 文档: 新增交互运行时基础文档，更新架构说明、框架蓝图第 6.1 与 6.8 节相关成熟度和差距说明，以及验证记录中的实际证据。
