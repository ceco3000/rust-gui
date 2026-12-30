# Change: 建立静态 overflow: clip 与基础裁剪边距能力

## Why

当前布局系统已经具备五变体 `Position`、四变体 `Overflow`、逐轴 `overflow_x`/`overflow_y`、确定性滚动容器、最终视觉裁剪、显示列表、命中测试和无窗口运行时滚轮处理，但 `Overflow` 仍缺少不回滚的静态裁剪模式。需要裁剪但绝不提供滚动行为的容器目前只能借助 `Hidden` 或可滚动模式近似，既无法表达“无滚动机制的静态裁剪”，也无法在需要时为裁剪区域保留基础的安全边距。

本轮补齐 `Overflow::Clip` 与基础 `overflow-clip-margin` 子集：`Clip` 不建立滚动容器、不参与滚轮与粘性滚动参考，只对非固定后代执行裁剪；基础裁剪边距仅扩展有效 `Clip` 轴。实现保持旧四变体、默认值、零偏移、单个 `clip_rect`、现有布局入口与 CPU/GPU 消费契约兼容，不扩展为完整 CSS 溢出模型。

## What Changes

- 在 `rgui_lang::Overflow` 新增 `Clip`，公开变体扩展为 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto`，保留既有 trait 与源兼容用法。
- 在 `Style` 新增 `overflow_clip_margin: Option<f32>`，缺省 `None`；`Style::apply_over` 对裁剪边距独立使用 `other.or(self)`，`overflow` 简写不得重置它。
- 在 `LayoutNode` 新增归一化权威字段 `overflow_clip_margin: f32`，缺省 `0.0`；保留 `overflow` 为兼容聚合投影，优先级更新为 `Visible < Clip < Hidden < Auto < Scroll`。
- 扩展 `style!` 编译期水平/纵向溢出关键字，大小写敏感地接受 `clip`；新增 `overflow-clip-margin` 基础语法，仅接受无符号有限非负裸数字或 `px` 后缀，对负数、百分比、指数、特殊值、错误大小写、额外 token 与畸形输入给出属性语境诊断。
- 定义 `Clip` 轴静态语义：只裁剪非固定后代，不裁剪自身，不施加滚动偏移，最大滚动范围恒为零，不建立滚动容器，不作为粘性定位的同轴滚动祖先，不参与滚轮祖先查找与运行时滚动键保留。
- 定义 `overflow-clip-margin` 基础语义：只对解析后有效溢出为 `Clip` 的轴，把该轴最终视觉 `border_box` 区间向两端各扩展归一化 margin；`Visible`、`Hidden`、`Scroll`、`Auto` 轴不因该属性扩展。
- 将 `Clip` 与 `overflow-clip-margin` 纳入嵌套裁剪、视口、相对/绝对/粘性定位、固定子树双轴重置、显示列表、命中测试、空交集归一化与可见性规则。
- 保持正常流、父子关系、来源路径、节点身份与层叠顺序不变；被裁后代保留完整布局与最终几何，`clip_rect` 继续是显示和命中共同消费的唯一裁剪几何。
- 明确极端或非有限裁剪边距归一化为零，正值安全钳制；连续布局与 CPU/GPU 双后端消费同一 `DisplayList` 保持确定一致，不引入新依赖或架构红线例外。
- 补充样式/宏、布局、嵌套裁剪、定位组合、固定逃逸、滚轮不滚动 `Clip`、运行时同步、极端数值与双后端测试；实现后更新语言、几何、架构、蓝图与验证文档至版本 `1.12`，移除 `overflow: clip` 尚未实现的过期声明。

明确不纳入本轮：`clip-path`、圆角精确裁剪、滚动条绘制或占位、惯性/平滑/吸附、滚动事件、完整 CSS `overflow-clip-margin` 语法、滚动链/完整 CSS scroll coupling、`transform`/`translate`、grid、文本测量、增量布局、稳定跨修订节点身份、原生窗口、IME、pointer capture 与完整无障碍；不引入新 crate/第三方依赖、运行期解析器、JIT、tracing GC、`unsafe` 或反向依赖。

## Capabilities

### New Capabilities

- `layout-overflow-clip`: 定义 `Overflow::Clip`、`overflow-clip-margin` 公开字段与宏语法、无滚动静态裁剪语义、仅 Clip 轴扩展裁剪区间、与其他裁剪/定位/固定子树的组合、显示命中一致性、数值安全、双后端一致性与版本 `1.12` 文档证据。

### Modified Capabilities

- `layout-overflow-clipping`: 纳入第五变体 `Clip` 和裁剪边距，更新五变体公开类型、编译期语法、非固定后代裁剪、嵌套扩展区间求交、显示/命中与跨后端一致性。
- `layout-scroll-container`: 明确 `Clip` 不是可滚动容器且滚动范围恒为零，更新五变体级联与语法、滚动键保留、固定逃逸及文档边界。
- `layout-per-axis-overflow`: 公开 `overflow_clip_margin`，保持简写不重置边距，将逐轴裁剪扩展为五变体并更新聚合优先级、数值安全与文档版本。
- `layout-tree-foundation`: 公开 `LayoutNode.overflow_clip_margin` 与五变体聚合投影，把 `Clip` 扩展区间纳入统一有效裁剪、可见性、数值安全和架构兼容条款。
- `layout-relative-positioning`: 将 `Clip` 与裁剪边距纳入最终视觉几何、固定视口裁剪与可见性，并修正四变体文档声明。
- `layout-absolute-positioning`: 非固定绝对后代消费 `Clip` 及其裁剪边距，固定绝对子树继续同时逃逸祖先 `Clip` 与边距，并更新文档版本。
- `layout-fixed-positioning`: 固定节点及固定子树继续隔离祖先所有裁剪模式，包括 `Clip` 及裁剪边距；自身内部 `Clip` 与边距仍作用于非固定后代。
- `layout-sticky-positioning`: 明确粘性节点受祖先 `Clip` 与扩展裁剪区间约束，`Clip` 不作为同轴滚动参考，并更新文档版本。
- `headless-interaction-runtime`: 明确滚轮祖先选择与滚动状态同步仅接受 `Scroll`/`Auto`，`Clip` 不参与滚动，并移除 `overflow: clip` 后续能力的过期声明。

## Impact

- `rgui-lang`: 扩展 `Overflow`、`Style` 与 `LayoutNode` 公共模型，更新级联、归一化、聚合投影、裁剪区间扩展、可见性与定位组合，不改变既有布局函数签名。
- `rgui-macros`: 扩展逐轴溢出关键字与新增 `overflow-clip-margin` 编译期解析，保持无运行期 CSS 解析和清晰非法输入诊断。
- `rgui-runtime`: 无需新增滚动状态结构；滚轮祖先查找与 `sync` 继续仅接受 `Scroll`/`Auto`，新增 `Clip` 自动不参与滚动。
- 测试与组件: 新增五变体样式与宏、边距级联、Clip 非滚动、单轴扩展、嵌套求交、定位/固定/粘性组合、命中/显示一致、极端数值与 CPU/GPU 测试，保留既有四变体行为基线。
- 文档与治理: 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 至版本 `1.12`，明确基础子集和剩余能力差距。
