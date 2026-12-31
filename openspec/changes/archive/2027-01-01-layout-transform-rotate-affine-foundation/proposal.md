# Change: 建立受限二维旋转、仿射变换与精确凸裁剪基础

## Why

版本 `1.15` 已建立受限静态 `translate`、`scale` 与 `transform-origin`，但最终视觉传播仍以轴对齐 `AxisAffine` 与单个 `Rect` 裁剪近似。该模型无法表达旋转后的平行四边形/多边形、旋转祖先裁剪交集、非轴对齐命中区域，以及随仿射一起变形的圆角和描边；同时 `style!` 仍明确拒绝 `rotate(...)`，显示契约也没有仿射字段。

本轮在 `1.15` 的未缩放布局、原子层叠上下文、绝对/固定包含块、滚动、粘性与五变体溢出不变量上，推进到受限二维仿射：新增 `Transform::Rotate { degrees }`、公开 `Affine2D` 与 `ConvexPolygon`，把最终 `border_box`/`content_box`/`clip_rect` 升级为精确多边形的保守 AABB，并让显示列表、CPU/GPU 渲染和命中测试统一消费同一份局部几何、仿射和精确凸裁剪。该能力不引入完整 CSS transform 引擎或运行期解析器。

## What Changes

- 在 `rgui_graphics_core` 公开 `Affine2D` 2×3 仿射矩阵与 `ConvexPolygon` 凸多边形；`rgui_lang` 根模块重导出 `Affine2D`（并继续重导出 `Point`）。`Affine2D` 提供单位、平移、缩放、旋转、点映射、`outer.after(inner)` 组合与逆变换，内部使用 `f64` 中间精度，非有限/奇异/逆结果非有限的矩阵不可逆，公开结果负零归正零。
- 将 `Transform` 扩展为 `Translate { x, y }`、`Scale { x, y }` 与 `Rotate { degrees }`；新增 `LayoutNode.rotate: f32` 仅记录自身旋转，保持单函数 `transform` 与既有字段级联。
- 扩展 `style!` 编译期语法：严格小写接受 `rotate(45deg)`、`rotate(-0.5deg)` 与 `rotate(+90deg)`；拒绝裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、`NaN`、`infinite`、错误大小写、多函数列表与额外 token。有限角度归一化到 `(-180, 180]`，90/180 等使用精确三角函数值，程序化非有限角度归零，`rotate(0deg)` 仍使 `Style.transform.is_some()`。
- 明确 `LayoutNode` 的精确几何契约：保留 `border_box`/`content_box`/`clip_rect` 为保守最终 AABB；新增 `local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon` 与 `clip_polygon`。`local_to_final` 把节点局部未缩放坐标映射到最终世界坐标。
- 保持未缩放基准由正常流/定位、祖先滚动、相对偏移与粘性位移组成；`Translate` 不移动原点，`Scale` 与 `Rotate` 围绕节点本地 `transform_origin`。祖先链保持 `parent ∘ own`，父级仿射只影响最终位置、形状与后代视觉，不写回正常流、flex、滚动范围/偏移、粘性求解输入或绝对/固定包含块求解。
- 将裁剪升级为精确二维仿射凸多边形求交。`Clip` 保留 `rect: Rect` 作为保守 scissor/AABB 并新增 `polygon: ConvexPolygon`，`Clip::new(rect)` 保持调用兼容；`overflow-clip-margin` 先在本地 Clip 轴扩展，再随节点/祖先仿射变换，最后与继承凸裁剪精确求交。`visible` 由精确边框形状与精确裁剪多边形的正面积交集决定，不再使用旋转后 AABB。
- 为 `FillRect`/`StrokeRect` 新增默认单位矩阵的 `affine`，显示命令改为基于局部几何与最终仿射生成；迁移 1.15“命令矩形等于最终 `border_box`”断言。圆角半径与描边宽度定义在局部空间，随旋转和非均匀缩放一起变形，迁移 1.15“缩放不改变边框宽度/圆角半径”旧断言。
- CPU 与 GPU 使用同一逆仿射把屏幕像素映射回局部形状空间再计算圆角矩形和描边 SDF。GPU scissor 仅作保守 AABB 优化，精确旋转裁剪由 shader 对同一组凸裁剪半平面判断；可变半平面通过只读 storage buffer 提供，并同步扩展 uniform 布局与 `UNIFORM_SIZE`。
- 命中测试严格按“精确 `clip_polygon` → 逆仿射到局部空间 → 本地边框盒”检查；不可逆/奇异矩阵不可命中，零宽高或零缩放轴节点不可见且不可命中。
- 新增 `layout-transform-rotate-affine` 能力并更新 16 个受影响能力规格、实现、测试与文档至 `1.16`。明确保留 `skew`、多函数 transform 列表、百分比/`calc`、三维变换、`clip-path`、文本/字形缩放、grid、文本测量、增量布局、运行期 CSS 解析器、新依赖、`unsafe`、JIT 与 tracing GC 为非目标。

## Capabilities

### New Capabilities

- `layout-transform-rotate-affine`: 定义 `rotate(...)`、公开 `Affine2D`/`ConvexPolygon`、精确局部/最终几何字段、`parent ∘ own` 仿射传播、凸多边形裁剪、局部空间 SDF、命中与双后端渲染，以及数值安全、兼容迁移和 `1.16` 验证证据。

### Modified Capabilities

- `layout-transform-scale-origin`: `scale`/`transform-origin` 升级为受限二维仿射中的原心缩放，精确多边形、局部 SDF 与 `visible` 判定替代轴对齐归一化。
- `layout-transform-translate`: `translate`/`scale` 与新增 `rotate` 统一为单函数受限仿射；更新传播、裁剪、命中和剩余非目标。
- `layout-transform-containment`: 有效 transform 覆盖 `rotate`（含 `rotate(0deg)`），维持原子层叠上下文、未缩放包含块与固定条件隔离。
- `layout-tree-foundation`: 布局树公开局部未缩放几何、最终仿射、精确多边形与保守 AABB，显示/命中消费同一真值。
- `layout-overflow-clipping`: 嵌套隐藏裁剪升级为精确凸多边形交集，保留 AABB 保守优化并迁移旧 `Rect` 裁剪断言。
- `layout-overflow-clip`: `Clip` 携带精确凸多边形并有意改为仅 `Clone`，`overflow-clip-margin` 先本地扩展再仿射变换，`Clip::new(rect)` 保持构造兼容。
- `layout-per-axis-overflow`: 逐轴裁剪通过本地轴向半平面与继承凸多边形求交精确表达，滚动范围与选择仍不读取仿射。
- `layout-stacking-contexts`: `rotate(0deg)` 等有效 transform 仍建立层叠上下文；显示和命中的最终真值改为多边形/局部几何/仿射。
- `layout-fixed-positioning`: 无有效 transform 祖先时固定节点重置祖先滚动、位移、仿射与裁剪；有候选祖先时消费精确最终仿射和凸裁剪。
- `layout-absolute-positioning`: 绝对包含块继续使用最近定位/有效 transform 祖先的未缩放 `content_box`，最终视觉使用精确仿射与凸裁剪。
- `layout-relative-positioning`: 相对偏移先进入未缩放基准，再进入自身/祖先仿射，不回写布局或包含块。
- `layout-scroll-container`: 滚动范围和偏移保持未缩放，滚动视觉位移进入最终仿射；滚轮与查询消费精确几何和凸裁剪。
- `layout-sticky-positioning`: 粘性位移在未缩放视口/父内容盒求解，再进入最终仿射；固定隔离与绝对包含块输入不变。
- `compile-time-language`: `style!` 增加严格 `rotate(<angle>deg)` 语法、角度归一化与完整拒绝矩阵，保持无运行期 CSS 解析器。
- `headless-interaction-runtime`: 指针命中、焦点可见性与重放消费精确凸裁剪、逆仿射与局部边框命中，不使用旋转 AABB 近似。
- `rendering-foundation`: 显示契约新增 `Affine2D` 与精确 `Clip`；CPU/GPU 共享逆仿射局部 SDF 与精确半平面裁剪，GPU 使用扩展 uniform 与只读 storage buffer。

## Impact

- `rgui-graphics-core`: 新增 `Affine2D`、`ConvexPolygon`，扩展 `Clip` 与 `FillRect`/`StrokeRect`；`Clip` 从 `Copy` 迁移为仅 `Clone` 并记录调用点迁移。
- `rgui-lang` 与 `rgui-macros`: 扩展 `Transform::Rotate`、`LayoutNode` 精确几何字段、编译期角度语法与最终视觉阶段；不改变正常流、滚动、粘性、定位和层叠入口签名。
- `rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 统一消费同一 `DisplayList` 的局部几何、仿射与凸裁剪；GPU 调整 uniform 布局、增加半平面 storage buffer，不保留后端特异的变换语义。
- 测试与文档: 新增角度/仿射/凸裁剪/旋转命中/局部圆角与描边/GPU 精确裁剪测试并迁移 1.15 旧断言；更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md` 至 `1.16`。

