# Design

## Context

当前布局系统已具备五变体 `Position`、五变体 `Overflow`、逐轴溢出、静态 `Clip` 与 `overflow-clip-margin`、确定性滚动容器、粘性定位、固定隔离、最终视觉裁剪、显示列表、命中测试、层叠上下文与无窗口交互运行时。现有样式与布局层可以把节点在正常流、相对定位、粘性定位、滚动和固定边界中求解到最终视觉几何，但没有可表达静态 2D 平移的公开类型或编译期语法。

本轮在保持正常流、绝对定位包含块、滚动范围、粘性求解输入、层叠结果、单个 `Rect` 型 `clip_rect` 和既有公开布局入口签名不变的前提下，加入受限的静态 `transform: translate(...)` 基础子集。该子集只改变最终视觉几何，不引入矩阵、旋转、缩放或运行期 CSS 解析器，并为后续更完整的变换模型保留兼容扩展点。

## Goals / Non-Goals

**Goals:**

- 公开 `Transform::Translate { x, y }`、`Style.transform: Option<Transform>` 与 `LayoutNode.translate: Point`，保持既有字段和设备/布局入口签名兼容。
- 扩展 `style!` 在编译期接受受限、大小写敏感的 `transform: translate(...)` 语法，并提供包含 `transform` 属性语境的诊断。
- 明确 `translate` 只进入最终视觉几何：不改变正常流、尺寸、兄弟、父尺寸、flex、margin、padding、`order`、节点身份、父子关系、`children` 顺序、`source_path`、滚动范围与偏移、粘性求解输入、绝对定位包含块或层叠结构。
- 明确祖先滚动、相对定位、粘性视觉位移、祖先与自身 `translate` 的最终视觉累计顺序，并让父 `translate` 向非固定后代传播且嵌套累加。
- 在 `Position::Fixed` 边界重置祖先滚动、相对位移、粘性视觉位移、继承 `translate` 与继承裁剪基准，保留固定节点自身 `translate` 及嵌套固定再次重置的语义。
- 让最终视觉 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 成为裁剪、显示列表与命中的唯一消费接口，并保证 CPU/GPU 双后端一致。
- 提供可重复、有限、无 panic 的数值归一化与钳制，更新语言、几何、架构、蓝图与验证文档至版本 `1.13`。

**Non-Goals:**

- 不实现 `rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比 `translate`、`calc(...)`、复杂表达式或完整 CSS transform 包含块/层叠上下文规则。
- 不实现 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS sticky 包含块条件或 scroll coupling。
- 不实现 grid、文本测量、增量布局、原生窗口、IME、pointer capture 或完整无障碍。
- 不引入新 crate、第三方依赖、运行期 CSS 解析器、反向或循环依赖、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 公开 API 与兼容字段

在 `rgui_lang` 根模块公开并重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transform {
    Translate { x: f32, y: f32 },
}
```

`Style` 新增 `pub transform: Option<Transform>`，缺省为 `None`，并保持既有 `Default`、`Clone`、`PartialEq` 以及所有既有样式字段语义。`Style::apply_over` 对 `transform` 独立执行：

```rust
self.transform = other.transform.or(self.transform);
```

既有样式字段的级联行为不因新增字段而改变。`LayoutNode` 新增公开归一化字段 `pub translate: Point`，缺省为 `(0, 0)`；它只记录节点自身解析后的 `translate`，不包含祖先累计、滚动、相对定位或粘性位移。既有公开字段、布局入口、`Clip` 与溢出语义保持兼容。

### 2. 编译期 `style!` 语法与诊断

`style!` SHALL 精确、大小写敏感地接受以下两种声明形式：

```css
transform: translate(12px, -4.5px);
transform: translate(12px);
```

单参数形式等价于 `y = 0`。每个参数允许可选 `+`/`-`、至少一个 ASCII 数字、至多一个小数点，并可选小写 `px` 后缀；裸数字按像素解释。参数周围允许 ASCII 空白，两个参数用逗号分隔，重复声明以最后一次为准。函数名必须精确为小写 `translate`，函数名与 `(` 之间不得有空白。`-0.0` SHALL 归一化为 `0.0`。合法值直接展开为 `rgui_lang::Transform::Translate { x, y }`，不生成运行期解析路径。

编译器 MUST 拒绝：`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、`none`、百分比、`calc(...)` 与表达式、科学计数法、`NaN`、`infinite`、超出 `f32` 的值、错误大小写、数字与单位间空格、符号与数字间空格、空参数、额外逗号或 token、畸形括号，以及函数名与 `(` 间空白。所有诊断必须包含 `transform` 属性语境并指出声明错误；不得生成可执行样式规则。

### 3. 最终视觉传播与嵌套累计

`translate` 只影响最终视觉几何。对每个非固定节点，最终视觉累计按确定顺序进行：先应用祖先滚动造成的几何平移，再应用相对定位位移，再应用粘性视觉位移，最后应用祖先与自身 `translate`。父节点的 `translate` 向非固定后代传播，嵌套 `translate` 以 `f64` 中间精度累加后安全转换回有限公开值。

`Absolute` 非固定后代在最终视觉阶段继承并累计祖先 `translate`，但 `translate` 不改变其绝对定位包含块、inset 求解输入或自动尺寸求解。粘性的合法区间、活动 inset、参考滚动容器与最终偏移求解输入均不计入 `translate`；滚动范围、滚动偏移、滚动容器的可滚动身份与 `source_path` 键也不因 `translate` 改变。`translate` 不创建层叠上下文，不修改 `z_index`、`stacking_context` 或 `stacking_order`。

### 4. 固定边界重置与嵌套固定

进入 `Position::Fixed` 时，将祖先累计的滚动平移、相对定位位移、粘性视觉位移和继承 `translate` 全部重置，并重置继承裁剪基准到目标视口。固定节点自身 `translate` 仍作用于其自身与内部非固定后代；固定节点继续以目标视口作为包含块和裁剪基准。固定节点内部的裁剪容器与嵌套固定节点按同一规则独立计算；进入嵌套固定节点时再次重置外层固定节点传播下来的 `translate`，不泄露外层固定节点的视觉位移。

### 5. 裁剪、可见性、显示与命中共享最终几何

节点自身 `translate` 更新其最终视觉 `border_box` 与 `content_box`。被祖先裁剪的后代仍保留完整最终几何，不因被裁剪而回写布局树。节点最终视觉 `border_box` 裁剪其非固定后代；固定节点及其固定子树按既有规则逃逸祖先裁剪并重新以目标视口为基准。`clip_rect` 仍是唯一公开裁剪几何，`translate` 后的最终边框盒与祖先裁剪区和视口求交后决定 `visible`。移出有效区域的节点不可见且不可命中，移回后恢复可见与命中。

`display_list` 与 `hit_test` SHALL 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`；不得重新解析 `transform`、重新累计 `translate`、重新计算定位或重新求交裁剪。显示列表按最终层叠顺序输出可见节点，命中测试按逆序检查可见节点，保证两者一致。

### 6. 数值安全与双后端一致

程序化 `Transform::Translate` 中的 `NaN`、正负无穷按既有 `normalize_signed` 规则归零；有限极端值钳制到 `±MAX_LAYOUT_EXTENT`。累计、坐标换算与边界运算使用 `f64` 中间精度，公开坐标有限且 `-0.0` 归零；矩形宽高保持非负且 `content_box` 不越出 `border_box`。零视口、极端嵌套、极大或非有限输入都不得产生 `NaN`、无穷、panic 或不确定结果。

相同视图、样式、视口、滚动偏移与布局入口连续计算 SHALL 产生逐项一致的节点、几何、裁剪、可见性、层叠与显示结果。CPU 与 GPU 后端消费同一 `DisplayList`，并在既有容差内产生一致的矩形、裁剪与像素结果；旧零平移基线与双后端像素基线不得回归。

### 7. 文档、测试与治理

实现完成后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至版本 `1.13`，移除“基础 `transform`/`translate` 完全未实现”的过期声明，准确记录受限静态 `translate` 子集、语法、最终视觉累计、固定隔离、裁剪/命中、双后端证据与剩余非目标。

测试至少覆盖宏合法/非法语法、`Style` 级联、`LayoutNode.translate` 归一化、正常流不变量、祖先传播与嵌套累计、相对/绝对/固定/粘性/滚动组合、裁剪与可见性、显示/命中一致、极端数值和 CPU/GPU 双后端。实现前须加载 ECC `rust-patterns` 与 `rust-testing`，实现后执行代码审查、安全审查和项目完整验证门禁；不得在本规格确认前修改实现代码。

## Risks / Trade-offs

- [新增 `Transform` 变体与 `Style` 字段可能影响穷尽匹配] -> 只新增公开字段与小型枚举并保持既有字段、入口和默认行为不变；测试覆盖既有调用与序列化/比较场景。
- [把 `translate` 误写回正常流会破坏布局不变量] -> 将其严格放在最终视觉累计阶段，布局求解、滚动、粘性与绝对包含块均只读原始输入，并用不变量测试锁定。
- [固定节点与嵌套固定组合容易泄漏祖先平移] -> 在每次进入固定边界时统一重置滚动、相对、粘性与继承 `translate` 及裁剪基准，固定自身平移仅作用于自身及内部非固定后代。
- [宏解析过度扩展成 CSS 解析器] -> 仅支持精确小写 `translate(...)` 的一/两参数静态语法，明确拒绝复数函数、表达式、百分比和非有限值，并保持无运行期解析器。
- [极端坐标或累计产生非有限值] -> 统一经 `normalize_signed`、`f64` 中间精度与安全上限钳制，并覆盖负零、空视口、溢出与非有限输入。
