# Tasks

## 1. 独立运行时 crate 与规范化输入模型

- [x] 1.1 在根 `Cargo.toml` 注册 `rgui-runtime` workspace 成员与 workspace 依赖，创建遵循 workspace 继承字段和中文描述的独立 crate，并确认正常依赖只包含 `rgui-lang` 与 `rgui-graphics-core`
- [x] 1.2 在 `rgui-runtime` 定义并导出 `InputEvent`、`Key`、`Modifiers` 等规范输入类型，覆盖指针移动/按下/释放与 `Tab`、`Enter`、`Space` 的按下/释放及 Shift 修饰
- [x] 1.3 实现非有限坐标的安全处理：无效指针事件不命中、不输出消息、不改变点击或焦点状态；补充输入相等性、逻辑坐标与非有限值边界测试

## 2. 布局同步、指针点击与事件冒泡

- [x] 2.1 实现 `InteractionRuntime<M>` 的创建与布局同步入口，由同一 `ViewNode`、`StyleSheet` 和 `RenderTarget` 计算并保存 `LayoutTree`，维护布局修订号并允许只读查询当前布局
- [x] 2.2 依据 `LayoutNode.source_path` 从当前视图解析节点事件绑定，固定按目标到根的父链顺序与节点内原始绑定顺序收集 `click` 消息
- [x] 2.3 实现主指针按下/释放状态机：有限点通过 `LayoutTree::hit_test` 命中；仅同一布局修订、同一目标节点的匹配按下与释放形成一次点击；错位释放、无命中、先释放、布局替换和重复按下均符合规格
- [x] 2.4 在成功点击可见路径节点后把焦点转移到目标到根路径上最近的可见 `Button`，并补齐冒泡顺序、多绑定、不可见/透明/裁剪节点、无命中与布局修订变化测试

## 3. 可见按钮焦点遍历与键盘激活

- [x] 3.1 实现仅针对 `visible && Tag::Button` 的确定性先序候选序列，完成 `Tab`/`Shift+Tab` 首尾回绕、无焦点落到首尾、单候选保持与无候选清空语义
- [x] 3.2 实现焦点快照与 `sync` 后的 `source_path + source_id` 复核；目标消失、标签变化或不可见时清除焦点，不自动聚焦其他节点，并验证跨结构变化只按明确规则退化
- [x] 3.3 实现 `KeyDown` 的 `Enter`/`Space` 对当前有效焦点按钮执行与指针点击一致的 `click` 冒泡路由，`KeyUp` 不重复激活，无焦点或失效焦点返回空消息，并覆盖祖先绑定冒泡测试
- [x] 3.4 补齐焦点顺序、焦点转移、重新同步保留/清除、键按下与抬起、无可见按钮和重复按键等单元与集成测试

## 4. 确定性重放与垂直切片集成

- [x] 4.1 在运行时测试层建立脚本化输入重放辅助，按相同同步边界记录每步消息序列、当前焦点与布局结果，验证重复执行得到完全一致的输出
- [x] 4.2 在 `apps/rgui-vertical-slice` 增加无窗口交互会话，将 `InputEvent` 交给 `InteractionRuntime<CounterCardEvent>`，把返回消息按顺序交给既有 `update`，状态变化后重建视图并同步布局，同时保留既有 `VerticalSlice` 接口与渲染行为
- [x] 4.3 使用布局树中真实 `Button` 几何编写垂直切片集成测试：指针点击递增计数并改变显示列表，`Tab`/`Shift+Tab` 与 `Enter`/`Space` 可完成键盘操作，状态更新后的重新同步保留同结构按钮焦点
- [x] 4.4 验证无命中、视口外、不可见、零尺寸、非有限输入、错位释放与焦点目标消失等失败/边界路径均可重复且不会 panic

## 5. 依赖治理、文档与质量门禁

- [x] 5.1 更新 `tools/rgui-workspace-checks` 的运行期依赖根集合，验证 `rgui-runtime` 正常依赖闭包不包含 CPU/GPU 后端、平台包、动态引擎、JIT、tracing GC、宏解析器或 `unsafe`
- [x] 5.2 更新依赖策略测试，确认组件包不依赖 `rgui-runtime` 或具体后端，新增依赖边仍保持无环向下拓扑
- [x] 5.3 新增 `docs/interaction-runtime.md`，说明公开 API、输入模型、点击状态机、焦点与键盘语义、重放条件、垂直切片集成方式和本轮非目标
- [x] 5.4 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`，记录交互运行时基础的成熟度、剩余差距和实际验证证据，不将其表述为完整运行时
- [x] 5.5 修改 Rust 源码前加载 ECC `rust-patterns`、`rust-testing` 与安全审查规范，完成实现和专项审查并处理全部发现
- [x] 5.6 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo run -p rgui-vertical-slice -- --backend both` 与 `openspec validate headless-interaction-runtime-foundation --strict --no-interactive`，记录可复现结果
- [x] 5.7 在交付审批通过后更新 OpenSpec 任务状态、同步或归档规格并复核归档后的证据一致性，不提前提交或推送
