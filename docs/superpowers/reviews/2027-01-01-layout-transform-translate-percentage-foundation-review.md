# 受限编译期百分比平移基础 ECC 审查报告

- 日期：2027-01-01
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.22` 的受限编译期百分比平移基础，包括 `translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)` 的 `px`/无单位与紧邻 `%` 语法、公开 `Length` 字段迁移、signed 归一与单位身份、最终本地 `border_box` 的 `f64` 解析、列表/原点/祖先传播、元数据与显式零、精确几何/裁剪/命中、奇异降级、CPU/GPU/无窗口运行时共享管线、夹具迁移、文档与最终门禁证据
- 审查依据：已批准的 `layout-transform-translate-percentage-foundation` 提案、设计、五份 delta specs 与 Superpowers 计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及真实日志目录 `/tmp/rgui-transform-translate-percent-verify-20270102/`

## 1. 审查范围

- `rgui-macros/src/css.rs`：`TransformSpec::Translate` 的 `x`/`y` 从 `f32` 迁移为 `LengthSpec`；`parse_translate_coordinate` 接受可选符号、至多一个小数点的有限十进制坐标，支持无单位/紧邻小写 `px`（生成 `LengthSpec::Px`）与紧邻 `%`（生成 `LengthSpec::Percent`），负零归正零；`parse_transform_axis_argument` 泛化为按返回类型复用；`translateX`/`translateY` 未指定轴生成 `LengthSpec::Px(0.0)`；`expand_style` 对单函数与列表均改用 `expand_length` 生成既有 `Length`。
- `rgui-lang/src/style.rs`：公开 `Transform::Translate` 与 `TransformFunction::Translate` 的 `x`/`y` 从 `f32` 迁移为既有 `Length`；`EMPTY_TRANSFORM_FUNCTION` 迁移为 `Length::Px(0.0)`；新增 `normalize_transform_translate_length`，按 `Px`/`Percent` 变体分别调用既有 `normalize_transform_translate_component`，保留单位身份与显式零；`TransformList::new` 不解析或折叠百分比，`scale` 仍保持 `f32`。
- `rgui-lang/src/layout.rs`：新增 `resolve_translate_component(value: Length, base: f32) -> f32`，`Px` 走 `normalize_signed`，`Percent` 以 `f64::from(normalize_length(base)) * f64::from(percent) / 100.0` 计算后作非有限归零、按 `±MAX_LAYOUT_EXTENT`（`f32::MAX / 4.0`）钳制、转回 `f32` 并把负零归 `+0.0`；`transform_function_affine`/`transform_list_affine`/`own_visual_affine` 增加 `width`/`height` 参数；`legacy_transform_fields` 仅在单个 `Transform::Translate` 时投影解析后的像素平移；`apply_visual_geometry` 在已知 `node.local_border_box` 后传入其 `width`/`height` 计算最终仿射；`LayoutBuilder` 以最终 `local_border_box` 尺寸投影旧字段。
- 新增与迁移测试：`rgui-lang/tests/style_transform_translate_percentage_macro.rs`（`2`）、`style_transform_translate_percentage_model.rs`（`1`）、`layout_transform_translate_percentage_{geometry,isolation,metadata,numeric}.rs`（`3`/`1`/`1`/`2`）、`rgui-graphics-cpu/tests/transform_translate_percentage.rs`（`3`）、`rgui-graphics-gpu/tests/transform_translate_percentage.rs`（`5`）、`rgui-runtime/tests/transform_translate_percentage.rs`（`3`）、`tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs`（`2`）；既有 `rgui-lang`/`rgui-runtime` 变换测试与 `style_model.rs` 等同步迁移为 `Length` 构造。
- 编译期夹具：删除 `rgui-lang/tests/ui/fail/style_transform_percent.rs/.stderr`（`translate(10%, 20%)` 已合法）；`style_transform_axis_functions_units.rs/.stderr` 移除 `translateX(10%)` 一条并同步剩余诊断行号；新增 `style_transform_translate_percent.rs` pass 样例与 `style_transform_translate_percent_invalid_{syntax,units,list_boundaries}.rs/.stderr` 三组拒绝矩阵；`style_transform_valid.rs`、`style_transform_list_units.rs`、`style_transform_list_two.rs`、`style_transform_list_eight.rs` 仅把 `Transform::Translate`/`TransformFunction::Translate` 的 `f32` 字段迁移为 `Length::Px` 并同步 `use`。
- 文档与守卫：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 35 节与 `transform_translate_percentage_docs` 文档守卫测试。
- `openspec/changes/layout-transform-translate-percentage-foundation/` 的已批准规格与任务；只更新 `tasks.md` 复选框，未改写 `proposal.md`、`design.md`、delta specs 或任务条目正文。

## 2. 关键审查结论

- **公开字段迁移完整且无重复模型**：`Transform::Translate` 与 `TransformFunction::Translate` 的 `x`/`y` 直接复用既有 `Length::{Px, Percent}`，未新增 `TranslatePercent`、专用坐标类型、公开枚举变体或依赖；`EMPTY_TRANSFORM_FUNCTION`、`TransformList::new`、宏生成表达式、仓内构造器、模式匹配与测试全部同步迁移。`scale` 仍为 `f32`，单参数 `translate(a)` 仍表示 `(a, 0)`、`scale(a)` 仍表示 `(a, a)`。
- **编译期语法严格且无运行期解析器**：`parse_translate_coordinate` 只接受可选符号、至多一个小数点的有限十进制坐标，后缀仅允许紧邻小写 `px` 或紧邻 `%`，其余单位、`calc()`、表达式、科学计数法指数、非有限字面量、数字与单位间空白、括号嵌套、空/逗号/额外/尾随/双逗号参数、错误大小写、函数名与 `(` 间空白、`translateX`/`translateY` 多参数、无空白相邻函数、逗号分隔函数与第 9 项均在编译期拒绝；`scale`/`scaleX`/`scaleY`/`rotate`/`skew`/`skewX`/`skewY`/`matrix` 继续拒绝 `%`。未发现运行期 CSS 解析器、降级样式或部分可执行代码。
- **signed 归一保留单位身份与显式零**：`normalize_transform_translate_length` 对 `Px`/`Percent` 分别执行既有 signed 归一：非有限值归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，保留 `Px`/`Percent` 身份，不把百分比误用非负布局长度规则；`TransformList::new` 不解析、不折算、不折叠百分比或显式零项。
- **百分比基准与解析时机正确**：百分比仅在布局视觉阶段、元素最终本地 `border_box` 与 `transform_origin` 已知后解析，x 使用 `border_box.width`、y 使用 `border_box.height`，基准包含元素自身 border 与 padding，不使用 `content_box`、祖先、包含块、滚动偏移、原点或中间变换盒；计算以 `f64` 执行 `base * percent / 100.0`，随后非有限归零、按 `±(f32::MAX / 4.0)` 钳制、负零归正零。
- **列表顺序、单一原点与祖先传播完整继承**：单个 `Transform::Translate` 解析后继续走直接平移等价路径；完整列表中每个 `Translate` 在原始位置使用同一最终本地 `border_box` 解析，按 `acc.after(function)` 保持 `F1 ∘ F2 ∘ ... ∘ Fn`，整表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，后代保持 `parent ∘ own`，不重排、不折叠、不去重；`translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`，且 `translateY(b) != translate(b)` 与仅 `transform-origin` 不构成 transform 的旧语义保持不变。
- **元数据投影与显式零身份正确**：`LayoutNode.transform_list` 保留带 `Length` 身份与显式零项的规范化列表；`LayoutNode.translate: Point` 仅对单个 `Transform::Translate` 投影解析后的像素值（`Px` 直接归一、`Percent` 按最终本地 `border_box` 解析），单元素列表、多函数列表及其他函数回退既有默认投影；`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)` 等显式零保持 `Some`、有效 `transform` 身份、层叠上下文与包含块候选。
- **布局隔离与精确几何正确**：给祖先或节点添加、移除、重排或改变百分比平移、原点与列表时，正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订结果不变，仅最终仿射、精确多边形、裁剪、显示与命中变化；非奇异节点复用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、圆角/描边局部逆仿射 SDF 与 `stacking_order` 逆序精确裁剪 → 逆仿射 → 本地边框盒命中；奇异、近奇异、映射溢出或退化时有限确定、不可逆、不可见、无显示命令且不可命中，无 panic。
- **双后端与无窗口运行时共享同一契约**：CPU/GPU 与 `rgui-runtime` 消费同一最终 `Affine2D` 真值，无 GPU 专用百分比平移分支、无新增 uniform/storage 布局、无 `UNIFORM_SIZE` 变化（保持 `112`）；GPU 专项日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言；`rgui-vertical-slice --backend both` 无 `GpuUnavailable`/`SKIP`，该入口不打印像素通道差，不据此声称通道差。
- **夹具迁移与实际 diff 一致**：仅删除 `style_transform_percent.rs/.stderr` 与 `style_transform_axis_functions_units.rs/.stderr` 中已合法的 `translateX(10%)` 一条并同步剩余行号；新增 pass 样例与三组拒绝矩阵；`translateY(2em)`、`translateY(3pt)`、`translateX(1rem)`、`scaleX(2px)`、`scaleY(50%)` 等继续失败，未虚构迁移、未放宽旧边界。
- **安全与架构红线满足**：生产代码仅修改编译期解析器、公开模型归一与布局视觉阶段解析；无 `unsafe`、无新增第三方 crate、无 `Cargo.toml`/`Cargo.lock` 变化、无反向 DAG 边、无运行期 CSS/几何解析器、无 JIT/VM/GC；`cargo metadata --no-deps --format-version 1` 确认仍为 `11 packages / 11 workspace members`。
- **成熟库评估与文档一致**：`docs/language-subset.md` 与 `docs/layout-geometry.md` 记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护/契合度与不引入理由；自研仅复用既有编译期过程宏、`Length`、`Affine2D`、精确凸裁剪与双后端管线。五份文档统一到 `1.22`，不再把 `translate`/`translateX`/`translateY` 百分比列为非法或未实现，同时保留 `scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、`matrix3d`、三维/透视、`clip-path`、动画/过渡、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe`、JIT 与 tracing GC 等非目标。

## 3. 发现与处理

- **F-01（已解决）**：首次 `cargo test --workspace --all-features` 退出码 `101`，唯一失败为 `tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs:41` 断言 `VERIFICATION.contains("## 35. 2027-01-01")`，原因是 `docs/verification.md` 尚未写入第 35 节；补写第 35 节并回填 35.2 后，`cargo test -p rgui-workspace-checks` 与全量工作区测试均复跑退出码 `0`。
- **F-02（已解决）**：`docs/verification.md` 第 35.1 节初稿误写活动变更包含 `6` 份 delta specs，并残留上一轮目标体积数字；经对照 `openspec/changes/layout-transform-translate-percentage-foundation/` 实际目录与最终日志，修正为 `5` 份 delta specs（`49 Requirements / 57 Scenarios`）并统一为最终实测目标体积。
- **F-03（已记录，非本轮新增）**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`28` 项中 `27` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`。本轮未改写历史规格，未将该命令伪报为通过；非严格全规格校验 `28 passed / 0 failed (28 items)`（仍显示上述两条 `WARNING`），活动变更严格校验通过。
- **未解决发现**：`0`。关闭项为验证文档第 35 节缺失、规格数量与目标体积笔误；未发现生产代码缺陷、安全漏洞或架构红线违规。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-translate-percent-verify-20270102/final/`（最终文档与复选框收尾后复跑的真实日志）。实际结果如下：

- `openspec validate layout-transform-translate-percentage-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-translate-percentage-foundation' is valid`；活动变更包含 `5` 份 delta specs（`49 Requirements / 57 Scenarios`）。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`28` 项中 `27` 项通过；唯一失败为既有历史规格 `layout-flex-wrap` 的两条长需求 `WARNING`。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 28 passed, 0 failed (28 items)`，历史 `layout-flex-wrap` 仍显示两条 `WARNING`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅有既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：最终退出码 `0`，`175` 个 `test result` 分组、`749 passed / 0 failed / 0 ignored`；trybuild `compile_fail` 驱动 `1 passed / 0 failed`，覆盖 `18` 个 pass 样例与 `225` 个 fail 样例全部 `ok`；日志无 `GpuUnavailable`，无测试被跳过（匹配 `skip` 的 `18` 行均为测试名称）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`12` 个 `test result` 分组、`24 passed / 0 failed / 0 ignored`（含新增文档守卫 `transform_translate_percentage_docs` `2 passed`）。
- `cargo test -p rgui-graphics-cpu --test transform_translate_percentage`：退出码 `0`，`3 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_translate_percentage`：退出码 `0`，`5 passed / 0 failed / 0 ignored`，日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_translate_percentage`：退出码 `0`，`3 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`/`SKIP`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：2.05 GiB（2204258304 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。
- 文档与复选框收尾后的复跑：活动变更严格校验、非严格全规格校验、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、CPU/GPU/runtime 专项、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`git diff --check` 与 `scripts/check-target-size.sh` 退出码均为 `0`，统计与上文一致。

本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。当前仍为活动变更，尚未同步主规格、归档、创建分支、提交或推送，交付受 `delivery_approved` 门禁约束。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
