# rendering-foundation Specification

## REMOVED Requirements

### Requirement: 绘制基础层由 core、cpu、gpu 三个 crate 组成
**Reason**: 三 crate 分层保持，但共享绘制模型扩展为 `Affine2D`、`ConvexPolygon`、精确 `Clip` 与带仿射的矩形命令。
**Migration**: 改用下方“绘制基础层、共享精确几何契约与依赖方向（版本 1.16）”。

### Requirement: 语言层与组件层只依赖共享绘制契约
**Reason**: 上层只依赖 `rgui-graphics-core` 的边界保持，并明确不会直接依赖 CPU/GPU 后端或新增运行期解析依赖。
**Migration**: 改用下方“绘制基础层、共享精确几何契约与依赖方向（版本 1.16）”。

### Requirement: 两种后端消费同一绘制契约
**Reason**: 双后端消费同一 `DisplayList` 保持，但命令改为局部矩形、`Affine2D` 与精确 `Clip`，并共享逆仿射局部 SDF 与凸半平面。
**Migration**: 改用下方“CPU/GPU 共享显示契约、逆仿射局部 SDF 与精确半平面（版本 1.16）”。

### Requirement: CPU 后端可独立完成离屏绘制
**Reason**: CPU 独立离屏能力保持，并须按精确凸裁剪半平面与逆仿射局部 SDF 执行旋转、缩放、圆角与描边。
**Migration**: 改用下方“CPU 独立离屏、精确裁剪与局部空间 SDF（版本 1.16）”。

### Requirement: GPU 后端明确报告不可用
**Reason**: GPU 不可用显式报错保持，可用路径须扩展 uniform、使用只读 storage buffer 传递半平面、scissor 仅作保守优化并跳过不可逆命令。
**Migration**: 改用下方“GPU 可用性、精确半平面裁剪与资源布局（版本 1.16）”。

### Requirement: CPU 与 GPU 输出保持一致
**Reason**: 双后端一致性扩展到旋转/非均匀缩放、精确凸裁剪、局部圆角/描边、负零/奇异命令与真实像素容差，并需记录旧显示基线兼容。
**Migration**: 改用下方“双后端一致性、兼容迁移、数值安全与 1.16 文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: 绘制基础层、共享精确几何契约与依赖方向（版本 1.16）
系统 SHALL 保持 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个独立 Cargo 包及向下无环依赖：core 提供共享绘制模型、`Affine2D`、`ConvexPolygon`、`Clip`、显示列表、离屏目标与错误类型；cpu 实现 CPU 离屏；gpu 基于 `wgpu` 实现 GPU 离屏。三个基础 crate MUST NOT 依赖 `rgui-lang`、`rgui-macros`、组件或应用；语言与组件只依赖 core，具体后端由应用显式选择。共享契约 SHALL 公开精确 `Clip` 与默认单位仿射的矩形命令，`Clip` 仅需 `Clone` 并保留 `Debug + Clone + PartialEq` 与 `Clip::new(rect)`。

#### Scenario: 包清单、依赖方向与公开契约

- **WHEN** 检查 workspace 元数据、三个绘制 crate 的依赖并读取 `rgui-graphics-core` 公开类型
- **THEN** core 不依赖具体后端或上层，后端只依赖共享契约与各自实现依赖，语言/组件只依赖 core；`Affine2D`、`ConvexPolygon`、精确 `Clip` 与带 `affine` 的矩形命令公开可用

#### Scenario: 应用显式选择后端

- **WHEN** 应用需要离屏渲染并显式依赖或调用 CPU/GPU 后端
- **THEN** 语言层和组件不隐式固定后端，core 只提供契约，具体后端由应用或渲染选择层决定

### Requirement: CPU/GPU 共享显示契约、逆仿射局部 SDF 与精确半平面（版本 1.16）
CPU 与 GPU SHALL 实现 `rgui-graphics-core` 定义的同一后端契约，接受同一个不可变 `DisplayList`、输出尺寸、颜色格式与精确裁剪语义，并输出相同尺寸和 RGBA8 通道顺序。命令 SHALL 携带局部矩形、`Affine2D` 与精确 `Clip`，圆角半径与描边宽度在局部空间定义并随旋转/缩放/非均匀缩放变形。CPU 与 GPU SHALL 通过同一逆仿射将屏幕像素映射回局部形状空间并计算圆角矩形/描边 SDF；不可逆/奇异仿射命令 MUST 在两端跳过渲染。裁剪 SHALL 由 `Clip.polygon` 的全部凸半平面执行，`Clip.rect`/GPU scissor 仅作保守 AABB 优化，MUST NOT 截断多边形或替代精确裁剪；GPU 变长半平面 SHALL 通过只读 storage buffer 提供，并同步扩展 uniform 布局与 `UNIFORM_SIZE`。

#### Scenario: 同一显示列表的双后端精确绘制

- **WHEN** 将含旋转祖先精确裁剪、非均匀缩放、局部圆角/描边、负缩放与 `Clip::new(rect)` 的同一显示列表交给 CPU 与 GPU
- **THEN** 两端使用同一局部几何、仿射、圆角/描边和精确半平面语义，输出相同尺寸/RGBA8 布局；AABB 角外区域不绘制，奇异命令跳过

#### Scenario: 精确裁剪而非 scissor 近似

- **WHEN** `Clip.polygon` 为旋转凸多边形且保守 `clip_rect` 包含旋转 AABB 角外空白区域
- **THEN** GPU scissor 仅缩小保守绘制范围，shader 仍逐全部凸半平面裁剪，角外区域保持透明并匹配 CPU

### Requirement: CPU 独立离屏、精确裁剪与局部空间 SDF（版本 1.16）
CPU 后端 SHALL 无需 GPU 即可独立完成清屏、实心矩形、圆角矩形、边框、透明混合与精确裁剪，且相同输入产生确定结果。CPU 光栅化 SHALL 以保守最终 AABB 扫描像素，严格测试精确 `Clip.polygon` 全部半平面，通过逆仿射映射到局部空间后在局部坐标计算圆角矩形/描边 SDF；不可逆命令不输出像素。旋转、非均匀缩放、负缩放和反射 SHALL 按精确局部形状与仿射传播，不得退回最终轴对齐矩形或屏幕恒定圆角/描边；旧显示命令矩形等于最终 `border_box` 与缩放不改变描边/圆角半径的 1.15 断言 SHALL 迁移。

#### Scenario: 无 GPU 环境执行旋转/裁剪 CPU 绘制

- **WHEN** 在无图形适配器环境用 CPU 后端渲染含旋转、非均匀缩放、局部圆角描边和精确凸裁剪的显示列表
- **THEN** 成功输出确定 RGBA8 像素，角外区域透明，局部圆角和描边随仿射变形，重复渲染结果一致

#### Scenario: 负缩放与奇异命令

- **WHEN** CPU 接收负缩放、零缩放、非有限安全归一后仿射及不可逆命令
- **THEN** 负缩放保持精确反射形状与局部 SDF，零缩放/不可逆命令不输出像素且无 panic

### Requirement: GPU 可用性、精确半平面裁剪与资源布局（版本 1.16）
`rgui-graphics-gpu` SHALL 提供基于 `wgpu` 的离屏后端；调用方显式请求 GPU 但无可用适配器或设备时，MUST 返回可识别的不可用错误，不得 panic 或静默改用 CPU。可用时后端 SHALL 创建离屏目标并按 `Affine2D::inverse()` 打包逆仿射、按 `Clip.polygon` 实际边数打包世界空间半平面；扩展 `DrawUniforms` 与 `UNIFORM_SIZE` 携带逆仿射和半平面数量，变长半平面通过只读 storage buffer 传递，无裁剪时绑定最小占位 buffer。scissor SHALL 仅由保守 `Clip.rect ∩ viewport` 计算，精确裁剪由 WGSL shader 测试全部半平面，圆角/描边 SDF 在局部空间计算；不可逆命令跳过执行。

#### Scenario: 真实设备精确绘制与半平面资源

- **WHEN** 在具备可用 GPU 适配器的环境请求后端并渲染含旋转凸裁剪、非均匀缩放、局部圆角描边和不可逆命令的显示列表
- **THEN** 后端成功创建离屏目标，使用扩展 uniform、逆仿射与只读半平面 storage buffer 精确裁剪，scissor 仅作优化，不可逆命令不绘制

#### Scenario: 显式请求 GPU 但设备不可用

- **WHEN** 调用方指定 GPU 后端而环境无法提供适配器或设备
- **THEN** 返回明确不可用错误，不 panic、不静默回退 CPU、不产生部分帧输出

### Requirement: 双后端一致性、兼容迁移、数值安全与 1.16 文档证据（版本 1.16）
CPU 与 GPU SHALL 对相同输入输出一致尺寸与 RGBA8 通道布局；实心内部像素完全一致，旋转/非均匀缩放/精确裁剪/圆角/描边边缘差异不超过规格容差，测试报告实际后端与跳过原因。`Clip::new(rect)`、默认单位仿射与旧无 transform 基线 SHALL 保持兼容；`Clip` 从 `Copy` 迁为 `Clone`、命令局部几何/仿射及旧圆角描边断言须显式迁移记录。仿射、逆、凸半平面、AABB 与 GPU 打包 SHALL 使用 `f64` 中间精度、有限检查与负零归零，极端/奇异/零视口/重复渲染无 `NaN`、无穷或 panic。工作区禁止新增依赖、`unsafe`、JIT 与 tracing GC；实现完成 ECC 审查及 1.16 文档与真实命令证据。

#### Scenario: CPU/GPU 一致性与旧基线回归

- **WHEN** 运行 CPU/GPU 一致性测试并回归旧无 transform、单位仿射、`Clip::new(rect)` 与默认矩形命令
- **THEN** 旧几何/像素基线不回归；旋转、非均匀缩放、精确凸裁剪和局部 SDF 的内部像素一致、边缘在声明容差内，测试报告实际后端信息

#### Scenario: 极端显示与 1.16 文档证据

- **WHEN** 注入非有限/极端仿射、空/退化多边形、奇异矩阵、零视口和极大半平面数并重复渲染，同时核对文档
- **THEN** 两端输出有限、确定、无 panic，GPU 资源布局和 storage buffer 与文档一致；文档准确记录局部逆仿射 SDF、精确半平面、uniform/storage 变化、`Clip` 与断言迁移、真实命令结果和全部剩余非目标
