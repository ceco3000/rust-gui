# Design

## Context

当前 `rgui-lang/src/layout.rs` 已提供不可变 `LayoutTree` 与 `LayoutTree::hit_test(Point)`；`LayoutNode` 保存 `id`、`parent`、`children`、`tag`、`source_id`、`source_path`、`border_box`、`clip_rect`、`visible` 与 `stacking_order`。`ViewNode<M>` 则保存每个节点的 `events: Vec<EventBinding<M>>`。两者结合已经足以在无窗口条件下完成“输入点 → 布局目标 → 祖先链 → 类型化消息”的路由。

但当前没有运行时承载点击过程与焦点状态，也没有公开输入模型；`rgui-vertical-slice` 只能手工构造 `CounterCardEvent` 调用 `dispatch`。因此本轮在布局真值之上增加一层薄而确定的交互运行时，不重复实现布局、不访问绘制后端，也不提前引入平台事件循环。

## Goals / Non-Goals

**Goals:**

- 新增后端无关的 `rgui-runtime` crate，以显式所有权保存当前视图、布局修订、指针按下状态与焦点状态。
- 提供可比较的规范输入事件，覆盖指针移动、按下、释放，以及 `Tab`、`Shift+Tab`、`Enter`、`Space` 的键盘按下与释放。
- 以 `LayoutTree::hit_test` 为唯一目标解析入口，实现目标到根的有序事件冒泡、按下/释放点击判定与类型化消息输出。
- 定义仅针对可见 `Button` 的确定性焦点顺序、焦点转移、重新布局后的焦点复核与键盘激活语义。
- 提供相同输入序列得到相同输出、焦点和最终状态的确定性测试能力，并通过垂直切片证明输入可驱动 `CounterCard` 状态与显示列表更新。
- 保持现有布局、命中、绘制、组件 DAG、CPU/GPU 一致性与宏语言契约不变，不引入 `unsafe`、动态引擎、JIT、GC 或平台依赖。

**Non-Goals:**

- 不实现原生窗口、表面呈现、平台适配、系统事件循环、IME、剪贴板、拖放或系统对话框。
- 不实现 pointer capture、hover/enter/leave、右键/双击、多点触控、手势、禁用状态、焦点陷阱或快捷键优先级系统。
- 不实现异步任务、取消、定时器、动画、失效传播、帧合并或调度器。
- 不实现无障碍语义树、屏幕阅读器桥接、国际化或双向文本。
- 不实现运行期 CSS 解析器、焦点/按压样式、主题化或任何 `view!`/`style!`/`script!` 语法扩展。
- 不修改布局算法、文本测量、滚动、嵌套裁剪、z-index、增量布局或稳定业务 key 机制。

## Decisions

### 1. 新增独立 `rgui-runtime` crate，保持向下依赖

交互逻辑不属于绘制后端，也不应让组件反向依赖应用或运行时。因此新增独立 workspace crate：

```text
apps/rgui-vertical-slice
    ├── rgui-runtime ──> rgui-lang ──> rgui-graphics-core
    │        └──────────────────────────────^
    ├── rgui-component-counter-card ──> components + rgui-lang
    └── rgui-graphics-cpu / rgui-graphics-gpu
```

- `rgui-runtime` 只直接依赖 `rgui-lang` 与 `rgui-graphics-core`，不依赖 CPU/GPU 后端、组件、平台包或宏解析依赖。
- 组件继续只直接依赖 `rgui-lang` 与 `rgui-graphics-core`（复合组件可依赖更低层组件），不得依赖 `rgui-runtime`。
- 应用显式依赖 `rgui-runtime`，由应用拥有组件状态并处理运行时返回的消息。
- 建议公开 API 形态如下；实现阶段可在不改变语义的前提下调整命名，但必须保留“视图与布局同步、显式派发、只读查询当前焦点”的边界：

```rust
pub enum InputEvent {
    PointerMove { position: Point },
    PointerPress { position: Point },
    PointerRelease { position: Point },
    KeyDown { key: Key, modifiers: Modifiers },
    KeyUp { key: Key, modifiers: Modifiers },
}

pub enum Key {
    Tab,
    Enter,
    Space,
}

pub struct Modifiers {
    pub shift: bool,
}

pub struct InteractionRuntime<M> { /* 私有保存视图、布局、修订号、按下次态与焦点快照 */ }

impl<M: Clone> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self;

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget);

    pub fn dispatch(&mut self, event: InputEvent) -> Vec<M>;

    #[must_use]
    pub fn layout(&self) -> &LayoutTree;

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId>;
}
```

`new` 与 `sync` 都通过 `compute_layout` 从同一份 `ViewNode`、`StyleSheet` 与 `RenderTarget` 生成新的 `LayoutTree`，从而避免调用方传入错配的视图和布局。运行时内部递增布局修订号；`focused_node()` 返回的 ID 只对当前 `layout()` 结果有效。

### 2. 规范化输入模型与有限值边界

- 指针坐标沿用布局树的视口局部逻辑坐标，单位与 `LayoutNode.border_box` 一致；本轮不做 DPI、窗口坐标或缩放换算。
- 本轮只表达主指针的移动、按下与释放；`PointerPress`/`PointerRelease` 即主按钮动作，不引入多指针、右键、双击或手势字段。
- 键盘模型只包含本阶段需要的 `Tab`、`Enter`、`Space`，以 `KeyDown`/`KeyUp` 区分按下阶段；`Modifiers` 目前只携带 `shift`，仅用于 `Tab` 反向遍历。
- `InputEvent`、`Key`、`Modifiers` 派生 `Debug`、`Clone`、`Copy`、`PartialEq`，可直接用于断言与脚本化重放，不新增序列化依赖。
- 非有限的指针坐标（`NaN` 或正负无穷）视为无效输入：`dispatch` 返回空消息，不调用命中结果改变按下次态，也不改变焦点。无效输入不静默归一化为 `(0, 0)`，避免把损坏坐标误判为左上角点击。
- 有效的 `PointerMove` 在当前阶段不产生消息、不改变点击或焦点状态；纳入模型是为了平台输入适配与后续 hover 迭代共享统一事件类型。

### 3. 视图与布局必须作为同一修订同步

- `InteractionRuntime` 同时保存当前 `ViewNode<M>` 与由其计算的 `LayoutTree`，并用单调递增的修订号标识每次 `new`/`sync`。
- 事件绑定的读取依据 `LayoutNode.source_path` 从当前 `ViewNode` 根节点逐级解析子节点，再按 `ViewNode.events` 原始顺序筛选 `name == "click"` 的绑定；不根据节点 ID 反查视图，也不使用无序集合决定消息顺序。
- `sync` 代表一次新的布局修订：清除尚未完成的指针按下状态，并按焦点复核规则更新或清除焦点；`sync` 本身不产生消息。
- 布局修订之间不比较 `LayoutNodeId` 的语义；任何跨 `sync` 的按下/释放都不能形成点击，避免旧 ID 在新树中误命中另一个节点。

### 4. 指针命中、点击判定与冒泡

指针点击遵循严格的“同目标按下与释放”状态机：

1. `PointerPress` 对有限点调用 `LayoutTree::hit_test`。命中则记录 `(当前布局修订号, LayoutNodeId)`；未命中则清除已有按下次态。新的有效按下会替换旧的未完成按下。
2. `PointerRelease` 对有限点再次调用 `hit_test`，并取出、清空按下次态。只有按下次态存在、布局修订号相同且释放命中的节点与按下目标完全相同，才形成一次 `click`；释放到其他节点、无命中、先释放后按下或修订已变化均不产生点击。
3. `PointerMove` 不参与命中或点击判定；不实现 pointer capture，也不把按下后移动到祖先或子节点重新定向为同一次点击。
4. 成功点击后，先沿目标节点到根的父链查找最近的可见 `Button` 并把焦点转移到它；若路径上不存在可见 `Button`，保持原焦点不变。随后沿同一条父链从目标节点向根节点收集 `click` 绑定。
5. 冒泡顺序固定为：目标节点优先，随后逐级父节点直到根；同一节点内按 `events` 中原始绑定顺序输出所有 `name == "click"` 的消息。当前不实现停止传播。若目标与祖先均绑定点击，输出为确定的 `[目标消息, ..., 祖先消息]`，而不是只取首个绑定。
6. 命中完全复用 `LayoutTree::hit_test` 的可见性、半开边界、视口裁剪与层叠顺序语义；无命中、不可见节点、零尺寸节点与视口外点不产生消息。

### 5. 可见 `Button` 焦点模型与重新布局复核

- 可聚焦候选仅限 `LayoutNode.visible == true` 且 `tag == Tag::Button` 的节点；当前没有 disabled、tabindex 或自定义焦点属性，不把其他标签或不可见按钮纳入遍历。
- 候选顺序采用布局树从根开始的先序遍历（父节点先于其子节点，同一父节点的 `children` 按视图顺序）。此顺序独立于绘制层叠排序，保证焦点导航与文档结构一致，也为未来 z-order 变化保留稳定语义。
- `KeyDown` 的 `Tab` 在 `modifiers.shift == false` 时前进到下一候选并循环到首部；`modifiers.shift == true` 时后退到上一候选并循环到尾部。无有效焦点时，正向选择首个候选、反向选择最后一个候选；只有一个候选时保持该候选；没有候选时保持无焦点。
- `KeyUp` 的 `Tab` 不改变焦点；焦点遍历本身不输出消息。每次 `KeyDown` 都作为离散事件处理，本轮不做平台按键重复过滤。
- 焦点内部保存当前 `LayoutNodeId` 以及该节点的 `source_path`、`source_id` 与 `Button` 标签快照。`sync` 生成新布局后，仅当旧 `source_path` 仍解析到可见 `Button` 且 `source_id` 完全相等时，才把焦点迁移到新布局中的对应节点；否则清除焦点。不会因为目录结构改变而按模糊 ID 搜索其它按钮，也不会自动聚焦到第一个按钮。
- 当前 `source_path + source_id` 只是本阶段可解释的复核规则，不承诺任意插入、删除、重排后的稳定身份；真正稳定 key 留待后续视图运行时迭代。
- 指针成功点击时把焦点转移到目标到根路径上最近的可见 `Button`；通过部分不可点击布局区域或非按钮容器点击时，不改变现有焦点。键盘 `Enter`/`Space` 激活只作用于当前有效的可见 `Button`。

### 6. 键盘激活与确定性消息输出

- 当 `KeyDown` 的键为 `Enter` 或 `Space` 且当前焦点指向可见 `Button` 时，从该焦点按钮节点开始，沿父链到根节点执行与指针点击相同的 `click` 绑定收集；因此祖先节点上的点击绑定也会按冒泡顺序收到消息。
- 键盘激活不改变焦点，不写入指针按下次态；`KeyUp` 不重复激活。`Shift` 只影响 `Tab`，对 `Enter`/`Space` 不改变激活结果。
- 无焦点、焦点节点已失效、目标不是可见 `Button` 或沿路径没有任何 `click` 绑定时，返回空消息，不 panic。
- `dispatch` 直接返回 `Vec<M>`；调用方负责把每条消息按顺序交给组件更新函数。运行时不自带业务 reducer、不依赖全局可变状态，也不通过回调反向借用应用状态。
- 消息顺序完全由命中节点、父链和向量绑定顺序决定，不使用 `HashMap`/`HashSet` 迭代决定输出；输入事件与输出消息都是可比较值，因此相同初始状态、相同视图/样式/视口、相同同步边界与相同输入序列必然得到相同输出序列和最终焦点。
- 测试层提供脚本化重放辅助：逐步派发 `Vec<InputEvent>`，记录每步返回消息与 `focused_node()`，在需要状态变化时按测试场景调用组件 `update` 并 `sync` 新视图；不把业务 reducer 泛化进运行时公共 API。

### 7. 垂直切片集成与兼容性

- 在 `apps/rgui-vertical-slice` 新增无窗口交互会话（建议名 `VerticalSliceSession` 或等价类型），持有 `CounterCardState` 与 `InteractionRuntime<CounterCardEvent>`：
  - `handle_input(event)` 调用运行时 `dispatch`，按顺序对返回的 `CounterCardEvent` 调用既有 `CounterCard` 的 `update`；若有消息导致状态重建，则重新构造 `view(&state)` 并调用 `sync`。
  - `display_list()` 继续使用既有 `counter_card::display_list(&state, VIEWPORT)`，不改变渲染契约。
  - 暴露只读当前状态、布局或焦点查询，供交互测试断言真实命中路径与焦点变化。
- 既有 `VerticalSlice` 的公开字段与 `display_list`/`dispatch` 签名保持不变，不强制其携带运行时状态，避免破坏现有调用方和 CPU/GPU 渲染测试。
- 集成测试通过 `LayoutTree` 中 `Button` 节点的实际边框盒中心构造指针事件，验证：
  - 点击按钮通过 `CounterCardEvent` 更新状态并改变显示列表中的按钮背景色；
  - 点击冒泡与多绑定按目标到根顺序输出；
  - `Tab`/`Shift+Tab` 切换焦点，`Enter`/`Space` 在焦点按钮上激活并递增计数；
  - 状态更新后重新生成视图与布局时，同结构按钮的焦点得到保留，按钮消失或不再可聚焦时焦点被清除。

### 8. 依赖拓扑、安全与文档证据

- 在根 `Cargo.toml` 增加 `rgui-runtime` workspace member 与 workspace dependency；`rgui-vertical-slice` 显式依赖 `rgui-runtime.workspace = true`，其余组件不新增依赖。
- 更新 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 的 `runtime_roots`，纳入 `rgui-runtime`；依赖策略测试继续断言组件不依赖运行期或具体后端，且所有依赖边向下无环。
- 工作区继续使用 `unsafe_code = "deny"`；运行期依赖闭包不得出现动态引擎、JIT、tracing GC、HTML/CSS/JS 解析器、`syn`/`quote`/`proc-macro2`、CPU/GPU 或平台包。
- 新增 `docs/interaction-runtime.md`，记录公开 API、输入与坐标语义、点击状态机、焦点顺序与复核规则、键盘激活、重放条件、垂直切片用法及本轮未实现边界。
- 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.8 节与 `docs/verification.md`，仅记录实际完成并验证的能力，明确仍不具备平台窗口、异步调度、动画和完整无障碍运行时。

## Risks / Trade-offs

- [按 `source_path + source_id` 复核焦点在插入/删除节点后会清除焦点] → 这是比错误聚焦到其它按钮更安全的退化行为；本轮明确不承诺稳定 key，后续视图运行时再提供显式 key 与列表协调。
- [严格要求同一精确命中节点完成按下/释放，与部分平台“拖出再拖回仍可点击”或 pointer capture 行为不同] → 本轮是 headless 基础语义，优先确定性与无指针捕获；平台适配层将来可显式映射或扩展捕获策略。
- [`PointerMove` 当前不产生可见效果] → 把它纳入规范输入模型可避免后续 hover/指针追踪改变公共事件形状；同时明确它不隐式生成点击或焦点变化。
- [每次 `sync` 重新计算布局] → 当前布局规模小且确定性优先，结果与直接 `compute_layout` 一致；增量布局、失效传播与帧合并属于后续调度迭代。
- [`dispatch` 返回多条消息而不直接调用 reducer] → 状态所有权仍留在应用，类型化消息可按顺序应用且便于测试；多消息合并与事务性状态更新留给应用运行时迭代。
- [只支持 `Button` 与四种按键，不能代表完整键盘/控件模型] → 交替补全面向当前垂直切片的最小闭环，完整控件语义、快捷键优先级、禁用与无障碍将在对应能力域单独裁决。

## Migration Plan

1. 在根 `Cargo.toml` 注册 `rgui-runtime`，创建依靠 `rgui-lang` 与 `rgui-graphics-core` 的 crate 与公开输入类型；先通过输入相等性、非有限值与边界单元测试。
2. 实现 `InteractionRuntime` 的 `new`/`sync`/`layout`/`focused_node`，建立布局修订、按下次态与 `source_path` 事件绑定解析，并验证重复同步的确定性。
3. 实现指针命中、按下/释放匹配、点击冒泡与类型化消息顺序；加入无命中、错位释放、布局变化、不可见节点与绑定顺序测试。
4. 实现可见按钮先序候选、`Tab`/`Shift+Tab` 回绕、重新布局焦点复核、点击转移焦点、`Enter`/`Space` 激活及 `KeyUp` 不重复激活测试。
5. 在 `rgui-vertical-slice` 增加无窗口会话与脚本化重放/集成测试，证明真实布局几何下的点击与键盘能驱动 `CounterCard` 状态和显示列表；确认原有接口、CPU/GPU 输出与组件 DAG 不回归。
6. 更新运行期依赖根集合、架构/交互/蓝图/验证文档，加载 ECC Rust 与安全规范完成审查，执行格式、Clippy、全量测试、垂直切片与 OpenSpec 校验；验证和交付批准通过后再同步规格并归档，不提前提交或推送。

回滚策略：运行时是新增 crate 与新增应用会话，既有 `VerticalSlice`、布局树、组件和渲染路径保持原签名。若实现阶段发现兼容风险，可移除新增运行时依赖与应用会话而保留已确认规格；在用户确认交付之前不提交、不推送。

## Open Questions

无阻塞问题。本轮明确采用“主指针、精确同节点点击、无 pointer capture、仅可见 Button 可聚焦、`KeyDown` 激活、`Enter`/`Space` 冒泡、跨重排按 `source_path + source_id` 复核焦点”的基础语义；如需改变这些边界，应在规格审批阶段直接提出并同步修订规格与验收标准。
