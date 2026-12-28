# rendering-foundation Specification

## Purpose
定义由 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个 crate 组成的绘制基础层，明确共享绘制契约、CPU/GPU 双后端行为、离屏输出一致性与上层依赖方向。

## Requirements

### Requirement: 绘制基础层由 core、cpu、gpu 三个 crate 组成

系统 SHALL 提供三个独立 Cargo 包：`rgui-graphics-core` 负责共享绘制模型、显示列表、离屏目标、后端契约与错误类型；`rgui-graphics-cpu` 实现 CPU 离屏后端；`rgui-graphics-gpu` 基于 `wgpu` 实现 GPU 离屏后端。三个基础 crate SHALL 只允许向下依赖，不得依赖 `rgui-lang`、`rgui-macros`、任何组件或应用包。

#### Scenario: 检查绘制基础包清单与依赖方向
- **WHEN** 检查 Cargo workspace 元数据与三个绘制 crate 的依赖列表
- **THEN** `rgui-graphics-core` 不依赖具体后端或上层包，`rgui-graphics-cpu` 与 `rgui-graphics-gpu` 只依赖共享契约和各自实现所需依赖，且三个基础 crate 均不依赖语言层、宏层、组件层或应用层

#### Scenario: 检查后端归属
- **WHEN** 查看 CPU 与 GPU 绘制能力
- **THEN** 共享模型与后端契约由 `rgui-graphics-core` 提供，CPU 和 GPU 实现分别位于 `rgui-graphics-cpu` 与 `rgui-graphics-gpu`

### Requirement: 语言层与组件层只依赖共享绘制契约

系统 SHALL 让 `rgui-lang` 与所有组件只依赖 `rgui-graphics-core` 获取绘制模型和后端契约，不直接依赖 `rgui-graphics-cpu` 或 `rgui-graphics-gpu`；具体 CPU/GPU 后端由应用或渲染选择层显式依赖和选择。

#### Scenario: 审计上层依赖
- **WHEN** 使用 `cargo metadata` 检查 `rgui-lang` 与全部组件的依赖闭包
- **THEN** 它们包含 `rgui-graphics-core`，但不包含 `rgui-graphics-cpu` 或 `rgui-graphics-gpu`

#### Scenario: 应用显式选择后端
- **WHEN** 应用需要执行离屏渲染
- **THEN** 应用显式依赖并调用所选 CPU 或 GPU 后端 crate，而不是由语言层或组件隐式固定后端

### Requirement: 两种后端消费同一绘制契约

系统 SHALL 让 CPU 与 GPU 后端实现 `rgui-graphics-core` 定义的同一后端契约，接受同一个不可变显示列表和同一套输出尺寸、颜色格式与裁剪语义，并输出尺寸与通道顺序一致的 RGBA8 离屏帧缓冲。

#### Scenario: 使用相同场景分别渲染
- **WHEN** 将同一显示列表和相同视口尺寸分别交给 CPU 与 GPU 后端渲染
- **THEN** 两者返回相同宽高、相同通道布局的 RGBA8 图像，且共享的几何、颜色、边框、圆角与裁剪语义一致

### Requirement: CPU 后端可独立完成离屏绘制

系统 SHALL 提供无 GPU 时可运行的 CPU 离屏后端，支持清屏、实心矩形、圆角矩形、边框、透明混合与裁剪，且相同输入产生确定性结果。

#### Scenario: 无 GPU 环境执行 CPU 绘制
- **WHEN** 在不启用 GPU 后端或无图形适配器的环境运行 CPU 后端
- **THEN** 能够成功渲染受支持的显示列表，并输出可预测的像素结果

### Requirement: GPU 后端明确报告不可用

系统 SHALL 在 `rgui-graphics-gpu` 中提供基于 `wgpu` 的离屏 GPU 后端；当调用方明确要求 GPU 但环境没有可用适配器或设备时，必须返回可识别的不可用错误，而不得 panic 或静默改用 CPU。

#### Scenario: GPU 在真实设备上完成绘制
- **WHEN** 在具备可用 GPU 适配器的环境请求 GPU 后端
- **THEN** 后端创建离屏目标并成功渲染受支持显示列表

#### Scenario: 显式请求 GPU 但设备不可用
- **WHEN** 调用方指定 GPU 后端而环境无法提供设备
- **THEN** 返回明确的不可用错误，且不产生 panic 或隐式 CPU 回退

### Requirement: CPU 与 GPU 输出保持一致

系统 SHALL 对相同输入保证 CPU 与 GPU 输出的尺寸完全一致；实心区域内部像素 SHALL 在颜色通道上完全一致，抗锯齿边缘 SHALL 处于规格测试定义的像素容差内。

#### Scenario: 比较双后端渲染结果
- **WHEN** 运行 CPU/GPU 一致性测试
- **THEN** 两个帧缓冲的实心区域像素一致，圆角或边缘差异不超过测试中声明的容差，且测试报告实际后端信息
