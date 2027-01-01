# 受限编译期百分比缩放基础 ECC 审查报告

- 日期：2027-01-02
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.24` 的受限编译期百分比缩放基础，包括 `scale`/`scaleX`/`scaleY` 无单位与 `%` 语法、拒绝 `px` 与其他单位、编译期 `f64 → f32` 有限性与负零、不提前钳制、公开 `f32` 模型与源码身份取舍、布局归一与显式 `Some`、原点/列表/祖先组合、精确几何与逆仿射命中、CPU/GPU/无窗口运行时共享管线、夹具迁移、文档、成熟库评估与真实门禁证据
- 审查依据：已批准的 `layout-transform-scale-percentage-foundation` 提案、设计、三份 delta specs 与 Superpowers 计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及真实日志目录 `/tmp/rgui-transform-scale-percent-verify-20270102/final/`

## 1. 审查范围

- `rgui-macros/src/css.rs`：`scale`、`scaleX`、`scaleY` 三条入口统一调用 `parse_scale_argument`；`parse_transform_axis_argument` 要求函数名紧邻 `(`、恰好一个非空参数且无列表分隔；`scale(a)` 双轴同值、`scale(a, b)` 分轴、`scaleX` 未指定 y 为 `1.0`、`scaleY` 未指定 x 为 `1.0`。宏在编译期用 `f64` 计算 `percent / 100.0`，再以 `as f32` 折算并检查结果有限，负零归 `+0.0`；不提前钳制到布局上限，只把既有 `Transform::Scale { x: f32, y: f32 }` / `TransformFunction::Scale { x: f32, y: f32 }` 字面量写入展开代码。
- 语法矩阵与拒绝边界：每个参数独立接受可选符号、至多一个小数点、至少一位数字的有限十进制无单位值，或紧邻小写 `%` 的同类有限十进制百分比；两轴可混合，允许合法外围 ASCII 空白。无单位分支复用 `parse_plain_decimal`，百分比分支拒绝内部空白、缺失数字、多小数点、其他后缀及非有限中间值；因此 `px` 与其他单位、`50 %`、`%50`、`50%%`、`calc()`、科学计数法、空/多余/尾随参数、错误大小写、嵌套括号、相邻函数无分隔及第 9 项均在编译期失败，并保持 `transform`/函数语境。
- 公开模型与归一：`rgui_lang::Transform::Scale` 与 `TransformFunction::Scale` 继续使用公开 `x: f32, y: f32`，不新增 `ScaleValue`、百分比枚举、`Length` 缩放字段或公开变体；`scale(50%)` 与 `scale(0.5)` 生成相同公开 `Style` 值，不保留源码词法身份。显式 `scale(100%)`、`scale(0%)`、`scaleX(1)` 等仍为 `Some` 且构成有效 `transform`。布局继续经 `TransformList::new`/`normalized_transform_list` 按既有顺序归一：宏与公开 `Style` 可保留未钳制有限值，布局将有限分量钳制到 `±1_000_000.0`、程序化非有限分量回退 `1.0`、负零归 `+0.0`。
- 布局、几何与命中：百分比缩放是无量纲比例，不读取 `border_box`、祖先、包含块、滚动或中间变换盒；单 `Scale`、其他单函数、矩阵与完整列表继续只在最终视觉阶段应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`，单 `Translate` 直接路径与祖先 `parent ∘ own` 不变。精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部圆角/描边 SDF 与 `stacking_order` 均复用既有管线；零缩放/奇异与反射没有 AABB 误判，不可逆节点不会伪造显示命令或命中。
- 新增专项测试：`rgui-lang/tests/style_transform_scale_percentage_macro.rs`（`2`）、`style_transform_scale_percentage_model.rs`（`2`）、`layout_transform_scale_percentage_numeric.rs`（`4`）、`layout_transform_scale_percentage_composition.rs`（`3`）、`layout_transform_scale_percentage_geometry.rs`（`6`），以及 `rgui-graphics-cpu/tests/transform_scale_percentage.rs`（`4`）、`rgui-graphics-gpu/tests/transform_scale_percentage.rs`（`4`）、`rgui-runtime/tests/transform_scale_percentage.rs`（`3`）。覆盖合法混合轴、百分号等价值、负零、超大有限值未提前钳制、程序化非有限载荷、缺省/像素/百分比/混合原点、列表顺序、祖先组合、布局求解隔离、奇异/反射/精确裁剪/局部 SDF/层叠、CPU/GPU 同一显示列表和不可逆无窗口交互。
- 编译期夹具：删除原 `rgui-lang/tests/ui/fail/style_transform_scale_percent.rs/.stderr`（`scale(50%)` 已合法），新增 `style_transform_scale_percentage_valid.rs` pass 样例与 `style_transform_scale_percent_{arguments,invalid_spacing,invalid_units,list_and_adjacent,malformed,numeric_syntax}` fail 矩阵；迁移 `style_transform_axis_functions_units.rs/.stderr` 与 `style_transform_translate_percent_invalid_units.rs/.stderr` 中已合法的 `scaleY(50%)`/`scale(50%)` 并同步行号，保留 `scale(1px)`、其他单位、非法平移单位、指数、表达式、额外 token、非有限、溢出、空参数及 `rotate`/`skew`/`matrix` 百分比继续失败。最终 trybuild 为 `21` 个 pass 样例、`240` 个 fail 样例，全部有配对 `.stderr`。
- 文档与守卫：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 37 节统一记录 `1.24` 语法、编译期 `f64` 折算、公开 `f32` 模型不变、源码身份取舍、不提前钳制、归一顺序、显式 `Some`、原点/列表/祖先、奇异/反射、精确几何/命中、双后端、夹具迁移与剩余非目标；`tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs` 新增 `version_1_24_documents_transform_scale_percentage_syntax_model_and_geometry` 守卫。
- 成熟库评估：`docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/framework-blueprint.md` 记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护与契合度结论。`cssparser`/`lightningcss` 需要运行期 CSS 令牌化或完整解析，违反编译期展开红线；`euclid`/`kurbo` 的通用二维几何/曲线 API 不能替代既有 `Affine2D` 的 `f64` 中间精度、有限钳制、奇异阈值与精确凸几何契约。四者均不引入，自研仅限既有过程宏参数解析上的 `%` 后缀校验与一次编译期折算，复用既有归一、仿射、裁剪、命中与双后端管线。

## 2. ECC 审查结论

- **语法与拒绝矩阵一致**：仅无单位与紧邻小写 `%` 被接受；`px`、其他单位、空白分隔、科学计数法、表达式、非有限字面量、参数数量/标点错误均编译失败，未发现绕过路径或错误函数语境。
- **数值与归一安全**：百分比以 `f64` 计算后检查 `f32` 结果有限，负零归 `+0.0`；宏不提前钳制，公开载荷与布局归一的顺序清晰且与既有契约兼容，无 panic、无静默溢出、无不一致舍入路径。
- **模型与身份取舍自洽**：复用公开 `f32` 模型避免引入 `ScaleValue` 或迁移公开 API，代价是 `50%` 与 `0.5` 不再可区分；该取舍已由获批规格、实现、专项测试与全部文档一致记录，显式 `0`/`1` 的 `Some` 身份未丢失。
- **布局与渲染边界一致**：缩放仍无量纲且不参与布局求解；单次原点、列表顺序、祖先传播、精确几何/命中与双后端契约未变，无 GPU 专用缩放百分比分支、无新增 uniform/storage、`UNIFORM_SIZE = 112` 不变。
- **安全红线满足**：生产代码仅修改 `rgui-macros/src/css.rs`，无新增依赖、`Cargo.toml`/`Cargo.lock` 变化、反向 DAG 边、运行期 CSS/几何解析器、JIT/VM/GC、动态执行器或 `unsafe`；`cargo metadata` 仍为 `11 packages / 11 workspace members`。
- **验收边界完整**：剩余非目标明确保留为 `px` 缩放单位、`rotate`/`skew`/`matrix` 百分比、`ScaleValue` 源码词法身份、`calc()`、其他单位、三维/透视、`matrix3d`、`clip-path`、动画/过渡、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe` 与 JIT/tracing GC。

## 3. 审查发现与历史记录说明

- **生产代码与安全发现**：`0` 项未解决；本轮未发现功能缺陷、数值安全缺陷、架构红线违规、依赖变化或公共 API 回归。
- **历史路由评估元数据说明（非生产发现）**：`.codex/delivery-state.json` 的早期 `assessment` 元数据曾描述 `scale` 支持 `px`/`%` 且公开模型需承载百分比身份；最终获批的 `1.24` 规格与实现仅支持无单位/`%`、拒绝 `px`，并保持公开 `f32` 模型不变。该早期文本是路由评估记录，不替代获批规格事实源；未手工修改状态文件，实际范围与验收以获批规格、实现、测试与本报告为准。
- **历史严格校验非零结果（已记录，非本轮新增）**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`30` 项中 `28 passed / 2 failed`；失败为历史 `layout-flex-wrap` 的两条超长需求 `WARNING`，以及历史 `layout-transform-origin-percentage-foundation` 的 Purpose 占位 `WARNING`。本轮未改写历史规格，未将该命令记为通过；活动变更严格校验与全规格非严格校验分别退出 `0`。
- **未解决发现合计**：`0`。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-scale-percent-verify-20270102/final/`。实际结果如下：

- `openspec validate layout-transform-scale-percentage-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-scale-percentage-foundation' is valid`；活动变更含 `3` 份 delta specs，合计 `24 Requirements / 31 Scenarios`。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`30` 项中 `28 passed / 2 failed`；仅有上述两条历史规格警告，未将该命令伪报为通过。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 30 passed, 0 failed (30 items)`，历史 `WARNING` 仍显示。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`192` 个 `test result` 分组、`806 passed / 0 failed / 0 ignored`；trybuild `21` 个 pass 与 `240` 个 fail 样例全部 `ok`，失败夹具均有配对 `.stderr`；日志无 `SKIP`/`GpuUnavailable`/`FAILED`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`12` 个 `test result` 分组、`26 passed / 0 failed / 0 ignored`；`transform_translate_percentage_docs` 为 `4 passed`，包含新增 `1.24` 守卫。
- `cargo test -p rgui-graphics-cpu --test transform_scale_percentage`：退出码 `0`，`4 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_scale_percentage`：退出码 `0`，`4 passed / 0 failed / 0 ignored`，无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_scale_percentage`：退出码 `0`，`3 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `SKIP`/`GpuUnavailable`；该入口仅证明双后端入口可运行，不据此声称逐像素通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：2.16 GiB（2317688832 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 或无障碍检查。当前活动变更尚未同步主规格或归档，工作区尚未提交或推送，等待 `delivery_approved` 人工审批。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
