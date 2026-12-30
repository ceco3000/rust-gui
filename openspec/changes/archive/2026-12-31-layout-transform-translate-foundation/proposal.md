# Change: 建立静态 2D transform translate 基础

## Why

当前布局系统已经具备五变体 `Position`、五变体 `Overflow`、逐轴溢出、静态 `Clip` 与 `overflow-clip-margin`、确定性滚动容器、粘性定位、固定隔离、最终视觉裁剪、显示列表、命中测试、层叠上下文与无窗口交互运行时，但样式与布局层仍缺少轻量、编译期可验证的 2D 变换能力。需要在不改变正常流、绝对定位包含块、滚动范围、粘性求解与层叠结构的前提下，提供仅影响最终视觉几何的静态平移能力，为后续更完整的变换模型建立可验证基础。

本轮补齐受限的静态 `transform: translate(...)` 子集：`Transform` 公开类型、`Style.transform` 级联、`LayoutNode.translate` 归一化字段、`style!` 编译期解析与诊断、最终视觉阶段祖先传播与嵌套累计、固定定位边界隔离、裁剪/可见性/显示/命中统一消费，以及 CPU/GPU 双后端一致性和版本 `1.13` 文档证据。不引入运行期 CSS 解析器，不扩展为完整 CSS transform 系统。

## What Changes

- 在 `rgui_lang` 根模块公开并重导出 `Transform` 枚举，本轮仅包含 `Transform::Translate { x: f32, y: f32 }`，支持 `Debug + Clone + Copy + PartialEq`。
- 在 `Style` 新增 `transform: Option<Transform>`，缺省 `None`；`Style::apply_over` 对 `transform` 独立使用 `other.transform.or(self.transform)`，不改变既有样式字段级联规则。
- 在 `LayoutNode` 新增公开归一化字段 `translate: Point`，缺省 `(0, 0)`，只记录节点自身 translate，不包含祖先累计、滚动、相对定位或粘性位移；既有公开字段与布局入口签名保持不变。
- 扩展 `style!` 编译期语法，精确、大小写敏感地接受 `transform: translate(x)` 与 `transform: translate(x, y)`：参数可选 `+`/`-`，至少一个 ASCII 数字，至多一个小数点，可选小写 `px` 后缀，裸数字按像素；参数周围允许 ASCII 空白，参数间用逗号分隔；单参数形式 `y = 0`；重复声明以最后一次为准；`-0.0` 归一化为 `0.0`。
- 明确编译期拒绝 `rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、`none`、百分比、`calc(...)`/表达式、科学计数法、`NaN`、`infinite`、超出 `f32`、错误大小写、数字与单位间空格、符号与数字间空格、空参数、额外逗号或 token、畸形括号及函数名与 `(` 间空白，诊断必须包含 `transform` 属性语境。
- 定义 `translate` 只影响最终视觉几何：不改变正常流、尺寸、兄弟、父尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动范围与滚动偏移、粘性求解输入、绝对定位包含块、`z-index`、`stacking_context` 或 `stacking_order`；也不创建层叠上下文、绝对包含块或滚动容器。
- 定义最终视觉累计顺序：祖先滚动、相对定位位移、粘性视觉位移、祖先和自身 `translate`；父 `translate` 向非固定后代传播并嵌套累加，`Absolute` 非固定后代同样累计祖先 `translate`，粘性求解输入与滚动范围不计入 `translate`。
- 定义固定定位隔离边界：进入 `Position::Fixed` 时重置祖先滚动、祖先相对位移、祖先粘性视觉位移、继承 `translate` 与继承裁剪基准；固定节点自身 `translate` 仍作用于自身及后代；固定节点继续以目标视口为包含块与裁剪基准；嵌套固定节点再次重置并隔离外层固定节点 `translate`。
- 定义裁剪与显示命中语义：节点自身 `translate` 更新最终 `border_box`/`content_box`；被裁剪后代保留完整最终几何；节点最终视觉 `border_box` 裁剪非固定后代；`clip_rect` 仍是唯一公开裁剪几何；`translate` 后与祖先裁剪区和视口求交决定 `visible`，移出不可见不可命中、移回恢复；`display_list` 与 `hit_test` 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`。
- 定义数值安全与兼容性：程序化 `NaN`/无穷按既有 `normalize_signed` 归零，有限极端值钳制到 `±MAX_LAYOUT_EXTENT`，中间计算使用 `f64`，公开坐标有限且 `-0.0` 归零，矩形宽高非负且 `content_box` 不越出 `border_box`；重复布局结果确定一致，CPU/GPU 消费同一 `DisplayList` 并在既有容差内一致。
- 补充宏、样式级联、布局传播、定位/裁剪/固定/粘性/层叠/滚动组合、显示命中、极端数值与 CPU/GPU 双后端测试；实现后更新语言、几何、架构、蓝图与验证文档至版本 `1.13`，移除“基础 `transform`/`translate` 完全未实现”的过期声明。

明确不纳入本轮：`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比 `translate`、`calc(...)` 与复杂表达式、完整 CSS transform 包含块或层叠上下文、`clip-path`、grid、文本测量、增量布局、原生窗口、IME、pointer capture 与完整无障碍；不引入新 crate/第三方依赖、运行期解析器、JIT、tracing GC、`unsafe` 或反向依赖。

## Capabilities

### New Capabilities

- `layout-transform-translate`: 定义公开 `Transform` 类型、`Style.transform` 级联、`LayoutNode.translate` 归一化字段、`style!` 编译期 `translate(...)` 语法与诊断、仅影响最终视觉几何的平移语义、祖先传播与嵌套累计、固定定位边界隔离、裁剪/可见性/显示/命中一致性、数值安全、双后端一致性与版本 `1.13` 文档证据。

### Modified Capabilities

- `compile-time-language`: 将 `style!` 的 CSS 风格静态子集扩展到受限 `transform: translate(...)` 语法，明确前缀、大小写、数值格式、参数数量、重复声明与 `transform` 属性语境诊断，并保持无运行期解析。
- `layout-tree-foundation`: 公开 `LayoutNode.translate`，明确最终视觉几何、`clip_rect`、`visible`、`hit_test` 与显示列表统一消费 `translate` 结果，保持正常流、树关系、滚动与层叠不变量和有限性。
- `layout-relative-positioning`: 将 `translate` 纳入最终视觉平移累计，保持相对偏移求解输入、正常流几何、`relative_offset` 与固定隔离边界不变，并更新文档版本。
- `layout-absolute-positioning`: 明确非固定绝对后代在最终视觉阶段累计祖先 `translate`，固定绝对子树隔离祖先 `translate`，且 `translate` 不改变绝对包含块或求解输入，并更新文档版本。
- `layout-fixed-positioning`: 明确固定边界同时隔离祖先 `translate` 与既有滚动、相对、粘性位移和裁剪；固定节点自身 `translate` 作用于自身与后代，嵌套固定节点再次重置，并更新文档版本。
- `layout-sticky-positioning`: 明确粘性求解输入与阈值不包含 `translate`，粘性最终视觉位移与祖先 `translate` 在最终视觉阶段累计且受祖先最终边框盒裁剪，并更新文档版本。
- `layout-overflow-clipping`: 将 `translate` 后的最终视觉 `border_box` 纳入非固定后代裁剪与可见性判定，保持 `clip_rect` 单一权威与显示命中一致，并更新文档版本。
- `layout-overflow-clip`: 将 `translate` 纳入 `Clip` 与裁剪边距的最终视觉求交，保持 `Clip` 非滚动身份与几何不变量，并更新文档版本。
- `layout-per-axis-overflow`: 明确 `translate` 不改变逐轴溢出模式、滚动范围或偏移，仅进入最终视觉几何与逐轴裁剪求交，并更新文档版本。
- `layout-scroll-container`: 修正五变体规格表述，明确滚动范围、滚动偏移与粘性参考排除 `translate`，最终视觉几何统一累计滚动与 `translate`，并更新文档版本。
- `layout-stacking-contexts`: 明确 `translate` 不创建层叠上下文、不改变 `z_index`、`stacking_context` 或 `stacking_order`，并更新文档版本。
- `headless-interaction-runtime`: 明确交互命中继续使用布局树最终几何与 `stacking_order`，`translate` 后的显示、命中与重放结果确定一致，并更新文档版本。

## Impact

- `rgui-lang`: 新增 `Transform`、`Style.transform`、`LayoutNode.translate`，在最终视觉阶段累计与传播 `translate`，保持既有布局入口、几何查询与层叠契约兼容。
- `rgui-macros`: 扩展 `style!` 编译期 `transform: translate(...)` 解析与诊断，不新增运行期解析路径。
- `rgui-runtime`: 消费布局树最终几何进行显示、命中与交互，`translate` 不改变滚动状态结构或事件语义。
- 测试与组件: 新增宏、样式级联、正常流不变量、祖先传播、固定隔离、裁剪/可见性/显示/命中、数值安全与 CPU/GPU 双后端测试，保留既有布局与渲染基线。
- 文档与治理: 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至版本 `1.13`，准确记录基础子集、组合规则与剩余能力差距。
