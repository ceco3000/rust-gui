# 相对定位与 inset 偏移基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、样式宏、相对定位求解、视觉几何与裁剪、显示列表与命中测试、渲染回归、文档与 OpenSpec 规格
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定与编译器/测试实际结果

## 审查范围

- `rgui-lang/src/style.rs`
- `rgui-lang/src/lib.rs`
- `rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_relative_positioning.rs`
- `rgui-lang/tests/layout_overflow_clipping.rs`
- `rgui-lang/tests/hit_testing.rs`
- `rgui-lang/tests/layout_stacking_contexts.rs`
- `rgui-lang/tests/style_model.rs`
- `rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_position_*` / `style_invalid_inset_*.rs` / `.stderr`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`
- `openspec/changes/archive/2026-12-29-layout-relative-positioning-foundation/` 下的提案、设计、规格与任务清单

## 关键检查结论

- **内存安全与运行期约束**：本轮修改的生产源码、宏代码与测试无 `unsafe`，新增生产代码未引入 `unwrap()`/`expect()` 调用；工作区 `unsafe_code = "deny"` 保持不变。未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM；`position` 与四边 inset 均在过程宏展开期静态白名单校验并展开为公开枚举字面量，不存在运行期字符串解析路径。
- **依赖与 crate 边界**：未新增 crate 或第三方依赖，未改变 `Cargo.toml` / `Cargo.lock`，未引入反向边或循环依赖。`cargo metadata --no-deps --format-version 1` 显示 workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖仍为 `rgui-graphics-core` 与 `rgui-lang`。
- **公开 API 与级联**：`rgui-lang/src/style.rs` 新增并公开 `Position::{Static, Relative}`（`Debug + Clone + Copy + PartialEq + Eq`）、`Inset::{Auto, Px(f32), Percent(f32)}`（`Debug + Clone + Copy + PartialEq`），以及 `Style` 的 `position`/`top`/`right`/`bottom`/`left` 五个 `Option` 字段；`rgui-lang/src/lib.rs` 从根模块重导出 `Position` 与 `Inset`；`Style` 保持 `Default + Clone + PartialEq`，五字段缺省均为 `None`；`Style::apply_over` 对五个字段分别执行 `other.field.or(self.field)`，显式 `Static`/`Auto`/具体数值覆盖前值，`None` 保留前值且字段间互不串扰。
- **宏编译期语法与诊断**：`rgui-macros/src/css.rs` 新增 `PositionSpec`、`InsetSpec`、`StyleSpec` 五字段、`parse_position`、`parse_inset` 与 `expand_inset`；`position` 仅接受精确小写 `static` 与 `relative`，拒绝 `absolute`/`fixed`/`sticky`、空值、错误大小写、额外 token 与未知关键字；四边 inset 仅接受精确小写 `auto`，或可选单个 `+`/`-` 前缀加至少一位 ASCII 数字、至多一个小数点、可选 `px`/`%` 后缀的数值，裸数字按 `px` 解释；采用独立解析而不复用、也不放宽既有非负 `Length` 契约；`str::parse::<f32>()` 处理溢出并拒绝非有限值；`+0`/`-0` 归一化为数值零并保留正零符号；重复声明按最后一条生效；非法值均在编译期产生包含对应属性语境的诊断。
- **宏展开安全性**：`expand_style` 直接生成 `rgui_lang::Position::{Static, Relative}` 与 `rgui_lang::Inset::{Auto, Px(<字面量>), Percent(<字面量>)}`；数值通过 `expand_float` 字面量插入而非字符串拼接或代码求值，不存在注入面。
- **归一化与数值安全**：`normalize_signed` 对非有限值归一化为 `0.0`，对有限值钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`；`normalize_inset` 保持 `Inset::Auto` 为 `Auto`，显式非有限数值仍保留 `Some(Px(0.0))`/`Some(Percent(0.0))` 的“已指定”身份，从而维持同轴优先级且不误回退另一侧；百分比 inset 乘法、祖先相对偏移累计与最终视觉坐标均使用 `f64` 中间值并钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`；最终坐标可为负但保持有限，宽高经 `normalize_length` 保持有限且非负，重复布局结果确定一致。
- **方向、优先级与包含块**：仅 `Position::Relative` 解析 inset，缺省或 `Static` 返回零偏移；`left` 优先于 `right` 且 `right` 正值取负，`top` 优先于 `bottom` 且 `bottom` 正值取负，`Auto` 视为未指定并回退同轴另一侧；百分比横轴参照包含块宽度、纵轴参照包含块高度；非根节点使用父节点正常流 `content_box`，根节点使用目标视口宽高；零尺寸包含块安全得到 `0.0`。
- **正常流不变量**：正常流建树阶段不写入相对偏移，节点尺寸、兄弟位置、父容器尺寸、flex 换行/对齐/分配、`order`、节点 ID、父子关系与来源路径保持不变；`LayoutNode` 公开 `pub position: Position` 与仅含自身本地偏移的 `pub relative_offset: Point`，祖先累计只发生在视觉阶段；子节点百分比 inset 仍基于未平移的父内容盒解析，父节点相对偏移不改变子节点正常流定位。
- **视觉几何与裁剪**：`compute_layout` 在正常流建树后调用 `apply_visual_geometry`，再派生层叠顺序；视觉阶段使用显式任务栈按树遍历（无递归深度风险），以 `f64` 累计自身及全部祖先偏移并重算最终 `border_box`，由最终 `border_box` 按 padding 通过 `clamped_content_box` 推导最终 `content_box`；`clip_rect` 以固定目标视口和全部 `Overflow::Hidden` 祖先的最终 `border_box` 逐层求正面积交集，空交集归一化为 `(0,0,0,0)`；`visible` 在最终几何上重新判定（正宽高、边框盒与裁剪区相交、内容盒非负），被完全裁掉或移出视口的节点保留完整最终几何与树关系；隐藏节点自身仍不裁剪自身。
- **层叠独立性与共享最终字段**：相对定位不设置 `z_index`/`stacking_context`，`apply_stacking_order` 仅依赖树先序与 `z_index` 元数据，不读取 `relative_offset`；相对定位可与正负/正常 `z-index` 独立组合，最终 `stacking_order` 保持连续唯一。`LayoutTree::display_list` 仅按最终 `stacking_order` 升序消费最终 `border_box`、`clip_rect`、`visible` 生成可见节点命令，`LayoutTree::hit_test` 按同一最终顺序降序且仅检查有限查询点、`visible`、最终 `clip_rect.contains` 与最终 `border_box.contains`；二者均不重新解析样式或偏移。
- **Rust 实现细节**：生产代码沿用既有类型与辅助函数风格，新增逻辑以显式循环、`f64` 中间计算与饱和钳制处理极值，未新增 `unsafe`；`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码为 `0`，无 workspace 源码 lint 警告。
- **测试覆盖**：新增 `layout_relative_positioning.rs` `16` 项，覆盖四方向正负偏移、同轴优先级与 `Auto` 回退、缺省/`Static` 忽略 inset、父内容盒/根视口/零尺寸包含块百分比、非有限 inset 归一化、正常流关系与 flex 顺序不变、行列换行不重排、祖先累计与本地偏移分离、静态中间节点与根偏移、百分比先解析后平移、极大有限偏移确定性与有限性、固定视口裁剪与移回恢复、隐藏祖先最终边框盒裁剪、嵌套隐藏祖先空交集、`display_list`/`hit_test` 共享最终几何与 `z-index` 顺序；`layout_overflow_clipping.rs` 共 `11` 项（新增 `4` 项），`hit_testing.rs` 共 `12` 项（新增 `2` 项），`layout_stacking_contexts.rs` 共 `16` 项（新增 `1` 项），`style_model.rs` 共 `10` 项（新增 `3` 项），`style_macro.rs` 共 `15` 项（新增 `style_macro_parses_position_and_signed_insets_into_typed_literals`），新增 `6` 组 `style_invalid_position_*` 与 `16` 组 `style_invalid_inset_*` 编译失败夹具，`vertical_slice.rs` 共 `5` 项（新增 `relative_positioning_renders_consistently_on_cpu_and_gpu`）。
- **整体验证结果**：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`（`58` 个 test-result 分组、`270 passed / 0 failed / 0 ignored`）、`cargo test -p rgui-workspace-checks`（`5` 个分组、`9 passed / 0 failed / 0 ignored`）、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo run -p rgui-vertical-slice --example layout_viewports`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-relative-positioning-foundation --strict --no-interactive` 与 `git diff --check` 均退出码 `0`。
- **跨后端与兼容基线**：CPU 与 GPU 继续消费同一显示列表；既有垂直切片与各布局视口场景的 `320 x 200` / `720 x 1280` PNG 尺寸、字节数和 SHA-256 与上一迭代基线一致；新增 `relative_positioning_renders_consistently_on_cpu_and_gpu` 对相对定位场景的内存帧做像素断言并验证 CPU/GPU 最大通道差在既有容差内，不额外落盘静态 PNG。
- **文档与能力边界**：`docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4/10 节与 `docs/verification.md` 第 19 节准确记录本轮仅完成 `position: static|relative` 与四边有符号 inset 的相对定位基础子集，明确 `absolute`/`fixed`/`sticky` 定位、完整包含块、inset 自动对中/拉伸、`transform`/`translate`、滚动、分轴溢出、完整 CSS 绘制阶段层叠、`opacity`/`transform`/`filter`/`isolation` 上下文、grid、文本与增量布局仍未实现，未夸大为完整 CSS 定位。
- **可访问性核对**：本轮 `ui = false`、`design_change = false`，不新增或修改 UI 视觉方向、无障碍语义树、焦点/键盘路径或浏览器页面，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁；渲染证据来自真实 CPU/GPU 离屏测试。
- **已知第三方依赖提示**：第三方依赖链 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入的 `block v0.1.6` future-incompatibility 提示仍存在，按用户要求忽略；该提示不影响本仓库编译、Clippy 或测试退出码，也不属于本轮 workspace 源码问题。

## 发现与处理

本轮审查未发现阻塞交付的缺陷、安全问题或未解决项；实现、测试与文档均落在已批准规格范围内。

## 发现汇总

- `open_findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = false`

审查结论：本轮实现、测试、文档与已批准规格范围一致，未发现阻塞交付或安全风险的问题；`ui = false`，不新增无障碍路径。
