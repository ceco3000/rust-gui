# 受限静态二维 transform 列表基础一致性复核报告

- 日期：2027-01-01
- 活动变更：`layout-transform-list-foundation`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 复核范围：提案、设计、delta specs、任务、Superpowers 计划、实现与测试、公开文档、验证记录、ECC 审查报告和交付状态
- 完整验证日志：`/tmp/rgui-transform-list-verify-20270101-final-gate/`

## 1. OpenSpec 产物与数量

- 活动变更 `openspec/changes/layout-transform-list-foundation/` 包含 `8` 份 delta specs，合计 `80 Requirements / 87 Scenarios`：`compile-time-language` `10 / 12`、`layout-transform-containment` `8 / 8`、`layout-transform-list-foundation` `6 / 11`、`layout-transform-rotate-affine` `14 / 14`、`layout-transform-scale-origin` `8 / 8`、`layout-transform-skew-foundation` `12 / 12`、`layout-transform-translate` `10 / 10`、`layout-tree-foundation` `12 / 12`。
- 批准产物共 `11` 个：`proposal.md`、`design.md`、`tasks.md` 与八份 `specs/**/spec.md`。任务收尾只更新 `tasks.md` 的复选框；已批准的 `proposal.md`、`design.md` 与全部 delta specs 正文未改写，审批摘要保持一致。
- 规格正文与实现一致覆盖版本 `1.18`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError`、`Transform::List`、`LayoutNode.transform_list`、1–8 项编译期列表语法、`F1 ∘ ... ∘ Fn` 顺序、一次原点应用、`parent ∘ own` 传播、旧字段兼容投影、精确凸裁剪、逆仿射命中、奇异降级与 CPU/GPU 共享管线。

## 2. 任务、计划与审查状态

- `openspec/changes/layout-transform-list-foundation/tasks.md`：`21/21` 项已勾选，`0` 项未勾选。
- `docs/superpowers/plans/2027-01-01-layout-transform-list-foundation.md`：`26/26` 个步骤已勾选，`0` 项未勾选；执行状态为“实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。”。
- 任务与计划只完成复选框及执行状态收尾，未改写已批准计划的实质正文；Delivery Conductor 的已完成状态检查满足一致性门禁要求。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-review.md` 存在，记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`；格式、三项测试 Clippy、验证章节缺失与历史文档守卫回归均已修复并关闭。

## 3. 实现、文档与验证一致性

- 公开 API 与实现一致：`rgui-lang/src/style.rs` 提供 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定 8 槽内联 `TransformList`、`TransformListError::{Empty, TooMany}` 与 `Transform::List(TransformList)`；`rgui-lang/src/lib.rs` 重导出公开模型。`TransformList::new` 拒绝空切片与超过 8 项，合法项复用既有一致归一化并保持顺序、重复项、显式零与单位项，负零归 `+0.0`，无堆分配。
- 编译期语法与实现一致：`rgui-macros/src/css.rs` 只接受 1–8 个严格小写 `translate`/`scale`/`rotate`/`skew`，顶层函数之间强制至少一个 ASCII 空白；单函数展开旧 `Transform` 变体，多函数展开 `Transform::List`。空列表、第 9 项、逗号分隔、相邻括号、畸形括号、非法参数/单位/大小写、额外 token、`calc()`、`skewX`/`skewY` 均在编译期拒绝，不存在运行期 CSS 解析器。
- 顺序、原点与传播一致：布局按 `acc.after(function)` 从恒等矩阵折叠为 `F1 ∘ ... ∘ Fn`，最右函数先作用于点；非纯平移列表只应用一次 `T(origin) ∘ list ∘ T(-origin)`，单个纯 `translate` 保持等价快路径；最终沿祖先链严格按 `parent ∘ own` 传播，最右函数先作用。
- 元数据与隔离一致：`LayoutNode.transform_list` 仅记录自身规范化列表；无变换为 `None`、单函数变体为一项目标投影、多函数保留顺序，旧标量字段仅在恰有一项时兼容填充，否则回退默认值。有效 transform、包含块候选与原子层叠上下文继续由原始 `Style.transform.is_some()` 判定；正常流、尺寸、flex、滚动、粘性、相对偏移与绝对/固定未缩放包含块不读取最终仿射。
- 几何、显示与命中一致：非奇异列表产生有限精确多边形、保守 AABB 与 `local_to_final`；`overflow-clip-margin` 先本地扩展再整体变换；命中按精确 `clip_polygon`、逆仿射与本地边框盒顺序执行；显示命令保留局部矩形、圆角/描边与最终仿射。奇异、近奇异、零缩放轴或不可映射矩形节点保持有限、无 panic、`visible = false`、显示列表跳过且不可命中。
- 双后端与安全红线一致：CPU、GPU、无窗口运行时与垂直切片消费同一显示列表与最终几何，无 GPU 专用列表分支、`UNIFORM_SIZE = 112` 未变；没有新增 `unsafe`、crate、依赖清单变化、运行期 CSS/几何解析器、JIT/VM/动态解释器或 tracing GC。`cargo metadata` 仍为 `11 packages / 11 workspace members`。
- 当前能力文档统一到版本 `1.18`：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 第 31 节已记录列表 API、语法、顺序/原点、元数据、几何/命中、成熟库评估与自研边界，并保留 `skewX`/`skewY`、逗号分隔列表、百分比、`calc()`、`matrix`/`matrix3d`、三维变换、动画、`clip-path`、完整固定包含块/层叠上下文、grid、增量布局与完整无障碍等剩余边界；历史版本语境保留。
- 完整验证日志 `/tmp/rgui-transform-list-verify-20270101-final-gate/` 中 `12` 条命令退出码均为 `0`：workspace 全量 `130` 个 test-result 分组、`618 passed / 0 failed / 0 ignored`；`rgui-workspace-checks` `8` 组、`12 passed / 0 failed`；`compile_fail` 驱动 `1 passed / 0 failed`，trybuild `12 pass / 189 fail`（共 `201` 个夹具）全部符合预期；`transform_list_docs`、`transform_rotate_docs`、`transform_skew_docs` 各 `1 passed / 0 failed`；`cargo run -p rgui-vertical-slice -- --backend both` 退出 `0` 且日志无 `GpuUnavailable`（不声称通道差为零）；`cargo metadata` 为 `11 packages / 11 workspace members`；`scripts/check-target-size.sh` 为 `1.78 GiB（1907277824 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。
- 列表专项测试与文档一致：语言层 `affine` `5`、`clipping` `3`、`containment` `5`、`geometry` `2`、`hit` `3`、`isolation` `1`、`metadata` `6`、`numeric` `3`、`singular` `2`，API `4`、宏 `4`；CPU 与 GPU `transform_list` 各 `6`；运行时 `transform_list` `6`；垂直切片 `transform_list_render` `2`，全部 `0 failed / 0 ignored`。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码为 `0`；仅剩既有第三方 `block v0.1.6` future-incompatibility 提示，不是本轮源码 lint 或测试失败。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。
- 当前仍为活动变更：尚未申请或获得 `delivery_approved`，尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送。

## 4. 复核结论

规格、任务、计划、实现、测试、公开文档、验证记录、ECC 审查与交付状态一致，未发现未解决发现；陈述性测试数量、版本号、目标体积和能力边界与最新真实证据一致。

open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
