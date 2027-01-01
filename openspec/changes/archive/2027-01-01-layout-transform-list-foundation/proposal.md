# Change: 建立受限静态二维 transform 列表基础

## Why

版本 `1.17` 已具备受限单函数 `translate`、`scale`、`rotate`、`skew`、本地未缩放 `transform-origin`、公开 `Affine2D`、精确凸多边形裁剪、`parent ∘ own` 视觉传播、逆仿射命中及 CPU/GPU 局部空间 SDF。当前 `style!` 仍明确拒绝多函数 `transform` 列表，`Transform` 与节点元数据也只能表达单个函数，无法用多个受限二维仿射函数组合出顺序相关的最终视觉几何。

本轮推进下一项独立的二维仿射能力：在既有限制内支持 1 至 8 个受限静态二维函数的 `transform` 列表，严格编译期解析、从左到右累积矩阵、整个列表只应用一次 `transform-origin`，并通过固定的内联公开列表模型保留顺序和现有单函数兼容性。本能力继续复用现有 `Affine2D`、精确凸裁剪、逆仿射命中、显示列表与 CPU/GPU 管线，不引入完整 CSS transform 引擎、运行期解析器、新依赖或 `unsafe`。

## What Changes

- 在 `rgui_lang` 新增公开常量 `MAX_TRANSFORM_FUNCTIONS = 8`、四函数公开枚举 `TransformFunction`、固定容量内联 `TransformList`（保持 `Debug + Clone + Copy + PartialEq`）与 `TransformListError`，并新增 `Transform::List(TransformList)`。保留既有 `Transform::{Translate, Scale, Rotate, Skew}` 字段、`Style.transform: Option<Transform>` 与 `Style` 级联“最后一次声明整体替换”语义。
- `TransformList` SHALL 提供安全程序化构造与只读访问：空列表或超过 8 项返回错误，合法 1 至 8 项按输入顺序保存并沿用既有非有限值/极端值归一；显式单位函数列表仍是有效的 `Some`。宏对单函数继续展开为原单函数变体，对 2 至 8 个函数展开为 `Transform::List`，程序化单元素列表也保持合法。
- 扩展 `style!` 的编译期 `transform` 解析：按原有参数规则解析 1 至 8 个严格小写 `translate`、`scale`、`rotate`、`skew` 函数，函数之间必须由一个或多个 ASCII 空白分隔，禁止以逗号或相邻括号分隔函数；空项、尾随/双逗号、错误参数数量、其他单位、百分比/`calc`/表达式、科学计数法、非有限值、错误大小写、`skewX`/`skewY`、嵌套括号、额外 token、畸形括号及超过上限 MUST 编译失败并保留对应函数与 `transform` 诊断语境。
- 锁定列表组合语义：`F1 F2 ... Fn` 等价于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右侧函数先作用于点；实现以 `Affine2D::IDENTITY` 开始按列表顺序执行 `acc = acc.after(Fi)`。`transform-origin` 仅对完整列表应用一次，自身矩阵为 `T(origin) ∘ list ∘ T(-origin)`，`local_to_final` 继续严格满足 `parent ∘ own`。
- `LayoutNode` 新增完整规范化 `transform_list: Option<TransformList>`，保留自身函数顺序且不累计祖先；仅含单个函数时旧 `translate`/`scale`/`rotate`/`skew_*` 字段维持既有记录规则，多函数列表时旧单函数字段回退默认值 `(0, 0)`、`(1, 1)`、`0`、`0`、`0`。有效 transform、原子层叠上下文与包含块候选仍由原始 `Style.transform.is_some()` 判定，显式全零/单位列表不丢失存在性。
- 列表自身、单个函数或与祖先组合后产生奇异/近奇异、非有限映射或退化几何时，复用既有不变量：公开结果有限、`visible = false`、不生成显示命令、不可命中、无 panic、重复布局确定。非奇异列表继续通过精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、局部空间 SDF 与全部凸半平面渲染，不新增后端特定分支。
- 新增 `layout-transform-list-foundation` 能力，并同步更新编译期语言、变换公开模型、原心缩放、旋转仿射、包含块/层叠、布局树与 skew 能力的受影响规格及未来文档至 `1.18`。明确保留 `skewX`/`skewY`、百分比与 `calc()`、三维变换、`clip-path`、动画、完整 CSS transform、grid、文本测量、增量布局、运行期 CSS/几何解析器、新依赖、`unsafe`、JIT 与 tracing GC 为非目标。

## Capabilities

### New Capabilities

- `layout-transform-list-foundation`: 定义版本 `1.18` 的受限静态二维多函数 `transform` 列表公开模型、1 至 8 项约束、严格编译期解析、列表矩阵顺序、单一原点应用、节点列表元数据、布局/包含块隔离、奇异可见性/显示/命中、数值安全、CPU/GPU 一致性及验证边界。

### Modified Capabilities

- `compile-time-language`: 将 `transform` 从单函数迁移为 1 至 8 个受限函数的空白分隔列表，同时保留单函数展开兼容和完整非法语法拒绝矩阵。
- `layout-transform-translate`: 公开变换模型扩展 `TransformFunction`、`TransformList` 与 `Transform::List`；节点公开完整列表元数据并保持旧单函数字段兼容。
- `layout-transform-scale-origin`: `transform-origin` 语义扩展到完整函数列表仅应用一次，单函数与列表均围绕本地未缩放原点执行并保持布局隔离。
- `layout-transform-rotate-affine`: 精确仿射公开模型、组合顺序、裁剪、显示、局部 SDF 与 CPU/GPU 契约覆盖有序列表及列表奇异降级。
- `layout-transform-containment`: 有效 transform、原子层叠上下文与包含块候选覆盖 `Transform::List` 和显式单位列表，求解仍不读取最终仿射。
- `layout-tree-foundation`: `LayoutNode` 新增规范化 `transform_list`，公开真值、精确多边形与命中覆盖单函数与多函数列表。
- `layout-transform-skew-foundation`: 从剩余非目标移除多函数列表，明确 `skew` 可作为列表中一项参与顺序组合、单一原心和奇异不变量。

## Impact

- `rgui-lang`: 新增固定内联列表与其错误/访问 API，扩展 `Transform`、重导出、归一化、布局自身仿射与 `LayoutNode` 元数据；不改变 `Style.transform` 字段类型。
- `rgui-macros`: 将单函数解析重构为列表扫描与既有参数解析器的组合，严格处理空白、括号层级、逗号归属、数量上限和诊断；不引入运行期字符串解析。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增几何类型、依赖、GPU uniform/storage 字段或后端特定列表分支，继续消费最终 `Affine2D`、精确 `Clip` 与显示列表，并增加多函数顺序、精确裁剪/命中及 CPU/GPU 回归。
- 测试与文档: 新增列表 API、编译通过/失败、顺序/原点/祖先传播、节点元数据、奇异/退化、精确裁剪/命中与 CPU/GPU 对比测试；实现验证通过后更新语言、几何、架构、框架蓝图与验证文档至 `1.18`。
