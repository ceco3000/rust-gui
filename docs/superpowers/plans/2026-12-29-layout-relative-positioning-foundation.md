# 相对定位与 inset 偏移基础实现计划

> **执行状态：已完成实现、验证与归档。**

> **For agentic workers:** 按本计划逐任务执行 TDD：先写失败测试，再做最小实现，复跑后记录真实结果。未获用户明确要求时不得执行 `git commit`、创建分支、推送、同步规格或归档。

**Goal / 目标：** 在现有静态样式、编译期 `style!` 宏、正常流布局、`overflow: hidden` 裁剪、显示列表、命中测试与静态 `z-index` 基础上，交付蓝图第 6.4 节的下一组独立能力：公开 `Position` 与 `Inset`、`Style` 五字段级联、`style!` 相对定位子集、按方向/同轴优先级/父内容盒百分比解析本地相对偏移、正常流与最终视觉几何分离、自身与祖先偏移累计，以及在最终视觉几何上统一裁剪、可见性、绘制与命中。缺省定位与显式 `Static`/`Auto` 时，既有布局、裁剪、显示、命中、组件与 CPU/GPU 像素基线必须保持不变。

**Architecture / 架构：** 公开样式类型位于 `rgui-lang/src/style.rs`，由 `rgui-lang/src/lib.rs` 重导出。`rgui-macros/src/css.rs` 只做编译期白名单解析并展开为公开枚举字面量，不引入运行期解析。`rgui-lang/src/layout.rs` 继续以正常流建树并解析每个节点的本地偏移；随后执行一次确定性的视觉阶段，按祖先累计偏移平移最终 `border_box`，由最终 `border_box` 按 padding 推导 `content_box`，使用固定目标视口与全部隐藏祖先的最终 `border_box` 重算 `clip_rect` 与 `visible`。`LayoutTree::display_list` 与 `hit_test` 继续只消费最终布局树字段与最终 `stacking_order`，不重新解析样式或偏移；相对定位不改变 `stacking_order` 的计算结果。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；沿用 `trybuild`、集成测试与 CPU/GPU 离屏渲染验证。不新增 crate、第三方依赖、`unsafe`、运行期 CSS/HTML/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-relative-positioning-foundation/proposal.md`
- `openspec/changes/layout-relative-positioning-foundation/design.md`
- `openspec/changes/layout-relative-positioning-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-relative-positioning-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-relative-positioning-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-relative-positioning-foundation` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏、`Cargo.toml` 或项目文档。首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`；若实现中发现规格冲突，停止并走规格重新审批，不用代码静默覆盖规格。
- 保留 `Length::{Px, Percent}` 的既有非负契约，不放宽为有符号长度；新增独立 `Inset::{Auto, Px(f32), Percent(f32)}` 表达有符号偏移。`Position` 必须实现 `Debug + Clone + Copy + PartialEq + Eq`，`Inset` 必须实现 `Debug + Clone + Copy + PartialEq`，两者均由 `rgui_lang` 根模块重导出。
- `Style` 保持 `Default + Clone + PartialEq`，新增 `pub position: Option<Position>` 与 `pub top`/`right`/`bottom`/`left: Option<Inset>`，五个字段缺省均为 `None`。`Style::apply_over` 对五个字段分别使用 `other.field.or(self.field)`：显式 `Static` 覆盖旧 `Relative`，显式 `Auto` 覆盖旧 `Px`/`Percent`，`None` 保留旧值，五个字段互不串扰。
- `style!` 的 `position` 大小写敏感地只接受 `static` 与 `relative`；四个 inset 只接受精确小写 `auto`，或可选前导 `+`/`-`、至少一个 ASCII 数字、至多一个小数点、可选 `px`/`%` 后缀的数值，裸数字按 `px` 解释。非法定位关键字、空值、错误大小写、内部空白、`calc()`、其它单位、指数、十六进制、下划线、多小数点、非有限值、溢出 `f32` 与额外 token 必须编译失败并给出包含对应属性语境的诊断。同规则重复声明以最后一次为准，不引入运行期解析。
- 仅 `Position::Relative` 解析 inset；缺省或 `Static` 忽略全部 inset，本地偏移为零并写入公开节点元数据 `position = Position::Static`、`relative_offset = Point::new(0.0, 0.0)`。`top` 正值向下、`bottom` 正值向上、`left` 正值向右、`right` 正值向左，负值反向；同轴 `top` 优先于 `bottom`、`left` 优先于 `right`，`Auto` 视为未指定并回退同轴另一侧。
- 百分比 inset 横轴参照包含块宽度、纵轴参照包含块高度；非根节点参照父节点正常流 `content_box`，根节点参照目标视口，零尺寸包含块解析为零。百分比解析使用 `f64` 中间精度，保留有符号 inset 的符号，并钳制到既有安全范围；不得复用拒绝负数的 `normalize_length` 来归一化 inset 数值。
- 正常流与视觉几何严格分离：相对定位不得改变节点尺寸、兄弟位置、父容器尺寸、flex 换行/对齐/分配、`order`、节点 ID、父子关系、`source_path`、`source_children` 或 `stacking_order`。`LayoutNode` 新增公开 `position: Position` 与 `relative_offset: Point`；`relative_offset` 只记录自身本地偏移，不含祖先累计。
- `border_box`/`content_box` 对外表示叠加自身及全部祖先相对偏移后的最终视觉几何；后代排布与百分比包含块始终使用未平移的父级正常流 `content_box`，不得先把父级 `content_box` 平移后再用于子项解析或排布。根节点相对偏移平移整棵树。
- 目标视口保持固定，不随根偏移移动；`clip_rect` 为目标视口与路径上全部 `Overflow::Hidden` 祖先最终视觉 `border_box` 的正面积交集；隐藏祖先只裁剪后代不裁剪自身。节点仅在最终视觉边框盒与有效裁剪区均有正面积且正面积相交时 `visible = true`；不可见节点保留完整视觉几何但与既有语义一致地不绘制、不命中。
- `position: relative` 不创建层叠上下文，不改变 `z_index`、`stacking_context` 或 `stacking_order`；显示列表继续按最终 `stacking_order` 升序使用最终 `border_box`/`clip_rect`，命中继续按最终 `stacking_order` 降序同时检查最终 `clip_rect` 与 `border_box`。
- 非有限 inset 归一化为零偏移；极大有限 px/百分比、百分比乘法与祖先累计使用 `f64` 中间值和现有 `MAX_LAYOUT_EXTENT` 钳制。最终坐标允许为负但必须有限且不超出安全范围，宽高非负，`content_box` 始终由最终 `border_box` 按 padding 内缩且不越出边框盒；空裁剪归一化为确定有限零面积矩形；重复计算逐项确定。
- 不实现绝对/固定/粘性定位、完整 CSS 包含块、inset 自动居中/拉伸、`transform`/`translate`、滚动、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定节点身份、输入路由或焦点系统；不扩张组件直接依赖集合、不引入反向/循环依赖或平台/渲染后端感知。

## Task 1：公开类型、样式级联与编译期宏语法

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_model.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/compile_fail.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Add: `rgui-lang/tests/ui/fail/` 下对应相对定位与 inset 非法语法夹具

**Interfaces:**

- Consumes：既有 `Style` 级联模型、`Length` 非负契约、`StyleSpec` 编译期声明解析与 `trybuild` 编译失败测试框架。
- Produces：根模块公开的 `Position::{Static, Relative}`、`Inset::{Auto, Px(f32), Percent(f32)}`；`Style` 五个独立级联字段；`style!` 对合法定位/inset 字面量的编译期展开与非法声明的编译期诊断。

### Step 1：先写失败测试

在 `rgui-lang/tests/style_model.rs` 增加：

- 从 `rgui_lang` 根模块导入 `Position` 与 `Inset`，验证公开变体、复制/比较 trait、`Style::default()` 五个字段均为 `None`，并确认 `Length::Px(-1.0)` 仍被既有契约视为非法非负长度而非新 inset 语义。
- 构造 base/override 规则，逐项验证 `position`、`top`、`right`、`bottom`、`left` 的 `Some` 覆盖、显式 `Some(Position::Static)`、显式 `Some(Inset::Auto)`、`None` 保留旧值与字段间互不串扰；确认已有字段保持不变。

在 `rgui-lang/tests/style_macro.rs` 增加：

- `position: static`、`position: relative`；`top: auto`、`right: +12px`、`bottom: -1.5`、`left: -25%`、`top: 007px`、`right: .5%`、零值与重复声明，断言展开为对应 `Some(Position::...)` / `Some(Inset::...)` 且裸数字为 `Px`、重复声明取最后一次。
- 确认 `width`/`padding` 等既有 `Length` 不允许负数的行为未改变，避免把 inset 解析规则泄漏给非负长度属性。

在 `rgui-lang/tests/compile_fail.rs` 与 `rgui-lang/tests/ui/fail/` 增加编译失败夹具，覆盖空 `position` 值、`absolute`/`fixed`/`sticky`、错误大小写、额外 token；空 inset、`AUTO`、`calc(10px)`、`1em`/`1rem`/`1vw`、`1e2px`、`1_000px`、`0x10`、`10 px`、`+ 10px`、`1.2.3px`、`NaN`、`infinite`、溢出有限 `f32` 与额外 token，并断言诊断包含对应属性语境。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**预期：** 新公开类型、字段与宏展开尚不存在，测试编译失败或断言失败；不得通过提前修改实现绕过红灯。

### Step 3：最小实现

- 在 `rgui-lang/src/style.rs` 新增 `Position` 与 `Inset` 及 derive；在 `Style` 新增 `position` 与四边 inset 字段，更新 `apply_over` 为五个独立 `or` 级联；在 `rgui-lang/src/lib.rs` 重导出两个类型。
- 在 `rgui-macros/src/css.rs` 为 `StyleSpec` 增加 `position` 与四边 inset 的编译期存储类型，在 `apply_declaration` 中分派 `position`、`top`、`right`、`bottom`、`left`；新增独立 `PositionSpec`/`InsetSpec` 的解析与展开辅助。
- inset 数值解析只允许可选 `+`/`-`、ASCII 数字与至多一个小数点、可选 `px`/`%` 后缀；使用 `f32` 完整解析并检查 `is_finite()`；`auto` 单独匹配；错误返回包含属性名的 `syn::Error`。禁止复用 `parse_length` 或修改其非负规则。
- 宏展开直接生成 `rgui_lang::Position::{Static, Relative}` 与 `rgui_lang::Inset::{Auto, Px, Percent}` 字面量；零值按数值零规范化；不得保留源字符串或引入运行期解析。
- 仅为本次规格要求的测试新增夹具，不顺手改动无关宏属性与解析器行为。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo fmt --all -- --check
```

**检查点：** 公开类型与 trait、根导出、五字段级联、合法宏展开、非法宏诊断全部通过；既有非负 `Length` 解析和样式字段回归保持通过。

## Task 2：归一化、独立 inset 解析与节点本地偏移元数据

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Add/Modify: `rgui-lang/tests/layout_relative_positioning.rs`

**Interfaces:**

- Consumes：Task 1 的 `Position`、`Inset` 与 `Style` 字段；既有 `NormalizedStyle::from_style`、`LayoutBuilder::build_node`/`append_node`、`MAX_LAYOUT_EXTENT` 与 `clamped_coordinate`/`clamped_extent`。
- Produces：布局归一化后的 `Position` 与四边有符号 inset；仅 `Relative` 生效的本地偏移解析；新增公开 `LayoutNode.position: Position` 与 `LayoutNode.relative_offset: Point`；`Static` 或忽略 inset 时的确定零偏移元数据。

### Step 1：先写失败测试

在 `rgui-lang/tests/layout_relative_positioning.rs` 增加：

- 四个同等尺寸节点分别使用 `top`、`bottom`、`left`、`right` 的 `10px` 与 `-10px`，断言本地 `relative_offset` 分别为 `(0, 10)`、`(0, -10)`、`(10, 0)`、`(-10, 0)` 及对应反向值，`position` 为 `Position::Relative`。
- 同轴同时声明 `top`/`bottom` 与 `left`/`right` 时验证 `top`、`left` 优先；一侧为 `Auto` 时回退另一侧；两侧都缺省或 `Auto` 时该轴为零；无 `position` 或显式 `Static` 即使带 inset 也忽略并输出零本地偏移。
- 百分比 inset 在横轴参照父节点正常流 `content_box` 宽度、纵轴参照其高度；根节点参照目标视口宽高；零宽/零高包含块解析为零；父内容盒 padding 不影响解析基准的正确性。
- 程序化传入 `Inset::Px(NaN)`、正负无穷与 `Inset::Percent` 非有限值时，本地偏移归一化为零且不 panic；显式非有限 inset 仍按已指定侧参与同轴优先级，不误当作 `Auto`。
- 查询 `LayoutNode.position` 与 `relative_offset`，确认本地元数据只包含节点自身偏移，不掺入父节点偏移。

在现有 `rgui-lang/src/layout.rs` 内部测试与相关构造辅助中补齐新公开字段，确保既有 `synthetic_node`、命中单测在扩展节点结构后可编译并保持原语义。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_relative_positioning
```

**预期：** 新 `LayoutNode` 字段、归一化定位与 inset 解析尚不存在，测试无法编译或断言失败。

### Step 3：最小实现

- 在 `NormalizedStyle` 新增归一化后的 `position: Position` 与四边有符号 inset 表示；`position` 缺省为 `Position::Static`。为 `Inset` 使用独立归一化逻辑：非有限值变零，保留正负号与 `Auto` 语义，有限幅度钳制到 `MAX_LAYOUT_EXTENT`；不得用 `normalize_length` 处理 `Inset::Percent` 的负号。
- 实现每轴解析辅助：先识别 `Auto`/缺省为未指定，按 `top` 优先 `bottom`、`left` 优先 `right` 选择有效侧；`Px` 直接取有符号值，`Percent` 用 `f64::from(containing_extent) * f64::from(percent) / 100.0` 后经有符号坐标钳制；最终方向按 `top: +y`、`bottom: -y`、`left: +x`、`right: -x` 组合，并将结果限制在有限安全范围。
- 在 `LayoutBuilder` 建树时解析每个节点的本地偏移：根节点包含块为目标视口宽高；非根节点包含块取已建父节点尚未视觉平移的正常流 `content_box` 宽高。`Position::Static` 时直接返回零偏移，不解析四边。
- 在 `LayoutNode` 增加公开 `position: Position` 与 `relative_offset: Point`，在 `append_node` 正确写入归一化位置和本地偏移；保持节点 ID、父子关系、`source_path`、`children`、`order` 与正常流几何暂时不变，为 Task 3 的视觉阶段保留正常流输入。
- 保持 `LayoutTree::display_list`、`hit_test` 与 `apply_stacking_order` 不读取样式；此任务不改变既有正常流排布和层叠计算。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test layout_pipeline
```

**检查点：** `Static`/`Relative` 归一化、四方向与负值、同轴优先级与 `Auto` 回退、父内容盒/根视口百分比参照、零包含块与非有限 inset 全部符合规格；节点仍保留正常流几何作为下一视觉阶段的输入。

## Task 3：正常流不变量与累计视觉平移

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_relative_positioning.rs`
- Modify: `rgui-lang/tests/layout_flex_wrap.rs`（如需补充定位不影响 flex 的断言）

**Interfaces:**

- Consumes：Task 2 的 `LayoutNode.position`、`LayoutNode.relative_offset`、正常流 `border_box`/`content_box`、归一化 `padding` 与节点父子树。
- Produces：保持正常流不变量后得到的最终视觉 `border_box`/`content_box`；自身与全部祖先偏移的确定性累计；根偏移平移全树；不改变 flex、`order`、关系、来源路径与层叠元数据的视觉后处理。

### Step 1：先写失败测试

在 `rgui-lang/tests/layout_relative_positioning.rs` 增加：

- 正常流不变量：对同一固定尺寸/列或行布局，比较基线视图与仅添加相对偏移的视图，逐节点断言节点 ID、`parent`、`children`、`source_path`、尺寸、父容器与兄弟的正常流位置、flex 换行/对齐/分配、`order` 与 `stacking_order` 不变，只有目标节点及后代的最终视觉几何发生平移。
- flex 行/列与换行场景：在子项上加入正负相对偏移后，主轴尺寸分配、行断行、交叉轴对齐和兄弟占用空间不因偏移重排；父容器矩形不变。
- 祖先累计：父与子同时相对偏移时，子最终 `border_box` 相对正常流位置平移两者之和，且子的 `relative_offset` 仍只等于自身偏移；中间节点为 `Static` 时仍继承祖先累计；根节点相对偏移平移整棵树；`content_box` 始终由最终 `border_box` 按 padding 内缩。
- 百分比解析时序：父节点自身带相对偏移且子节点使用百分比 inset 时，子的百分比仍参照父未平移的正常流 `content_box`，最终几何再累计父与子偏移，避免“先移动父内容盒再解析子”导致百分比漂移。
- 数值安全与确定性：极大有限 px/百分比、多个祖先极大偏移、负坐标与极端 padding 组合下，所有最终坐标/偏移/边界有限，宽高非负，`content_box` 不越出 `border_box`，连续两次布局的偏移、几何与可见性逐项相同。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_flex_wrap
```

**预期：** 当前 `border_box`/`content_box` 尚未叠加本地与祖先偏移，累计与最终内容盒断言失败；缺省基线测试仍通过。

### Step 3：最小实现

- 在 `LayoutBuilder` 保留仅布局阶段使用的私有并行元数据（例如每节点归一化 `padding` 与 `overflow`），使正常流建树完成后能按最终 `border_box` 重算 `content_box` 与裁剪；不得为算法便利扩张公开 API 或把正常流几何作为额外公开字段暴露。
- 在构建正常流节点与子节点的全部过程中始终使用未平移的父 `content_box` 作为排布和百分比参照；待整棵树正常流字段建立后，再执行一次确定性视觉阶段。
- 视觉阶段按树先序或等价确定顺序计算每节点累计偏移：`accumulated = clamp_signed(parent_accumulated + local.relative_offset)`，根节点的父累计为零。将正常流 `border_box` 的 `x`/`y` 平移累计偏移，宽度与高度不变；用最终 `border_box` 与归一化 padding 计算最终 `content_box`（复用/对应 `clamped_content_box`，保证有限且不越出边框盒）。
- 保持 `LayoutNode.relative_offset` 为本地偏移；保持 `position` 与所有正常流派生关系不变。`Position::Static` 与零 inset 节点累计平移为零，缺省场景逐项等价。
- 所有加法、百分比与坐标转换使用 `f64` 中间值并经过既有安全钳制；避免 `NaN`、无穷、负宽高与二次平移。视觉阶段不得改动 `z_index`、`stacking_context`、`stacking_order`、ID、关系、来源字段或 flex 结果。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_flex_wrap
cargo test -p rgui-lang --test layout_pipeline
cargo test -p rgui-lang --test layout_tree
```

**检查点：** 相对定位只改变最终视觉几何；父子累计、静态中间节点继承、根偏移全树、百分比先解析后累计、padding 内容盒与极端数值安全全部通过；flex 与关系/来源/层叠不变量无回归。

## Task 4：最终视觉几何上的裁剪、可见性、显示、命中与层叠组合

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_overflow_clipping.rs`
- Modify: `rgui-lang/tests/hit_testing.rs`
- Modify: `rgui-lang/tests/layout_stacking_contexts.rs`
- Modify: `rgui-lang/tests/layout_relative_positioning.rs`
- Modify: `apps/rgui-vertical-slice/tests/vertical_slice.rs`

**Interfaces:**

- Consumes：Task 3 的最终视觉 `border_box`/`content_box`、固定目标视口、每节点 `overflow` 元数据、既有 `apply_stacking_order`、`LayoutTree::display_list` 与 `hit_test`、CPU/GPU 渲染器。
- Produces：在最终视觉几何上重算的 `clip_rect`/`visible`；显示列表与命中共享最终视觉盒与最终 `stacking_order`；相对定位与隐藏裁剪、正负/正常 `z-index` 组合及双后端像素一致性的验证证据。

### Step 1：先写失败测试

在 `rgui-lang/tests/layout_overflow_clipping.rs` 与 `rgui-lang/tests/layout_relative_positioning.rs` 增加：

- 节点经相对偏移部分越过视口、完全移出视口后再移回、被零尺寸/边界接触视口裁剪时的 `clip_rect` 与 `visible`；完全移出时保留完整最终视觉 `border_box` 与父子关系但不绘制、不命中。
- 隐藏祖先自身相对偏移后，使用其最终视觉 `border_box` 裁剪后代；后代自身偏移越过/进入隐藏边界时裁剪与可见性随之更新，隐藏祖先不裁剪自身；嵌套隐藏祖先与目标视口逐层正面积求交，空交集归一化为确定有限零面积矩形。
- 根节点偏移时目标视口固定，不随根视觉几何移动；根偏移只平移全树视觉几何并受固定视口裁剪。
- 确认 `display_list` 只为可见节点生成命令、按最终 `stacking_order` 升序使用最终 `border_box` 与最终 `clip_rect`；`hit_test` 按最终 `stacking_order` 降序同时检查最终 `clip_rect` 与最终 `border_box`，非有限命中点仍安全返回 `None`。

在 `rgui-lang/tests/layout_stacking_contexts.rs` 与 `rgui-lang/tests/hit_testing.rs` 增加：

- 同一含重叠兄弟和嵌套节点视图仅添加相对定位与 inset 时，`z_index`、`stacking_context`、`stacking_order` 逐项与无定位基线一致，`position: relative` 不创建层叠上下文。
- 两个重叠节点配合 `z-index: -1` 与 `z-index: 1` 并各自相对偏移，使交点位于最终矩形内：显示列表仍按既有负/正常/正分组顺序输出，命中返回高 `z-index` 可见节点，绘制与命中使用各自偏移后的最终矩形和最终裁剪；隐藏裁剪仍约束高 `z-index`。

在 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 增加：

- 含正负偏移、父子累计、隐藏祖先裁剪及正负 `z-index` 组合的纯色矩形场景，CPU 断言关键重叠像素为最终上层节点正确颜色、裁剪区域外未被绘制、未覆盖处底层像素正确。
- GPU 遵循既有 `GpuRenderer::new()` 与 `RenderError::GpuUnavailable(reason)` 显式跳过模式；GPU 可用时断言目标尺寸一致、命令列表一致、现有容差内像素一致。保留既有 `320 x 200` 垂直切片、溢出裁剪与层叠上下文 CPU/GPU 基线不变。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-vertical-slice --test vertical_slice
```

**预期：** 当前裁剪与可见性仍由未平移的正常流几何计算，偏移后的边界、隐藏祖先裁剪、显示/命中与双后端像素断言失败。

### Step 3：最小实现

- 在最终视觉阶段用固定目标视口初始化根 `clip_rect`；沿父子树传播继承裁剪：节点自身先保留继承裁剪，节点 `overflow == Hidden` 时仅对子节点将继承裁剪与节点最终 `border_box` 求正面积交集，节点自身绝不裁剪自己。复用或实现有限安全交集，交集无正面积时归一化为确定零面积矩形。
- 使用最终 `clip_rect` 与最终 `border_box` 重算每个节点 `visible`：宽高为正、与有效裁剪有正面积相交且内容盒安全；完全移出视口或隐藏祖先裁剪区时仅将 `visible` 置为 `false`，不移除节点、不清空其最终几何、关系或来源字段。
- 确认视觉阶段在层叠计算前后均不读写影响层叠排序的字段；保留 `apply_stacking_order` 的既有根/显式整数上下文与三组排序逻辑。必要时调整 `compute_layout` 中的阶段次序，但保证最终 `stacking_order` 与缺省场景完全一致。
- 保持 `LayoutTree::display_list` 与 `hit_test` 为纯消费接口，不增加样式解析、偏移重算或裁剪重算；只消费最终 `visible`、`border_box`、`clip_rect` 与 `stacking_order`。
- 仅在最终阶段通过后构造返回给调用方的 `LayoutTree`；保持所有内部辅助构造与现有命中/裁剪单测语义一致。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-vertical-slice --test vertical_slice
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
```

**检查点：** 视口固定、隐藏祖先最终边框裁剪、空裁剪与边界接触、不可见保留完整几何、显示/命中与 `stacking_order` 的独立组合、CPU/GPU 双后端一致性与既有像素基线全部通过；`display_list`/`hit_test` 只依赖最终布局树。

## Task 5：文档、ECC 审查、完整验证与门禁收尾

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Add: `docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-review.md`
- Add: `docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-consistency.md`
- Modify: `openspec/changes/layout-relative-positioning-foundation/tasks.md`

**Interfaces:**

- Consumes：Task 1-4 的实现、测试与真实运行结果。
- Produces：能力/限制一致的文档、ECC Rust 与安全审查记录、一致性复核、验证记录及仅按真实证据勾选的任务清单。

### Step 1：更新语言、布局、架构与蓝图文档

- `docs/language-subset.md`：补充 `Position::{Static, Relative}`、`Inset::{Auto, Px(f32), Percent(f32)}`、根模块重导出、`Style` 五字段缺省与 `apply_over` 规则；记录 `style!` 大小写敏感的定位关键字、`auto` 与有符号 px/百分比/裸数字白名单、归一化与拒绝项，明确不复用有符号规则到非负 `Length` 且无运行期解析。
- `docs/layout-geometry.md`：记录相对定位方向、负值反向、同轴 `top`/`left` 优先与 `Auto` 回退、父正常流内容盒/根视口百分比参照；准确说明正常流与最终视觉几何分离、`LayoutNode.position`/`relative_offset` 本地含义、祖先累计与根全树平移；记录固定视口、最终视觉盒上的裁剪/可见性、隐藏祖先不裁自身、显示/命中继续消费最终 `stacking_order` 与最终几何，并说明相对定位不创建层叠上下文、不改变 `z-index` 排序。
- `docs/architecture.md`：说明布局阶段先保持正常流求解，再执行独立确定的视觉阶段累计偏移并重算最终内容盒、裁剪、可见性；CPU/GPU 继续消费同一 `DisplayList`，组件与依赖 DAG 不感知平台或渲染后端，不引入运行期解析器。
- `docs/framework-blueprint.md` 第 6.1、6.4 节：将静态相对定位与 inset 基础标记为已实现子集，同时保留绝对/固定/粘性定位、完整包含块、inset 自动居中/拉伸、变换、滚动、分轴溢出、grid、文本、增量布局等后续差距，不把本轮描述为完整 CSS 定位系统。
- `docs/verification.md`：仅写入实际执行过的命令、退出状态与关键结果，不提前填写未运行证据。

### Step 2：执行 ECC Rust 与安全审查

实现完成后，依据 `rust-patterns`、`rust-testing` 与 `security-review` 检查并记录：

1. 公开 API：`Position`/`Inset` derive、根模块重导出、`Style` 保持兼容 trait；新增公开无副作用方法如有则带 `#[must_use]`；`Length` 非负契约未被放宽。
2. 宏安全：`position` 与四边 inset 白名单严格，只接受受控 ASCII 数值/符号/单位与前缀，使用完整有限 `f32` 解析并返回编译期诊断；无运行期解析、宏注入、宽松接受或 panic 路径；错误诊断包含对应属性语境。
3. 布局安全：本地偏移与祖先累计全程使用有限检查、`f64` 中间值和安全钳制，非有限输入不会污染几何；百分比使用未平移父内容盒；最终 `content_box` 始终由最终 `border_box` 内缩且不越界；没有因二维坐标平移造成的溢出、负宽高或二次平移。
4. 最终几何单一事实源：裁剪/可见性在最终视觉几何上计算，隐藏祖先只裁剪后代、目标视口固定；`display_list` 与 `hit_test` 不读取样式、不重算偏移或裁剪；透明/不可见与命中语义不回归。
5. 层叠独立：相对定位不创建上下文、不改变 `stacking_order`；偏移与正负/正常 `z-index` 组合不互相覆盖；裁剪上下文与层叠上下文保持独立。
6. 架构红线：无新 crate/依赖/反向边/循环；无 `unsafe`；组件无平台/渲染后端感知；不修改第三方 `block v0.1.6` 依赖链提示。

将范围、发现与处理结果写入 `docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-review.md`；任何阻塞发现必须修复、复跑相关验证并更新记录后再继续。

### Step 3：运行完整质量门禁

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
cargo metadata --no-deps --format-version 1
openspec validate layout-relative-positioning-foundation --strict --no-interactive
git diff --check
```

将每条命令的真实退出状态与关键输出摘要写入 `docs/verification.md`。若格式检查发现问题，最多迭代三次修复后复跑；不得忽略 workspace 源码错误、Clippy 警告或测试失败。第三方 `block v0.1.6` 提示按已批准约束忽略，不修改依赖链。

### Step 4：一致性复核与任务清单

在 `docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-consistency.md` 逐项核对：

- 批准规格中的每条 Requirement/Scenario 都能映射到实现与具体测试名称/结果。
- `proposal.md`、`design.md`、`specs/*/spec.md` 未被实现阶段修改，能力边界与非目标一致。
- `Position`/`Inset` 公开变体与 trait、根导出、`Style` 五字段级联、`LayoutNode.position`/`relative_offset` 与 `style!` 合法/非法语义和公开签名一致。
- 四方向与负值、同轴优先级与 `Auto` 回退、父内容盒/根视口百分比、零包含块、非有限 inset、极大偏移累计、最终 `content_box` 内缩与固定视口裁剪全部有测试证据。
- 正常流尺寸/兄弟位置/父尺寸/flex 换行对齐分配/`order`/ID/关系/来源路径/`stacking_order` 不变量与祖先累计/静态中间节点/根全树平移全部有测试证据。
- 隐藏祖先最终边框裁剪、后代不可见但保留几何、显示列表与命中共享最终几何与最终层叠顺序、相对定位与正负/正常 `z-index` 独立组合全部有测试证据。
- 缺省、显式 `Static`、无 inset `Relative` 与既有 `320 x 200`、盒模型、flex、溢出裁剪、层叠上下文、命中及 CPU/GPU 像素基线无回归；`docs/verification.md` 中每条命令与结果均真实可复现。
- 文档、蓝图、任务清单与实现准确区分已交付的相对定位基础与尚未实现的绝对/固定/粘性定位、完整包含块、变换、滚动、grid、文本和增量布局。

确认以上全部真实通过后，再更新 `openspec/changes/layout-relative-positioning-foundation/tasks.md`，仅勾选已经完成并有证据的条目；随后按 delivery-conductor 流程准备评审与验证证据并申请最终交付批准。未经 `delivery_approved` 或用户明确指令，不执行规格同步、归档、提交、创建分支或推送。

**检查点：** 格式、Clippy、workspace 测试、workspace 检查工具、垂直切片双后端、视口示例、OpenSpec 严格校验、依赖元数据与差异检查均有真实结果；ECC/安全审查与一致性复核无未解决阻塞项；文档只用已验证数字；`tasks.md` 只勾选有证据的条目。
