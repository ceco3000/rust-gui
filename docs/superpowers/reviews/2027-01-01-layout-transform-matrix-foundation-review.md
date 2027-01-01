# 受限静态二维 matrix 仿射矩阵基础 ECC 审查报告

- 日期：2027-01-01
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：版本 `1.19` 的受限静态二维 `matrix(a, b, c, d, tx, ty)` 公开模型、编译期语法、共享分量归一、矩阵映射与列表顺序、单一原点应用与祖先传播、布局元数据与隔离、精确几何/裁剪/命中/显示、奇异与数值安全、CPU/GPU/运行时共享管线、回归修复、测试与文档收尾
- 审查依据：已批准的 `layout-transform-matrix-foundation` 提案、设计、delta specs 与计划，ECC `rust-patterns`、`rust-testing`、`security-review`，以及最终真实日志 `/tmp/rgui-transform-matrix-verify-20270101-final-gate-3/`

## 1. 审查范围

- `rgui-lang/src/style.rs`：`Transform::Matrix { a, b, c, d, tx, ty }`、`TransformFunction::Matrix { a, b, c, d, tx, ty }`、`normalize_transform_matrix_component` 与 `TransformList::new` 共享归一
- `rgui-macros/src/css.rs`：`TransformSpec::Matrix`、`parse_transform_matrix` 六参数严格编译期解析、单矩阵与列表项展开、`matrix3d`/大写/非法参数诊断
- `rgui-lang/src/layout.rs`：`normalized_transform_list`、`single_transform_function`、`legacy_transform_fields`、`transform_function_affine`、`own_visual_affine`、`map_local_geometry`、`LayoutNode.transform_list` 与 `transform_source` 的来源身份
- 新增与迁移测试：`rgui-lang/tests/style_transform_matrix_{api,macro}.rs`、`layout_transform_matrix_{affine,containment,geometry,hit,isolation,metadata,numeric,singular}.rs`、`rgui-graphics-cpu/tests/transform_matrix.rs`、`rgui-graphics-gpu/tests/transform_matrix.rs`、`rgui-runtime/tests/transform_matrix.rs`、`apps/rgui-vertical-slice/tests/transform_matrix_render.rs`
- 编译期夹具：`rgui-lang/tests/ui/pass/style_transform_matrix_{single,list,eight}.rs`、`rgui-lang/tests/ui/fail/style_transform_matrix_*.rs` 与 `style_transform_list_matrix_{comma,ninth,no_whitespace}.rs`，以及被迁移的旧列表 fail/stderr 夹具
- 文档与守卫：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md` 第 32 节、`tools/rgui-workspace-checks/tests/transform_matrix_docs.rs` 与 `transform_list_docs.rs`
- `openspec/changes/layout-transform-matrix-foundation/` 的已批准规格与任务；本次审查未改写 `proposal.md`、`design.md`、delta specs 或任务条目正文

## 2. 关键审查结论

- **公开模型与归一化边界正确**：`Transform` 与 `TransformFunction` 保持既有变体、字段、重导出与 `Debug + Clone + Copy + PartialEq`，仅新增 `Matrix` 六字段变体；`normalize_transform_matrix_component` 对有限值钳制到 `±(f32::MAX / 4.0)`，`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`，所有 `-0.0` 归 `+0.0`。`TransformList::new` 与布局直接构造共享同一归一，仍拒绝空切片与第 9 项，保留显式单位/零矩阵且不折叠、不去重、不删除。
- **编译期语法严格且无运行期解析**：`style!` 仅接受大小写敏感且与 `(` 紧邻的 `matrix(...)`，恰好六个逗号分隔的有限十进制参数，允许可选 `+`/`-`、ASCII 数字、至多一个小数点与参数外围 ASCII 空白；拒绝单位、百分比、`calc()`、指数、非有限值、嵌套/额外/错误括号、额外 token、大写、`matrix3d`、第 9 项与列表相邻无空白。单矩阵展开 `Transform::Matrix`，列表中展开 `TransformFunction::Matrix`，无运行期 CSS 解析器或部分样式降级。
- **映射、顺序与原点语义正确**：`transform_function_affine` 将矩阵直接映射为 `Affine2D { a, b, c, d, tx, ty }`，以 `f64` 精确计算 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`；列表继续按 `acc = acc.after(function)` 折叠为 `F1 ∘ ... ∘ Fn`；仅单个 `Translate` 保留直接平移路径，单个 `Transform::Matrix` 与全部 `Transform::List` 只应用一次 `T(origin) ∘ M ∘ T(-origin)`，最终沿祖先链严格按 `parent ∘ own` 传播。
- **元数据与布局隔离一致**：`LayoutNode.transform_list` 记录自身规范化列表，单矩阵为单元素 `Some`，列表中矩阵项保持顺序；单矩阵及所有 `List` 的旧标量字段回退 `(0,0)`/`(1,1)`/`0`/`0`/`0` 且不从矩阵分量反推。有效 transform、包含块候选、原子层叠上下文与条件固定隔离继续由原始 `Style.transform.is_some()` 判定，`Transform::Matrix`、含矩阵列表与显式单位/零矩阵均覆盖；正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块不读取最终仿射。
- **精确几何、奇异降级、显示与命中一致**：非奇异矩阵生成有限精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB 与有限 `local_to_final`；`overflow-clip-margin` 先本地扩展再整体变换。零行列式、近奇异、不可映射溢出以及列表/祖先组合不可逆时保持有限确定、`inverse()` 为 `None`、`visible = false`、无 panic，显示列表跳过且不命中；命中按 `stacking_order` 逆序执行精确 `clip_polygon` → 逆仿射 → 本地边框盒，AABB 角外不误命中。CPU/GPU/runtime 消费同一显示列表与最终几何，`transform_matrix_render` 实测最大通道差 `1`，`render_consistency` 矩阵场景实测最大通道差 `0`，在既有容差内一致。
- **双后端与安全红线满足**：未新增 GPU 专用矩阵分支、uniform/storage 字段、shader 布局或 scissor 优化变化，`UNIFORM_SIZE = 112` 保持；生产改动未引入 `unsafe`、第三方 crate 或 `Cargo.toml`/`Cargo.lock` 变化、全局可变状态、文件/网络/进程 I/O、秘密或危险调用，也未引入运行期 CSS/几何解析器、JIT/VM/动态解释器或 tracing GC。`cargo metadata` 仍为 `11 packages / 11 workspace members`。
- **测试与文档收尾完整**：新增 14 条矩阵专项命令共 `45 passed / 0 failed`；`compile_fail` 驱动 `1 passed / 0 failed`，`trybuild` 实测 `15 pass / 211 fail`（共 `226` 个夹具）；全量工作区最终 `667 passed / 0 failed / 0 ignored`；`transform_matrix_docs` `3 passed`，`transform_list_docs`、`transform_rotate_docs`、`transform_skew_docs` 各 `1 passed`。公开文档与验证记录已同步到 `1.19` 并保留历史基线。

## 3. 发现与处理

- **F-01（已解决）**：实现后的首次全量回归暴露 1.18 行为回归，`rgui-lang/tests/layout_box_model.rs:239` 的 `oversized_percentages_content_box_clamping_and_extreme_gaps_are_bounded_and_deterministic` 失败：`huge.local_to_final.tx` 期望 `8.0`，实际为 `0.0`。根因是 `map_local_geometry` 使用变换后 `border_polygon.vertices().is_empty()` 判定溢出，有限但退化的边框多边形被误判为仿射溢出并将最终仿射降级为 `Affine2D::scaling(0.0, 0.0)`。修复为检查本地边框与内容多边形的全部本地顶点，仅当任一顶点 `affine.map_point(point)` 返回 `None` 时才降级；保留退化多边形的真实平移分量与有限确定性。复跑 `layout_box_model` 为 `16 passed / 0 failed`，矩阵专项与最终全量门禁全部通过。初轮失败记录见 `/tmp/rgui-transform-matrix-verify-20270101-gate-final/04_workspace_tests.log:559`，修复后探查记录见 `/tmp/rgui-transform-matrix-verify-20270101-probe/workspace_tests.log:557`。
- **F-02（已解决）**：初步验证时 `docs/verification.md` 缺少 1.19 第 32 节，`transform_matrix_docs::version_1_19_verification_is_recorded_and_previous_baseline_is_preserved` 失败。已补齐第 32 节并保留第 31 节及历史文档语义，最终 `transform_matrix_docs` `3 passed`、`transform_list_docs` `1 passed`、`rgui-workspace-checks` 全量通过。
- **F-03（已记录，非本轮新增）**：`cargo audit --no-fetch --stale` 退出码 `0`，存在既有传递依赖 `paste 1.0.15` 的未维护警告 `RUSTSEC-2024-0436`；`cargo deny check` 因仓库无项目 `deny.toml` 回退默认配置而退出 `5`（`advisories FAILED`、`licenses FAILED`），本轮未新增依赖且未将其伪报为通过；详见 `docs/verification.md` 第 32.1 节与一致性复核报告。
- **未解决发现**：`0`。关闭项为一次 1.18 回归缺陷（已修复并复跑）与一次验证文档缺失（已补齐并复跑）；未发现其余生产代码缺陷、安全或架构红线违规。

## 4. 实际命令与结果

最终证据目录：`/tmp/rgui-transform-matrix-verify-20270101-final-gate-3/`。`status.tsv` 记录最终门禁命令的真实退出码；其中 `cargo deny check` 退出码 `5`，其余记录为通过的命令退出码均为 `0`：

- `openspec validate layout-transform-matrix-foundation --strict --no-interactive`：退出码 `0`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，仅保留既有 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`145` 组、`667 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9` 组、`16 passed / 0 failed`。
- `transform_matrix_docs` + `transform_list_docs`：退出码 `0`，`3 passed + 1 passed`。
- `transform_rotate_docs` + `transform_skew_docs`：退出码 `0`，各 `1 passed`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，无 `GpuUnavailable`；不声称该入口打印通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`。
- `git diff --check`：退出码 `0`。
- `scripts/check-target-size.sh`：退出码 `0`，`target 正常：1.88 GiB（2018156544 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，`1 passed / 0 failed`，`trybuild` `15 pass / 211 fail`（共 `226`）。
- `cargo test -p rgui-workspace-checks --test render_consistency -- --nocapture`：退出码 `0`，`2 passed / 0 failed`，打印 `render_consistency max channel difference: 0` 与 `transform matrix render consistency max channel difference: 0`。
- `cargo audit --no-fetch --stale`：退出码 `0`，`warning: 1 allowed warning found`（既有 `paste 1.0.15` / `RUSTSEC-2024-0436`）。
- `cargo deny check`：退出码 `5`，`advisories FAILED, bans ok, licenses FAILED, sources ok`；未计为通过。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
