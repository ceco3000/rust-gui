# Tasks

## 1. 样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 增加 `FlexWrap`、`AlignContent`、`AlignSelf` 与 `Style` 的 `flex_wrap`、`align_content`、`align_self`、`order` 字段，并在 `rgui-lang/src/lib.rs` 重导出三个公开枚举
- [x] 1.2 更新 `Style::apply_over`，确保四个新字段逐字段级联，显式 `order: Some(0)` 与 `align_self: Some(Auto)` 能覆盖旧值
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `StyleSpec`、声明分派、整数解析与 `expand_style`，支持 `flex-wrap`、`align-content`、`align-self` 静态关键字及可解析为 `i32` 的有符号十进制 `order`
- [x] 1.4 更新 `rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/` 与 `rgui-lang/tests/ui/fail/`，覆盖全部合法值、重复声明、`i32` 边界、非法关键字、单位、小数、空值与溢出诊断

## 2. 排序、换行与每行主轴求解

- [x] 2.1 在 `rgui-lang/src/layout.rs` 扩展 `NormalizedStyle`/子项解析，保留原始 `source_index` 并按 `(order, source_index)` 稳定确定视觉定位顺序，不执行 `i32` 减法
- [x] 2.2 实现基于初始外框主轴尺寸与 `gap` 的 `nowrap`/`wrap`/`wrap-reverse` 分组，确保空行只接收首个超宽单项、空子项不建行、贴合边界不换行
- [x] 2.3 为每个行盒独立调用现有 `resolve_flex_main` 与 `justify_offsets`，落实每行 grow/shrink 冻结迭代、正/非正自由空间与单/多子项 `justify-content` 语义
- [x] 2.4 按原始 `source_index` 写回几何，并保持递归建树、`source_path`、`children`、`stacking_order` 与节点插入顺序不变

## 3. 行盒交叉轴、`align-content` 与 `align-self`

- [x] 3.1 实现子项假设交叉尺寸、行盒初始最大外框交叉尺寸，以及 `nowrap` 直接使用容器内容交叉尺寸的兼容路径
- [x] 3.2 实现 `align-content` 七种模式的交叉自由空间计算：`stretch` 扩行、其余按正自由空间分布、非正自由空间回退与单行退化，且仅在 `wrap`/`wrap-reverse` 下生效
- [x] 3.3 实现有效 `align-self`（`Auto` 回退 `align-items`）、行内 `stretch` 相对最终行盒尺寸拉伸、显式交叉尺寸与 `max-*` 钳制不居中规则
- [x] 3.4 实现 `wrap-reverse` 的反向交叉轴流向与物理坐标映射，覆盖 Row/Column 的行堆叠、`align-content` 剩余空间方向和行内 `flex-start`/`flex-end` 反转
- [x] 3.5 统一使用 `f64` 中间量、有限钳制与无除零路径，覆盖极端 `order`、巨大 `gap`、零容器、非有限样式输入与多行溢出

## 4. 布局树、绘制与命中一致性

- [x] 4.1 确认多行最终 `border_box` 进入现有 `append_node`/`build_node` 链路，`content_box`、`visible`、`clip_rect` 与视口裁剪语义不变
- [x] 4.2 增加多行布局测试，验证 `display_list` 命令矩形等于节点 `border_box`、`hit_test` 命中节点使用同一几何，且 `order` 不改变 `stacking_order`
- [x] 4.3 运行缺省 `nowrap` 下既有 `320 x 200` 布局、显示列表、命中、组件、运行期与 CPU/GPU 垂直切片回归，确认坐标与像素基线无变化

## 5. 布局、宏与跨层测试矩阵

- [x] 5.1 增加 `style!` 与级联测试，覆盖所有合法枚举、`order` 正负/零/边界、非法静态输入编译失败及缺省字段
- [x] 5.2 增加换行与主轴测试，覆盖 `order` 稳定排序、精确边界、超宽单项、空容器、不同行自由空间下的 grow/shrink 与六种 `justify-content`
- [x] 5.3 增加交叉轴测试，覆盖 `align-content` 七种模式、负自由空间与单行退化、`align-self` 五种值、行级 `stretch`/`max` 钳制与 `wrap-reverse`
- [x] 5.4 增加数值安全与终止性测试，覆盖 `i32::MIN/MAX`、`gap` 大于容器、零尺寸、`NaN`/无穷/负数长度和多行超宽项
- [x] 5.5 增加至少一个可运行的多行示例或垂直切片场景，生成桌面与移动视口渲染证据并确认 CPU/GPU 输出一致

## 6. 文档、审查与质量门禁

- [x] 6.1 更新 `docs/language-subset.md` 与 `docs/layout-geometry.md`，记录新声明、缺省值、每行求解、行盒分布、`wrap-reverse`、固有尺寸限制与非目标
- [x] 6.2 更新 `docs/architecture.md` 与 `docs/framework-blueprint.md` 第 6.1/6.4 节，准确描述已验证的多行 flex 子集和剩余布局差距
- [x] 6.3 修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 6.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`openspec validate layout-flex-wrap-foundation --strict --no-interactive`、`git diff --check` 与依赖元数据检查并记录结果
- [x] 6.5 在 `docs/verification.md` 记录实际命令、测试数量、垂直切片产物与桌面/移动视口证据，更新本任务清单后在交付门禁前完成一致性复核，再执行规格同步与归档
