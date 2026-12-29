# Tasks

## 1. 基础几何查询契约

- [x] 1.1 在 `rgui-graphics-core` 增加 `Point` 公开类型并导出，提供有限值查询所需的构造与只读访问契约
- [x] 1.2 为 `Rect` 实现半开区间 `contains(Point)` 与正面积 `intersection(Rect)` 查询，覆盖边界接触、非有限输入与非法尺寸的安全行为
- [x] 1.3 为核心几何查询补充单元测试并确认 `rgui-graphics-core` 不新增向上层或具体后端依赖

## 2. 独立布局树与确定性几何

- [x] 2.1 在 `rgui-lang` 定义并导出 `LayoutTree`、`LayoutNode`、`LayoutNodeId` 及父子和来源路径查询，保证每次布局结果包含唯一且确定分配的根节点与节点标识
- [x] 2.2 实现 `compute_layout`，把现有根尺寸、行/列排布、padding、gap 与固有尺寸规则产出为扁平布局节点表，并保存边框盒、内容盒与绘制属性快照
- [x] 2.3 实现 padding 过量时的内容盒钳制，以及非有限、负尺寸、边框数值和溢出运算的确定性归一化，保证所有布局矩形有限、宽高非负且内容盒不越出边框盒
- [x] 2.4 为布局节点计算视口有效裁剪、可见性与确定性层叠顺序，并为重复计算、嵌套父子关系、来源路径、现有坐标、极端 padding 和非法数值增加布局树测试

## 3. 绘制派生与命中测试闭环

- [x] 3.1 实现 `LayoutTree::display_list`，仅按层叠顺序升序遍历可见节点并从节点快照生成绘制命令，确保命令矩形与裁剪区域来自布局树
- [x] 3.2 将 `build_display_list` 改为 `compute_layout(...).display_list()` 的兼容包装，验证显式两步流程与兼容入口输出一致
- [x] 3.3 实现 `LayoutTree::hit_test(Point)`，按层叠顺序降序检查可见、裁剪与半开边框盒条件，返回最上层 `LayoutNodeId`
- [x] 3.4 增加命中测试覆盖：父子重叠、兄弟重叠、透明节点、左右上下边界、视口外与部分可见节点、非有限查询点，以及命中几何与绘制几何一致性

## 4. 兼容性、文档与质量门禁

- [x] 4.1 运行现有布局、组件、垂直切片、CPU/GPU 一致性与依赖策略测试，确认旧坐标、状态更新、渲染像素与组件 DAG 无回归
- [x] 4.2 撰写布局与几何查询文档，列明当前盒模型、公开 API、命中/裁剪/层叠/标识语义、数值归一化规则与完整布局系统的剩余边界
- [x] 4.3 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 与验证记录，回写布局与几何查询的成熟度、已覆盖能力和剩余差距，并避免把本轮称为完整布局实现
- [x] 4.4 加载 ECC Rust 与安全规范完成实现和专项审查，确认无 `unsafe`、无运行期动态引擎、无反向依赖或未处理审查问题
- [x] 4.5 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` 并记录可复现结果，验证通过后再同步规格与归档
