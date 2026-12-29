# Design

## Context

当前 `rgui-lang/src/style.rs` 的 `Style` 全部字段为 `Option<...>`，通过 `Style::apply_over` 按 `other.field.or(self.field)` 逐字段覆盖；`rgui-lang/src/layout.rs` 的 `NormalizedStyle` 负责缺省归一化，`LayoutBuilder::append_node` 把节点的 `stacking_order` 直接设为当前追加序号，`build_node` 按源顺序先序建立节点。`LayoutTree::display_list` 收集全部节点并按 `stacking_order` 升序绘制可见节点，`hit_test` 按 `stacking_order` 降序检查可见节点并同时验证 `clip_rect` 与 `border_box`。

现有 `overflow: hidden` 已建立视口与隐藏祖先边框盒的嵌套裁剪，`clip_rect` 与 `visible` 已独立于层叠顺序。本轮只扩展静态 `z-index` 与层叠上下文排序，不引入定位、滚动或新的显示列表模型。关键约束是：把最终绘制顺序作为一次建树后的确定性派生结果写入现有 `stacking_order`，让显示列表与命中继续共享同一字段，且在所有 `z-index` 缺省时逐项保持当前先序结果。

## Goals / Non-Goals

**Goals:**

- 公开 `ZIndex::{Auto, Integer(i32)}` 与 `Style.z_index: Option<ZIndex>`，支持 `style!` 编译期静态语法与非法值诊断。
- 明确根节点与显式整数节点创建层叠上下文、`Auto` 不创建，并在 `LayoutNode` 公开归一化 `z_index` 与 `stacking_context` 查询字段。
- 建立可复现的层叠上下文内排序：负整数、正常流、正整数三组；显式子上下文作为原子层整体参与排序，内部 `z-index` 不逃逸。
- 保持缺省无 `z-index` 时的先序 `stacking_order`、几何、裁剪、可见性、显示列表、命中与 CPU/GPU 像素基线完全不变。
- 保持显示列表与命中测试消费同一最终 `stacking_order`，不新增第二套排序或样式推算。

**Non-Goals:**

- 不实现绝对/固定/粘性定位、包含块规则、滚动偏移、滚动条、分轴 `overflow` 或其他溢出关键字。
- 不实现完整 CSS 绘制阶段模型，不新增 `isolation`、`opacity` 分组、`transform`、`filter`、`mix-blend-mode`、伪元素或完整 CSS 层叠规则。
- 不实现 grid、文本/图片固有尺寸、增量布局、稳定节点身份、输入路由与焦点系统。
- 不引入运行期 CSS/HTML/JS 解析器、JIT、tracing GC、`unsafe` 或新 crate/第三方依赖。

## Decisions

### 1. 公开类型、布局字段与逐字段级联

在 `rgui-lang/src/style.rs` 增加并由 `rgui-lang/src/lib.rs` 重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZIndex {
    Auto,
    Integer(i32),
}

pub struct Style {
    pub z_index: Option<ZIndex>,
    // 其余字段保持既有类型
}
```

`Style` 继续保持 `Default + Clone + PartialEq`，`z_index` 缺省为 `None`。`Style::apply_over` 使用 `self.z_index = other.z_index.or(self.z_index)`：显式 `Some(ZIndex::Auto)` 覆盖旧整数，`Some(ZIndex::Integer(_))` 覆盖旧 `Auto`，`None` 保留前值。`NormalizedStyle` 增加 `z_index: ZIndex`，把 `None` 归一化为 `ZIndex::Auto`。

`LayoutNode` 增加两个公开字段：

```rust
pub z_index: ZIndex,
pub stacking_context: bool,
```

其中 `z_index` 是归一化有效值，`stacking_context` 在根节点恒为 `true`，在其他节点当且仅当 `z_index` 为 `ZIndex::Integer(_)` 时为 `true`。两者只描述层叠语义，不参与尺寸、坐标或裁剪求解。

### 2. style! 编译期接受 auto 与有符号十进制整数

在 `rgui-macros/src/css.rs` 增加 `z_index: Option<ZIndexSpec>`、`ZIndexSpec::{Auto, Integer(i32)}` 与 `z-index` 分派分支。`auto` 大小写敏感地展开为 `Some(rgui_lang::ZIndex::Auto)`；整数允许可选的前导 `+` 或 `-`，其余部分必须是一个或多个 ASCII 十进制数字，再通过 `parse::<i32>()` 检查完整 `i32` 范围。`+0`、`-0` 与前导零按数值归一化为 `ZIndex::Integer(0)`，`i32::MIN` 与 `i32::MAX` 均合法。

合法值在宏展开期直接生成 `rgui_lang::ZIndex` 字面量，不保留源字符串。同规则重复声明沿用现有行为，以最后一次为准。空值、内部空白、小数、指数、百分数、带单位值、十六进制、下划线、非 ASCII 数字、`none`/`initial`/`inherit`/`unset`、大小写不符（如 `AUTO`）以及超出 `i32` 范围的整数均编译失败，并给出包含 `z-index` 语义的诊断（例如 `非法 z-index '{value}'`）；`z_index` 等其他属性名继续走现有不支持属性诊断。该设计参考 `parse_order` 的符号与数字校验，但诊断必须使用 `z-index` 语境。

### 3. 根与显式整数节点建立层叠上下文

根节点始终建立根层叠上下文，其自身 `z_index` 无论为 `Auto` 还是任意 `Integer`，都只作为节点可查询值记录，不参与任何父级排序，也不产生逃逸。非根节点仅在 `z_index` 为 `ZIndex::Integer(_)` 时建立独立层叠上下文；负整数、零与正整数都属于显式整数，因此 `Integer(0)` 也创建上下文，而 `None` 与 `Some(ZIndex::Auto)` 归一化后都不创建。

层叠上下文资格与节点是否可见、是否被裁剪无关：被隐藏祖先裁掉的节点仍保留确定且可查询的 `z_index`、`stacking_context` 与排序位置，只是继续通过 `visible = false` 排除在显示列表和命中结果之外。

### 4. 按最近祖先上下文收集成员并稳定分组

以布局树源顺序的根先序（根、每个子节点的完整源子树递归、再下一个子节点）作为唯一先序基准；flex `order` 只改变最终位置坐标，不改变先序。对某个层叠上下文 `C`，其成员是全部“最近祖先层叠上下文为 `C`”的后代节点：从直接子节点按先序扫描，遇到显式整数节点即将其作为原子子上下文加入且不再向内为 `C` 收集；遇到 `Auto` 节点则把该节点自身加入正常流并继续向内收集其子孙。

在每个上下文内部，先输出上下文节点自身，然后按以下三组依次输出成员：

| 组 | 成员 | 组内顺序 |
|---|---|---|
| 负数组 | `Integer(z)` 且 `z < 0` 的子上下文 | `z` 升序（更负先绘制）；相同 `z` 按节点先序 |
| 正常流组 | `Auto` 节点与 `Integer(0)` 子上下文 | 统一按节点先序；不把 `Auto` 与 `Integer(0)` 再拆成两层 |
| 正数组 | `Integer(z)` 且 `z > 0` 的子上下文 | `z` 升序（较小正数先绘制）；相同 `z` 按节点先序 |

正常流组中，`Auto` 节点只输出自身绘制单元，其子孙已经作为 `C` 的成员继续排序；`Integer(0)` 节点是原子子上下文，轮到它时立即完整输出其内部层叠顺序。任何显式子上下文都先在自身层内输出上下文节点自身，再递归输出其内部三组，因此该子树的全部节点在最终顺序中连续出现。

`z-index` 比较直接使用 `i32` 的小于与等于关系，不对整数做加减、取绝对值或转换，因此 `i32::MIN` 与 `i32::MAX` 不会溢出或 panic。节点自身是否可见不改变排序计算；所有节点都获得确定位置，绘制与命中阶段再过滤 `visible`。

### 5. 上下文原子性与非上下文 Auto 节点

显式整数子上下文是原子图层：其内部任意负值或极大正值只影响该上下文内部顺序，不能让内部后代与外部上下文成员交错。例如外层上下文中的 `Integer(2)` 子树包含 `Integer(999)` 后代时，整棵 `Integer(2)` 子树仍先于外层 `Integer(3)` 兄弟输出。

`Auto` 节点不创建隔离层，因此其显式整数后代归属于最近的祖先层叠上下文：正数后代可排到外层正常流节点之后，负数后代可排到外层正常流节点之前（包括可能位于非上下文 `Auto` 祖先自身绘制之前）。这是“只有根与显式整数创建上下文”的直接结果，不是遗漏；文档会明确说明该简化模型与完整 CSS 的差异。

根层叠上下文始终先输出根节点自身，再排序其成员，因此根的负整数后代仍位于根自身绘制之后，不会落到根画布背景之后。

### 6. 用最终排序重写 stacking_order

在建树完成后执行一次层叠排序派生：按第 4 节的递归输出序列得到全部节点的绘制顺序，再按输出位置把 `stacking_order` 重写为确定、严格递增的 `u32` 名次（当前受 `LayoutNodeId` 限制的树规模内使用 `0..node_count`）。`LayoutNodeId` 仍基于建树先序分配，不随 `stacking_order` 改变；`source_id`、`source_path`、`parent`、`children`、`border_box`、`content_box`、`clip_rect`、`visible` 均保持不变。

当不存在显式整数 `z-index` 时，根是唯一上下文，其余所有节点都是正常流 `Auto` 成员并按先序输出，因此最终顺序与原建树先序完全一致，`stacking_order` 等于原节点追加序号。根节点自身设置显式整数时，由于根没有父级且自身固定为根上下文第一个绘制，子节点先序也不变。这样缺省路径不需要特判即可保持兼容。

### 7. 显示列表与命中测试共享最终顺序

`LayoutTree::display_list` 继续只输出 `visible` 节点，按最终 `stacking_order` 升序排列，并保持每个节点背景先于边框的既有命令结构。`LayoutTree::hit_test` 继续忽略非有限点与不可见节点，按最终 `stacking_order` 降序检查，仅当查询点同时位于有效 `clip_rect` 与 `border_box` 内时返回首个节点。两者只读取布局树已写入的最终顺序，不得重新解析样式、重新判断层叠上下文或重算排序。

`z-index` 不改变透明节点的可命中性：只要节点可见、裁剪允许且拥有更高最终顺序，即使没有背景色或边框，仍按既有契约优先命中。

### 8. 不变量与边界

`z-index` 只影响 `z_index`、`stacking_context` 与 `stacking_order`，不得改变布局求解、flex `order` 的定位结果、几何矩形、有效裁剪、可见性、父子关系、来源路径或节点 ID。高高度的正 `z-index` 节点若位于隐藏祖先或视口裁剪之外，仍按原裁剪不可见或不可命中；相反，低 `z-index` 节点只要可见且未被更高节点覆盖，仍正常绘制和命中。

裁剪上下文与层叠上下文彼此独立：`overflow: hidden` 不创建层叠上下文，显式整数 `z-index` 也不创建裁剪区。重复计算必须得到逐项相同的 `z_index`、`stacking_context`、`stacking_order` 与全部既有布局字段。

### 9. 兼容性与验证矩阵

1. 模型与级联：`ZIndex` 公开变体、根模块重导出、`Style::default().z_index == None`、`apply_over` 对 `Auto`/`Integer`/`None` 的覆盖与保留、`i32` 极值。
2. 宏通过/失败：`auto`、正负数、`+0`/`-0`、前导零、重复声明；空值、小数、指数、单位、非法字符、错误大小写、关键字与溢出整数的编译失败诊断。
3. 上下文资格：根始终为上下文且根 `z-index` 不逃逸；非根 `Integer(-1)`/`Integer(0)`/`Integer(1)` 为上下文，`Auto`/缺省不是。
4. 分组排序：负、正常、正三组顺序；负/正组按 `z` 升序且同值按先序；`Auto` 与 `Integer(0)` 在正常流组统一按先序；上下文自身先于其负整数后代。
5. 原子性与不逃逸：显式子上下文的内部极大正值/负值不穿过外层兄弟；`Integer(0)` 作为原子上下文在正常流位置完整输出；`Auto` 节点的显式整数后代参与最近祖先上下文排序。
6. 不变量：同一视图仅改变 `z-index` 时，节点 ID、关系、来源路径、几何、裁剪、可见性与 flex 定位不变；高 `z-index` 仍被隐藏祖先/视口裁剪；flex `order` 不改变先序或同值决胜。
7. 显示与命中：显示列表按最终顺序升序、命中按降序；重叠负/正/正常节点、同 `z` 兄弟、透明节点与被裁剪高 `z` 节点结果一致；缺省 `320 x 200` 场景的坐标、命令、命中与 CPU/GPU 像素与基线一致。
8. 文档与门禁：更新语言、布局、架构、蓝图与验证文档；运行格式、Clippy、workspace 测试、依赖策略、垂直切片双后端、OpenSpec 严格校验与差异检查；实现后完成 ECC 代码审查与 `security-review`。

## Risks / Trade-offs

- [简化绘制模型而非完整 CSS 绘制阶段] → 每个节点把背景与边框作为一个绘制单元，且 `Auto` 与 `Integer(0)` 共用正常流先序；不区分块、浮动、行内或定位阶段，也不支持 `opacity`/`transform`/`isolation` 触发的上下文。文档会明确这是当前静态样式子集的阶段性契约。
- [非上下文 Auto 祖先可能被负 z-index 后代覆盖] → 因为 `Auto` 不创建层叠上下文，负整数后代归属最近祖先上下文并排在正常流之前。该选择与“仅根与显式整数建上下文”一致，但可能与直觉不同，需通过测试与文档明确。
- [显式 Integer(0) 会创建原子上下文] → 它虽与 `Auto` 同属正常流组，但其内部正 `z-index` 不能越过后续正常流兄弟。该区分保留未来定位/隔离能力所需的上下文边界，并明确 `Integer(0)` 与 `Auto` 不等价。
- [公开 LayoutNode 元数据字段] → 扩大公开结构字段面，但可直接观察上下文资格与有效 `z-index`，减少测试和调试时反推样式/排序的需要；现有私有绘制字段继续阻止外部任意构造。
- [建树后整体重算排序] → 每次完整布局增加一次节点收集与分组排序，暂不做增量优化；换来单一真值、缺省零差异和实现可验证性，符合当前非增量布局阶段。
