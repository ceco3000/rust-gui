# 受限编译期百分比 transform-origin 基础一致性复核报告

- 日期：2027-01-02
- 变更：`layout-transform-origin-percentage-foundation`（已归档）
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：提案、设计、delta specs、任务、Superpowers 计划、实现、专项测试与夹具、公开文档、验证记录、ECC 审查报告和交付状态
- 完整验证日志：`/tmp/rgui-transform-origin-percent-verify-20270102/final2/`
- ECC 审查报告：`docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-review.md`

## 1. OpenSpec 产物与规格数量

- 归档变更 `openspec/changes/archive/2027-01-02-layout-transform-origin-percentage-foundation/` 包含三份 delta specs，合计 `24 Requirements / 31 Scenarios`：`compile-time-language` `10 / 11`、`layout-transform-origin-percentage-foundation` `6 / 12`、`layout-transform-scale-origin` `8 / 8`。
- 已批准产物为 `proposal.md`、`design.md`、`tasks.md` 与上述三份 `specs/**/spec.md`。任务收尾只更新 `tasks.md` 的复选框；已批准提案、设计与全部 delta specs 正文未改写，`plan_approved` 摘要保持有效。
- 规格与编译期模型一致：版本 `1.23` 的 `transform-origin` 恰好接收两个 ASCII 空白分隔坐标，每轴支持无单位、紧邻小写 `px` 或紧邻 `%` 并按轴混合；宏在编译期生成公开 `TransformOrigin { x: Length, y: Length }`，`Style.transform_origin` 迁移为 `Option<TransformOrigin>` 并从 `rgui_lang` 根重导出；不新增专用百分比枚举、重复坐标类型或依赖。
- 规格与归一、分辨率及身份一致：两轴经 `normalize_signed_length` 保留 `Px`/`Percent` 身份、非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，规范化阶段不提前折算百分比；百分比仅在最终本地 `border_box` 已知后以同轴宽高和 `f64` 计算，并经有限性、钳制与负零归正化写回 `LayoutNode.transform_origin: Point`。`None` 保持中心解析，显式零/`50% 50%` 保留 `Some` 身份，仅原点不建立 `has_transform`。
- 规格与组合、几何和双后端一致：单 `Transform::Translate` 保持不读取原点的直接平移路径；其他单函数、矩阵与列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表按 `F1 ∘ F2 ∘ ... ∘ Fn` 保持顺序，祖先按 `parent ∘ own` 组合；正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块与 `source_path` 不受视觉原点变化影响。精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF 与 CPU/GPU/无窗口运行时共享同一最终仿射，奇异节点有限、不可逆、不可见、无显示命令且不可命中。
- 规格与安全红线及非目标一致：无 `unsafe`、新依赖、反向 DAG 边、运行期 CSS/几何解析器、JIT/VM/GC、GPU 专用原点分支或 uniform/storage 变化（`UNIFORM_SIZE = 112`）；`transform-origin` 关键字/单值/三值/三维原点、其他 transform 百分比、`calc()`、其他单位、`matrix3d`、三维/透视、`clip-path`、动画、grid、文本测量、增量布局等继续明确列为非目标。

## 2. 任务、计划与审查状态

- `openspec/changes/archive/2027-01-02-layout-transform-origin-percentage-foundation/tasks.md`：`21/21` 项已勾选，`0` 项未勾选；仅将真实完成的复选框由 `[ ]` 更新为 `[x]`，条目正文未改写。
- `docs/superpowers/plans/2027-01-02-layout-transform-origin-percentage-foundation.md`：`24/24` 个 Step 复选框已勾选，`0` 项未勾选；顶部执行状态为 `> **执行状态：已完成并归档。**`。计划说明与示例文本中的 ``- [ ]`` 不属于步骤复选框，保持原样；已批准计划的实质正文未改写，复选框与执行状态变化不改变 `plan_approved` 摘要。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-02-layout-transform-origin-percentage-foundation-review.md` 存在，记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`，完整记录草稿文档守卫失败与修复、目标体积笔误修正、历史严格校验警告和最终复跑结果。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。

## 3. 实现、测试、文档与证据一致性

- **编译期解析与公开模型一致**：`rgui-macros/src/css.rs` 的 `TransformOriginSpec` 两轴为 `LengthSpec`，`parse_origin_coordinate` 只接受无单位/紧邻小写 `px` 与紧邻 `%`，复用 `parse_plain_decimal` 完成有限十进制、负零归正与严格拒绝；`expand_style` 展开为 `rgui_lang::TransformOrigin { x, y }` 及既有 `Length`。`rgui-lang/src/style.rs` 新增并派生公开 `TransformOrigin`，`Style.transform_origin` 迁移为 `Option<TransformOrigin>`，`rgui-lang/src/lib.rs` 重导出，`normalize_signed_length` 按单位变体保留身份并执行 signed 归一。
- **最终边框盒解析与隔离一致**：`rgui-lang/src/layout.rs` 的 `resolve_origin_axis` 在 `append_node` 已知最终本地 `border_box` 后用 `f64` 解析 `Percent`，经有限性/钳制/负零处理写回 `Point`；`None` 仍解析中心，`Some` 身份不丢失，`has_transform` 仍由 `Style.transform.is_some()` 决定。单 `Translate` 直接路径、其他变换单次原点、列表保序与 `parent ∘ own` 均与既有管线一致；布局求解不读取最终仿射。
- **专项、全量与夹具一致**：新增 `style_transform_origin_percentage_macro` `1`、`style_transform_origin_percentage_model` `3`、`layout_transform_origin_percentage_numeric` `2`、`layout_transform_origin_percentage_composition` `3`、`layout_transform_origin_percentage_geometry` `2`、`view_transform_origin_percentage` `1`、CPU `transform_origin_percentage` `4`、GPU `transform_origin_percentage` `5`、runtime `transform_origin_percentage` `6`。删除已合法的 `style_transform_origin_percent.rs/.stderr`，新增合法 pass 样例与完整拒绝矩阵，既有非法夹具继续失败。最终全量工作区测试 `184` 组、`777 passed / 0 failed / 0 ignored`，trybuild `20` 个 pass 与 `235` 个 fail 样例全部 `ok`；`rgui-workspace-checks` `12` 组、`25 passed / 0 failed / 0 ignored`，其中文档守卫 `transform_translate_percentage_docs` 的 `3` 项全部通过。
- **文档、成熟库评估与安全红线一致**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 36 节统一到 `1.23`；记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 四候选库的许可证、维护/契合度与不引入理由，以及复用既有编译期宏、`Length`、`Affine2D`、精确凸裁剪与双后端管线的自研边界；明确记录剩余非目标。生产代码仅修改 `rgui-macros/src/css.rs`、`rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs`、`rgui-lang/src/layout.rs`；无 `unsafe`、新依赖、`Cargo.toml`/`Cargo.lock` 变化、运行期解析器或后端专用分支；`cargo metadata --no-deps --format-version 1` 确认仍为 `11 packages / 11 workspace members`。
- **归档前最终命令与日志一致**：`/tmp/rgui-transform-origin-percent-verify-20270102/final2/` 下的日志为归档前最终真实证据。活动规格严格校验、非严格全规格校验、格式、Clippy、全量工作区测试、工作区检查、CPU/GPU/runtime 专项、垂直切片、metadata、`git diff --check` 与目标体积检查退出码均为 `0`；严格全规格校验退出 `1`。目标体积实测 `2262368256 bytes`（`2.11 GiB`），不超过 `5,000,000,000 bytes`。
- **归档前唯一非零结果如实保留**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`29` 项中 `28` 项通过，唯一失败为既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`；本轮未改写历史规格，未将其记录为通过。非严格全规格校验为 `29 passed / 0 failed`（仍显示上述两条 `WARNING`），活动变更严格校验通过。`cargo clippy` 仅保留既有第三方 `block v0.1.6` future-incompatibility 提示；GPU 专项与垂直切片无 `SKIP`/`GpuUnavailable`。
- **归档后规格同步验证**：`openspec validate --specs --no-interactive` 退出码 `0`，`30 passed / 0 failed`；`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`30` 项中 `28` 项通过、`2` 项失败。失败项一为既有 `layout-flex-wrap` 的两条历史超长 `WARNING`，二为新主规格 `layout-transform-origin-percentage-foundation` 按同步规程保留的 `TBD` Purpose 占位 `WARNING`；未改写历史规格，也未虚构 Purpose。`openspec list --json` 确认无活动变更。
- **草稿修复一致**：历史 `transform_skew_axis_docs` 守卫因文档丢失 `显式 skewX(0deg)/skewY(0deg)` 曾失败，恢复既有条目且未放宽旧测试后最终全量退出 `0`；验证记录目标体积按最终实测修正为 `2262368256 bytes`。两项均已关闭，无代码或规格偏差。
- 已同步三份主规格并将变更归档至 `openspec/changes/archive/2027-01-02-layout-transform-origin-percentage-foundation/`；交付审批已完成，未创建分支、提交或推送。

## 4. 复核结论

三份 delta specs、任务、计划、实现、专项与全量测试、夹具迁移、五份文档、验证记录、ECC 审查报告和交付状态相互一致；版本号、规格数量、测试数量、目标体积、GPU 实际状态、历史严格校验警告与能力边界均与最终真实日志及代码核对结果一致，未发现未解决发现。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
