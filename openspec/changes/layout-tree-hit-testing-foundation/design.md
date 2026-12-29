# Design

## Context

当前布局逻辑位于 `rgui-lang/src/layout.rs`，在 `build_display_list` 的一次递归中同时解析样式、计算子节点矩形并追加 `FillRect`/`StrokeRect`。它只支持固定像素尺寸、基础 `padding`/`gap` 与简单行/列排列，且不保留节点几何。因此：

- 组件或调用方无法查询节点在视口中的实际边框盒与内容盒；
- 同一组坐标不能在绘制之外复用于命中测试、焦点导航、滚动或无障碍几何；
- 裁剪字段虽已存在于 `DisplayList`，布局流程却始终传入 `None`；
- 非法或极端的程序化样式值可能在坐标运算中产生负数、`NaN` 或无穷并传播到后端。

本轮目标是把现有“一次性画命令”变成“可查询布局结果 + 由其派生绘制与命中”的基础闭环，同时不改变当前受支持样式的可见输出。

## Goals / Non-Goals

**Goals:**

- 由一次布局计算产出不可变的 `LayoutTree`，包含稳定于本次结果的节点标识、父子关系、来源视图路径、边框盒、内容盒、有效裁剪区域、可见性与层叠顺序。
- 让显示列表生成和命中测试都只消费 `LayoutTree`，不再各自重新解析样式或推算几何。
- 保持当前有效的像素盒模型与行/列布局结果，包括根尺寸、`padding`、`gap`、背景和边框绘制顺序。
- 为视口裁剪、边界点、重叠节点、不可见节点及非法数值定义确定且可测试的语义。
- 为后续盒模型、溢出、滚动、z 序、焦点与输入路由提供可扩展的数据模型，不在本轮提前实现这些能力。

**Non-Goals:**

- 不实现 margin、百分比、min/max、宽高比、flex grow/shrink/basis、换行、对齐、grid、绝对/固定/粘性定位、RTL 或逻辑属性。
- 不实现 `overflow` 样式、滚动视口、滚动范围计算、嵌套容器裁剪或 `z-index`/层叠上下文。
- 不实现文本测量、字体、文本布局、图片固有尺寸、DPI 与像素网格取整。
- 不实现增量布局、失效传播、布局缓存、窗口缩放或与文本/主题变化联动的重排。
- 不实现输入事件路由、焦点顺序、指针捕获、按键激活、IME 或无障碍树。
- 不改变 CPU/GPU 后端的绘制语义，不新增平台或窗口依赖，不引入 `unsafe`、运行期解释器、JIT 或 GC。

## Decisions

### 1. 本轮继续由 `rgui-lang` 承载布局，基础几何下沉到 `rgui-graphics-core`

当前 `ViewNode`、`StyleSheet`、`Style` 与布局都在 `rgui-lang` 中，组件也直接依赖它。本轮只引入布局真值层和命中查询，不拆分新的布局 crate：

- `rgui-graphics-core` 提供后端无关的 `Point`、`Rect` 查询与正面积相交语义，供绘制、布局和未来输入共同使用。
- `rgui-lang` 负责把 `ViewNode` + `StyleSheet` + `RenderTarget` 计算成 `LayoutTree`，并从树派生 `DisplayList` 与命中结果。
- `LayoutTree` 不依赖具体 CPU/GPU 后端，也不保存 GPU 资源；`rgui-graphics-core` 不反向依赖语言层。

拆分独立 `rgui-layout` crate 在布局规则显著增长或需要被不依赖语言层的运行时独立使用时更有收益；当前阶段拆包只会扩大迁移面，并把视图/样式类型再复制一套中间模型。后续若出现独立消费者，可在保持 `LayoutTree` 语义不变的前提下再抽取。

### 2. `LayoutTree` 是单次布局修订的不可变真值

建议公开契约如下（最终标识名为实现阶段可保持一致的公开 API）：

```rust
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub struct LayoutNodeId(u32);

pub struct LayoutNode {
    pub id: LayoutNodeId,
    pub parent: Option<LayoutNodeId>,
    pub children: Vec<LayoutNodeId>,
    pub tag: Tag,
    pub source_id: Option<String>,
    pub source_path: Vec<usize>,
    pub border_box: Rect,
    pub content_box: Rect,
    pub clip_rect: Rect,
    pub visible: bool,
    pub stacking_order: u32,
}

pub struct LayoutTree { /* target、root、nodes 与绘制属性快照私有保存 */ }

pub fn compute_layout<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> LayoutTree;
```

- `LayoutTree` 始终包含根节点；`root()` 返回根 `LayoutNodeId`，`nodes()` 返回按树内存储顺序排列的只读切片，`node(id)` 与 `parent(id)`/`children(id)` 提供无歧义查询。
- 节点标识按确定性先序遍历分配，单次结果内唯一且重复计算一致。它不承诺跨布局修订保持同一身份；跨修订身份要等视图 key/运行时节点模型完成后单独定义。
- `source_path` 是从视图根到该节点的子索引路径，`source_id` 是视图 `id` 属性快照；运行时可由路径定位原 `ViewNode` 而不要求视图 `id` 唯一。
- `stacking_order` 在当前阶段等于确定性绘制顺序的序号：父节点先于子节点，同一父节点下靠后的子节点更靠上。它是后续 z 序能力的稳定承载字段，但本轮不解析 `z-index`，不创建层叠上下文。
- 每个节点还会私有保存生成绘制命令所需的已解析背景色、边框色、边框宽度与圆角半径，避免 `display_list` 再次解析样式。公开查询重点是几何与身份，绘制属性公开与否不影响后续布局检查器扩展。

`LayoutTree` 采用扁平节点表加 `LayoutNodeId` 索引，而不是每个节点持有递归 `Vec<LayoutNode>`。扁平结构便于按 ID 查询、做命中排序、记录诊断信息和未来做失效子树标记；父与子只保存 ID，避免复制几何与递归所有权。

### 3. 布局计算与显示列表生成严格分层

公开流程拆为两步：

```rust
pub fn compute_layout<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> LayoutTree;

impl LayoutTree {
    pub fn display_list(&self) -> DisplayList;
    pub fn hit_test(&self, point: Point) -> Option<LayoutNodeId>;
}

pub fn build_display_list<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> DisplayList;
```

- `compute_layout` 是唯一允许解析样式与计算节点坐标的入口。
- `LayoutTree::display_list` 只按 `stacking_order` 升序遍历可见节点，使用节点保存的边框盒与绘制属性追加命令；不得访问 `ViewNode` 或 `StyleSheet`。每条绘制命令附带节点的有效裁剪区域，使后端裁剪与布局命中共享同一矩形语义。
- `build_display_list` 保留原签名，仅作为 `compute_layout(...).display_list()` 的兼容包装，避免破坏组件与垂直切片。
- 节点无背景且无边框时可以不生成绘制命令，但仍保留在布局树中并可被命中；容器与透明节点不因缺少绘制命令而消失。
- 完全位于有效裁剪区域外的节点不参与命中，也不生成绘制命令；部分可见节点保留完整边框盒与绘制矩形，由命令上的裁剪区域约束实际可见部分，避免因局部裁剪改变绘制几何。

### 4. 本轮盒模型明确为现有像素模型的规范化表达

本轮不改变现有布局规则，只把结果显式化：

- 根节点边框盒取根样式显式宽高，否则取 `RenderTarget` 的宽高；根节点坐标从 `(0, 0)` 开始。
- 行/列方向沿用 `flex_direction`，未指定时使用标签默认方向；`gap` 只加在相邻子节点之间；固定像素 `width`/`height` 保持原值，未指定时沿用当前行/列规则与固有尺寸计算。
- `border_box` 是节点参与布局、背景绘制和命中的外框。当前阶段 `border_width` 仍是绘制属性，不缩小内容盒，以免改变已验收的像素结果。
- `content_box` 由 `border_box` 四边内缩 `padding` 得到；若 `padding` 超过可用尺寸，内缩量被限制在使内容盒保持非负且不超出边框盒的范围内。行/列子节点继续相对 `content_box` 排布。
- 因为当前只支持固定像素尺寸与自动行/列规则，不引入 CSS `box-sizing` 枚举；待后续完整盒模型迭代再明确并迁移 box-sizing 语义。

### 5. 数值归一化保持 API 无 panic，并保证布局树全为有限几何

宏层 `style!` 已在编译期拒绝非法长度，但公开 `Style` 结构体允许程序化构造，仍可能传入 `NaN`、无穷或负值。为避免帧渲染和命中测试崩溃，本轮不把 `compute_layout` 改为可失败 API，而是采用确定性归一化：

- 所有长度类输入（宽、高、padding、gap）在参与计算前把非有限或负值归一化为 `0.0`；边框宽度与圆角同样归一化为有限非负值。
- 所有坐标与尺寸运算使用受控的有限值算术；若有限输入相加仍溢出为无穷，则钳制到有限边界，并保证 `right`、`bottom` 仍为有限值。
- 内容盒在边框盒内裁剪为零或正尺寸；布局树中每个矩形的四个字段必须有限，`width`/`height` 必须大于等于 `0`。
- `Rect::contains(Point)` 对非有限点、非有限矩形或负宽高返回 `false`；`Rect::intersection` 对无正面积交集或非法矩形返回 `None`。查询方法本身不得产生 `NaN`。
- 归一化不虚构诊断输出；错误定位仍由编译期宏诊断承担，程序化构造 API 的显式错误模型可在后续样式验证迭代单独设计，避免本轮同时改动多个公开契约。

### 6. 命中测试以层叠顺序、可见性和裁剪为唯一判定顺序

`LayoutTree::hit_test(point)` 使用以下确定性顺序：

1. 点或目标无效、点为非有限值时返回 `None`。
2. 从 `stacking_order` 最大的节点向最小遍历，即按精确逆绘制顺序检查。
3. 仅考虑 `visible == true` 的节点；`visible` 定义为边框盒有正面积且与有效裁剪区域有正面积交集。
4. 节点必须被其 `clip_rect` 包含，且点必须被 `border_box` 以半开区间 `[x, x + width) × [y, y + height)` 包含。
5. 第一个满足条件的节点即为最上层命中结果，返回其 `LayoutNodeId`；不进行事件冒泡或祖先回退。

因此重叠的兄弟节点由靠后的节点胜出，子节点覆盖父节点时由子节点胜出，窗口右/下边界外的点不命中，恰好位于左/上边界的点命中，恰好位于右/下边界的点不命中。是否设置背景色或边框不影响命中资格；后续若需要禁用点击或捕获，应由输入/样式迭代增加显式策略，而不是在基础命中函数中猜测。

有效裁剪区域本轮等于目标视口 `Rect::new(0, 0, target.width, target.height)`，每个节点都记录该有限 `clip_rect`。未来 `overflow`/滚动迭代把祖先裁剪与视口继续求交即可扩展本字段，不需要改变命中函数签名或显示列表裁剪模型。命中当前采用线性逆序扫描，规模适合基础验证；空间索引与子树剪枝留给性能迭代。

### 7. 测试与治理证据

验证分为四层：

- 几何契约单元测试：半开包含、边界、相交与非法值。
- 布局树快照测试：固定视口、嵌套容器、行/列、padding/gap、内容盒钳制、节点 ID/父子/来源路径、重复计算确定性。
- 命中与裁剪测试：父子覆盖、兄弟覆盖、透明节点、边界点、视口外节点、部分可见节点、非法查询点。
- 兼容与跨层测试：无非法数值时旧场景坐标与像素结果无回归；`LayoutTree::display_list` 与兼容包装一致；CPU/GPU 一致性、垂直切片、组件依赖与运行期依赖审计继续通过。

实现阶段修改 Rust 源码前必须加载 ECC 的 `rust-patterns` 与 `rust-testing`，完成后再执行 `security-review`；验证使用工作区现有的 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`，并核对依赖拓扑没有新增反向边。文档完成后同步更新蓝图中的成熟度、剩余差距与证据链接；只有验证通过才允许归档规格。

## Risks / Trade-offs

- [布局与显示列表仍同处 `rgui-lang`，后续运行时可能不希望依赖宏语言层] → 本轮保持最小迁移面，并把几何查询留在 `rgui-graphics-core`、布局树保持后端与组件无关；出现真实独立消费者时再以 OpenSpec/ADR 抽取布局 crate。
- [在 `compute_layout` 中静默归一化非法值可能掩盖程序化样式错误] → 宏层继续在编译期报错；归一化只为保证公开数据 API 不 panic 和几何有限。后续可增加只读校验/诊断入口，而本轮不改变兼容函数签名。
- [节点 ID 仅在同次布局内稳定，不能直接作为事件状态身份] → 同时保留来源路径，并明确跨重排身份由后续 key/运行时迭代裁决，避免提前固化错误身份模型。
- [视口裁剪尚不能表达容器溢出] → 树模型先提供 `clip_rect` 真值和统一裁剪链路，后续只需增加祖先裁剪求交，不重写绘制或命中接口。
- [线性命中测试在大规模树上不是最终性能形态] → 本轮以语义正确和几何一致为先，保留按层叠顺序逆序遍历，后续可在此基础上增加空间索引而不改变结果。
- [把裁剪附加到每条命令可能暴露 CPU/GPU 对边界裁剪的细微差异] → 先对比现有场景像素与容差；若裁剪语义不一致，修复应位于共享几何/后端契约并单独记录，不得通过不同命中/绘制裁剪规则规避。

## Migration Plan

1. 在 `rgui-graphics-core` 增加 `Point` 与安全 `Rect` 查询，并先通过边界与非法值单元测试。
2. 在 `rgui-lang` 引入 `LayoutTree`/`LayoutNode`/`LayoutNodeId` 与 `compute_layout`，把现有递归计算改写为先生成节点表，补齐确定性、盒模型、钳制与损坏输入检查。
3. 实现 `LayoutTree::display_list`，将 `build_display_list` 改为兼容包装；验证旧布局测试、组件与垂直切片的坐标和像素结果。
4. 实现 `LayoutTree::hit_test` 与重叠、透明、裁剪、边界测试，确认命中几何与绘制几何来自同一树节点。
5. 更新文档、蓝图成熟度与验证证据，执行全量质量门禁与 Rust/安全审查；交付确认后再执行 OpenSpec 同步与归档，不提前提交 Git。

回滚策略：`compute_layout`、`LayoutTree` 与 `Point` 是新增 API，旧 `build_display_list` 签名保留。若实现阶段发现兼容风险，可回退布局内部重构到原递归路径而保留已确认的规格边界；在用户确认交付前不提交、不推送。

## Open Questions

无阻塞问题。本轮将“视口裁剪、无 overflow/z-index、无增量布局、无文本测量、节点 ID 仅单次修订内稳定”明确为本阶段边界；如果希望在实现前加入 `overflow: hidden` 或独立 `rgui-layout` crate，应在规格审批时直接提出并修订提案。
