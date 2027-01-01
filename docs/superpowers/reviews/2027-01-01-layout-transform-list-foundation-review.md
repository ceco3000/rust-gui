# 受限静态二维 transform 列表基础 ECC 审查报告

- 日期：2027-01-01
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.18` 的受限静态二维 1–8 项 `transform` 列表公开 API、编译期语法、列表归一化与顺序、原点应用与仿射传播、布局元数据与隔离、精确几何/裁剪/命中/显示、奇异与数值安全、CPU/GPU/运行时共享管线、测试与文档收尾
- 审查依据：已批准的 `layout-transform-list-foundation` 提案、设计、delta specs 与计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及最终真实日志 `/tmp/rgui-transform-list-verify-20270101-final-gate/`

## 1. 审查范围

- `rgui-lang/src/style.rs` 与 `rgui-lang/src/lib.rs`：`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError`、`Transform::List` 及共享归一化
- `rgui-macros/src/css.rs`：`style!` 的 1–8 项 ASCII 空白分隔列表编译期解析与展开
- `rgui-lang/src/layout.rs`：列表折叠、自身与祖先仿射传播、原点、`LayoutNode.transform_list` 与旧字段兼容投影、有效 transform/包含块/层叠上下文身份、裁剪/可见性/命中
- `rgui-lang/tests/style_transform_list_api.rs`、`style_transform_list_macro.rs`、`layout_transform_list_{affine,clipping,containment,geometry,hit,isolation,metadata,numeric,singular}.rs`
- `rgui-lang/tests/ui/pass/style_transform_list_{two,eight,units}.rs` 与 `rgui-lang/tests/ui/fail/style_transform_list_*`，以及迁移后的 `style_transform_list.rs`、`style_transform_rotate_multi_function.rs`、`style_transform_skew_multi_function.rs`
- `rgui-graphics-cpu/tests/transform_list.rs`、`rgui-graphics-gpu/tests/transform_list.rs`、`rgui-runtime/tests/transform_list.rs`、`apps/rgui-vertical-slice/tests/transform_list_render.rs`
- `tools/rgui-workspace-checks/tests/transform_list_docs.rs` 与版本 `1.18` 的公开文档、验证记录、任务和计划
- `openspec/changes/layout-transform-list-foundation/` 的已批准规格与任务；本次审查未改写 `proposal.md`、`design.md`、delta specs 或任务条目正文

## 2. 关键审查结论

- **公开模型与归一化边界正确**：`TransformList` 使用固定 8 槽内联数组和长度，`TransformList::new` 拒绝空列表与超过 8 项，公开 `len`/`is_empty`/`as_slice`，保持 `Copy + Clone + PartialEq` 且无堆分配。归一化统一处理 Translate 非有限分量归 `0`、Scale 归 `1`、Rotate 非有限归 `0` 并按 `(-180, 180]` 规范化、Skew 非有限归 `0`、有限极端值钳制、负零归 `+0.0`；合法输入保序且不折叠、不去重、不删除显式零或单位项。
- **编译期语法严格且无运行期解析**：`style!` 仅接受 1–8 个严格小写 `translate`/`scale`/`rotate`/`skew`，顶层函数之间必须由至少一个 ASCII 空白分隔，函数名与左括号之间不得有空白。单函数继续展开旧 `Transform` 变体，多函数展开 `Transform::List`。宏拒绝空列表、第 9 项、逗号函数分隔、相邻括号、缺失/多余括号、逗号空项、额外 token、单位/大小写/参数错误及 `skewX`/`skewY`，诊断保留 `transform` 与对应函数语境，不引入运行期 CSS 解析器或部分样式降级。
- **顺序与原点语义正确**：布局从 `Affine2D::IDENTITY` 起步，按 `list.as_slice()` 顺序执行 `acc.after(transform_function_affine(function))`，得到 `F1 ∘ ... ∘ Fn`，最右函数先作用于点。非纯平移列表只应用一次 `T(origin) ∘ list ∘ T(-origin)`；单个纯 `translate` 保持既有平移等价快路径。沿祖先链严格按 `parent ∘ own` 传播，且 `transform_origin` 继续基于未缩放本地边框盒解析与归一化。
- **元数据与布局隔离一致**：`LayoutNode.transform_list` 只记录节点自身规范化列表，无变换为 `None`、旧单函数变体投影为一项、列表保留原顺序；仅在恰有一项时旧标量字段沿用 1.17 的兼容投影，多函数时回退默认值。有效 transform、包含块候选与原子层叠上下文仍由原始 `Style.transform.is_some()` 决定；正常流、尺寸、flex、滚动、粘性、相对偏移与绝对/固定未缩放包含块不读取最终仿射，未发现布局写回。
- **精确几何、裁剪、显示与命中一致**：非奇异列表生成精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB 与有限 `local_to_final`；`overflow-clip-margin` 先扩展本地轴再整体变换。显示命令保留局部矩形、圆角/描边与最终仿射，命中按精确 `clip_polygon`、逆仿射与本地半开边框盒顺序执行。CPU/GPU 切片验证混合列表的非交换顺序、反射缩放、精确多边形裁剪、局部圆角/描边变形及奇异列表无像素；运行时测试验证最终字段与无窗口命中路径。
- **奇异与数值降级安全**：单项或组合奇异、近奇异、零缩放轴及不可映射矩形均保持输出有限、不 panic，节点 `visible = false`、显示列表跳过且不可命中；极端/非有限分量与原点、零视口和深层嵌套列表均保持有限且可重复。没有发现新的数值逃逸、负零输出或逆矩阵误判。
- **双后端共享单一真值**：CPU、GPU、无窗口运行时与垂直切片消费同一显示列表、矩形与最终仿射；未出现 GPU 专用 transform 列表分支、新 uniform/storage 字段或布局变化，`UNIFORM_SIZE` 保持 `112`。
- **安全与架构红线满足**：生产改动未引入 `unsafe`、第三方 crate 或依赖清单变化、全局可变状态、文件/网络/进程 I/O、秘密或危险调用，也未引入运行期 CSS/几何解析器、JIT/VM/动态解释器或 tracing GC。`cargo metadata` 仍为 `11 packages / 11 workspace members`。
- **测试与文档收尾完整**：专项测试覆盖 API、宏编译期接受/拒绝矩阵、顺序与原点、祖先传播、隔离、包含块、元数据兼容投影、精确裁剪、命中、奇异、极端数值、CPU/GPU 与运行时；全部公开文档、文档守卫、任务与计划已同步到 `1.18`，剩余能力边界明确保留。

## 3. 发现与处理

- **F-01（已解决）**：首轮 `cargo fmt --all -- --check` 失败。执行格式化后，最终全工作区格式检查退出 `0`；初轮记录见 `/tmp/rgui-transform-list-verify-20270101-a/cargo_fmt.log` 与 `status.tsv`。
- **F-02（已解决）**：测试代码在 `rgui-lang/tests/layout_transform_list_geometry.rs:161` 触发 `clippy::needless_borrow`。已去除多余借用，最终全工作区 Clippy 退出 `0`；初轮记录见 `/tmp/rgui-transform-list-verify-20270101-a/cargo_clippy.log`。
- **F-03（已解决）**：后续测试 Clippy 还暴露测试代码的 `clippy::err_expect` 与 `clippy::explicit_auto_deref`。均已按行为等价方式修复，最终 `cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出 `0`；仅剩既有第三方 `block v0.1.6` future-incompatibility 提示，不属于 workspace 源码告警。
- **F-04（已解决）**：初次文档守卫失败，原因是 `docs/verification.md` 尚未记录 1.18 章节。已补齐第 31 节并复跑，`transform_list_docs`、`rgui-workspace-checks` 与全工作区测试全部通过。
- **F-05（已解决）**：文档收尾过程中，`transform_rotate_docs` 与 `transform_skew_docs` 因历史版本 `1.16` 语境与 `Transform::Skew` 历史引用被覆盖而出现回归。已恢复历史时点语境并保留本轮 `1.18` 声明，两项守卫在 `/tmp/rgui-transform-list-verify-20270101-final-gate/` 中均以 `1 passed / 0 failed` 通过。
- **未解决发现**：`0`。关闭项均为格式、测试 Clippy 或文档守卫问题，未发现生产代码行为缺陷。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-list-verify-20270101-final-gate/`。`status.tsv` 记录以下 12 条最终门禁命令，退出码均为 `0`：

- `openspec validate layout-transform-list-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-list-foundation' is valid`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `130` 个 test-result 分组、`618 passed / 0 failed / 0 ignored`；其中 trybuild 为 `12 pass / 189 fail`（共 `201` 个夹具），`compile_fail` 驱动 `1 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`8` 组、`12 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks --test transform_list_docs`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks --test transform_rotate_docs`：退出码 `0`，`1 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks --test transform_skew_docs`：退出码 `0`，`1 passed / 0 failed`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`；该入口不打印具体最大通道差，因此不作“通道差为 `0`”的断言。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。
- `scripts/check-target-size.sh`：退出码 `0`，记录 `target 正常：1.78 GiB（1907277824 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

列表专项测试在全量日志中的实际结果为：`layout_transform_list_affine` `5`、`layout_transform_list_clipping` `3`、`layout_transform_list_containment` `5`、`layout_transform_list_geometry` `2`、`layout_transform_list_hit` `3`、`layout_transform_list_isolation` `1`、`layout_transform_list_metadata` `6`、`layout_transform_list_numeric` `3`、`layout_transform_list_singular` `2`；`style_transform_list_api` `4`、`style_transform_list_macro` `4`；CPU 与 GPU `transform_list` 各 `6`；`rgui-runtime` `transform_list` `6`；`rgui-vertical-slice` `transform_list_render` `2`，均为 `0 failed / 0 ignored`。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
