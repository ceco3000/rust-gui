# single-window-lifecycle-macos Specification

## Purpose
定义平台无关单窗口生命周期、结构化错误、资源守恒与 macOS 真实窗口适配契约，为 M1-D1 提供可审计、可验证的单窗口运行基础。

## Requirements

### Requirement: 单窗口生命周期状态机与关闭幂等性（M1-D1）
平台无关生命周期 MUST 显式建模 `Starting → Running → CloseRequested → Stopping → Stopped/Failed`，并仅接受规格列出的合法转换。`Stopped` 与 `Failed` MUST 为不可重启终态；重复关闭 MUST 幂等且无副作用；其他非法转换 MUST 返回 `InvalidTransition` 且不改变状态、事件或资源台账。

#### Scenario: 合法转换表与禁止的快捷路径

- **WHEN** 审阅状态机转换表并逐项驱动合法与非法事件，包括程序化退出和原生关闭
- **THEN** 合法转换仅限 `Starting → Running`、`Starting → CloseRequested`、`Starting → Failed`、`Running → CloseRequested`、`Running → Failed`、`CloseRequested → Stopping`、`CloseRequested → Failed`、`Stopping → Stopped`、`Stopping → Failed`；程序化退出与原生关闭都先进入 `CloseRequested`，不存在 `Running → Stopping` 或 `Running → Stopped` 等快捷路径

#### Scenario: 正常启动、关闭、停止的完整路径

- **WHEN** 会话使用合法配置与确定性测试适配器从 `Starting` 启动，初始化成功进入 `Running`，随后收到关闭请求或原生关闭事件，再依次确认停止并完成资源清理
- **THEN** 状态按精确顺序 `Starting → Running → CloseRequested → Stopping → Stopped` 转换，事件轨迹中关闭请求只被接受一次，清理只执行一次，最终状态为 `Stopped` 且资源活跃计数为 `0`

#### Scenario: 重复关闭与终态请求幂等

- **WHEN** 在 `CloseRequested`、`Stopping`、`Stopped` 和 `Failed` 状态分别再次提交程序化关闭请求，并向终态提交启动或恢复请求
- **THEN** `CloseRequested`/`Stopping`/`Stopped`/`Failed` 的重复关闭均不改变状态、不增加清理次数、不增加释放计数、不产生 panic；终态的启动/恢复请求被拒绝并返回结构化错误，状态与资源计数保持不变

#### Scenario: 非法转换无副作用

- **WHEN** 在 `Starting` 请求直接 `Stopping`、在 `Running` 请求直接 `Stopped`、在 `Stopped` 请求 `Running` 或 `Stopping`，或以未定义状态事件驱动状态机
- **THEN** 调用返回 `InvalidTransition` 类错误，原状态、已记录事件、资源句柄、活跃/释放计数与窗口/表面快照均保持不变

#### Scenario: 启动期间关闭与失败路径进入终态

- **WHEN** 会话在 `Starting` 尚未完成窗口或表面绑定前收到关闭请求，或在启动/运行阶段注入致命错误
- **THEN** 关闭请求路径进入 `CloseRequested → Stopping → Stopped` 或直接进入 `Failed`（初始化失败），错误路径进入 `Failed`；两条路径都先执行最佳努力清理且终态不再接受重启

### Requirement: 结构化错误与显式 CPU/GPU 选择失败语义（M1-D1）
公开错误 MUST 使用稳定、可匹配的结构化类别并保留原始错误链和清理失败聚合信息。无效配置 MUST 在进入 `Running` 前被拒绝；单窗口 MUST 在 `Running` 前显式选择 `Cpu` 或 `Gpu`，请求的 GPU 不可用 MUST 返回 `BackendUnavailable` 并清理，MUST NOT 静默回退。常规错误路径 MUST NOT 依靠 panic、`unwrap` 或吞错继续运行。

#### Scenario: 稳定错误类别完整可匹配

- **WHEN** 审阅公开错误枚举并分别触发每类失败路径
- **THEN** 至少存在且可匹配 `InvalidConfiguration`、`InvalidTransition`、`PlatformInit`、`EventLoop`、`Surface`、`BackendUnavailable`、`UnknownResource`、`StaleResource`、`Cleanup` 与 `UnsupportedPlatformOrEnvironment`；像素表面绘制仍不属于 M1-D1，但选择、可用性失败与无静默回退契约在平台无关测试中成立

#### Scenario: 非法配置与显式后端不可用以错误退出

- **WHEN** 以零尺寸、非有限尺寸、非法缩放因子、缺失后端选择或不可用 GPU 创建单窗口会话，并分别在确定性测试适配器中注入 GPU 不可用
- **THEN** 创建/启动返回对应 `InvalidConfiguration` 或 `BackendUnavailable` 结构化错误，状态为 `Failed` 或保持未进入 `Running` 的安全状态，资源已按规则清理；不会回退到 CPU，不会产生伪造的 `Running` 或成功退出

#### Scenario: 错误类别、显示与根因链可审计

- **WHEN** 分别注入平台初始化失败、事件循环致命错误、表面绑定失败、未知/失效资源查询与实际清理失败
- **THEN** 返回结果包含对应的稳定错误类别、可读 `Display` 文本和原始失败原因；清理失败聚合结果包含失败的资源身份与已释放计数，调用方能够区分根因、清理次生错误和最终 `Failed` 状态

### Requirement: 资源解析、所有权与确定性清理守恒（M1-D1）
窗口生命周期 MUST 通过稳定、会话内不复用的句柄解析受管资源，至少覆盖事件循环、窗口、表面与显式后端选择/可用性资源。句柄 MUST 绑定资源种类且不能跨种类或跨会话解析；查询未知句柄 MUST 返回 `UnknownResource`，查询已释放句柄 MUST 返回 `StaleResource` 且不得静默重建。资源 MUST 按依赖安全的逆创建顺序释放：表面/后端相关表面资源先于窗口，窗口先于事件循环；每个资源只能成功释放一次，重复释放不得重复扣减计数。正常关闭、重复关闭、启动中途失败、运行致命错误与清理失败 MUST 执行确定且互斥的清理流程；启动失败时只清理已创建资源，运行/清理失败时仍须尝试释放其余资源。每个测试路径结束时 MUST 能证明 `created == released`、`active == 0`，且重复关闭不增加创建或释放计数；台账 MUST 保留创建、解析成功、活跃、释放与重复释放被拒计数供审计。

#### Scenario: 启动与关闭的资源生命周期守恒

- **WHEN** 在确定性测试适配器中成功启动单窗口会话并依次创建事件循环、窗口、表面与后端选择资源，记录各资源句柄，然后正常关闭并在 `Stopping` 阶段释放
- **THEN** 释放事件严格按表面/后端、窗口、事件循环的逆创建顺序出现，每个句柄只成功释放一次，最终 `created == released` 且 `active == 0`；重复关闭不新增创建或释放

#### Scenario: 启动任意阶段失败的清理与句柄失效

- **WHEN** 分别在创建事件循环、创建窗口、绑定表面与解析后端选择时注入失败，再查询先前已创建和未创建资源的句柄
- **THEN** 已创建资源按逆序全部清理且活跃计数归零，未创建资源没有伪造记录；先前句柄在释放后返回 `StaleResource`，未知句柄返回 `UnknownResource`，不会重建资源

#### Scenario: 清理回调失败仍完成最佳努力释放

- **WHEN** 在 `Stopping` 或失败清理路径对其中一个资源注入释放错误，同时存在其他正常资源
- **THEN** 其余资源仍按逆创建顺序被释放，最终活跃计数归零，结果聚合报告失败资源与原始错误，状态进入 `Failed` 而不是伪装 `Stopped`

### Requirement: 平台无关窗口、表面、尺寸/缩放与事件循环契约（M1-D1）
平台无关层 MUST 定义单窗口应用驱动与窗口/表面/事件循环适配契约，支持启动、就绪、普通可调整大小单窗口、物理像素尺寸、有限正缩放因子、逻辑尺寸推导、尺寸变化、缩放变化、零尺寸瞬态与恢复、原生关闭请求和致命错误。物理尺寸 MUST 以非负整数像素表示，缩放因子 MUST 为有限 `> 0` 的实数，逻辑尺寸 MUST 与物理尺寸/缩放因子一致；拒绝 `NaN`、无穷、零或负缩放因子时 MUST 保持上一有效快照且返回结构化错误。原生尺寸与缩放的变化 MUST 原子更新窗口/表面共享快照，不暴露旧缩放配新尺寸或反之的混合状态。零物理尺寸 MUST 表示为允许的瞬态（如最小化/过渡），不得除零、panic 或伪造失败，后续非零尺寸 MUST 恢复有效表面状态。原生关闭 MUST 归一化为单一 `CloseRequested` 生命周期事件。平台无关公开 API MUST NOT 暴露 AppKit、窗口库原生类型或原生句柄；指针、键盘、焦点、IME、文本、图片和像素绘制命令 MUST 不属于本契约。

#### Scenario: 尺寸与缩放快照一致更新

- **WHEN** 测试适配器按脚本依次发送初始就绪、纯尺寸变化、纯缩放变化以及一次同时包含缩放与尺寸变化的原生复合事件
- **THEN** 每次发布只读窗口/表面快照中的物理尺寸、缩放因子与派生逻辑尺寸一致，复合事件只产生一致的新快照而不暴露中间混合值；表面尺寸与对应窗口指标同步，转换顺序确定

#### Scenario: 零尺寸瞬态安全且可恢复

- **WHEN** 运行中的窗口先收到零宽/零高或双零物理尺寸事件，再收到非零物理尺寸并改变缩放因子
- **THEN** 零尺寸期间会话保持合法非 panic 状态且不创建/要求零尺寸渲染目标，资源计数不泄漏；恢复事件后窗口与表面快照恢复到一致的非零有效状态

#### Scenario: 非法指标与原生关闭/致命错误归一化

- **WHEN** 适配器收到 `NaN`、无穷、零或负缩放因子，或收到原生关闭请求与致命平台错误
- **THEN** 非法指标返回 `InvalidConfiguration`/`Surface` 类错误且不修改上一有效快照；原生关闭被归一化为一次 `CloseRequested` 并走幂等关闭流程；致命错误被归一化为结构化错误并进入失败清理路径

### Requirement: 确定性测试后端、脚本回放与可注入故障（M1-D1）
平台无关层 MUST 提供无操作系统依赖的确定性测试适配器，由显式事件脚本驱动启动、就绪、尺寸/缩放变化、零尺寸、关闭、重复关闭、致命错误与清理，并支持在资源创建/表面绑定/事件处理/清理阶段注入故障。测试适配器 MUST NOT 读取真实时钟、启动线程、睡眠、访问 WindowServer 或依赖无序哈希遍历；相同初始配置与脚本在两个独立会话上 MUST 产生逐项相同的状态转换、错误种类、句柄代次、归一化事件、窗口/表面快照与资源计数。确定性契约测试 MUST 在接入真实 macOS 实现前先覆盖全部合法/非法生命周期转换、重复关闭、成功/失败/启动中途失败清理、尺寸/缩放与零尺寸、显式后端不可用和无静默回退。

#### Scenario: 相同脚本在两个独立实例上完全重放

- **WHEN** 用同一份包含启动、复合尺寸/缩放、零尺寸恢复、重复关闭与清理计数的脚本分别驱动两个独立测试会话
- **THEN** 两个实例逐步返回相同的状态序列、事件序列、句柄值/代次、错误集合、窗口/表面快照与资源计数，且测试进程不依赖 sleep、线程或操作系统窗口

#### Scenario: 先于 macOS 适配的契约测试矩阵完整通过

- **WHEN** 运行平台无关生命周期测试套件，枚举全部合法转换、全部非法转换、重复关闭、每个启动资源阶段失败、运行致命错误、清理失败、非法缩放、零尺寸恢复、GPU 不可用与缺失后端选择
- **THEN** 每类用例均有明确断言和预期结构化结果，成功路径终态为 `Stopped` 且计数归零，失败路径终态为 `Failed` 且已创建资源全部释放；任何静默回退、重复释放、泄漏或未知句柄重建都会被测试失败捕获

### Requirement: macOS 实窗适配隔离、成熟库与无 unsafe 扩散（M1-D1）
macOS 真实窗口 MUST 隔离在仅面向 macOS 的独立平台适配 crate 中，私有持有窗口库与 AppKit 类型，并通过实施前完成的成熟库评估与 ADR 接入平台无关契约。平台无关层、运行时、组件、语言与绘制后端 MUST NOT 依赖该适配层或窗口库；非 macOS 目标 MUST 返回明确不支持错误，Windows/Linux MUST NOT 纳入本变更。

#### Scenario: 平台差异只存在于 macOS 适配边界

- **WHEN** 检查 `rgui-window` 的公开类型、依赖闭包以及 `rgui-runtime`、组件、语言和图形后端的 Cargo metadata 与源码，并核验 macOS 适配 crate 的依赖和 `cfg` 边界
- **THEN** 平台无关契约不出现 AppKit/窗口库/原生句柄类型，`rgui-runtime` 直接依赖仍恰为 `rgui-lang` 与 `rgui-graphics-core`，组件/运行时/图形包不依赖平台适配包或窗口库；窗口库依赖只出现在 macOS 适配边界，既有无环向下 DAG 与运行期依赖审计不退化

### Requirement: 无 unsafe 扩散与依赖核验（M1-D1）
除经独立 ADR 批准的单一 macOS 最小 FFI 封装边界外，所有 workspace crate MUST 保持 `unsafe_code = "deny"` 且不得新增 `unsafe`。所选依赖 MUST 完成维护活跃度、使用面、许可证、MSRV（Rust 1.85）、架构契合度与工作区依赖审计；未核验的版本或元数据 MUST NOT 虚构。

#### Scenario: unsafe/FFI 审计与 ADR 证据一致

- **WHEN** 对全部 workspace crate 执行 `unsafe` 源码/Cargo lint 审计、依赖与许可证检查并核对窗口适配 ADR
- **THEN** 未出现直接 FFI 例外时，所有 workspace crate 均保持 `unsafe_code = "deny"` 且不存在新增 `unsafe` 块/impl；若出现已批准例外，独立 ADR、单一最小封装边界、安全审查记录与审计输出一致，且无例外扩散

### Requirement: macOS 真实窗口冒烟、成功/失败退出与可审计证据（M1-D1）
应用入口 MUST 提供保留离屏行为的 macOS 实窗冒烟模式，显式接受 `--backend cpu|gpu`，真实创建可调整大小单窗口、观察至少两次尺寸变化、接收原生关闭并完成清理后以退出码 `0` 退出。GPU 不可用 MUST 明确失败且不得回退 CPU；无窗口或超时 MUST 结构化非零退出。成功产物 MUST 记录真实命令、尺寸/缩放、状态转换与资源计数，MUST NOT 宣称 M1-D2 呈现或伪造截图。

#### Scenario: macOS 真实窗口启动、缩放、关闭并成功退出

- **WHEN** 在当前 macOS 环境以文档记录的命令和显式 `--backend cpu` 运行冒烟入口（真实 WindowServer 可用）
- **THEN** 实际创建并进入一个普通可调整大小窗口的真实事件循环，程序化请求至少两个不同的窗口尺寸并观察到对应归一化尺寸事件，随后由原生关闭路径触发 `CloseRequested`，完成 `Stopping → Stopped`、活跃资源计数为 `0`，进程以退出码 `0` 结束，产物记录与日志包含真实事件和计数

#### Scenario: GPU 不可用与无窗口环境显式失败

- **WHEN** 以 `--backend gpu` 运行且所选 GPU 后端不可用，或在没有可用 WindowServer/真实窗口环境运行冒烟，或窗口阶段超过规定超时
- **THEN** 进程以非零退出码结束，输出明确的 `BackendUnavailable`/`UnsupportedPlatformOrEnvironment`/超时结构化错误，并已完成必要清理；不会改用 CPU、不会声称 `Stopped` 成功、不会生成伪造成功产物或截图

### Requirement: M1-D1 范围边界、文档与项目验证门禁（M1-D1）
实现 MUST 仅交付 M1-D1，不得提前实现 M1-D2–M1-D4 或扩展主计划「明确不做」与 §7 排除项，并 MUST 保持既有 C01–C29 公共行为与离屏输出不回归。实现后 MUST 更新窗口生命周期、架构、框架蓝图证据和 `docs/verification.md`，只记录真实执行结果，不可用检查 MUST 如实标注。

#### Scenario: 范围审计不触碰 M1 后续交付物和排除清单

- **WHEN** 对比本轮实际改动、公开 API、测试、CLI 与规格的非目标清单，并运行既有离屏垂直切片及全工作区回归
- **THEN** 只存在单窗口生命周期/适配与其测试/文档/必要 workspace 接线；没有新字体/文本/图片呈现、输入/IME、端到端演示、布局扩展、Button 完整性或平台扩展；既有离屏 CLI 与 C01–C29 行为保持兼容，排除清单事项未被隐式实现

#### Scenario: 验证证据与实际命令结果一致

- **WHEN** 核对 OpenSpec 严格校验、Rust 格式/Clippy/全量测试/workspace checks、既有垂直切片离屏双后端、依赖与许可/unsafe 审计、目标目录检查和 macOS 实窗冒烟的命令、退出码与产物，并阅读更新后的架构/窗口生命周期/蓝图/验证文档
- **THEN** 文档中的每个通过声明都能对应到实际命令输出与产物；失败、跳过或环境不可用项被明确记录，资源释放计数、实窗尺寸变化、关闭退出与 `unsafe`/FFI 状态无相互矛盾或虚构证据
