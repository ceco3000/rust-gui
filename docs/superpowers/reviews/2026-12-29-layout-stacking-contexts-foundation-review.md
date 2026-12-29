# 静态 z-index 与层叠上下文基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、样式宏、层叠排序、布局树、显示列表与命中测试、渲染回归、文档与 OpenSpec 规格
- 审查依据：`rust-patterns`、`rust-testing`、`security-review`、工作区约定与编译器/测试实际结果

## 审查范围

- `rgui-lang/src/style.rs`
- `rgui-lang/src/lib.rs`
- `rgui-lang/src/layout.rs`
- `rgui-macros/src/css.rs`
- `rgui-lang/tests/layout_stacking_contexts.rs`
- `rgui-lang/tests/hit_testing.rs`
- `rgui-lang/tests/style_model.rs`
- `rgui-lang/tests/style_macro.rs`
- `rgui-lang/tests/ui/pass/style_valid.rs` 与 `rgui-lang/tests/ui/fail/style_invalid_z_index_*.rs` / `.stderr`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`
- `openspec/changes/layout-stacking-contexts-foundation/` 下的提案、设计、规格与任务清单

## 关键检查结论

- **内存安全与运行期约束**：本轮修改的生产源码、宏代码与测试无 `unsafe`，新增生产代码无 `unwrap`/`expect`；工作区 `unsafe_code = "deny"` 保持不变。未引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，所有 `z-index` 关键字与整数均在过程宏展开期静态校验并展开为公开枚举字面量，不存在运行期字符串解析路径。
- **依赖与 crate 边界**：未新增 crate 或第三方依赖，未改变 `Cargo.toml` / `Cargo.lock`，未引入反向边或循环依赖。`cargo metadata --no-deps --format-version 1` 显示 workspace 仍为 `11` 个 package、`11` 个 workspace member；`rgui-runtime` 正常直接依赖仍为 `rgui-graphics-core` 与 `rgui-lang`。
- **公开 API 与级联**：`rgui-lang/src/style.rs` 新增并公开 `ZIndex::{Auto, Integer(i32)}`（`Debug + Clone + Copy + PartialEq + Eq`）与 `Style.z_index: Option<ZIndex>`，`Style` 保持 `Default + Clone + PartialEq`，`Style::default().z_index == None`；`rgui-lang/src/lib.rs` 从根模块重导出 `ZIndex`；`Style::apply_over` 使用 `other.z_index.or(self.z_index)`，显式 `Auto`/`Integer` 覆盖前值，`None` 保留前值且不影响其他字段。
- **宏编译期语法与诊断**：`rgui-macros/src/css.rs` 新增 `ZIndexSpec::{Auto, Integer(i32)}`、`StyleSpec.z_index`、`parse_z_index` 与宏展开分支；仅接受精确小写 `auto`，或可选单个 `+`/`-` 前缀加一个以上 ASCII 十进制数字且完整落入 `i32` 范围的整数；允许 `+0`、`-0`、前导零并按数值归一化为 `ZIndex::Integer(0)` 与对应整数；采用 `str::parse::<i32>()` 处理溢出，不做宽松 `trim` 或浮点解析；重复声明由逐条解析覆盖，最后一次生效；非法值均在编译期产生包含 `z-index` 语境的诊断。
- **宏展开安全性**：`expand_style` 直接生成 `Some(rgui_lang::ZIndex::Auto)` 或 `Some(rgui_lang::ZIndex::Integer(<字面量>))`，缺省生成 `None`；整数通过字面量插入而不是字符串拼接或代码求值，不存在注入面。
- **层叠上下文资格**：`NormalizedStyle::z_index` 缺省归一化为 `ZIndex::Auto`；`LayoutNode` 公开 `pub z_index: ZIndex` 与 `pub stacking_context: bool`；根节点 `stacking_context` 恒为 `true`，非根节点当且仅当 `z_index == ZIndex::Integer(_)`（含负数、`0`、正数）时为 `true`；`ZIndex::Auto` 与缺省值不创建上下文；`Integer(0)` 与 `Auto` 在上下文资格及正常流原子性上明确区分。
- **排序与树不变量**：`apply_stacking_order` 在建树完成后一次性运行，先按原树先序为每个节点计算 `preorder_rank`（含防重复访问与未遍历节点确定性回填），随后用显式 `StackingTask::{EmitNode, EmitContext}` 任务栈输出节点，避免递归深度风险；输出数组按 `emitted` 去重，确保每个节点只输出一次，最终 `stacking_order` 通过 `enumerate()` 写回为 `0..node_count` 的连续唯一递增序列；所有排序键仅使用 `i32`/`usize` 元组比较，无减法溢出，无 `HashMap` 迭代顺序依赖，重复计算确定一致。
- **根语义与分组稳定排序**：根节点总是先输出自身，其 `z-index` 仅作为元数据保留，不参与父级排序或逃逸；每个上下文先输出上下文自身，再依次输出负整数子上下文（`z-index` 升序）、正常流成员（`Auto` 非上下文节点与 `Integer(0)` 子上下文统一按原树先序）、正整数子上下文（`z-index` 升序）；同 `z-index` 子上下文按 `preorder_rank` 决胜，与 flex `order` 的视觉重排解耦。
- **原子性与不逃逸**：显式整数子上下文通过 `EmitContext` 整体展开，内部所有节点连续输出，内部任意 `z-index` 不越出该上下文与外部成员交错；`Integer(0)` 在正常流位置同样作为原子层输出；非上下文 `Auto` 祖先在遍历中作为普通正常流成员并继续向下收集，其显式整数后代归属最近祖先层叠上下文；负整数子上下文自身先于其负后代输出。
- **布局与裁剪不变性**：`z-index` 仅参与建树后的层叠顺序派生，不参与长度归一化、flex 求解、坐标写回或裁剪传播；`border_box`、`content_box`、`clip_rect`、`visible`、父子关系、`source_id`、`source_path`、`children` 与 flex `order` 结果保持不变；裁剪上下文与层叠上下文相互独立，高 `z-index` 节点仍受隐藏祖先与视口裁剪约束。
- **共享顺序与绘制/命中一致**：`LayoutTree::display_list` 仅按最终 `stacking_order` 升序为 `visible` 节点生成命令，保持同一节点背景先于边框；`LayoutTree::hit_test` 按同一最终 `stacking_order` 降序仅检查 `visible` 节点，同时验证 `clip_rect.contains(point)` 与 `border_box.contains(point)`；二者均不重新读取样式或重算祖先上下文，透明节点不生成绘制命令但仍可命中。
- **极值与边界处理**：`i32::MIN` 与 `i32::MAX` 通过公开 API 设置时不 panic，正常参与负/正分组排序；不可见节点仍保留 `z_index`、`stacking_context` 与确定的 `stacking_order`，仅不进入显示列表和命中；`stacking_order` 写回使用 `u32::try_from(order).unwrap_or(u32::MAX)` 做饱和回退，不在超大规模节点数下产生截断回绕。
- **Rust 实现细节**：首次 Clippy 报告 `rgui-lang/src/layout.rs` 两处源码 lint：`preorder_rank` 初始化循环触发 `clippy::needless_range_loop`，已改为 `preorder_rank.iter_mut().enumerate()`；`LayoutBuilder::append_node` 因新增层叠/上下文参数达到 8 个参数触发 `clippy::too_many_arguments`，已合并为私有 `AppendNodeContext` 结构体。修复后复跑 Clippy 退出码为 `0`，无源码 lint 警告。
- **测试覆盖**：新增 `layout_stacking_contexts.rs` `15` 项，覆盖根始终为上下文与根值不逃逸、非根显式整数建上下文与 `Auto`/缺省不建、极值与不可见节点元数据、负/正常/正三组稳定排序、同值先序决胜、显式上下文原子性与负后代不逃逸、`Integer(0)` 正常流原子层、`Auto` 祖先不阻断后代、缺省全 `Auto` 与原先序逐项一致、flex `order` 不改变同值先序、`z-index` 不改变几何/裁剪/可见性/关系/ID/flex 结果、嵌套上下文连续唯一 `stacking_order`、高 `z-index` 裁剪下低层仍可绘制与命中；`hit_testing.rs` 共 `10` 项（新增 `4` 项），`style_model.rs` 共 `7` 项（新增 `2` 项），`style_macro.rs` 共 `14` 项（新增 `style_macro_parses_z_index_keywords_and_integers`），新增 `16` 组 `style_invalid_z_index_*` 编译失败夹具与对应 `.stderr`，`vertical_slice.rs` 共 `4` 项（新增 `overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu`）。
- **整体验证结果**：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`（`57` 个 test-result 分组、`242 passed / 0 failed / 0 ignored`）、`cargo test -p rgui-workspace-checks`（`5` 个分组、`9 passed / 0 failed / 0 ignored`）、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo run -p rgui-vertical-slice --example layout_viewports`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-stacking-contexts-foundation --strict --no-interactive` 与 `git diff --check` 均退出码 `0`。
- **跨后端与兼容基线**：CPU 与 GPU 继续消费同一显示列表；既有垂直切片与各布局视口场景的 `320 x 200` / `720 x 1280` PNG 尺寸、字节数和 SHA-256 与上一迭代基线一致；新增 `overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu` 对重叠 `z-index` 与嵌套上下文的内存帧做像素断言并验证 CPU/GPU 最大通道差在既有容差内，不额外落盘静态 PNG。
- **文档与能力边界**：`docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md` 第 18 节准确记录本轮仅完成静态 `z-index: auto|<integer>` 与层叠上下文基础子集，明确绝对/固定/粘性定位、滚动、分轴溢出、完整 CSS 绘制阶段层叠、`opacity`/`transform`/`filter`/`isolation` 上下文、grid、文本与增量布局仍未实现，未夸大为完整 CSS 层叠。
- **可访问性核对**：本轮 `ui = false`、`design_change = false`，不新增或修改 UI 视觉方向、无障碍语义树、焦点/键盘路径或浏览器页面，不触发 UI UX Pro Max 或 Chrome CDP 设计门禁；渲染证据来自真实 CPU/GPU 离屏测试。
- **已知第三方依赖提示**：第三方依赖链 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入的 `block v0.1.6` future-incompatibility 提示仍存在，按用户要求忽略；该提示不影响本仓库编译、Clippy 或测试退出码，也不属于本轮 workspace 源码问题。

## 发现与处理

本轮审查发现两处 Clippy 源码 lint（`needless_range_loop` 与 `too_many_arguments`），均已在 Clippy 复跑前修复；未发现其他阻塞交付的缺陷、安全问题或未解决项。

## 发现汇总

- `open_findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `a11y_checked = false`

审查结论：本轮实现、测试、文档与已批准规格范围一致，未发现阻塞交付或安全风险的问题；`ui = false`，不新增无障碍路径。
