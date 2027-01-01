# 受限编译期百分比 transform-origin 基础 ECC 审查报告

- 日期：2027-01-02
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.23` 的受限编译期百分比 `transform-origin` 基础，包括 `px`/无单位与紧邻 `%` 两轴语法、`Length` 混合坐标、公开 `TransformOrigin` 模型与源码迁移、signed 归一、单位身份与显式零、最终本地 `border_box` 上的 `f64` 延迟解析、单次原点与单 `Translate` 路径、列表/祖先组合、布局隔离、精确凸几何与逆仿射命中、CPU/GPU/无窗口运行时共享管线、夹具迁移、文档、成熟库评估与最终门禁证据
- 审查依据：已批准的 `layout-transform-origin-percentage-foundation` 提案、设计、三份 delta specs 与 Superpowers 计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及真实日志目录 `/tmp/rgui-transform-origin-percent-verify-20270102/final2/`

## 1. 审查范围

- `rgui-macros/src/css.rs`：`TransformOriginSpec` 两轴迁移为 `LengthSpec`；`parse_transform_origin` 严格要求恰好两个 ASCII 空白分隔参数；`parse_origin_coordinate` 仅接受无单位/紧邻小写 `px`（`LengthSpec::Px`）或紧邻 `%`（`LengthSpec::Percent`），复用 `parse_plain_decimal` 的有限十进制校验并把负零归正零；`expand_style` 展开为 `rgui_lang::TransformOrigin { x: expand_length(origin.x), y: expand_length(origin.y) }`，不生成运行期 CSS 解析器。
- `rgui-lang/src/style.rs` 与 `rgui-lang/src/lib.rs`：公开 `#[derive(Debug, Clone, Copy, PartialEq)] pub struct TransformOrigin { pub x: Length, pub y: Length }`，从 crate 根重导出；`Style.transform_origin` 从 `Option<Point>` 迁移为 `Option<TransformOrigin>`，级联整体覆盖语义保持不变；`normalize_signed_length` 按 `Px`/`Percent` 变体分别执行既有 signed 归一（非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`），保留单位身份且不提前折算百分比。
- `rgui-lang/src/layout.rs`：`NormalizedStyle.transform_origin` 使用归一后的 `Option<TransformOrigin>`；`append_node` 在最终本地 `border_box` 已知后调用 `resolve_transform_origin`；`resolve_origin_axis` 对 `Percent` 使用 `f64::from(normalize_length(base)) * f64::from(normalize_signed(percent)) / 100.0`，经非有限归零、`±MAX_LAYOUT_EXTENT` 钳制和负零归正化后写为 `LayoutNode.transform_origin: Point`；`None` 保持未缩放本地边框盒中心；单 `Transform::Translate` 继续走不读取原点的直接平移路径，单 `Scale`/`Rotate`/`Skew`/`Matrix` 与列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`；`has_transform` 仍仅取决于 `Style.transform.is_some()`。
- 新增专项测试：`rgui-lang/tests/style_transform_origin_percentage_macro.rs`（`1`）、`style_transform_origin_percentage_model.rs`（`3`）、`layout_transform_origin_percentage_numeric.rs`（`2`）、`layout_transform_origin_percentage_composition.rs`（`3`）、`layout_transform_origin_percentage_geometry.rs`（`2`）、`view_transform_origin_percentage.rs`（`1`），以及 `rgui-graphics-cpu/tests/transform_origin_percentage.rs`（`4`）、`rgui-graphics-gpu/tests/transform_origin_percentage.rs`（`5`）、`rgui-runtime/tests/transform_origin_percentage.rs`（`6`）。覆盖合法混合坐标、公开字段与级联、仅原点身份、负/越界/极值/非有限/负零、border/padding 基准、零轴、单次原点、单 `Translate` 例外、列表顺序、祖先 `parent ∘ own`、布局隔离、精确多边形/裁剪/AABB/逆命中、奇异不可见且无命令、局部圆角/描边 SDF、CPU/GPU 基线一致与无窗口滚动/命中/焦点行为。
- 编译期夹具：删除 `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs/.stderr`（`transform-origin: 10% 20px` 已合法）；新增 `style_transform_origin_percentage_valid.rs` 与 `script_transform_origin_valid.rs` 两个 pass 样例；新增 `script_transform_origin_type_mismatch`、`style_transform_origin_{calc,double_percent,empty,keyword_pair,malformed_punctuation,missing_second,non_finite,percentage_three_values,space_before_unit,uppercase_unit}` 等拒绝矩阵；既有 `property`、`single_value`、`three_values`、`exponent`、`expression`、`unit` 等非法夹具继续失败；既有 `style_transform_scale_valid.rs` 与全仓构造、模式匹配和测试迁移为 `TransformOrigin`/`Length`。
- 文档与守卫：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 36 节与 `tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs` 新增的 `1.23` 文档语义守卫；成熟库评估列出 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护与契合度结论，并记录复用既有过程宏、`Length`、`Affine2D`、精确凸裁剪与双后端管线的自研边界。
- `openspec/changes/archive/2027-01-02-layout-transform-origin-percentage-foundation/` 的已批准提案、设计、三份 delta specs 与任务；收尾只更新 `tasks.md` 复选框和计划执行状态/Step 复选框，不改写已批准实质正文。

## 2. 关键审查结论

- **编译期解析严格且无重复模型**：`TransformOriginSpec`、公开 `TransformOrigin` 与布局解析分层清晰；两轴直接复用既有 `Length::{Px, Percent}`，未新增专用百分比枚举、重复坐标类型或依赖。无单位值与 `px` 生成 `LengthSpec::Px`，紧邻 `%` 生成 `LengthSpec::Percent`，支持按轴混合和外围 ASCII 空白，显式零/负零归正且单位身份保留；`center`/`top`/`left` 关键字、单值/三值、`calc()`、指数、表达式、其他单位、错误大小写、`%%`、单位间空白、缺失坐标与畸形标点均在编译期失败。
- **归一与解析数值安全**：`normalize_signed_length` 复用既有 signed 归一，两轴 `Px`/`Percent` 都不在规范化阶段提前折算；程序化非有限值安全归零、有限极值钳制、负零归正零。百分比仅在最终本地 `border_box` 已知后用 `f64` 解析并以 x 宽/y 高为同轴基准，不使用 `content_box`、祖先、包含块、滚动偏移或中间盒；结果在写回 `f32` 前仍按 `MAX_LAYOUT_EXTENT` 钳制并处理非有限/负零，允许负百分比与越界原点。缺省 `None` 仍解析中心，显式 `50% 50%`/零保留 `Some` 身份，仅原点声明不建立有效 `transform`、列表、层叠上下文或包含块候选。
- **组合、布局隔离与几何一致**：单个 `Transform::Translate` 保持不读取原点的直接平移路径；其他单函数、矩阵与完整列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表继续按 `F1 ∘ F2 ∘ ... ∘ Fn` 保序，后代继续 `parent ∘ own`。原点变化不进入正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块与 `source_path` 求解，仅改变最终仿射、精确多边形、裁剪、显示与命中。非奇异节点共享同一 `Affine2D` 真值完成精确凸裁剪、逆仿射命中与局部圆角/描边 SDF；奇异组合保持有限、不可逆、不可见、无显示命令且不可命中。
- **双后端与运行时一致**：CPU、GPU 与无窗口运行时消费同一最终布局与显示契约，无 GPU 专用原点分支、无新增 uniform/storage 字段、无 shader 布局变化；`rgui-graphics-gpu/src/lib.rs` 的 `UNIFORM_SIZE = 112` 未变化。GPU 专项与垂直切片日志无 `SKIP`/`GpuUnavailable`，垂直切片仅证明双后端入口可运行，不据此声称像素通道差。
- **安全、兼容与成熟库边界**：生产代码仅修改 `rgui-macros/src/css.rs`、`rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs`、`rgui-lang/src/layout.rs`；工作区仍为 `unsafe_code = "deny"`，无 `unsafe`、无新增第三方 crate、`Cargo.toml`/`Cargo.lock` 无变化、无反向 DAG 边、无运行期 CSS/几何解析器、无 JIT/VM/GC。复用既有成熟生态与项目内编译期管线优于引入运行期 CSS 引擎；评估的四候选库均不引入并已记录原因。未实现能力（关键字/单值/三值/三维原点、其他 transform 百分比、`calc()`、其他单位、`matrix3d`、三维/透视、动画、grid、文本测量、增量布局等）继续明确列出。

## 3. 发现与处理

- **F-01（已解决）**：草稿阶段 `cargo test --workspace --all-features` 与 `cargo test -p rgui-workspace-checks` 曾退出 `101`，原因是历史 `transform_skew_axis_docs` 文档守卫要求 `docs/language-subset.md` 保留字符串 `显式 skewX(0deg)/skewY(0deg)`，文档改写时丢失该条目。已恢复既有文档条目且未放宽旧测试，最终全量工作区测试与工作区检查均退出 `0`。
- **F-02（已解决）**：`docs/verification.md` 第 36 节初稿的目标体积尚未采用最终复跑结果，后续按 `final2/` 实测修正为 `2262368256 bytes`（`2.11 GiB`），并让整节命令、统计、警告与边界同最终日志一致；迁移脚本、测试或生产代码未因该文档修正而改变。
- **F-03（已记录，非本轮新增）**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`29` 项中 `28` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`。本轮未改写历史规格，未将该命令伪报为通过；活动变更严格校验通过，非严格全规格校验退出 `0` 且为 `29 passed / 0 failed`，历史警告仍如实显示。
- **未解决发现**：`0`。关闭项为草稿文档守卫回归与验证记录目标体积笔误；未发现生产代码缺陷、安全漏洞或架构红线违规。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-origin-percent-verify-20270102/final2/`（最终文档与来源事实收尾后复跑的真实输出与退出码）。实际结果如下：

- `openspec validate layout-transform-origin-percentage-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-origin-percentage-foundation' is valid`；活动变更包含 `3` 份 delta specs（`24 Requirements / 31 Scenarios`）。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`29` 项中 `28` 项通过；唯一失败为既有历史规格 `layout-flex-wrap` 的两条长需求 `WARNING`。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 29 passed, 0 failed (29 items)`，历史 `layout-flex-wrap` 仍显示两条 `WARNING`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：最终退出码 `0`，`184` 个 `test result` 分组、`777 passed / 0 failed / 0 ignored`；trybuild `compile_fail` 驱动通过，`20` 个 pass 样例与 `235` 个 fail 样例全部 `ok`；日志无 `SKIP`/`GpuUnavailable`/`FAILED`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`12` 个 `test result` 分组、`25 passed / 0 failed / 0 ignored`（其中 `transform_translate_percentage_docs` 含 `3` 项文档守卫全部通过）。
- `cargo test -p rgui-graphics-cpu --test transform_origin_percentage`：退出码 `0`，`4 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_origin_percentage`：退出码 `0`，`5 passed / 0 failed / 0 ignored`，无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_origin_percentage`：退出码 `0`，`6 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`/`SKIP`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：2.11 GiB（2262368256 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。主规格已同步，变更已归档至 `openspec/changes/archive/2027-01-02-layout-transform-origin-percentage-foundation/`；交付审批已完成，未创建分支、提交或推送。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
