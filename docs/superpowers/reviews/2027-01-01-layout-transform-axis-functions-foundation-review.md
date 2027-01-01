# 受限静态二维 translateX/translateY/scaleX/scaleY 单轴函数基础 ECC 审查报告

- 日期：2027-01-01
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.21` 的受限静态二维 `translateX(<x>)`、`translateY(<y>)`、`scaleX(<s>)`、`scaleY(<s>)` 编译期语法、单轴映射与诊断、列表/原点/祖先继承、元数据与显式身份、数值有限性、精确几何/裁剪/命中、奇异降级、CPU/GPU/无窗口运行时共享管线、夹具与文档，以及最终门禁证据
- 审查依据：已批准的 `layout-transform-axis-functions-foundation` 提案、设计、六份 delta specs 与 Superpowers 计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及真实日志目录 `/tmp/rgui-transform-axis-functions-verify-20270101-delivery/`

## 1. 审查范围

- `rgui-macros/src/css.rs`：`parse_transform_list` 精确大小写白名单、`parse_transform` 在通用 `translate`/`scale` 分支之前精确分派 `translateX(`/`translateY(`/`scaleX(`/`scaleY(`、内部 `transform_axis_name_error` 与 `parse_transform_axis_argument` 严格单参数校验与诊断，并复用 `parse_translate_coordinate` 与 `parse_plain_decimal`。
- 新增专项测试：`rgui-lang/tests/style_transform_axis_functions_macro.rs`、`layout_transform_axis_functions_{semantics,metadata,numeric,geometry,singular}.rs`、`rgui-graphics-cpu/tests/transform_axis_functions.rs`、`rgui-graphics-gpu/tests/transform_axis_functions.rs`、`rgui-runtime/tests/transform_axis_functions.rs`、`tools/rgui-workspace-checks/tests/transform_axis_functions_docs.rs`。
- 编译期夹具：`rgui-lang/tests/ui/pass/style_transform_axis_functions_valid.rs`、六组 `style_transform_axis_functions_{arguments,case,list,numeric,syntax,units}.rs/.stderr`；旧夹具 `style_transform_list_extra_token.stderr`、`style_transform_list_invalid_function.stderr`、`style_transform_skew_axis_syntax.stderr` 仅同步合法函数白名单诊断。
- 文档与守卫：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 34 节与文档守卫测试。
- `openspec/changes/layout-transform-axis-functions-foundation/` 的已批准规格与任务；只更新 `tasks.md` 复选框，未改写 `proposal.md`、`design.md`、delta specs 或任务条目正文。

## 2. 关键审查结论

- **编译期语法严格且无运行期解析器**：`parse_transform_list` 仅加入精确大小写的 `translateX`/`translateY`/`scaleX`/`scaleY`；`parse_transform` 在通用 `translate`/`scale` 之前按 `translateX(`、`translateY(`、`scaleX(`、`scaleY(` 精确分派，不误落入旧拒绝分支。`parse_transform_axis_argument` 只接受恰好一个无逗号、无嵌套括号的有限参数；平移复用 `parse_translate_coordinate`，缩放复用 `parse_plain_decimal`，未复制或另写数值规则。函数名严格区分 ASCII 大小写并紧邻 `(`；错误大小写、函数名与括号间空白、空/多/尾随/双逗号参数、其他单位、百分比、`calc()`、表达式、指数、非有限字面量、畸形括号、额外 token、无空白相邻函数与第 9 项均在编译期拒绝，不生成降级样式、运行期解析回退或部分可执行代码。
- **映射、等价关系、顺序、原点与祖先语义完整继承**：`translateX(a)` 展开为既有 `TransformSpec::Translate { x: a, y: 0.0 }`，`translateY(b)` 为 `{ x: 0.0, y: b }`，`scaleX(a)` 为 `TransformSpec::Scale { x: a, y: 1.0 }`，`scaleY(b)` 为 `{ x: 1.0, y: b }`；列表项生成既有 `TransformFunction::Translate`/`TransformFunction::Scale`。由此保持 `translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`，并锁定 `translateY(b) != translate(b)` 与单参数 `scale(a)` 仍为 `(a, a)`。1 至 8 项列表继续按 `acc.after(function)` 保序折叠为 `F1 ∘ ... ∘ Fn`，整表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，祖先传播保持 `parent ∘ own`，仅原点不构成 transform。
- **元数据、显式零身份与布局隔离正确**：单个轴函数保留旧 `translate`/`scale` 字段投影与单元素 `transform_list`；多函数列表旧字段回退默认值；重复声明取最后一次。显式 `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 保持 `Some` 与有效 transform 身份、层叠上下文和包含块候选，不折叠为缺省值。正常流、尺寸、flex、滚动、粘性、相对/绝对/固定定位与包含块计算不读取最终仿射，隔离测试确认布局输入不变且重复确定。
- **数值、精确几何与奇异降级安全**：平移归一保持非有限归 `0.0`、有限钳制 `f32::MAX / 4.0`、负零归 `+0.0`；缩放归一保持非有限归 `1.0`、有限钳制 `±1_000_000.0`、负零归 `+0.0`。非奇异节点产生有限精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，显示命令保持局部矩形与单一最终仿射，圆角/描边使用局部逆仿射 SDF，命中按精确裁剪后逆仿射到本地半开边框盒；`overflow-clip-margin` 先本地扩展再整体变换。`scaleX(0)`/`scaleY(0)`、任意项或祖先组合奇异、近奇异、映射溢出或退化时公开几何有限确定、`inverse()` 为 `None`、不可见、无显示命令且不可命中，无 panic。
- **双后端、安全与架构红线满足**：CPU/GPU 与无窗口运行时消费同一显示契约，无 GPU 专用 `translateX`/`translateY`/`scaleX`/`scaleY` 分支、无 uniform/storage 字段变化，`UNIFORM_SIZE = 112` 不变。唯一生产改动为 `rgui-macros/src/css.rs`；无新增公开枚举变体或字段、无新依赖、无 `Cargo.toml`/`Cargo.lock` 变化、无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC。成熟库评估覆盖 `cssparser`、`lightningcss`、`euclid`、`kurbo`（许可证、维护与契合度均有记录），结论均为不引入，自研仅复用既有过程宏、数值解析、`Affine2D` 与凸裁剪。
- **测试、夹具与文档一致**：专项测试覆盖宏 `2`、语义 `4`、元数据 `3`、数值 `3`、几何 `2`、奇异 `2`、CPU `5`、GPU `5`、runtime `2`、文档守卫 `3`；trybuild pass `1` 个与 fail `6` 组全部为 `ok`，旧夹具未删除或放宽边界。五份文档统一到 `1.21`，记录语法、映射、等价关系、单参数 `scale(a)` 不变、拒绝矩阵、列表/原点/祖先、元数据、数值/奇异、精确几何/双后端、夹具复查结论、成熟库评估、真实证据与剩余非目标；仍保留错误大小写、非 `px`/无单位之外的参数、百分比、`calc()`、`matrix3d`、三维/透视、`clip-path`、动画/过渡、运行期解析、新依赖、`unsafe` 与 JIT/GC 非目标。`rgui-lang/tests/ui/` 复查未发现把四轴函数断言为非法的旧夹具，未虚构迁移。

## 3. 发现与处理

- **F-01（已解决）**：首轮 `cargo fmt --all -- --check` 退出码 `1`，新增测试与 `rgui-macros/src/css.rs` 存在格式差异；执行 `cargo fmt --all` 后复检退出码 `0`，未改动无关文件。
- **F-02（已解决）**：首轮 `cargo test --workspace --all-features` 退出码 `101`，`rgui-workspace-checks::transform_rotate_docs` 断言 `docs/language-subset.md` 缺少历史版本标记 `1.16`；补回 `1.16` 旋转仿射及精确凸裁剪基线后，`cargo test -p rgui-workspace-checks` 与全量工作区测试均复跑退出码 `0`。
- **F-03（已解决）**：`docs/verification.md` 第 34 节回填后尾部残留重复的 `### 34.2 实现、审查与一致性状态` 旧骨架标题；已删除重复旧尾部，保留新的 `34.1`、`34.2`、`34.3`，并在同目录 `*.rerun.log` 复跑全套验证全部退出 `0`、统计一致。目标体积在首次最终门禁为 `2142965760 bytes`、文档去重后复跑为 `2143129600 bytes`，均为 `2.00 GiB` 且低于 `5,000,000,000 bytes` 限额。
- **F-04（已记录，非本轮新增）**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`26/27` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`。本轮未改写历史规格，未将该命令伪报为通过；非严格全规格校验 `27 passed / 0 failed`（仍显示上述两条 `WARNING`），活动变更严格校验通过。
- **未解决发现**：`0`。关闭项为格式、历史文档标记与验证文档重复尾部；未发现其余生产代码缺陷、安全漏洞或架构红线违规。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-axis-functions-verify-20270101-delivery/`（原始门禁日志与文档去重后的 `*.rerun.log`）。实际结果如下：

- `openspec validate layout-transform-axis-functions-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-axis-functions-foundation' is valid`；活动变更包含 `6` 份 delta specs（`59 Requirements / 65 Scenarios`）。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`26/27` 项通过；唯一失败为既有历史规格 `layout-flex-wrap` 的两条长需求 `WARNING`。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 27 passed, 0 failed (27 items)`，历史 `layout-flex-wrap` 仍显示两条 `WARNING`。
- `cargo fmt --all -- --check`：首次退出码 `1`，执行 `cargo fmt --all` 后最终退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅有既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：首次退出码 `101`，修复 `1.16` 历史文档标记并复跑后退出码 `0`；`165` 个 test-result 分组、`726 passed / 0 failed / 0 ignored`；trybuild 为 `17 pass / 223 fail`，`compile_fail` 驱动测试 `1 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`11` 个 test-result 分组、`22 passed / 0 failed / 0 ignored`（包含新增文档守卫 `3 passed` 与历史文档守卫）。
- `cargo test -p rgui-graphics-cpu --test transform_axis_functions`：退出码 `0`，`5 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_axis_functions -- --nocapture`：退出码 `0`，`5 passed / 0 failed / 0 ignored`，日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_axis_functions`：退出码 `0`，`2 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`/`SKIP`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，文档去重后复跑输出 `target 正常：2.00 GiB（2143129600 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。
- 删除验证文档重复旧尾部后的复跑（`workspace_tests.rerun.log`、`workspace_checks.rerun.log`、`docs_guards.rerun.log`、`gpu_axis.rerun.log`、`vertical_slice.rerun.log`、`fmt_check.rerun.log`、`clippy.rerun.log`、`diff_check.rerun.log`、`target_size.rerun.log`）退出码均为 `0`，统计与上文一致；任务与计划复选框回填后再次运行活动变更严格校验、非严格全规格校验、`cargo test -p rgui-workspace-checks` 与 `git diff --check` 亦均退出 `0`（`22 passed / 0 failed / 0 ignored`）。

本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。当前仍为活动变更，尚未同步主规格、归档、创建分支、提交或推送，交付受 `delivery_approved` 门禁约束。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
