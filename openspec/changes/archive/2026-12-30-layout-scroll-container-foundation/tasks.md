# Tasks

## 1. 公开类型、样式模型与宏语法

- [x] 1.1 在 `rgui-lang/src/style.rs` 将 `Overflow` 扩展为 `Visible`、`Hidden`、`Scroll`、`Auto`，保持既有 trait、`Style.overflow` 字段与逐字段 `apply_over` 级联契约
- [x] 1.2 在 `rgui-lang` 公开并根模块重导出 `ScrollOffset { x, y }`，覆盖 `Debug + Clone + Copy + PartialEq + Default` 与有限归一化辅助规则
- [x] 1.3 扩展 `rgui-macros/src/css.rs` 的 `OverflowSpec` 与 `overflow` 解析，编译期大小写敏感地接受 `scroll`、`auto` 并展开公开枚举字面量，继续拒绝 `clip`、错误大小写、额外 token 与分轴属性
- [x] 1.4 更新样式与宏测试：覆盖四变体公开 API、重导出、显式覆盖/`None` 保留、`overflow: scroll|auto` 通过与畸形输入失败诊断

## 2. 滚动范围、偏移归一化与显式布局入口

- [x] 2.1 在 `rgui-lang/src/layout.rs` 新增 `compute_layout_with_scroll_offsets`，以 `BTreeMap<Vec<usize>, ScrollOffset>` 按稳定 `source_path` 接收偏移，保持 `compute_layout` 等价零偏移兼容
- [x] 2.2 实现 `Visible`/`Hidden`/`Scroll`/`Auto` 模式判定与滚动范围：从 `Scroll`/`Auto` 容器未滚动正常流基础几何计算每轴 `[0, max_scroll]`，排除固定与绝对脱离正常流子树及相对/粘性视觉偏移
- [x] 2.3 实现 `ScrollOffset` 非有限归零、负值归零、安全上限与每轴范围钳制，确保未知路径、非滚动容器、空范围与零视口产生确定零偏移
- [x] 2.4 实现嵌套滚动偏移累计、容器自身不因自身偏移移动，以及相对、绝对和粘性后代继承祖先滚动平移而固定节点及其固定子树隔离祖先滚动
- [x] 2.5 确认滚动偏移不改变正常流输入、父子关系、`children`、`source_path`、节点身份、`stacking_order`、正常流尺寸或兄弟位置，并保持重复布局确定性

## 3. 粘性、裁剪、可见性、显示与命中组合

- [x] 3.1 更新滚动容器内 `Position::Sticky` 求解：使用最近滚动容器滚动后视口、节点滚动后正常流几何与父内容盒约束，保留同轴优先级、百分比、空区间零位移与安全钳制
- [x] 3.2 更新最终视觉累计，使滚动偏移、相对偏移与粘性位移按固定次序组合，并在固定节点边界隔离祖先滚动与裁剪基准
- [x] 3.3 将 `Hidden`、`Scroll`、`Auto` 统一纳入有效裁剪：容器自身不裁剪、不因自身溢出裁剪，后代按最终视觉 `border_box` 裁剪，滚动平移与裁剪使用同一最终几何
- [x] 3.4 确认 `display_list` 与 `hit_test` 只消费最终滚动几何、`clip_rect`、`visible` 与 `stacking_order`，滚动场景绘制命令裁剪与命中行为一致
- [x] 3.5 处理零范围、完全/部分越界、嵌套滚动、滚动中粘性、固定逃逸和极端数值，保证所有最终几何有限、宽高非负、`content_box` 不越出 `border_box`

## 4. 无窗口交互运行时滚轮与同步

- [x] 4.1 在 `rgui-runtime/src/input.rs` 增加 `InputEvent::Wheel { position: Point, delta: Point }`，保持 `Debug + Clone + Copy + PartialEq` 与既有事件兼容
- [x] 4.2 在 `InteractionRuntime` 持有确定有序的 `source_path -> ScrollOffset` 状态，创建、同步与布局复核改用 `compute_layout_with_scroll_offsets`
- [x] 4.3 实现 `Wheel` 非有限输入安全忽略、命中后自身到父链查找最近 `Scroll`/`Auto` 容器、按 `source_path` 累加并钳制偏移、重算布局且返回空消息
- [x] 4.4 确认 `Wheel` 不形成点击、不改变焦点；`sync` 保留仍存在且仍可滚动的滚动键、清除消失键，并保留既有指针/键盘/垂直切片行为

## 5. 测试矩阵

- [x] 5.1 增加样式与宏测试：`Overflow` 四变体、`ScrollOffset` 派生与默认值、`overflow: scroll|auto` 展开、重复声明、非法关键字与分轴属性失败
- [x] 5.2 增加布局入口与范围测试：`compute_layout` 零偏移兼容、显式入口未知键忽略、`Hidden` 偏移忽略、`Scroll`/`Auto` 内容范围、空范围、正负/非有限/极端偏移钳制与重复布局
- [x] 5.3 增加滚动不变量与嵌套测试：正常流尺寸/兄弟/父子/`source_path`/节点身份/`stacking_order` 不变，嵌套滚动累计，相对/绝对/粘性后代平移且固定子树隔离
- [x] 5.4 增加粘性与固定组合测试：滚动后粘性视口与父内容盒约束、滚动中粘性裁剪、固定节点逃逸祖先滚动与裁剪、固定子树内部自有滚动容器
- [x] 5.5 增加裁剪、显示与命中测试：`Visible`/`Hidden`/`Scroll`/`Auto` 差异、部分/完全越界、空交集、命令 `Clip` 与最终 `clip_rect` 一致、命中仅返回可见且裁剪内节点
- [x] 5.6 增加运行时测试：有限滚轮滚动并重算、命中可滚动容器自身/祖先/无目标、非有限输入、滚轮不点击不改焦点、`sync` 保留/清理滚动键与确定性重放
- [x] 5.7 增加数值安全与双后端测试：零视口、极值、嵌套滚动与粘性、无 panic、无 `NaN`/无穷、重复布局逐项一致，以及滚动场景 CPU/GPU 显示列表与像素一致性

## 6. 文档、审查与质量门禁

- [x] 6.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/architecture.md`，记录四变体 `Overflow`、`style!` 语法、`ScrollOffset`、显式滚动布局入口、滚动范围、最终几何、粘性/固定组合、滚轮与限制
- [x] 6.2 更新 `docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表至 `1.10` 与 `docs/verification.md`，记录实际验证证据并明确滚动条、惯性、分轴溢出、完整 CSS 滚动与增量布局仍未实现
- [x] 6.3 首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 ECC 代码审查与 `security-review` 并解决全部发现
- [x] 6.4 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks`、`cargo run -p rgui-vertical-slice -- --backend both`、`cargo metadata --no-deps --format-version 1`、`openspec validate layout-scroll-container-foundation --strict --no-interactive` 与 `git diff --check` 并记录结果
- [x] 6.5 在交付门禁前完成一致性复核，更新任务清单、验证证据与审查记录，通过后再同步规格与归档
