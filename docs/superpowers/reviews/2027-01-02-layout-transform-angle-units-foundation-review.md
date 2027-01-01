# 受限编译期角度单位基础 ECC 审查报告

- 日期：2027-01-02
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.25` 的受限编译期角度单位基础，包括 `rotate`、`skew`、`skewX`、`skewY` 严格角度语法、完整拒绝矩阵、编译期 `f64 → f32` 有限性与负零归 `+0.0`、公开 `f32` 模型与源码词法身份取舍、旋转归一边界、切变非周期与单轴等价、列表/原点/祖先组合、精确几何/裁剪/命中、CPU/GPU/无窗口运行时一致性、夹具迁移、五份 `1.25` 文档、成熟库评估与真实门禁证据
- 审查依据：已批准的 `layout-transform-angle-units-foundation` 提案、设计、delta specs 与 Superpowers 计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及真实日志目录 `/tmp/rgui-transform-angle-units-verify-20270102/final2/`

## 1. 审查范围与实现

- 生产代码仅修改 `rgui-macros/src/css.rs`；`style!` 的 `rotate`、`skew`、`skewX`、`skewY` 共用私有 `parse_angle_argument`，并继续复用既有括号、参数数量、无空白相邻函数、列表容量与属性语境校验。
- 严格四单位语法：每个角度参数去外围 ASCII 空白后，必须由可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点且紧邻严格小写的 `deg`、`rad`、`grad`、`turn` 之一组成；允许 `+0`、`-0`、前导零和小数形式，不接受单位前空白。`grad` 在 `rad` 前匹配，避免后缀歧义。
- 完整拒绝矩阵：裸数字、`%`、`px`/`em`/`rem`/`pt` 等其他单位、数字与单位间空白、错误大小写、空参数、多余或尾随参数、逗号、嵌套括号、表达式、`calc()`、科学计数法、多符号、多小数点、`NaN`/`inf`/`infinity`、非有限中间值、溢出或不可表示 `f32`、畸形括号、无空白相邻函数、第 9 项，以及向 `scale`/`scaleX`/`scaleY`/`translate*`/`matrix` 传入角度单位，均在编译期失败并保留具体属性/函数语境。
- 数值换算与安全：宏以 `f64` 计算 `deg = n`、`rad = (n * 180.0) / π`、`grad = n * 0.9`、`turn = n * 360.0`，依次检查原始十进制值、换算结果与 `f64 → f32` 最终结果的有限性；非有限或不可表示输入直接编译失败，不静默归零或钳制；所有结果中等于零的负零统一归 `+0.0`，不保留符号位。
- 公开模型与身份取舍：只展开既有 `Transform::Rotate`/`Transform::Skew` 与 `TransformFunction::Rotate`/`TransformFunction::Skew` 的 `f32` 度字面量；不新增 `Angle`、`AngleUnit`、单位枚举、字符串或公开字段，不保留源码词法身份，`rotate(180deg)` 与 `rotate(0.5turn)` 等公开值不可区分。显式零值/单位项仍保持有效 `Some` transform 身份；重复声明按既有最后声明覆盖，列表容量仍为 1 至 8 项。
- 归一与单轴等价：`rotate` 在宏内继续调用既有 `normalize_rotate_degrees`，落入 `(-180, 180]`；布局阶段再次归一保持幂等。`skew`/`skewX`/`skewY` 保持既有 `normalize_transform_skew_degrees` 非周期存储、有限钳制与 `Affine2D::skew_degrees` 周期三角规则；`skew(a)` 的未指定 y 轴为 `+0.0`，`skewX(a)` 与 `skew(a, 0)`、`skewY(b)` 与 `skew(0, b)` 的公开值、`transform_list` 与最终几何等价。
- 已批准 `design.md` 的矛盾与决议：文档同时出现“宏不提前执行旋转周期归一”与 `rotate(1turn)` 归一为 `180deg`，二者互相矛盾，后者也不符合既有 `(-180, 180]` 归一及真实测试。保持已批准 OpenSpec 文本不修改，决议保留既有源码语义：`rotate(0.5turn) -> 180.0`、`rotate(1turn) -> 0.0`、`rotate(-0.25turn) -> -90.0`；`skew` 保持非周期。该决议与本报告结论一致，并在安全审查和一致性审计中同步记录。

## 2. 布局、几何、命中与双后端

- 角度单位仅改变编译期度载荷，不读取布局、包含块或祖先尺寸；正常流、flex、尺寸、定位、滚动范围/偏移、粘性、包含块、`source_path` 与布局修订不因单位写法改变。
- 列表保持 `F1 ∘ F2 ∘ ... ∘ Fn` 顺序并由 `acc.after(function)` 折叠；单函数/列表/矩阵仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，单 `Translate` 直接路径与祖先 `parent ∘ own` 不变。缺省、像素、百分比与混合 `transform-origin` 继续走共享最终仿射。
- 精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部圆角/描边 SDF 与层叠顺序均复用既有管线；反射、零缩放、奇异矩阵、接近奇异阈值、极端有限角与列表组合不可逆保持既有可见/命中契约，不可逆节点不生成可见命令且不可命中。
- CPU、GPU 与无窗口 runtime 使用同一布局结果和最终仿射，无角度专用 GPU 分支、动态着色器逻辑、后端协议变化或新增 uniform/storage，`UNIFORM_SIZE = 112` 不变。GPU 专项日志无 `SKIP`、`GpuUnavailable` 或 `GPU unavailable`，真实执行渲染断言。
- 新增语言层专项测试：`style_transform_angle_units_macro`（`3`）、`style_transform_angle_units_model`（`3`）、`layout_transform_angle_units_numeric`（`2`）、`layout_transform_angle_units_composition`（`3`）、`layout_transform_angle_units_geometry`（`3`）、`layout_transform_angle_units_clip_hit`（`3`）、`layout_transform_angle_units_display`（`2`）；图形层 CPU `transform_angle_units`（`3`）、GPU `transform_angle_units`（`2`）与 runtime `transform_angle_units`（`2`）全部通过。
- 编译期夹具迁移属实：删除原 `style_transform_rotate_rad`、`style_transform_rotate_turn`、`style_transform_skew_rad`、`style_transform_skew_turn`、`style_transform_skew_grad` 的 `.rs/.stderr`（新语法已合法）；迁移 `style_transform_skew_axis_units` 与 `style_transform_rotate_multi_function` 并保留其余拒绝项；新增 `style_transform_rotate_units_valid`、`style_transform_skew_units_valid`、`style_transform_skew_axis_units_valid` 三个 pass 样例，以及 `style_transform_angle_units_non_angle`、`style_transform_angle_units_rotate_invalid`、`style_transform_angle_units_skew_invalid` 三组 fail 矩阵。全量 trybuild 为 `24` pass / `238` fail 全部 `ok`，每个失败夹具均有配对 `.stderr`。

## 3. 成熟库评估与架构安全边界

- 评估 `cssparser`（MPL-2.0，Servo 生态活跃、CSS token 解析使用广）、`lightningcss`（MPL-2.0，维护活跃、完整 CSS 解析/转换使用广）、`euclid`（MPL-2.0，Servo 生态活跃、二维几何使用广）与 `kurbo`（Apache-2.0 OR MIT，Linebender 生态活跃、曲线/路径库使用广）。
- `cssparser` 与 `lightningcss` 面向运行期 CSS 分词或完整 CSS 流程，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突；`euclid` 与 `kurbo` 不提供所需受限角度单位语法，其通用几何 API 也不能替代既有 `Affine2D` 的 `f64` 中间精度、有限钳制、奇异阈值、负零归一与精确凸几何契约。四者均不引入。
- 自研范围仅为既有过程宏十进制/角度后缀严格校验与一次编译期 `f64 → f32` 换算，完全复用既有模型、归一、列表、原点、仿射、裁剪、命中与双后端管线；无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC/动态执行器、无新依赖、无反向 DAG 边、无 `Cargo.toml`/`Cargo.lock` 变化。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`；不涉及页面/组件结构、视觉系统或无障碍契约，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。

## 4. 验证、文档与发现处理

- 最终日志 `/tmp/rgui-transform-angle-units-verify-20270102/final2/` 记录：`cargo fmt --all -- --check` 退出 `0`；`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出 `0`（仅保留既有第三方 `block v0.1.6` future-incompatibility 提示）；`cargo test --workspace --all-features` 退出 `0`，`202` 个分组共 `833 passed / 0 failed / 0 ignored`；`cargo test -p rgui-workspace-checks` 退出 `0`，`12` 个分组共 `27 passed / 0 failed / 0 ignored`，其中 `transform_translate_percentage_docs` 为 `5 passed` 并包含 `version_1_25_documents_transform_angle_units_syntax_model_and_geometry`。
- 专项 CPU/GPU/runtime、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`（`11 packages / 11 workspace members`）、`scripts/check-target-size.sh`（`2.47 GiB / 2651394048 bytes`）与 `git diff --check` 均退出 `0`；`openspec validate layout-transform-angle-units-foundation --strict --no-interactive` 退出 `0`。
- 全规格严格校验 `openspec validate --specs --strict --no-interactive` 退出 `1`，`31` 项中 `28 passed / 3 failed`，失败仅为既有历史规格 `layout-flex-wrap` 两条超长 requirement，以及 `layout-transform-origin-percentage-foundation`、`layout-transform-scale-percentage-foundation` 的 Purpose 占位 `WARNING`；未修改历史规格，未将该项登记为通过。非严格 `openspec validate --specs --no-interactive` 退出 `0`，`31 passed / 0 failed`，警告仍如实保留。
- 发现与修复：修复本轮两处 `needless_lifetimes` Clippy 告警；历史测试常量 `57.295_78` 保留分组写法以满足 lint；文档守卫初次因缺少第 38 节失败，补齐真实验证记录后复跑通过，未弱化或删除守卫。其余审查发现均已解决，未解决发现为 `0`。
- 五份文档 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 均已更新到 `1.25`，与实现语义、测试统计、夹具迁移、成熟库评估和非目标边界一致。
- 当前活动变更尚未同步主规格、尚未归档，工作区尚未创建分支、提交或推送；这些动作须等待 `delivery_approved`。

## 5. 审查结论

该变更在获批范围内完成了严格四单位语法、数值安全、公开模型兼容、既有归一/切变语义与精确几何/双后端回归；未发现未解决缺陷、安全红线违规、范围漂移或证据矛盾。总结：通过 ECC Rust、测试与安全审查。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
