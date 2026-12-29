# Tasks

## 1. 样式模型与编译期语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 增加 `JustifyContent`、`AlignItems`、`FlexBasis` 与 `Style` 新字段，并在 `rgui-lang/src/lib.rs` 公开重导出
- [x] 1.2 更新 `Style::apply_over`，确保新增字段逐字段级联且 `FlexBasis::Auto` 能覆盖先前的像素基值，并补充样式合并测试
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `StyleSpec`、声明分派和 `expand_style`，支持新增长度、权重、`flex-basis: auto|<length>`、`justify-content` 与 `align-items` 静态值
- [x] 1.4 更新 `style!` 通过与失败样例，覆盖每个新属性、枚举关键字、负数、百分比、非法单位、未知值与编译诊断

## 2. 约束、边距与固有尺寸

- [x] 2.1 在 `rgui-lang/src/layout.rs` 建立统一的长度/权重归一化、min/max 区间求解与可复用的有限值运算辅助函数，落实 `min` 优先和 `MAX_LAYOUT_EXTENT` 钳制
- [x] 2.2 实现根节点与普通节点的 `margin` 占位、自动/显式尺寸、根可用空间扣减以及 `min/max` 约束，保持无 margin 时旧根几何不变
- [x] 2.3 扩展固有尺寸递归计算以纳入子项 margin、主轴 `flex-basis`/显式尺寸与各轴 `min/max`，同时保留无新属性时的旧计算结果
- [x] 2.4 增加 margin、根边界、`min > max`、padding 过量、尺寸约束与固有尺寸回归测试

## 3. 单行 Flex 主轴分配

- [x] 3.1 实现子项假设主轴尺寸计算：`flex-basis: Px` 优先，其次 `auto` 下的显式主轴尺寸与递归固有尺寸，并应用主轴约束
- [x] 3.2 实现包含 `gap` 与两侧 margin 的自由空间计算，并对空子项、单子项与零权重给出确定性路径
- [x] 3.3 实现 `flex-grow` 正自由空间加权分配、命中上界后的冻结与剩余空间再分配，保证最多按子项数终止
- [x] 3.4 实现 `flex-shrink` 负自由空间收缩权重、命中下界后的冻结与再分配，保持缺省 `0` 不收缩和允许溢出语义
- [x] 3.5 增加主轴算例测试：basis 优先级、增长/收缩权重、约束冻结、默认溢出、显式收缩、零权重与极端/非有限输入

## 4. 主轴分布与交叉轴对齐

- [x] 4.1 实现 `justify-content` 的六种模式、`gap` 叠加、单/零子项行为与负自由空间回退规则
- [x] 4.2 实现交叉轴显式/固有尺寸、`align-items: stretch` 的自动拉伸及 `max` 钳制、显式交叉尺寸不拉伸规则
- [x] 4.3 实现 `flex-start`/`flex-end`/`center`/`stretch` 的外框定位与 margin 换算，允许有限负坐标但不产生负宽高
- [x] 4.4 增加主轴分布正/零/负自由空间测试与交叉轴四模式、margin、拉伸约束、溢出测试

## 5. 布局树、绘制与命中兼容

- [x] 5.1 将最终主轴/交叉轴边框几何接入现有递归建树链路，确认 `content_box`、可见性、裁剪、层叠顺序和节点标识语义不变
- [x] 5.2 验证显示列表命令矩形与命中结果均来自新布局树的同一 `border_box`，且不新增父容器裁剪
- [x] 5.3 对缺省样式运行既有 `320 x 200` 布局坐标、显示列表、命中、组件、运行期、依赖策略与 CPU/GPU 垂直切片回归，确认旧像素基线不变化

## 6. 文档、审查与质量门禁

- [x] 6.1 更新 `docs/language-subset.md`，记录新增声明、静态值域、缺省值与明确的 `flex-shrink = 0` 兼容差异
- [x] 6.2 更新 `docs/layout-geometry.md` 与 `docs/architecture.md`，说明约束求解、主轴分配、对齐、溢出、有限值归一化和非目标
- [x] 6.3 更新 `docs/framework-blueprint.md` 第 6.1 与 6.4 节的成熟度、已覆盖子集和剩余差距，并在 `docs/verification.md` 记录实际命令、测试数量、CPU/GPU 产物证据
- [x] 6.4 修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，完成后执行 `security-review`、代码审查并解决全部发现
- [x] 6.5 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`openspec validate layout-constraints-flex-foundation --strict --no-interactive`、`git diff --check` 与依赖元数据检查并记录结果
- [x] 6.6 按当前 UI 验证门禁准备桌面与移动视口渲染证据，明确本轮无结构性视觉设计变化，并完成 `tasks.md` 更新、规格同步/归档与一致性复核前的证据整理
