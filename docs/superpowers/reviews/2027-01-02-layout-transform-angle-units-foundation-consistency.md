# 一致性审计：受限编译期角度单位基础

- 变更：`layout-transform-angle-units-foundation`
- 日期：`2027-01-02`
- 路由：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 事实源：`openspec/changes/layout-transform-angle-units-foundation/`、已批准规格 `RNx86cTfuNDrZgpS` 与已批准计划 `aCjF3VaW_MhGXjwb`
- 执行计划：`docs/superpowers/plans/2027-01-02-layout-transform-angle-units-foundation.md`
- ECC 审查：`docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-review.md`
- 安全审查：`docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-security-review.md`

## 1. 审计范围与当前交付状态

- 活动变更包含 `compile-time-language`、`layout-transform-rotate-affine`、`layout-transform-skew-foundation`、`layout-transform-skew-axis-foundation`、`layout-transform-angle-units-foundation` 五份 delta specs；活动变更严格校验 `openspec validate layout-transform-angle-units-foundation --strict --no-interactive` 退出 `0`。
- OpenSpec `tasks.md` 的 `22/22` 项已勾选、`0` 项未完成；Superpowers 计划中的 `22/22` 个 Step 已勾选，顶部执行状态已回填为“实现、审查、验证与一致性复核完成；等待 delivery_approved”。
- 生产代码仅修改 `rgui-macros/src/css.rs`；其余为语言/图形/运行时专项测试、trybuild 通过/失败夹具与 `.stderr`、文档守卫测试、五份 `1.25` 文档、验证记录、OpenSpec 活动变更及三份审查报告。
- 活动变更尚未同步主规格、尚未归档；工作区尚未创建分支、提交或推送，这些动作均须等待 `delivery_approved`。未修改历史主规格。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，不涉及 UI 设计或无障碍契约。

## 2. 规格、任务、实现与测试一致性

- **严格语法与拒绝矩阵一致**：`rotate`、`skew`、`skewX`、`skewY` 只接受紧邻且严格小写的 `deg`/`rad`/`grad`/`turn`，可选单个符号、至少一位数字、至多一个小数点及外围 ASCII 空白；裸数字、`%`、其他单位、内部空白、大小写错误、`calc()`、表达式、指数、非有限值、畸形/多余参数、相邻函数、第 9 项及非角度函数使用角度单位均在编译期失败，诊断保留函数/属性语境。
- **数值与公开模型一致**：宏以 `f64` 计算 `rad = n * 180 / π`、`grad = n * 0.9`、`turn = n * 360`，检查原始值、换算结果与最终 `f32` 有限性，负零归 `+0.0`，溢出/不可表示编译失败；只展开既有 `Transform`/`TransformFunction` 的 `f32` 度字面量，公开模型不变，不新增 `Angle`/`AngleUnit`，不保留源码词法身份；显式 `Some` 身份、重复覆盖、1 至 8 项列表容量与顺序保持。
- **旋转归一、切变非周期与单轴等价一致**：`rotate` 在宏内继续调用 `normalize_rotate_degrees`，布局再次归一幂等；`skew`/`skewX`/`skewY` 保持 `normalize_transform_skew_degrees` 非周期存储与 `Affine2D::skew_degrees` 周期三角规则；`skew(a)` 未指定 y 轴和 `skewX`/`skewY` 缺省轴精确为 `+0.0`，`skewX(a) == skew(a, 0)`、`skewY(b) == skew(0, b)` 的公开值、列表和几何一致。
- **设计矛盾决议一致**：已批准 `design.md` 同时包含“宏不提前执行旋转周期归一”与 `rotate(1turn)` 归一为 `180deg`，二者矛盾且后者不符合既有 `(-180, 180]` 规则和当前测试。未修改已批准 OpenSpec；保留既有源码语义：`rotate(0.5turn) -> 180.0`、`rotate(1turn) -> 0.0`、`rotate(-0.25turn) -> -90.0`，`skew` 非周期。该决议已在验证记录、ECC 审查、安全审查与本报告中一致记录。
- **布局、几何与双后端一致**：单位只改变编译期度载荷，不读取布局/包含块；列表 `F1 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)`、单 `Translate` 直接路径、祖先 `parent ∘ own` 与正常流/flex/尺寸/定位/滚动/粘性/包含块/`source_path`/布局修订均不变。精确 `border_polygon`/`content_polygon`/`clip_polygon`、AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部 SDF、层叠、奇异/反射/零缩放/极端有限角/组合不可逆复用既有实现；CPU、GPU、无窗口 runtime 共享最终仿射，无新 GPU 分支、协议、uniform/storage，`UNIFORM_SIZE = 112` 不变。
- **测试覆盖与规格对齐**：新增宏 `3`、模型 `3`、数值 `2`、组合 `3`、几何 `3`、裁剪/命中 `3`、显示 `2`、CPU `3`、GPU `2`、runtime `2` 项专项测试；全量 trybuild `24` pass / `238` fail 全部 `ok`，每个失败夹具均有配对 `.stderr`；全量 workspace 日志无 `SKIP`、`GpuUnavailable`、`GPU unavailable` 或 `FAILED`。
- **文档一致**：`docs/language-subset.md` 与 `docs/layout-geometry.md` 顶部版本状态更新为 `2027-01-02`、`1.25` 在 `1.24`，`docs/framework-blueprint.md` 新增 `| 1.25 | 2027-01-02 |`，`docs/architecture.md` 与 `docs/verification.md` 同步第 38 节及真实统计；旧顶部 `1.24` 状态和本文档守卫要求的旧统计不存在，`cargo test -p rgui-workspace-checks` 中 `transform_translate_percentage_docs` 为 `5 passed`。
- **夹具迁移一致**：删除 `style_transform_rotate_rad`、`style_transform_rotate_turn`、`style_transform_skew_rad`、`style_transform_skew_turn`、`style_transform_skew_grad` 的 `.rs/.stderr`；迁移 `style_transform_skew_axis_units` 与 `style_transform_rotate_multi_function` 中已合法行并保留其他拒绝项；新增 `style_transform_rotate_units_valid`、`style_transform_skew_units_valid`、`style_transform_skew_axis_units_valid` 三个 pass 样例与 `style_transform_angle_units_non_angle`、`style_transform_angle_units_rotate_invalid`、`style_transform_angle_units_skew_invalid` 三组 fail 夹具。

## 3. 成熟库评估、安全与验收证据

- 成熟库评估与决议一致：`cssparser`、`lightningcss` 因运行期 CSS 解析红线不引入；`euclid`、`kurbo` 因不能提供所需受限语法或替代既有 `Affine2D`/有限钳制/奇异/凸几何契约不引入。仅扩展现有过程宏，无新依赖、无 `Cargo.toml`/`Cargo.lock` 变化，无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC。
- 最终日志位于 `/tmp/rgui-transform-angle-units-verify-20270102/final2/`：`cargo fmt --all -- --check` 退出 `0`；`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出 `0`（仅第三方 `block v0.1.6` future-incompatibility 提示）；`cargo test --workspace --all-features` 退出 `0`（`202` 组、`833 passed / 0 failed / 0 ignored`）；`cargo test -p rgui-workspace-checks` 退出 `0`（`12` 组、`27 passed / 0 failed / 0 ignored`）；CPU `3 passed`、GPU `2 passed`、runtime `2 passed`。
- `cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`（`11 packages / 11 workspace members`）、`scripts/check-target-size.sh`（`2.47 GiB / 2651394048 bytes`，低于 `5,000,000,000 bytes`）与 `git diff --check` 均退出 `0`。
- `openspec validate layout-transform-angle-units-foundation --strict --no-interactive` 退出 `0`；`openspec validate --specs --no-interactive` 退出 `0`（`31 passed / 0 failed`）；`openspec validate --specs --strict --no-interactive` 退出 `1`（`31` 项中 `28 passed / 3 failed`），失败仅来自历史 `layout-flex-wrap` 两条超长 requirement 与 `layout-transform-origin-percentage-foundation`、`layout-transform-scale-percentage-foundation` 的 Purpose 占位 `WARNING`。该严格命令未伪报通过、未登记为通过证据，也未改动历史规格。
- 发现处理一致：修复本轮两处 `needless_lifetimes` Clippy 告警并保留历史常量 `57.295_78` 分组写法；文档守卫初次因缺少第 38 节失败，补齐真实验证记录后复跑通过；ECC 审查与安全审查均记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- 文档内容守卫基于 `docs/language-subset.md`、`docs/layout-geometry.md` 的 `1.25`/`1.24` 版本状态、旧状态缺失、`docs/framework-blueprint.md` 的 `1.25 | 2027-01-02`、`docs/architecture.md` 与 `docs/verification.md` 第 38 节均通过；最终文档回填后的 `cargo test -p rgui-workspace-checks` 与 `git diff --check` 复跑用于最终命令证据。

## 4. 审计结论

- 获批规格、计划、任务、实现、测试、夹具、五份文档、验证记录、ECC/安全审查与交付总控证据相互一致，未发现范围漂移、未勾选任务、旧统计残留、未解决缺陷或安全红线违规。
- 剩余动作仅限：登记审查/命令/一致性证据，推进至 `CONSISTENCY_VERIFIED`，运行证据与主机信任校验，再请求 `delivery_approved` 人工审批；获批前不同步主规格、不归档、不提交、不推送。

findings_resolved = true
open_findings = 0
tasks_updated = true
