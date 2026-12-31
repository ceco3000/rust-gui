# Tasks

## 1. 公开几何、变换与编译期语法

- [x] 1.1 在 `rgui-graphics-core` 新增 `Affine2D`（2×3、`f64` 中间精度、单位/平移/缩放/旋转、`outer.after(inner)`、点映射、逆变换、负零规范化）与 `ConvexPolygon`（规范绕序、bounds、contains、transformed、凸求交），从 `rgui-lang` 根模块重导出 `Affine2D` 与 `Point`
- [x] 1.2 将 `Transform` 扩展为 `Translate`/`Scale`/`Rotate { degrees }`，为 `LayoutNode` 新增 `rotate`、`local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`，保留既有 AABB 字段名并更新语义
- [x] 1.3 将 `Clip` 扩展为 `{ rect, polygon }` 并有意迁移为仅 `Clone`；保留 `Clip::new(rect)` 与 `from_polygon`，迁移调用点；为 `FillRect`/`StrokeRect` 新增默认单位矩阵的 `affine`
- [x] 1.4 扩展 `rgui-macros` `style!` 严格 `rotate(<angle>deg)` 语法、角度归一化与精确 90/180 矩阵映射，拒绝裸数字/其他单位/百分比/`calc`/表达式/科学计数法/非有限值/错误大小写/多函数/额外 token
- [x] 1.5 补充样式与宏测试：`rotate(0deg)` 有效性、正负零/角度回绕/程序化非有限角度归零、旧 translate/scale/origin 级联与错误诊断

## 2. 最终仿射传播、精确裁剪与命中

- [x] 2.1 将最终视觉阶段从 `AxisAffine`/`TransformChain` 迁移为 `Affine2D`，按未缩放基准、解析本地 `transform_origin`、单函数自身变换与 `parent ∘ own` 祖先链生成 `local_to_final` 与精确多边形
- [x] 2.2 保持正常流、flex、尺寸、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块不读取仿射；固定节点仅在无有效 transform 祖先时重置滚动/位移/仿射/裁剪
- [x] 2.3 用精确凸多边形逐层求交实现继承 `clip_polygon`、逐轴本地轴向裁剪、`overflow-clip-margin` 先本地扩展再仿射变换、保守 `clip_rect` 与精确正面积 `visible`
- [x] 2.4 按“精确 `clip_polygon` → 逆仿射 → 本地边框盒”更新 `hit_test`，处理不可逆/奇异矩阵、零宽高、零缩放轴与负缩放/旋转
- [x] 2.5 保持有效 transform（含 `rotate(0deg)`）的包含块/原子层叠/Fixed 隔离语义与既有 `stacking_order`，确认显示与命中共享最终真值

## 3. 显示列表、CPU/GPU 渲染与运行时

- [x] 3.1 更新 `LayoutTree::display_list` 以局部边框盒、`local_to_final`、局部圆角/描边宽度和精确 `Clip` 生成命令；保留既有 display list 辅助方法为恒等仿射委托并新增仿射辅助方法
- [x] 3.2 更新 CPU 光栅器：保守 AABB 扫描、精确凸裁剪半平面、共享逆仿射到局部空间、局部圆角/描边 SDF，奇异命令跳过
- [x] 3.3 更新 GPU `DrawUniforms`/`UNIFORM_SIZE`（扩展 uniform、逆仿射、half-plane 计数）与只读 storage buffer 半平面，scissor 仅作保守优化，shader 使用同一逆仿射与精确半平面裁剪
- [x] 3.4 更新无窗口交互运行时命中、焦点可见性与事件重放，消费精确裁剪/逆仿射/局部边框结果，不引入独立近似或运行期样式解析

## 4. 测试矩阵与 1.15 迁移

- [x] 4.1 仿射/角度测试：单位、平移、缩放、旋转、`after` 顺序、逆变换失败、非有限/奇异/负零、90/180 精确值、角度 `(-180, 180]` 与重复计算确定性
- [x] 4.2 旋转传播测试：原点缩放/旋转、Translate 不受原点影响、祖先旋转/非均匀缩放影响后代、parent ∘ own 顺序、布局/滚动/粘性/包含块不写回
- [x] 4.3 凸裁剪与命中测试：旋转祖先裁剪交集、逐轴 overflow、先本地扩展的 `overflow-clip-margin`、精确正面积可见性、AABB 角外误判回归、逆仿射命中与奇异/零缩放不可命中
- [x] 4.4 显示与双后端测试：局部几何/仿射/精确裁剪命令、旋转与非均匀缩放圆角/描边局部 SDF、GPU half-plane 匹配、CPU/GPU 既有容差一致、无变换基线回归
- [x] 4.5 显式迁移 1.15 断言：命令矩形不再等于最终 `border_box` 而经仿射精确映射；缩放会变形局部描边宽度/圆角半径而非保持屏幕恒定，并保留迁移说明

## 5. 文档、审查、验证与交付门禁

- [x] 5.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.16`，移除 rotate/通用仿射未实现表述并保留全部剩余非目标
- [x] 5.2 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决发现
- [x] 5.3 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-transform-rotate-affine-foundation --strict --no-interactive` 与 `git diff --check`
- [x] 5.4 运行 `scripts/check-target-size.sh`，在执行记录中保存真实命令输出与结果；未通过前不得声称完成或测试通过
- [x] 5.5 更新本 `tasks.md` 与真实证据，完成一致性复核、同步规格与归档，并遵守交付审批门禁

