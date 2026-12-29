# layout-tree-foundation Specification

## Purpose

修订布局树统一表达有效裁剪、可见性与层叠顺序的契约：保留视口与隐藏祖先裁剪规则，同时让 `stacking_order` 在缺省无 `z-index` 时保持建树先序，并在存在显式整数 `z-index` 时按层叠上下文分组稳定排序。

## MODIFIED Requirements

### Requirement: 有效裁剪、可见性与层叠顺序由布局树统一表达

系统 SHALL 为每个布局节点计算有限、宽高非负的 `clip_rect`，其值 SHALL 为目标视口与全部 `Overflow::Hidden` 祖先边框盒的有效交集；无正面积交集时 SHALL 归一化为确定空矩形。节点 SHALL 仅在边框盒与有效裁剪区域均有正面积且正面积相交时可见。系统 SHALL 为每个节点分配唯一、确定的 `stacking_order`：当不存在显式整数 `z-index` 时，顺序 SHALL 保持根先于子、同父靠后的子节点顺序更大的建树先序；当存在显式整数 `z-index` 时，顺序 SHALL 按 `layout-stacking-contexts` 规格的根与显式整数层叠上下文、负/正常/正分组、同值先序及子上下文原子规则计算。`z-index` SHALL NOT 改变任何节点的有效裁剪、可见性或布局几何。

#### Scenario: 视口外节点不可见
- **WHEN** 节点边框盒完全位于目标视口之外、宽高为零，或其有效裁剪区域没有正面积
- **THEN** 该节点在布局树中保留来源关系和完整布局几何，但 `visible` 为 `false`，不生成绘制命令且不参与命中

#### Scenario: 部分越界节点保持完整几何并使用视口裁剪
- **WHEN** 节点一部分位于目标视口内、一部分位于视口外，且路径上没有隐藏祖先
- **THEN** 节点 `visible` 为 `true`，`border_box` 保留完整布局矩形，`clip_rect` 为视口矩形，绘制命令携带同一裁剪区域，命中判定同时检查节点边框盒与裁剪区域

#### Scenario: 隐藏祖先裁剪后代而不裁剪自身
- **WHEN** 可见节点设置 `overflow: hidden` 且其边框盒位于继承的裁剪区域内，其后代覆盖边框盒内外
- **THEN** 该节点自身保持 `visible`、可使用继承的 `clip_rect` 绘制与命中；后代 `clip_rect` 被限制为继承裁剪与该节点边框盒的有效交集，交集外后代不可见且不命中

#### Scenario: 嵌套隐藏祖先产生逐层交集或空裁剪
- **WHEN** 节点路径上存在多个隐藏祖先，或任一隐藏祖先边框盒与继承裁剪仅在边界接触、零面积或不相交
- **THEN** 有效裁剪区为全部正面积交集的逐层结果；无正面积交集时为确定的有限零宽高矩形，节点不可见，布局几何与父子关系保持不变

#### Scenario: 重叠节点的顺序确定
- **WHEN** 父节点与其子节点重叠，或同一父节点下两个兄弟节点重叠，且视图不存在显式整数 `z-index`
- **THEN** 子节点的 `stacking_order` 大于父节点，靠后的兄弟节点 `stacking_order` 大于靠前的兄弟节点，绘制按顺序升序执行，命中按顺序降序检查

#### Scenario: 显式整数 z-index 参与层叠排序但保留裁剪与可见性
- **WHEN** 根节点下包含重叠的 `Auto`、`Integer(-1)` 与 `Integer(1)` 子节点，且其中一个节点被隐藏祖先部分裁剪
- **THEN** 最终 `stacking_order` 按负整数、正常流、正整数分组确定，高 `z-index` 不越过隐藏祖先裁剪，所有节点仍按原裁剪规则决定 `visible`、绘制区域与命中资格
