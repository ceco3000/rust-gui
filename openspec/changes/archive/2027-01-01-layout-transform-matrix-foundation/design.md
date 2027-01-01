# Design

## Context

版本 `1.18` 的最终视觉真值由局部未缩放几何、单函数或有序 `TransformList` 自身变换、祖先 `parent ∘ own` 仿射链、精确凸多边形与保守 AABB 组成。`Affine2D` 已公开 `a/b/c/d/tx/ty` 六个字段，并用 `f64` 中间精度实现 `map_point`、`after`、`inverse`、相对奇异阈值与有限钳制；`ConvexPolygon` 已提供精确凸裁剪、反向命中与局部空间 SDF。布局、滚动、粘性、相对定位与未缩放包含块求解不读取最终仿射。

因此 `matrix(...)` 不应新建一条几何或渲染路径，而应作为现有二维仿射函数集合中的第六种受限值：公开模型直接携带与 `Affine2D` 同名的六个分量，在布局阶段映射为单一 `Affine2D`，然后完整复用有序组合、单一原点、祖先传播、精确裁剪、显示列表与双后端管线。宏侧继续在编译期解析静态字符串，只接受严格规则内的六个十进制分量，不引入运行期 CSS 解析器。

## Goals / Non-Goals

**Goals:**

- 在 `Transform` 与 `TransformFunction` 中新增 `Matrix { a, b, c, d, tx, ty }`，保持既有变体、字段、派生与 `Style.transform: Option<Transform>` 不变。
- 让 `style!` 编译期接受单个或列表项 `matrix(a, b, c, d, tx, ty)`，严格要求六个有限十进制参数，并对全部非法语法给出含 `transform`/`matrix` 语境的编译诊断。
- 锁定矩阵字段公式与组合规则：`x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`；列表仍为 `F1 ∘ ... ∘ Fn`，`matrix` 是普通仿射项；单个矩阵和完整列表均只应用一次 `transform-origin`。
- 保留 `LayoutNode.transform_list` 顺序和显式单位矩阵存在性，明确单矩阵及多函数旧标量字段全部回退默认值，且不写回布局或包含块求解。
- 复用既有奇异阈值、有限输出、精确多边形、保守 AABB、逆仿射命中与局部 SDF，不新增后端字段或分支。
- 保持零新增依赖、`unsafe_code = "deny"`、有限确定结果与 1.18 全量回归。

**Non-Goals:**

- 不实现 `matrix3d`、三维变换、透视、`perspective(...)`、`translate3d`、`scale3d`、`rotate3d` 或其他三维函数。
- 不支持百分比参数、`px`/`deg` 等任何单位、`calc()`、变量、表达式、科学计数法、非有限字面量、注释、转义函数名或运行期动态矩阵字符串。
- 不实现 `clip-path`、动画、过渡、完整 CSS transform 引擎或独立运行期样式/几何解析器。
- 不改变单函数 translate/scale/rotate/skew 的数值与视觉语义，不重命名既有 `Transform` 变体，不改变 `Style.transform` 级联替换语义。
- 不引入文本/字形变换、grid、文本测量、增量布局、滚动条、IME、原生窗口、pointer capture 或完整无障碍。
- 不新增 crate/第三方依赖、反向或循环依赖、`unsafe`、JIT 或 tracing GC。

## Decisions

### 1. 公开矩阵模型与归一化

在 `rgui-lang` 的公开枚举中新增矩阵变体，并随现有模型一起重导出：

```rust
pub enum Transform {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
    Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 },
    List(TransformList),
}

pub enum TransformFunction {
    Translate { x: f32, y: f32 },
    Scale { x: f32, y: f32 },
    Rotate { degrees: f32 },
    Skew { x_degrees: f32, y_degrees: f32 },
    Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 },
}
```

`Transform`、`TransformFunction` 与 `TransformList` 保持 `Debug + Clone + Copy + PartialEq`。字段名直接对应现有 `Affine2D`，积分顺序固定为：

- `a` 为 x 基向量的 x 分量，`b` 为 x 基向量的 y 分量；
- `c` 为 y 基向量的 x 分量，`d` 为 y 基向量的 y 分量；
- `tx`/`ty` 为仿射平移；
- 映射公式为 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`。

矩阵分量归一规则与现有 `Affine2D` 常量语义一致：有限分量按 `±(f32::MAX / 4.0)` 钳制，负零归正零；非有限时 `a`/`d` 回退 `1.0`、`b`/`c`/`tx`/`ty` 回退 `0.0`。这样逐分量缺失/非法退化为单位矩阵对应位置，避免一个非法项产生 `NaN` 传播。`TransformList::new` 在保存 `TransformFunction::Matrix` 前执行该归一；直接构造的 `Transform::Matrix` 在布局归一化阶段执行相同归一。归一不计算行列式、不折叠单位矩阵、不删除显式函数。

新增矩阵变体是对下游穷尽匹配的 additive 变化；workspace 内全部匹配同步补齐 `Matrix` 分支。既有四个变体名称、字段与 `List` 保持兼容，`Style.transform` 仍为 `Option<Transform>`。

### 2. 编译期 matrix 语法与诊断

`style!` 继续要求 `transform` 为静态字符串，顶层沿用 1.18 的空白分隔列表扫描，并将 `matrix` 加入允许函数名。每个函数名必须严格小写且与左括号紧邻；函数之间的分隔规则不变：至少一个 ASCII 空白，禁止逗号、分号、相邻括号或空项。

单矩阵参数规则：

- 形式严格为 `matrix(a, b, c, d, tx, ty)`；
- 恰好 6 个逗号分隔参数，顺序固定为 `a, b, c, d, tx, ty`；
- 每个参数去外围 ASCII 空白后必须非空，允许一个可选 `+`/`-`，其余字符只能为 ASCII 数字和至多一个小数点，且至少含一个数字；
- 每个参数必须解析为有限 `f32`，负零在生成字面量前归一为 `0.0`；
- 参数不带任何单位，不接受 `px`、`deg`、`%`、`rad`、`turn` 等后缀；`tx`/`ty` 数值直接作为本地坐标平移量；
- 拒绝空参数、缺失/额外逗号、少于或多于 6 个参数、额外 token、嵌套/未闭合/多余括号、`calc()`、科学计数法、`NaN`/`inf`、大小写错误、`matrix3d` 以及列表中第 9 个函数。

宏内部新增 `TransformSpec::Matrix { a, b, c, d, tx, ty }`。当整个 `transform` 只有这一个函数时展开 `Transform::Matrix { ... }`；当它位于 2 至 8 项列表中时按原位置展开 `TransformFunction::Matrix { ... }`，再由 `TransformList::new(&[...])` 构造。所有编译失败均由过程宏在源码 span 返回 `syn::Error`，消息含 `transform` 与 `matrix` 或列表分隔原因，不生成运行期解析或降级值。

### 3. 矩阵仿射、列表顺序与原点

`rgui-lang` 将规范化的矩阵函数映射为：

```rust
Affine2D { a, b, c, d, tx, ty }
```

`transform_list_affine` 从 `Affine2D::IDENTITY` 开始按列表顺序执行 `acc = acc.after(function)`，因此 `F1 F2 ... Fn` 仍严格等于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右侧函数先作用于点。矩阵在列表中不享有特殊位置：例如 `translate(10, 0) matrix(...)` 等于 `translate ∘ matrix`，而 `matrix(...) translate(10, 0)` 等于 `matrix ∘ translate`，二者在矩阵含旋转/缩放/切变时通常不同。

自身视觉仿射继续以缺省本地未缩放边框盒中心或显式有限本地坐标作为原点：

- 单个 `Transform::Translate` 保持现有直接平移等价路径；
- 单个 `Transform::Matrix` MUST 进入一般路径，计算 `M_own = T(origin) ∘ M_matrix ∘ T(-origin)`；
- `Transform::List` 无论是否只含一项，均先求 `M_list`，再对整个列表应用一次 `T(origin) ∘ M_list ∘ T(-origin)`；
- 祖先传播继续严格为 `local_to_final = parent ∘ own`。

显式单位矩阵、零矩阵或含单位矩阵的列表都保持原始 `Style.transform.is_some()` 与列表项存在性，不因矩阵值退化为缺省变换。

### 4. 节点元数据与布局/包含块隔离

`LayoutNode.transform_list` 继续记录仅自身规范化函数列表，不累计祖先。缺省 transform 为 `None`；单个旧函数变为单元素 `Some`；单个 `matrix(...)` 为单元素 `Some(TransformList[Matrix])`；列表中的矩阵项保持原位置与顺序。旧标量字段投影规则：

- 仅单函数 `Translate`/`Scale`/`Rotate`/`Skew` 时沿用 1.18 对应字段记录；
- 单个 `Transform::Matrix` 以及所有 `Transform::List`（包括程序化单元素列表）时，`translate`、`scale`、`rotate`、`skew_x_degrees`、`skew_y_degrees` 全部回退默认值 `(0, 0)`、`(1, 1)`、`0.0`、`0.0`、`0.0`，不得从矩阵分量反推。

有效 transform、原子层叠上下文与绝对/固定包含块候选仍仅由原始 `Style.transform.is_some()` 等既定条件判定，不读取矩阵值、行列式或最终仿射。单位矩阵与零矩阵均保留存在性。布局、flex、尺寸、margin/padding、滚动范围/偏移、粘性、相对偏移、固定边界和未缩放包含块 MUST NOT 读取矩阵分量、列表顺序、原点或最终仿射；仅最终显示、裁剪、命中与交互阶段消费最终几何。

### 5. 非奇异几何、奇异降级与双后端

非奇异矩阵沿用精确凸几何真值：`border_polygon`/`content_polygon` 是本地矩形经 `local_to_final` 映射的精确凸多边形，`clip_polygon` 是视口与有效祖先裁剪多边形的精确凸交集，`clip_rect`/`border_box`/`content_box` 仅为保守 AABB。`overflow-clip-margin` 在本地扩展后随完整变换映射。`hit_test` 继续按 `stacking_order` 逆序执行“精确 `clip_polygon` → `local_to_final.inverse()` → 本地边框盒”，不把 AABB 当作可见或命中范围。

当矩阵自身 `ad - bc = 0`、行列式落入既有相对奇异阈值、分量组合映射溢出、非有限或最终几何退化时，`Affine2D::inverse()` 返回 `None`，节点公开几何保持有限确定、`visible = false`、显示列表跳过命令且命中不可达。列表中的奇异矩阵、矩阵与其他函数组合后的奇异矩阵、与祖先矩阵组合后的奇异最终仿射均按同一规则处理，不 panic，重复布局逐项一致。

显示命令继续携带局部矩形与单一最终 `Affine2D`；圆角与描边定义在局部空间，通过既有逆仿射局部 SDF 随矩阵旋转、切变、缩放或反射变形。CPU/GPU 消费同一 `DisplayList`、同一逆仿射与全部凸半平面；GPU scissor 只是保守优化，不截断精确 `clip_polygon`。不新增 GPU uniform/storage 字段、shader 分支、矩阵上传格式或后端特定几何。

### 6. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `euclid` | MPL-2.0 | Servo 生态长期活跃，几何类型使用面广 | 通用变换类型不能直接承载现有 `Affine2D` 字段、有限钳制、相对奇异阈值与布局/裁剪契约，仍需适配并新增依赖审计 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，二维几何库广泛使用 | 含曲线与路径体系；本轮不需要路径引擎，替换现有仿射会扩大 API 与依赖面 | 不引入 |
| `glam` | MIT OR Apache-2.0 OR Zlib | 图形/游戏生态活跃，SIMD 矩阵使用广 | 通用 SIMD 矩阵不匹配当前 `f64` 中间精度、有限钳制、负零归一与精确凸裁剪语义 | 不引入 |
| `nalgebra` | Apache-2.0 | 成熟线性代数库，泛型矩阵使用广 | 通用矩阵能力远超 2×3 仿射需求，编译成本与契约适配不划算 | 不引入 |
| `cssparser` | MPL-2.0 | Servo 生态成熟，运行期 CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线直接冲突 | 不引入 |

项目已有 `Affine2D`、精确凸裁剪与过程宏编译期解析器。本轮只需在两个公开枚举中增加矩阵变体、复用现有归一化/仿射/裁剪路径，并在宏侧扩展一个固定六参数的编译期 parser；自研范围小、无 `unsafe`、无新依赖，能直接满足 workspace 约束与许可证审计。因此继续自研组合层，不引入上述库。

### 7. 测试迁移与版本证据

- API 单元测试覆盖 `Transform::Matrix`/`TransformFunction::Matrix` 字段、`Copy`/`PartialEq`、单矩阵与含矩阵 1/2/8 项列表、第 9 项拒绝、单位/零矩阵显式存在、分量归一、负零、极端值、旧四函数兼容与穷尽匹配迁移。
- 编译期测试覆盖 `matrix(1, 0, 0, 1, 10, -4.5)` 单函数、不同 ASCII 空白、矩阵位于列表首/中/尾、8 项上限、混合旧函数、重复声明整体替换，以及错误参数数量、空项、逗号、括号、单位、百分比、`calc()`、指数、非有限值、错误大小写、`matrix3d`、额外 token 与第 9 项拒绝矩阵；断言诊断含 `transform` 与 `matrix` 语境。
- 几何与布局测试覆盖 `matrix` 映射公式、`translate` 与矩阵两种顺序差异、原点单次应用、含矩阵列表祖先的 `parent ∘ own`、负行列式反射、非均匀缩放/切变、单位/零矩阵上下文与包含块候选、旧字段默认投影及 layout 输入快照不变。
- 奇异与退化测试覆盖零行列式、近奇异阈值、极端分量映射溢出、列表组合奇异、祖先组合奇异及零视口/裁剪退化；断言不可逆、不可见、无命令、不可命中、结果有限且重复布局确定。
- 视觉/交互测试证明非奇异矩阵的精确凸多边形、精确裁剪、保守 AABB、逆仿射命中、局部圆角/描边随矩阵变形，以及 CPU/GPU 在既有容差内一致；1.18 全量回归保持。
- 验证通过后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.19`，记录真实命令结果、夹具迁移、成熟库评估与剩余非目标。

## Risks / Trade-offs

- [矩阵字段顺序容易与视觉操作混淆] -> 公开字段直接沿用 `Affine2D` 与公式 `x' = a*x + c*y + tx`，测试同时断言六分量映射与列表顺序，不引入转置或列主序歧义。
- [单个矩阵被误当作纯平移从而忽略原点] -> 明确只对 `Transform::Translate` 保留直接平移路径，矩阵始终执行 `T(origin) ∘ M ∘ T(-origin)`，并设显式预期矩阵回归。
- [非有限矩阵分量产生 `NaN` 传播] -> `a/d` 回退 `1.0`、其余回退 `0.0`，有限值统一钳制并归正零，布局前再次归一化，保证公开结果有限确定。
- [奇异矩阵导致调用链 panic 或错误可见/命中] -> 统一依赖 `Affine2D::inverse()` 的相对奇异阈值与节点不可见/无命令/不可命中不变量，不新增另一套判定。
- [编辑枚举影响下游穷尽匹配] -> 明确记录 additive 迁移，workspace 内同步处理全部匹配分支并保留旧变体字段与派生。
- [GPU 另写矩阵路径造成漂移] -> 布局阶段只输出一个最终 `Affine2D`，CPU/GPU 与命中继续消费同一显示契约，不改变 uniform/storage 或 shader 布局。
