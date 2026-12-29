# 布局约束与单行 Flex 基础 ECC 审查报告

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
- `rgui-lang/tests/layout_pipeline.rs`
- `rgui-lang/tests/layout_tree.rs`
- `rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_*.rs`
- `apps/rgui-vertical-slice/examples/layout_viewports.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`
- `openspec/changes/layout-constraints-flex-foundation/` 下的提案、设计、规格与任务

## 关键检查结论

- **内存安全与运行期约束**：本轮新增源码与测试无 `unsafe`、`unwrap`、`expect` 或运行期解析器；工作区 `unsafe_code = "deny"` 保持不变。未引入 HTML/CSS/JS 解释器、脚本引擎、JIT、tracing GC 或外部 VM；未新增外部第三方依赖，`Cargo.toml`/`Cargo.lock` 无变化。
- **编译期语法可执行性**：`rgui-macros/src/css.rs` 仅在过程宏展开期把 `margin`、`min/max-*`、`flex-grow/shrink/basis`、`justify-content`、`align-items` 静态映射为普通 Rust 表达式；非法值、负数、百分比、非法单位、`calc()`、缺少值、额外 token 均展开为 `compile_error!`，由 `trybuild` 的 `11` 组新增失败样例覆盖，不生成运行期解析器。
- **数值归一化与防溢出**：`normalize_length` 将 `NaN`、正负无穷与负值归一化为 `0.0`，并钳制到 `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`；`clamp_axis_f64` 在 `f64` 中提升后钳制，`max < min` 时以 `min` 优先；`clamped_extent`/`clamped_coordinate` 对 `NaN` 返回 `0.0`，对超界值钳制，累加与乘法先转 `f64`，避免有限输入溢出成无穷；所有布局结果保持有限、宽高非负。
- **冻结迭代终止性**：`resolve_flex_main` 的 grow 与 shrink 分支每次循环至少冻结一个命中边界的子项（或无违规后立即 `break`），循环上界为子项数量，空子项、零权重、无增长/收缩权重均在进入分配前早退；所有向量下标来自 `enumerate`/同长度 `Vec`，无未检查的越界索引或除零路径（分母均有正数守卫）。
- **兼容差异显式化**：`flex-shrink` 缺省为 `0`，不同于 CSS 默认 `1`，已在 `docs/language-subset.md`、`docs/layout-geometry.md` 与实现注释/测试中显式说明，并通过缺省不收缩、允许有限溢出的测试锁定；既有缺省样式的 `320 x 200` 垂直切片 PNG 尺寸、字节数与 SHA-256 与上一迭代完全一致。
- **单一几何真值**：`display_list` 与 `hit_test` 仍只消费 `LayoutTree::node` 中同一份 `border_box`/`clip_rect`；新求解只改变建树时的几何输入，不新增父容器裁剪、不改变层叠顺序、节点身份或可见性规则；溢出子项在绘制与命中上均不被父容器裁剪，已有回归测试覆盖。
- **公开 API 契约**：`JustifyContent`、`AlignItems`、`FlexBasis` 以普通 `pub enum` 由 `rgui-lang` 重导出；`Style` 新增字段均为 `Option`，`Style::apply_over` 逐字段覆盖且 `FlexBasis::Auto` 能覆盖先前像素基值；未新增公开布局函数，`compute_layout`/`build_display_list`/`LayoutTree` 签名不变，无副作用查询保持 `#[must_use]`。
- **规格数值笔误**：已批准 `spec.md` 中 `space-between`/`space-evenly` 场景的 `35px`/`12.5px` 为算例笔误，正确值为 `65px`/`32.5px`；实现、测试与文档使用正确值，未修改已批准规格，笔误已在 `docs/layout-geometry.md`、`docs/verification.md` 与本轮一致性报告中记录。
- **可访问性核对**：本轮 `design_change = false`，不新增或修改焦点/键盘路径、控件语义、无障碍语义树或屏幕阅读器桥接；不触发 UI UX Pro Max 或 Chrome CDP 设计门禁。渲染证据来自真实 CPU/GPU 离屏渲染器的桌面 `320 x 200` 与移动 `720 x 1280` 输出。

## 发现与处理

### 发现 1：已批准规格算例数值笔误

- 位置：`openspec/changes/layout-constraints-flex-foundation/specs/layout-constraints-flex/spec.md` 的 `space-between`/`space-evenly` 场景。
- 性质：规格文本计算错误，非实现缺陷；实现与测试按容器内容宽、子项外框与 `gap` 计算出的正确值执行。
- 处理：不修改已批准 `spec.md`（避免审批摘要失效），在 `docs/layout-geometry.md`、`docs/verification.md` 第 14.4 节与本轮一致性报告中记录；如未来需修订规格文本，按新审批流程处理。不阻塞本轮交付。

### 发现 2：`flex-shrink = 0` 与 CSS 缺省不同

- 位置：`rgui-lang/src/layout.rs` 的缩小子项冻结判定与 `NormalizedStyle::from_style` 缺省值。
- 性质：为保持旧场景允许溢出的行为而做出的兼容性裁决，属于已批准设计决策。
- 处理：已在样式语言文档与布局几何文档醒目标注，并由缺省不收缩测试覆盖；不构成缺陷。

## 发现汇总

- `open_findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = true`

审查结论：本轮实现、测试、文档与已批准规格（含已记录的算例笔误）一致，未发现阻塞交付的缺陷或安全风险。
