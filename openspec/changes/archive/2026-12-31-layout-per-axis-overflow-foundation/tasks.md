# Tasks

## 1. 逐轴样式与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 为 `Style` 新增公开 `overflow_x: Option<Overflow>` 与 `overflow_y: Option<Overflow>`，保持缺省 `None`、现有 `overflow` 字段与既有 trait 契约
- [x] 1.2 实现单条 `Style` 的轴值解析优先级（轴字段 → `overflow` 简写 → `Visible`）与跨规则 `apply_over` 顺序：后长属性只覆盖对应轴，后简写覆盖两轴并重置较早轴值
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 编译期大小写敏感解析 `overflow`、`overflow-x`、`overflow-y` 的四个关键字，同规则按源码顺序折叠并展开最终字段，继续拒绝 `clip`、空值、大小写偏差、额外 token 与未知关键字
- [x] 1.4 更新并新增样式与宏测试，覆盖轴字段公开 API、单规则优先级、跨规则简写重置/长属性仅覆盖单轴、宏内相反声明顺序、重复声明与畸形输入诊断

## 2. 布局逐轴语义与兼容投影

- [x] 2.1 在 `LayoutNode` 公开 `overflow_x` 与 `overflow_y` 权威字段，保留 `overflow` 保守聚合投影并确保混合轴内部逻辑只读取轴字段
- [x] 2.2 将滚动范围、`ScrollOffset` 归一化、未知路径忽略、容器自身不移动与嵌套累计改为逐轴独立，保持 `compute_layout` 与 `compute_layout_with_scroll_offsets` 签名及零偏移兼容
- [x] 2.3 实现逐轴有效裁剪：从目标视口初始化两轴区间，仅对非 `Visible` 轴与祖先最终边框盒求交，合成为单个 `clip_rect`，任一轴空交集归一化为确定空矩形，节点可见要求两轴正面积交集
- [x] 2.4 更新粘性定位按轴选择最近同轴可滚动祖先与滚动后视口/父内容盒约束，更新固定节点同时重置两轴裁剪并隔离祖先两轴滚动，保留内部自有逐轴滚动与嵌套固定
- [x] 2.5 更新相对/绝对定位与逐轴最终滚动累计、显示列表和命中的组合，确认单轴裁剪不误裁另一轴且正常流、关系、来源路径与层叠顺序不变

## 3. 无窗口交互运行时

- [x] 3.1 保持 `InputEvent::Wheel` 与 `source_path -> ScrollOffset` 状态形态，任一坐标字段非有限时整体无效，不改变偏移、布局、焦点或按下状态
- [x] 3.2 将 `Wheel` 改为对 x/y 增量分别沿目标父链查找最近同轴可滚动祖先，支持两个轴命中不同容器，逐轴累加、钳制并重算布局，始终返回空消息且不点击/不改焦点/不清除按下
- [x] 3.3 更新 `sync` 滚动键存活规则：任一轴仍为 `Scroll`/`Auto` 时保留并按新布局逐轴重新钳制，不可滚动轴归零；两轴均不可滚动或节点消失时移除

## 4. 测试矩阵

- [x] 4.1 增加样式与宏测试：`overflow-x`/`overflow-y` 公开字段、单个 `Style` 优先级、跨规则简写与长属性覆盖、`style!` 同规则源码顺序、默认与单值兼容、非法输入失败
- [x] 4.2 增加逐轴滚动测试：各轴独立 `Visible`/`Hidden`/`Scroll`/`Auto`、独立滚动范围与钳制、非有限/负值/超限/未知路径、嵌套逐轴累计、正常流与关系不变量
- [x] 4.3 增加逐轴裁剪与可见性测试：单轴裁剪另一轴可见、两轴不同裁剪祖先、空交集归一化、单 `clip_rect` 合成、显示列表裁剪与命中一致、极端区间有限安全
- [x] 4.4 增加逐轴组合测试：粘性在 x/y 使用不同滚动祖先、单轴滚动容器中的粘性、固定节点两轴隔离与内部自有滚动、相对/绝对后代逐轴累计、层叠组合
- [x] 4.5 增加运行时测试：x/y 滚轮命中不同祖先、仅一轴可滚动、非有限事件整体无效、无命中无操作、滚轮不点击不改焦点不清除按下、同步保留任一可滚动轴与清理规则、确定性重放
- [x] 4.6 增加数值安全与双后端测试：零视口、极值、混合轴嵌套、单轴裁剪与粘性固定组合无 `NaN`/无穷/负尺寸、重复布局逐项一致、CPU/GPU 消费同一显示列表并保持像素与既有基线兼容

## 5. 文档、审查与质量门禁

- [x] 5.1 更新 `docs/layout-geometry.md`、`docs/language-subset.md` 与 `docs/architecture.md`，记录逐轴字段、解析与级联顺序、兼容投影、逐轴裁剪/滚动/粘性/固定/滚轮语义、`1.11` 版本和限制，并修正仍将已归档滚动变更称为 active 的过期声明
- [x] 5.2 更新 `docs/framework-blueprint.md` 与 `docs/verification.md`，记录逐轴溢出基础、推进版本至 `1.11`、实际验证命令/结果、双后端证据与仍未实现的滚动条、惯性/吸附、滚动事件、完整 CSS 滚动耦合、transform、grid 与增量布局
- [x] 5.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 5.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 5.5 在交付门禁前完成一致性复核，更新任务清单、验证证据与审查记录，通过后再同步规格与归档
