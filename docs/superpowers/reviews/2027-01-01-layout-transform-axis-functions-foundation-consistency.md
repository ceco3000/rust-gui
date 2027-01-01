# 受限静态二维 translateX/translateY/scaleX/scaleY 单轴函数基础一致性复核报告

- 日期：2027-01-01
- 活动变更：`layout-transform-axis-functions-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：提案、设计、delta specs、任务、Superpowers 计划、实现、专项测试与夹具、公开文档、验证记录、ECC 审查报告和交付状态
- 完整验证日志：`/tmp/rgui-transform-axis-functions-verify-20270101-delivery/`（含 `*.rerun.log` 文档去重后复跑）
- ECC 审查报告：`docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-review.md`

## 1. OpenSpec 产物与规格数量

- 活动变更 `openspec/changes/layout-transform-axis-functions-foundation/` 包含六份 delta specs，合计 `59 Requirements / 65 Scenarios`：`compile-time-language` `10 / 11`、`layout-transform-axis-functions-foundation` `5 / 10`、`layout-transform-list-foundation` `12 / 12`、`layout-transform-rotate-affine` `14 / 14`、`layout-transform-scale-origin` `8 / 8`、`layout-transform-translate` `10 / 10`。
- 已批准产物为 `proposal.md`、`design.md`、`tasks.md` 与上述六份 `specs/**/spec.md`。任务收尾只更新 `tasks.md` 的复选框；已批准提案、设计与全部 delta specs 正文未改写，审批摘要保持有效。
- 规格与实现一致：版本 `1.21` 的精确大小写 `translateX(<x>)`/`translateY(<y>)`/`scaleX(<s>)`/`scaleY(<s>)` 是编译期语法糖，分别映射到既有 `Transform::Translate { x, y }`/`Transform::Scale { x, y }` 与列表项 `TransformFunction::Translate`/`TransformFunction::Scale`，不新增公开变体或字段；等价关系 `translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`、单参数 `scale(a)` 仍为 `(a, a)`；语法拒绝矩阵、有限数值归一、列表 1–8 项与 `F1 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own`、旧字段投影、显式零有效身份、精确几何/裁剪/命中、奇异/溢出降级、CPU/GPU 共享契约、成熟库评估与剩余非目标均有对应规格与验证。

## 2. 任务、计划与审查状态

- `openspec/changes/layout-transform-axis-functions-foundation/tasks.md`：`23/23` 项已勾选，`0` 项未勾选；仅将真实完成的复选框由 `[ ]` 更新为 `[x]`，条目正文未改写。
- `docs/superpowers/plans/2027-01-01-layout-transform-axis-functions-foundation.md`：`14/14` 个 Step 复选框已勾选，`0` 项未勾选；顶部执行状态为 `> **执行状态：实现、审查、验证与一致性复核已完成；等待 delivery_approved。**`。计划说明与示例文本中的 ``- [ ]`` 不属于步骤复选框，保持原样；已批准计划的实质正文未改写。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-01-layout-transform-axis-functions-foundation-review.md` 存在，记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`，完整记录格式修复、历史文档标记修复、验证文档重复尾部清理与复跑结果，以及既有历史严格校验警告。

## 3. 实现、测试、文档与证据一致性

- **编译期语法与实现一致**：唯一生产改动位于 `rgui-macros/src/css.rs`。`parse_transform_list` 白名单加入精确大小写 `translateX`/`translateY`/`scaleX`/`scaleY`；`parse_transform` 在通用 `translate`/`scale` 分支前精确匹配四个轴函数并映射到既有 `TransformSpec::Translate`/`TransformSpec::Scale`；新增内部 `transform_axis_name_error` 与 `parse_transform_axis_argument`，每个轴函数只接受恰好一个无逗号、无嵌套括号的有限参数，平移复用 `parse_translate_coordinate`、缩放复用 `parse_plain_decimal`。错误大小写、函数名与括号间空白、空/多/尾随参数、非允许单位、百分比、`calc()`、表达式、指数、非有限字面量、畸形括号、额外 token、第 9 项均编译期拒绝，诊断包含 `transform` 与对应轴函数或列表语境，无新增公开枚举变体、字段、运行期 CSS 解析器或部分样式降级。
- **语义、顺序、原点与祖先一致**：单函数生成 `Transform::Translate { x: a, y: 0.0 }`、`Translate { x: 0.0, y: b }`、`Transform::Scale { x: a, y: 1.0 }`、`Scale { x: 1.0, y: b }`，列表项生成既有 `TransformFunction::Translate`/`TransformFunction::Scale`，因此等价关系、列表 `acc.after(function)` 顺序、整表一次 `T(origin) ∘ M ∘ T(-origin)` 与祖先 `parent ∘ own` 完全继承既有管线；无 GPU 专用四轴分支，`UNIFORM_SIZE = 112` 不变。
- **元数据、显式零与隔离一致**：单轴单函数保留 `transform_list` 单元素与旧 `translate`/`scale` 字段投影；多函数列表旧字段回退默认值；重复声明取最后一次；显式 `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 保持 `Some`、有效 transform 身份、层叠上下文与包含块候选；仅 `transform-origin` 不构成有效身份；正常流、尺寸、flex、滚动、粘性、相对/绝对/固定与包含块输入不读取最终仿射。
- **数值、几何、奇异与交互一致**：平移归一保持非有限归 `0.0`、有限钳制 `f32::MAX / 4.0`、负零归 `+0.0`；缩放归一保持非有限归 `1.0`、有限钳制 `±1_000_000.0`、负零归 `+0.0`。非奇异节点产生有限精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，显示命令保持局部矩形与单一最终仿射，命中按精确裁剪后逆仿射到本地半开边框盒，`overflow-clip-margin` 先本地扩展再整体变换，圆角/描边使用局部逆仿射 SDF；`scaleX(0)`/`scaleY(0)`、任意项或祖先组合奇异、近奇异、映射溢出或退化时保持有限确定、不可逆、不可见、无显示命令、不可命中且无 panic。
- **测试与夹具一致**：专项测试 `style_transform_axis_functions_macro` `2`、`layout_transform_axis_functions_semantics` `4`、`metadata` `3`、`numeric` `3`、`geometry` `2`、`singular` `2`、CPU `transform_axis_functions` `5`、GPU `transform_axis_functions` `5`、runtime `transform_axis_functions` `2`、`transform_axis_functions_docs` `3`，均在最终全量日志中通过；`compile_fail` 驱动通过（`1 passed`），覆盖 `style_transform_axis_functions_valid` pass 样例与 `style_transform_axis_functions_{arguments,case,list,numeric,syntax,units}` 六组拒绝矩阵（trybuild 总计 `17 pass / 223 fail`）。旧 `style_transform_list_extra_token`、`style_transform_list_invalid_function`、`style_transform_skew_axis_syntax` 仅同步白名单诊断 `.stderr`，未删除或放宽旧边界；复查未发现把四轴函数断言为非法的旧夹具。
- **文档、成熟库评估与非目标一致**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 已统一到 `1.21`；记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护/契合度与不引入理由，以及复用既有编译期解析器、`Affine2D`、精确凸裁剪与双后端管线的自研边界；不再把四轴函数描述为非法或未实现，同时保留错误大小写、函数名空白、其他单位、百分比、`calc()`、`matrix3d`、三维/透视、`clip-path`、动画/过渡、运行期解析、新依赖、`unsafe` 与 JIT/GC 非目标。历史版本语境与旧文档守卫保留且通过。
- **安全与架构红线一致**：生产代码仅改编译期解析器，未新增 `unsafe`、第三方 crate、`Cargo.toml`/`Cargo.lock` 变化、反向 DAG 边、全局可变状态、I/O、运行期 CSS/几何解析器、JIT/VM/GC。`cargo metadata --no-deps --format-version 1` 确认 `11 packages / 11 workspace members`。
- **最终命令与日志一致**：`/tmp/rgui-transform-axis-functions-verify-20270101-delivery/` 下的原始日志与 `*.rerun.log` 为真实证据。活动规格严格校验、非严格全规格校验、格式、Clippy、全量工作区测试、`rgui-workspace-checks`、CPU/GPU/runtime 专项、垂直切片、metadata、`git diff --check` 与目标体积检查退出码均为 `0`；严格全规格校验退出 `1`。全量工作区测试 `165` 组、`726 passed / 0 failed / 0 ignored`；`rgui-workspace-checks` `11` 组、`22 passed / 0 failed / 0 ignored`；CPU 专项 `5 passed`、GPU 专项 `5 passed`、runtime 专项 `2 passed`；GPU 日志无 `SKIP`/`GpuUnavailable`；垂直切片无 `GpuUnavailable`/`SKIP` 且不声称通道差；目标体积首次最终门禁 `2142965760 bytes`、文档去重后复跑 `2143129600 bytes`，均 `2.00 GiB` 且不超过 `5,000,000,000 bytes`。
- **唯一非零结果如实保留**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`26/27` 项通过，唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]` 与 `requirements[11]` 超过 500 字符的 `WARNING`；本轮未改写历史规格，未将其记录为通过。非严格全规格校验为 `27 passed / 0 failed`（仍显示上述两条警告），活动变更严格校验通过。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。当前仍是活动变更：尚未获得 `delivery_approved`，尚未同步主规格、归档、创建分支、提交或推送。

## 4. 复核结论

六份 delta specs、任务、计划、实现、专项与全量测试、夹具同步、公开文档、验证记录、ECC 审查报告和交付状态相互一致；版本号、测试数量、目标体积、GPU 实际状态、历史严格校验警告与能力边界均与最终真实日志一致，未发现未解决发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
