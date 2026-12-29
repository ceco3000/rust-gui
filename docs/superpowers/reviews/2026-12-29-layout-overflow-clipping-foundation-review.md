# 溢出裁剪与嵌套裁剪区基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、样式宏、布局求解、裁剪几何、测试、渲染回归、文档与 OpenSpec 规格
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定与编译器/测试实际结果

## 审查范围

- `rgui-lang/src/style.rs`
- `rgui-lang/src/lib.rs`
- `rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_overflow_clipping.rs`
- `rgui-lang/tests/style_model.rs`
- `rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_overflow_*.rs` / `.stderr`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`
- `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/` 下的提案、设计、规格与任务清单

## 关键检查结论

- **内存安全与运行期约束**：本轮修改的生产源码、宏代码与测试无 `unsafe`，无外部代码执行或不受信任输入进入动态解释路径；工作区 `unsafe_code = "deny"` 保持不变。未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，所有 `overflow` 关键字均在过程宏展开期静态匹配并展开为公开枚举字面量。
- **依赖与 crate 边界**：未新增 crate 或第三方依赖，未改变 `Cargo.toml` / `Cargo.lock`，未引入反向边或循环依赖。`cargo metadata --no-deps --format-version 1` 显示 workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖仍为 `rgui-graphics-core` 与 `rgui-lang`，`rgui-lang` 正常直接依赖仍为 `rgui-graphics-core` 与 `rgui-macros`。
- **公开 API 与级联**：`rgui-lang/src/style.rs` 新增并公开 `Overflow::{Visible, Hidden}`（`Debug + Clone + Copy + PartialEq + Eq`）与 `Style.overflow: Option<Overflow>`，`Style` 保持 `Default + Clone + PartialEq`，`Style::default().overflow == None`；`rgui-lang/src/lib.rs` 从根模块重导出 `Overflow`；`Style::apply_over` 使用 `other.overflow.or(self.overflow)`，显式 `Visible` / `Hidden` 覆盖前值，`None` 保留前值且不影响其他字段。
- **宏编译期语法与诊断**：`rgui-macros/src/css.rs` 新增 `OverflowSpec`、`StyleSpec.overflow`、`parse_overflow` 与宏展开分支，仅接受精确小写的 `visible` 与 `hidden`；重复声明因逐条解析覆盖而由最后一次声明生效；空值、`auto`、`clip`、`scroll`、带单位值、大写值与分轴属性在编译期报错，不产生运行期解析逻辑。
- **祖先裁剪传播**：`rgui-lang/src/layout.rs` 以目标视口作为根节点的初始 `ancestor_clip`，先计算节点自身有效 `clip_rect` 并判断 `visible`，再根据节点自身的 `NormalizedStyle::overflow` 生成后代裁剪上下文；`NormalizedStyle::overflow` 缺省解析为 `Overflow::Visible`。
- **隐藏容器语义与嵌套交集**：`Overflow::Hidden` 只改变后代裁剪上下文，不裁剪节点自身；后代裁剪上下文为 `intersect(继承裁剪, 当前节点 border_box)`，多级隐藏祖先逐层求交；`padding` 与 `border_width` 不改变裁剪盒，保持本轮明确的 `border_box` 近似边界。
- **空裁剪与数值安全**：`normalize_clip_rect` 拒绝非有限坐标、非有限宽高、非有限右/下边界与非正面积，并统一返回 `Rect::new(0.0, 0.0, 0.0, 0.0)`；`intersect_or_empty` 在求交前归一化双方并在无正面积交集时返回同一确定空矩形，确保所有 `clip_rect` 有限、宽高非负、无 `NaN`/无穷且重复计算一致。
- **布局不变性与可见性**：`overflow` 只参与建树阶段的裁剪与可见性判定，不参与尺寸、间距、flex 或坐标求解。完全被裁掉的后代仍保留 `border_box`、`content_box`、父子关系、`source_id`、`source_path`、`children` 与 `stacking_order`，仅置 `visible = false`；隐藏容器自身在继承裁剪允许时保持可见、可绘制并可命中。
- **共享几何真值**：`LayoutTree::display_list` 仅为 `visible` 节点生成绘制命令，命令 `Clip::new(node.clip_rect)` 直接取自布局树；`LayoutTree::hit_test` 按 `stacking_order` 降序仅检查 `visible` 节点，同时要求查询点位于 `clip_rect` 与 `border_box` 内；二者均不重新读取样式或推算祖先裁剪。
- **Rust 实现细节**：此前 `LayoutBuilder::build_node` 因新增裁剪参数触发 `clippy::too_many_arguments`，现已将 `parent`、`source_path`、`ancestors` 与 `ancestor_clip` 合并为私有 `TraversalContext`；复跑 Clippy 退出码为 `0`，无源码 lint 警告。
- **测试覆盖**：新增 `layout_overflow_clipping.rs` 7 项，覆盖单层隐藏容器、完全裁剪后代、嵌套隐藏祖先与视口交集、隐藏容器超出视口、分离/边界接触/零面积/空视口空裁剪、盒模型近似与布局不变性、缺省与显式 `Visible` 等价；`style_model.rs` 5 项、`style_macro.rs` 13 项、`compile_fail` 1 项（trybuild 运行 `3` 组合法样例与 `44` 组失败样例，其中本轮新增 `8` 组 `style_invalid_overflow_*`）；`layout_tree` 12 项、`hit_testing` 5 项、`layout_pipeline` 21 项及 `vertical_slice` 3 项通过。
- **整体验证结果**：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`（`56` 个 test-result 分组、`218 passed / 0 failed / 0 ignored`）、`cargo test -p rgui-workspace-checks`（`5` 个分组、`9 passed / 0 failed`）、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo run -p rgui-vertical-slice --example layout_viewports`、`openspec validate layout-overflow-clipping-foundation --strict --no-interactive`、`git diff --check` 与 `cargo metadata --no-deps --format-version 1` 均退出码 `0`。
- **跨后端与兼容基线**：CPU 与 GPU 继续消费同一显示列表；既有垂直切片与各布局视口场景的尺寸、字节数和 SHA-256 与上一迭代基线一致；新增 `clipped_layout_renders_consistently_on_cpu_and_gpu` 对裁剪区内绿色子项、裁剪区外父级黑色与隐藏容器自身红色进行像素断言，并断言 CPU/GPU 最大通道差 `<= 3`。
- **文档与能力边界**：`docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md` 第 17 节准确记录本轮仅完成单值 `overflow: visible|hidden` 的 `border_box` 后代裁剪基础子集，未夸大为完整 CSS overflow、分轴裁剪或滚动系统。
- **可访问性核对**：本轮 `ui = false`、`design_change = false`，不新增或修改 UI 视觉方向、无障碍语义树、焦点/键盘路径或浏览器页面，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁；渲染证据来自真实 CPU/GPU 离屏测试。
- **已知第三方依赖提示**：第三方依赖链 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入的 `block v0.1.6` future-incompatibility 提示仍存在，按用户要求忽略；该提示不影响本仓库编译、Clippy 或测试退出码，也不属于本轮 workspace 源码问题。

## 发现与处理

本轮审查未发现阻塞交付的缺陷、安全问题或未解决项。

## 发现汇总

- `open_findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = false`

审查结论：本轮实现、测试、文档与已批准规格范围一致，未发现阻塞交付或安全风险的问题；`ui = false`，不新增无障碍路径。
