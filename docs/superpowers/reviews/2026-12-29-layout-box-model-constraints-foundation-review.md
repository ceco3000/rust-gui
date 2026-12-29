# 盒模型、百分比与独立间距基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、样式宏、布局求解、测试、渲染示例、文档与 OpenSpec 规格
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区既有约定与编译器/测试实际结果

## 审查范围

- `rgui-lang/src/style.rs`
- `rgui-lang/src/lib.rs`
- `rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_box_model.rs`
- `rgui-lang/tests/layout_spacing.rs`
- `rgui-lang/tests/style_model.rs`
- `rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/hit_testing.rs`
- `rgui-lang/tests/layout_flex_wrap.rs`
- `rgui-lang/tests/layout_pipeline.rs`
- `rgui-lang/tests/layout_tree.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_*.rs` / `.stderr`
- `apps/rgui-vertical-slice/examples/layout_viewports.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`
- `openspec/changes/layout-box-model-constraints-foundation/` 下的提案、设计、规格与任务

## 关键检查结论

- **内存安全与运行期约束**：本轮新增与修改的生产源码、测试与宏代码中无 `unsafe`，无会 panic 的 `.unwrap()` / `.expect()`；工作区 `unsafe_code = "deny"` 保持不变；未引入运行期 HTML/CSS/JS 解释器、脚本引擎、JIT、tracing GC 或外部 VM。所有长度解析均在过程宏展开期完成，布局路径只接受已展开的普通 Rust 枚举与数值。
- **依赖边界**：未新增外部第三方依赖、反向边或循环依赖，`Cargo.toml` 与 `Cargo.lock` 无变化；`cargo metadata --no-deps --format-version 1` 显示 workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖仍恰好为 `rgui-graphics-core` 与 `rgui-lang`；`rgui-lang` 正常直接依赖仍为 `rgui-graphics-core` 与 `rgui-macros`，依赖 DAG 无环。
- **公开 API 与兼容迁移**：`rgui-lang/src/style.rs` 新增并公开 `Length::{Px(f32), Percent(f32)}`（`Debug + Clone + Copy + PartialEq`）与 `BoxSizing::{BorderBox, ContentBox}`（额外 `Eq`），`rgui-lang/src/lib.rs` 完成重导出；`gap`、`row_gap`、`column_gap`、`width`、`height` 与四向 `min/max` 均为 `Option<Length>`，而 `padding`、`margin`、`border_width`、`border_radius` 仍为 `Option<f32>`，`flex_basis` 仍为 `Option<FlexBasis>`。直接构造 `Style` 的旧调用方已迁移为 `Length::Px(...)`；`style!` 既有的裸数字与 `px` 写法保持兼容。
- **级联与显式零值覆盖**：`Style::apply_over` 对所有字段逐字段执行 `other.or(self)`；显式 `Px(0)`、`Percent(0)`、`ContentBox` 与 `BorderBox` 都能覆盖前值；`gap` 与 `row_gap` / `column_gap` 互不清除，具体轴字段在布局解析时优先于 `gap`，且不受规则声明顺序影响。
- **宏编译期语法与诊断**：`rgui-macros/src/css.rs` 的 `parse_length` 仅接受 ASCII 数字与至多一个小数点，支持裸数字、`px` 与 `%` 三种写法，要求非空、非负且解析后为有限值；`box-sizing` 仅接受 `border-box` 与 `content-box`，并新增 `row-gap` / `column-gap`。`padding`、`margin`、`flex-basis`、`border-width` 与 `border-radius` 继续走 `parse_pixel_length`，百分比在编译期被拒绝；未知单位、负数、畸形数字、溢出、空值与非法 `box-sizing` 均产生编译期错误，不生成运行期解析路径。
- **百分比包含块与物理轴**：根节点的包含块是目标视口；子项的包含块是直接父容器同物理轴的 `content_box`，不随 `row` / `column` 主轴交换。百分比宽高、百分比 `min/max` 与百分比间距按物理轴解析：Row 主轴间距用 `column-gap`、行间用 `row-gap`；Column 主轴间距用 `row-gap`、行间用 `column-gap`；具体轴字段优先于 `gap`，两者均未声明时为 `0`，行首、行尾与容器端点不注入间距。
- **`box-sizing` 转换顺序与边框语义**：`ContentBox` 的显式尺寸先加 `2 * padding` 得到边框盒候选，再应用边框盒的 `min/max`；`max < min` 时 `min` 优先；自动尺寸在两种盒模型下路径一致。最终 `content_box` 由 `clamped_content_box` 钳制在边框盒内；`border_width` 仍只参与绘制，不缩小内容盒；`flex-basis: Px` 仍按既有边框盒基值语义处理，不因 `ContentBox` 改变。
- **无包含块的固有尺寸规则**：`intrinsic_size` 在没有确定包含块时，百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束；主轴累加子项外框贡献并计入 `(n - 1) * gap`，交叉轴取最大子项贡献且**不计间距**；物理轴宽度使用 `column_gap.or(gap)`、高度使用 `row_gap.or(gap)`。无内边距、`gap: 10px`、三个外框 `60 x 20` 子项的自动尺寸 `wrap` Row 固有尺寸为 `200 x 20`，其 `border_box` 同为 `200 x 20`。
- **数值归一化、防溢出与确定性**：长度统一经 `normalize_length` 归一化，`NaN`、正负无穷与负值归一化为 `0.0`，有限极大值钳制到 `MAX_LAYOUT_EXTENT`；百分比解析、约束应用、间距乘加、坐标累加与内容盒收缩均在 `f64` 中进行并经 `clamped_extent` / `clamped_coordinate` 回写为有限 `f32`；`max < min` 时取 `min`；零尺寸包含块、空容器、超百分比与过量 `padding` 均保持有限结果、无 panic 且无无限循环。
- **单一几何真值与共享命中**：最终 `border_box` 仍交给既有 `LayoutTree` 构建链路，`display_list` 与 `hit_test` 只消费同一份 `LayoutTree` 几何与 `clip_rect`，没有第二套布局或命中推算；`order`、`wrap-reverse`、`align-self` 与 `flex-basis` / grow / shrink 的既有交互语义保持，不因本轮百分比或独立间距破坏有限数值回退。
- **测试覆盖**：新增 `layout_box_model.rs` 16 项、`layout_spacing.rs` 14 项、`style_model.rs` 3 项，`style_macro.rs` 增至 12 项；`hit_testing.rs` 5 项、`layout_flex_wrap.rs` 17 项、`layout_pipeline.rs` 21 项与 `layout_tree.rs` 12 项完成迁移与回归；新增 6 组 `trybuild` 编译失败夹具（`style_invalid_box_sizing`、`style_invalid_length_negative`、`style_invalid_length_overflow`、`style_invalid_length_syntax`、`style_invalid_length_units`、`style_invalid_percent_restricted`），失败夹具总数 `36` 组，合法通过样例 `3` 组。`cargo test --workspace --all-features` 合计 `55` 个 test-result 分组、`207 passed / 0 failed / 0 ignored`；`cargo test -p rgui-workspace-checks` 为 `9 passed / 0 failed`。
- **跨后端与回归基线**：`cargo run -p rgui-vertical-slice -- --backend both` 与 `cargo run -p rgui-vertical-slice --example layout_viewports` 退出码均为 `0`；既有 `vertical-slice`、`layout-desktop/mobile` 与 `layout-wrap-desktop/mobile` 的尺寸、字节数与 SHA-256 与上一迭代基线一致；新增 `box-model-desktop-cpu/gpu.png` 为 `320 x 200`、`6112` 字节、SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`，`box-model-mobile-cpu/gpu.png` 为 `720 x 1280`、`47699` 字节、SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`，每对 CPU/GPU 完全一致。
- **可访问性核对**：本轮 `design_change = false`、`ui = false`，不新增或修改焦点/键盘路径、控件语义、无障碍语义树或屏幕阅读器桥接，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁；渲染证据来自真实 CPU/GPU 离屏渲染器的桌面与移动目标尺寸输出。

## 发现与处理

本轮审查未发现阻塞交付的缺陷、安全问题或未解决项。

## 发现汇总

- `open_findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = false`

审查结论：本轮实现、测试、文档与已批准规格范围一致，未发现阻塞交付或安全风险的问题；`ui = false`，不新增无障碍路径。
