# Tasks

## 1. 有效 transform 判定与层叠上下文

- [x] 1.1 在布局内部读取原始 `Style.transform.is_some()`，向子树传递最近有效 `transform` 祖先信息，不以 `LayoutNode.translate == (0, 0)` 推断存在性
- [x] 1.2 保持根节点始终建立层叠上下文，使非根节点在显式整数 `z_index` 或有效 `transform` 时建立上下文，并公开兼容的 `stacking_context` 元数据
- [x] 1.3 修正 `apply_stacking_order`，让 `Auto` 上下文作为原子边界，内部负/正常/正后代不逃逸到外层排序，同时保留源树先序与既有整数排序
- [x] 1.4 增加显式 `translate(0, 0)`、合法非零平移、`Auto` 与整数 `z-index` 组合的层叠上下文/原子性测试

## 2. 包含块与最终视觉/裁剪

- [x] 2.1 将绝对包含块候选扩展为最近 `Position != Static` 或有效 `transform` 祖先，仍取 `content_box`，不使节点自身成为自身包含块
- [x] 2.2 为固定节点选择最近有效 `transform` 祖先的 `content_box`；无有效候选时维持目标视口包含块和既有固定隔离规则，并支持根/节点自身作为后代候选
- [x] 2.3 在有有效 `transform` 祖先时让固定节点按路径累计视觉位移与祖先裁剪；无候选时保留固定边界重置，正确处理嵌套固定和节点自身平移
- [x] 2.4 确保有效 `transform` 不改变正常流、尺寸、flex、margin、padding、树关系、`source_path`、`z_index`、滚动范围/偏移和粘性求解输入
- [x] 2.5 让最终 `border_box`/`content_box`/`clip_rect`/`visible` 与 `stacking_order` 一致驱动显示列表和命中测试，覆盖 `Auto` 层叠上下文内可见性与裁剪

## 3. 测试矩阵与质量门禁

- [x] 3.1 增加有效 `transform` 判定与零平移差异测试，验证 `None`/`Translate(0,0)` 的 `stacking_context`、包含块和排序差异
- [x] 3.2 增加绝对/固定包含块测试，覆盖最近 `transform` 祖先 `content_box`、无候选视口回退、根/自身候选、嵌套固定和 `Position` 组合
- [x] 3.3 增加层叠原子性、固定/绝对、溢出裁剪、滚动、粘性、相对定位组合及显示/命中一致性测试
- [x] 3.4 增加非有限/极值、重复布局确定性、缺省基线兼容与 CPU/GPU 同 `DisplayList` 一致性测试
- [x] 3.5 首次修改 Rust 源前加载 ECC `rust-patterns` 与 `rust-testing`；实现后完成 `security-review`、代码审查并解决发现

## 4. 文档与交付证据

- [x] 4.1 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（6.1/6.4 与成熟度/版本表）与 `docs/verification.md` 至版本 `1.14`
- [x] 4.2 文档明确 `None` 与 `translate(0,0)` 差异、`Auto` 原子上下文、绝对/固定 `content_box` 候选、固定条件隔离与尚不支持的 transform 能力
- [x] 4.3 执行项目格式、静态分析、测试、双后端、元数据、OpenSpec strict 校验与 `git diff --check`，记录真实命令、结果和输出证据
