# 多行 Flex 布局基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、样式宏、测试、渲染示例、文档与 OpenSpec 规格
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区既有约定与编译器/测试实际结果

## 审查范围

- `rgui-lang/src/style.rs`
- `rgui-lang/src/lib.rs`
- `rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_flex_wrap.rs`
- `rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/hit_testing.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_*.rs` / `.stderr`
- `apps/rgui-vertical-slice/examples/layout_viewports.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`
- `openspec/changes/layout-flex-wrap-foundation/` 下的提案、设计、规格与任务

## 关键检查结论

- **内存安全与运行期约束**：本轮新增生产源码与测试无 `unsafe`，无会 panic 的 `.unwrap()` / `.expect()`；边界读取使用 `.get(...).copied().unwrap_or(...)`。`rgui-macros/src/script.rs` 中可见的 `.expect` 命中位于既有 `mod tests`，不属于生产路径。工作区 `unsafe_code = "deny"` 保持不变；未引入运行期 HTML/CSS/JS 解释器、脚本引擎、JIT、tracing GC 或外部 VM。
- **依赖边界**：未新增外部第三方依赖、反向边或循环依赖，`Cargo.toml` 与 `Cargo.lock` 无变化；`cargo metadata --no-deps --format-version 1` 显示 workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖仍恰好为 `rgui-graphics-core` 与 `rgui-lang`。
- **编译期语法与公开 API**：`rgui-macros/src/css.rs` 仅在过程宏展开期把 `flex-wrap`、`align-content`、`align-self` 与 `order` 静态映射为公开枚举或 `Option<i32>` 字面量；`parse_order` 只接受可带 `+` / `-` 的 ASCII 十进制整数并调用 `parse::<i32>()`，空值、小数、单位、额外 token 与 `i32` 溢出均产生编译期错误，不生成运行期解析路径。`Style` 四个新字段均为 `Option`，`Style::apply_over` 使用逐字段 `.or(...)` 合并，使显式 `Some(0)` 与 `Some(AlignSelf::Auto)` 能覆盖前值。
- **数值归一化与防溢出**：复用既有 `normalize_length`、`clamp_axis_f64`、`clamped_extent` 与 `clamped_coordinate`，将程序化输入中的 `NaN`、正负无穷与负值归一化为 `0.0`，将极大有限长度钳制到 `MAX_LAYOUT_EXTENT`，并在 `f64` 中执行分组、行盒分布与坐标累加；`order` 以 `i32` 存储并按 `(order, source_index)` 比较，不存在整数运算溢出。布局结果保持坐标有限、宽高非负。
- **无除零与越界 panic 路径**：`align_content_offsets` 在 `count == 0` 时早退，`SpaceBetween` 在 `count == 1` 时单独返回零额外间距，`SpaceAround` 与 `SpaceEvenly` 的分母分别由正行数与 `n + 1` 守卫；`resolve_flex_main` 的分母保留既有正数守卫。空子项不生成行，`lines` 与 `final_line_cross` 同源同长，行索引与子项索引均来自已构造集合，无未检查除零或越界索引。
- **冻结迭代终止性与分组**：`build_flex_lines` 线性遍历视觉顺序，每个子项只处理一次；初始外框尺寸精确贴合使用 `<=` 不换行，超出时以超宽首项独占新行。每行独立进入既有带冻结迭代上界的 `resolve_flex_main` 与 `justify_offsets`，无新增无界循环。
- **`order` 不重排布局树与层叠**：`order` 只用于构建 `positioning_order` 以计算 `border_box`；求解后 `child_layouts` 按原始 `source_index` 复位，再沿用既有节点构建顺序，因此 `LayoutTree::children`、`source_path`、`source_node_id` 与 `stacking_order` 均不因 `order` 改变。
- **缺省兼容与 `wrap-reverse`**：未声明新属性时按 `Nowrap`、`Stretch`、`Auto`、`0` 归一化；`Nowrap` 始终生成单行并忽略 `align_content`。缺省样式与 `nowrap` 兼容路径保持既有坐标、显示列表、命中及 CPU/GPU `320 x 200` 像素基线；`wrap-reverse` 在 Row 与 Column 上映射到物理交叉轴末端并反转行内交叉轴对齐方向。统一 `gap` 只注入相邻子项与相邻行盒之间，不在行首、行尾或容器端点注入。
- **单一几何真值与固有尺寸边界**：多行最终 `border_box` 继续交给既有 `LayoutTree` 构建链路，`display_list` 与 `hit_test` 只消费同一份 `border_box` / `clip_rect`，未新增父容器裁剪或第二套命中推算；`intrinsic_size` 保持既有单行 wrap-unaware 公式（主轴累加含总 `gap`），已在文档与测试中明确限制。
- **可访问性核对**：本轮 `design_change = false`、`ui = false`，不新增或修改焦点/键盘路径、控件语义、无障碍语义树或屏幕阅读器桥接，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁。渲染证据来自真实 CPU/GPU 离屏渲染器的桌面 `320 x 200` 与移动 `720 x 1280` 输出，每对 CPU/GPU 帧尺寸、字节数与 SHA-256 一致。
- **规格数值笔误**：已批准 `spec.md` 的“多行下 stretch 使用所在行高度而非容器高度”场景将子项 `A` 的偏移写成 `10px`；按第一行最终行高 `30px`、`A` 高 `30px`、`margin = 0`、`align-self: flex-end` 计算，正确值为 `30 - 30 = 0px`。实现、测试与 `docs/layout-geometry.md` 4.9 按 `0px` 执行；未修改已批准规格文本，以保持审批摘要一致。

## 发现与处理

### 发现 1：已批准规格算例数值笔误

- 位置：`openspec/changes/layout-flex-wrap-foundation/specs/layout-flex-wrap/spec.md` 的“多行下 stretch 使用所在行高度而非容器高度”场景。
- 性质：规格文本计算错误，非实现缺陷；实现与测试按行高、子项高度、外边距及 `align-self` 计算出的正确值执行。
- 处理：不修改已批准 `spec.md`（避免审批摘要失效），在 `docs/layout-geometry.md` 4.9、`docs/verification.md` 第 15.4 节与本轮一致性报告中记录；如未来需要修订规格文本，按新审批流程处理。不阻塞本轮交付。

### 既有兼容差异复核

- `flex-shrink` 缺省为 `0` 而非 CSS 缺省 `1`，属于上一迭代已批准的兼容性裁决；本轮保持该缺省不变，并在文档与回归测试中继续锁定，不构成本轮缺陷。

## 发现汇总

- `open_findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = true`

审查结论：本轮实现、测试、文档与已批准规格（含已记录的算例笔误）一致，未发现阻塞交付的缺陷或安全风险。
