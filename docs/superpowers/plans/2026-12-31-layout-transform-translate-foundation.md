# 静态 2D transform translate 基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 必须按本计划逐任务执行 TDD：先写失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实结果。未获得 `plan_approved` 前不得修改实现文件；获批后只执行本计划，不得模拟批准、不得改写已批准规格，也不得跳过任何人工门禁。

**Goal:** 在现有样式、编译期 `style!` 宏、正常流、相对/绝对/固定/粘性定位、滚动、裁剪、层叠、显示列表、命中测试与 CPU/GPU 离屏渲染基础上，交付受限静态 `transform: translate(...)` 基础闭环：公开 `Transform`、`Style.transform` 与 `LayoutNode.translate`，实现编译期语法与诊断、最终视觉平移累计、固定边界重置、裁剪/显示/命中统一消费、数值安全、双后端一致性及版本 `1.13` 文档证据。

**Architecture:** `rgui-lang/src/style.rs` 定义公开 `Transform::Translate { x, y }`、`Style.transform` 与独立级联，由 `rgui-lang/src/lib.rs` 根模块重导出。`rgui-macros/src/css.rs` 只在编译期识别精确小写 `transform: translate(...)` 一/两参数语法，直接展开为公开枚举字面量，不增加运行期解析器。`rgui-lang/src/layout.rs` 在样式归一化时保存节点的自身 `LayoutNode.translate`，正常流、绝对包含块、滚动范围与粘性求解继续只读未平移输入；唯一视觉阶段按既有滚动基底、相对位移、粘性位移、祖先与自身 `translate` 计算最终 `border_box`/`content_box`，在固定节点入口重置祖先视觉累计与裁剪基准，再写出唯一公开 `clip_rect`、`visible` 与确定性 `stacking_order`。`display_list` 与 `hit_test` 继续只消费最终树字段，不重新解析 transform 或重算几何。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-runtime`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；使用单元测试、集成测试、`trybuild` 编译失败测试与 CPU/GPU 离屏渲染。不新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT、动态解释器或 tracing GC。

**Spec:** `openspec/changes/layout-transform-translate-foundation/proposal.md`、`design.md`、`tasks.md`、`specs/layout-transform-translate/spec.md` 及该变更下全部 delta specs；对应 OpenSpec 能力变更 `layout-transform-translate-foundation`。

**Route:** `T2 | OpenSpec + Superpowers + ECC`

## Global Constraints

- `plan_approved` 前只允许修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、测试、宏、`Cargo.toml`、实现文档或 `.codex/`。
- 不修改已批准的 `proposal.md`、`design.md`、`specs/**/spec.md` 或验收标准；实现若与已批准规格冲突，立即停止并走规格重新确认，不得用代码静默覆盖契约。
- 首次编辑任一 Rust 源文件前，必须先加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后加载 ECC `security-review` 并审查数值归一化、固定隔离、无 `unsafe`、无运行期解析器、无新增依赖或反向依赖边，再完成代码审查。
- 公开 API 必须精确为：`#[derive(Debug, Clone, Copy, PartialEq)] pub enum Transform { Translate { x: f32, y: f32 } }`，由 `rgui_lang` 根模块重导出；`Style.transform: Option<Transform>` 缺省 `None`，保持 `Default + Clone + PartialEq` 与全部既有字段语义；`Style::apply_over` 对 `transform` 独立执行 `self.transform = other.transform.or(self.transform)`。
- `LayoutNode.translate: Point` 必须公开，缺省 `(0.0, 0.0)`，只保存节点自身归一化后的平移贡献，不包含祖先累计、滚动、相对定位或粘性位移；既有公开布局字段、入口签名、单 `Rect` 型 `clip_rect` 与节点关系保持不变。
- `style!` 大小写敏感地只接受精确小写 `translate(` 的一/两参数形式：可选 `+`/`-`、至少一个 ASCII 数字、至多一个小数点、可选小写 `px` 后缀；裸数字按像素，参数周围允许 ASCII 空白，单参数令 `y = 0.0`，重复声明取最后一次，`-0.0` 归一化为 `0.0`。函数名与 `(` 间不得有空白；数字与单位间、符号与数字间不得有空白。
- 宏必须拒绝 `rotate`、`scale`、`skew`、`transform-origin`、多函数列表、`none`、百分比、`calc(...)`、表达式、科学计数法、`NaN`、`infinite`、超出 `f32`、错误大小写、非法空白、空参数、额外逗号或 token、畸形括号；每条诊断必须包含 `transform` 属性语境且不得生成可执行规则。
- `translate` 只进入最终视觉阶段，累计顺序固定为祖先滚动、相对定位位移、粘性视觉位移、祖先与自身 `translate`；父 `translate` 向所有非固定后代传播并嵌套累计，`Absolute` 非固定后代累计但绝对包含块、inset、自动尺寸、margin 与百分比求解不变，滚动范围、滚动偏移、滚动身份、粘性求解输入与层叠元数据不变。
- 进入 `Position::Fixed` 时重置祖先滚动、相对定位、粘性视觉位移、继承 `translate` 与继承裁剪基准；固定节点继续以目标视口为包含块与裁剪基准，保留固定节点自身 `translate` 及其对内部非固定后代的传播；嵌套固定再次重置，不继承外层固定节点 `translate`。
- `translate` 更新最终 `border_box` 与 `content_box`；最终边框盒裁剪非固定后代，固定子树逃逸祖先裁剪；`clip_rect` 仍为唯一公开裁剪几何；`display_list`/`hit_test` 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order`，不得重新解析样式或重算定位/滚动/裁剪；移出有效区域不可见不可命中，移回恢复。
- 程序化 `NaN`、正负无穷经 `normalize_signed` 归零，有限极值钳制到 `±MAX_LAYOUT_EXTENT`，累计与坐标换算使用 `f64` 中间精度；公开坐标有限、`-0.0` 归一化为 `0.0`、宽高非负、`content_box` 不越出 `border_box`，零视口、极端嵌套、重复布局与 CPU/GPU 双后端均确定安全。
- 不实现 `rotate`、`scale`、`skew`、`transform-origin`、多函数列表、百分比、`calc`、完整 CSS transform 包含块/层叠上下文、`clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、grid、文本测量、增量布局、原生窗口、IME、pointer capture 或完整无障碍。
- 本计划不自动执行 `git commit`、创建分支、推送、同步规格或归档；只有用户明确要求时才能执行这些动作。每个复选框只有在对应实现与验证实际通过后才能改为 `[x]`。

## File Structure

- Modify `rgui-lang/src/style.rs`：定义 `Transform`，新增 `Style.transform`，扩展 `Style::apply_over`。
- Modify `rgui-lang/src/lib.rs`：在根模块重导出 `Transform`。
- Modify `rgui-macros/src/css.rs`：新增内部 `TransformSpec`、`StyleSpec.transform`、`transform` 声明解析、参数语法校验、属性语境诊断与字面量展开。
- Modify `rgui-lang/src/layout.rs`：新增 `LayoutNode.translate`、归一化样式与视觉元数据中的 `translate`，在 `apply_visual_geometry` 中累计并处理固定边界、裁剪与可见性，保持查询层只读最终字段。
- Create `rgui-lang/tests/style_transform.rs`：公开类型、默认值、特征、独立级联与既有样式兼容测试。
- Modify `rgui-lang/tests/style_macro.rs`：合法 `transform` 展开与重复声明测试（也可将宏展开断言集中在新建的 `style_transform_macro.rs`）。
- Create `rgui-lang/tests/ui/pass/style_transform_valid.rs` 与 `rgui-lang/tests/ui/fail/style_transform_*.rs`、对应 `.stderr`：编译期合法/非法语法矩阵。
- Create `rgui-lang/tests/layout_transform_translate.rs`：正常流不变量、祖先传播、嵌套累计、相对/绝对/粘性/滚动组合与固定隔离。
- Create `rgui-lang/tests/layout_transform_clipping.rs`：平移后盒更新、裁剪、可见性、显示列表、命中、层叠与移出/移回。
- Create `rgui-lang/tests/layout_transform_numeric.rs`：非有限值、极端值、负零、零视口、极端嵌套、重复布局确定性与几何安全检查。
- Create `apps/rgui-vertical-slice/tests/transform_translate.rs`：CPU/GPU 消费同一 `DisplayList` 的像素与几何一致性场景。
- Modify `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`：记录 `1.13`、受限静态 translate 语义、验证证据与剩余非目标。
- Create `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-review.md` 与 `-consistency.md`：ECC 审查、安全审查、完整性与交付前一致性证据。

---

## Task 1：公开 `Transform`、`Style.transform` 与独立级联

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Create: `rgui-lang/tests/style_transform.rs`

**Interfaces:**
- Consumes: 现有 `Style`、`Style::default`、`Style::apply_over`、`StyleSheet::merge/resolve` 与 `rgui-lang/src/lib.rs` 根重导出。
- Produces: `pub enum Transform { Translate { x: f32, y: f32 } }`（`Debug + Clone + Copy + PartialEq`）、`Style.transform: Option<Transform>`、`other.transform.or(self.transform)` 独立级联及 `rgui_lang::Transform` 根路径可导入。

- [x] **Step 1: 先写公开 API 与级联失败测试**

创建 `rgui-lang/tests/style_transform.rs`：

```rust
use rgui_lang::{Style, StyleQuery, StyleRule, StyleSheet, Tag, Transform};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: rgui_lang::Selector {
            segments: vec![vec![rgui_lang::SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn transform_is_public_reexported_and_has_required_traits() {
    assert_transform_traits::<Transform>();
    let value = Transform::Translate { x: 12.0, y: -4.5 };
    let copied = value;
    assert_eq!(value, copied);
    assert_eq!(format!("{value:?}"), "Translate { x: 12.0, y: -4.5 }");
    match value {
        Transform::Translate { x, y } => {
            assert_eq!(x, 12.0);
            assert_eq!(y, -4.5);
        }
    }
    assert_eq!(Style::default().transform, None);
}

#[test]
fn transform_cascades_independently_and_preserves_other_fields() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override", "empty"],
        ancestors: &[],
    };
    let base = StyleSheet::new(vec![class_rule(
        "base",
        Style {
            width: Some(rgui_lang::Length::Px(120.0)),
            padding: Some(8.0),
            position: Some(rgui_lang::Position::Relative),
            transform: Some(Transform::Translate { x: 8.0, y: -2.0 }),
            ..Style::default()
        },
    )]);
    let override_sheet = StyleSheet::new(vec![
        class_rule(
            "override",
            Style {
                transform: Some(Transform::Translate { x: -5.0, y: 3.0 }),
                ..Style::default()
            },
        ),
        class_rule("empty", Style::default()),
    ]);
    let resolved = StyleSheet::merge([base, override_sheet]).resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Translate { x: -5.0, y: 3.0 })
    );
    assert_eq!(resolved.width, Some(rgui_lang::Length::Px(120.0)));
    assert_eq!(resolved.padding, Some(8.0));
    assert_eq!(resolved.position, Some(rgui_lang::Position::Relative));
}

#[test]
fn none_transform_does_not_clear_existing_transform_in_lower_rule() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "empty"],
        ancestors: &[],
    };
    let base = StyleSheet::new(vec![class_rule(
        "base",
        Style {
            transform: Some(Transform::Translate { x: 1.0, y: 2.0 }),
            ..Style::default()
        },
    )]);
    let empty = StyleSheet::new(vec![class_rule("empty", Style::default())]);
    let resolved = StyleSheet::merge([base, empty]).resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Translate { x: 1.0, y: 2.0 })
    );
}
```

- [x] **Step 2: 运行测试确认按预期编译失败**

Run: `cargo test -p rgui-lang --test style_transform`

Expected: FAIL，编译器报告 `rgui_lang::Transform` 不存在，且 `Style` 缺少 `transform` 字段。

- [x] **Step 3: 做最小公开 API 实现**

在 `rgui-lang/src/style.rs` 的 `Position`/`Inset` 附近加入：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transform {
    Translate { x: f32, y: f32 },
}
```

在 `Style` 的 `left` 字段后加入：

```rust
pub transform: Option<Transform>,
```

在 `Style::apply_over` 的定位字段级联后加入独立分支，不改写其它字段：

```rust
self.transform = other.transform.or(self.transform);
```

在 `rgui-lang/src/lib.rs` 的 `pub use style::{...}` 列表中加入 `Transform`。

- [x] **Step 4: 复跑公开契约与既有样式测试**

Run: `cargo test -p rgui-lang --test style_transform`

Expected: PASS，根导入、构造、匹配、trait、缺省值、`Some` 覆盖与 `None` 保留全部通过。

Run: `cargo test -p rgui-lang --test style_model`

Expected: PASS，现有 `Style` 默认值、合并与解析不回归。

---

## Task 2：扩展 `style!` 编译期 translate 语法、展开与诊断

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Create: `rgui-lang/tests/style_transform_macro.rs`
- Create: `rgui-lang/tests/ui/pass/style_transform_valid.rs`
- Create: `rgui-lang/tests/ui/fail/style_transform_*.rs` 与对应 `.stderr`

**Interfaces:**
- Consumes: Task 1 的 `rgui_lang::Transform::Translate { x, y }` 与 `Style.transform`；既有 `CssParser::apply_declaration`、`parse_*` 辅助函数和 `expand_style`。
- Produces: `style!` 编译期解析精确小写 `translate(x[, y])`，输出 `::std::option::Option::Some(rgui_lang::Transform::Translate { x, y })`；所有非法声明在编译期失败且诊断含 `transform` 属性语境。

- [x] **Step 1: 先写合法展开与重复声明失败测试**

创建 `rgui-lang/tests/style_transform_macro.rs`：

```rust
use rgui_lang::{style, Transform};

#[test]
fn style_macro_expands_single_pair_signed_decimal_px_and_repeated_declarations() {
    let sheet = style! { "
        .pair { transform: translate(12px, -4.5px); }
        .single { transform: translate(12px); }
        .signed { transform: translate(+2, .5); }
        .zeros { transform: translate(007px, -0.0px); }
        .spaced { transform: translate( +2.5px , -3.25px ); }
        .repeat { transform: translate(1px, 2px); transform: translate(-7.5px, 9px); }
    " };
    let transforms: Vec<Option<Transform>> = sheet
        .rules()
        .iter()
        .map(|rule| rule.style.transform)
        .collect();
    assert_eq!(
        transforms,
        vec![
            Some(Transform::Translate { x: 12.0, y: -4.5 }),
            Some(Transform::Translate { x: 12.0, y: 0.0 }),
            Some(Transform::Translate { x: 2.0, y: 0.5 }),
            Some(Transform::Translate { x: 7.0, y: 0.0 }),
            Some(Transform::Translate { x: 2.5, y: -3.25 }),
            Some(Transform::Translate { x: -7.5, y: 9.0 }),
        ]
    );
}
```

创建 `rgui-lang/tests/ui/pass/style_transform_valid.rs`：

```rust
use rgui_lang::{style, Transform};

fn main() {
    let sheet = style! { ".target { transform: translate(12px, -4.5px); }" };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Translate { x: 12.0, y: -4.5 })
    );
}
```

- [x] **Step 2: 先加入非法声明编译失败夹具**

每个文件都使用同一最小结构，仅替换 `style!` 中的声明：

```rust
fn main() {
    let _ = rgui_lang::style! { ".bad { /* 下表中的 transform 声明 */ }" };
}
```

下表中的文件均创建于 `rgui-lang/tests/ui/fail/`，逐条验证规格要求的拒绝矩阵：

| 文件 | 宏内 transform 声明 |
|---|---|
| `style_transform_rotate.rs` | `transform: rotate(10deg);` |
| `style_transform_scale.rs` | `transform: scale(2);` |
| `style_transform_skew.rs` | `transform: skew(10deg);` |
| `style_transform_origin_property.rs` | `transform-origin: center;` |
| `style_transform_list.rs` | `transform: translate(1px, 2px) translate(3px, 4px);` |
| `style_transform_none.rs` | `transform: none;` |
| `style_transform_percent.rs` | `transform: translate(10%, 20%);` |
| `style_transform_calc.rs` | `transform: translate(calc(10px + 2px), 0px);` |
| `style_transform_expression.rs` | `transform: translate(10px * 2, 0px);` |
| `style_transform_scientific.rs` | `transform: translate(1e3px, 0px);` |
| `style_transform_nan.rs` | `transform: translate(NaN, 0px);` |
| `style_transform_infinite.rs` | `transform: translate(infinite, 0px);` |
| `style_transform_overflow.rs` | `transform: translate(340282366920938463463374607431768211456, 0px);` |
| `style_transform_uppercase.rs` | `transform: Translate(10px, 0px);` |
| `style_transform_function_space.rs` | `transform: translate (10px);` |
| `style_transform_number_unit_space.rs` | `transform: translate(10 px);` |
| `style_transform_sign_space.rs` | `transform: translate(+ 10px);` |
| `style_transform_empty_argument.rs` | `transform: translate();` |
| `style_transform_extra_comma.rs` | `transform: translate(1px, 2px, 3px);` |
| `style_transform_extra_token.rs` | `transform: translate(1px 2px);` |
| `style_transform_unclosed.rs` | `transform: translate(1px, 2px;` |

- [x] **Step 3: 运行测试确认合法测试与全部非法夹具按预期失败**

Run: `cargo test -p rgui-lang --test style_transform_macro`

Expected: FAIL，宏未识别 `transform` 属性或展开结构缺少该字段。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: 未实现的 `transform` 声明仍按“不支持属性”失败；在该失败输出确认每个夹具均产生包含 `transform` 的编译错误，随后进入实现。

- [x] **Step 4: 实现内部规格、解析与展开**

在 `rgui-macros/src/css.rs` 的 `StyleSpec` 增加：

```rust
transform: Option<TransformSpec>,
```

新增内部类型：

```rust
#[derive(Clone, Copy)]
struct TransformSpec {
    x: f32,
    y: f32,
}
```

在 `apply_declaration` 的 `left`/`position` 分支附近加入：

```rust
"transform" => style.transform = Some(self.parse_transform(value)?),
```

新增完整解析辅助函数，所有错误都带 `transform` 属性语境：

```rust
fn parse_transform(&self, value: &str) -> syn::Result<TransformSpec> {
    let trimmed = value.trim_matches(|character: char| character.is_ascii_whitespace());
    let Some(rest) = trimmed.strip_prefix("translate(") else {
        return Err(self.error(format!("不支持的 transform 值 '{value}'")));
    };
    let Some(body) = rest.strip_suffix(')') else {
        return Err(self.error(format!("非法 transform 语法 '{value}'")));
    };
    if body.contains(')') || body.contains('(') {
        return Err(self.error(format!("非法 transform 语法 '{value}'")));
    }
    let arguments: Vec<&str> = body.split(',').collect();
    if arguments.is_empty() || arguments.len() > 2 {
        return Err(self.error(format!("非法 transform 参数数量 '{value}'")));
    }
    let x = self.parse_translate_coordinate(arguments[0], value)?;
    let y = match arguments.get(1) {
        Some(argument) => self.parse_translate_coordinate(argument, value)?,
        None => 0.0,
    };
    Ok(TransformSpec { x, y })
}

fn parse_translate_coordinate(&self, raw: &str, full_value: &str) -> syn::Result<f32> {
    let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
    if trimmed.is_empty() {
        return Err(self.error(format!("非法 transform 参数 '{full_value}'")));
    }
    let numeric = trimmed.strip_suffix("px").unwrap_or(trimmed);
    let unsigned = numeric.strip_prefix(['+', '-']).unwrap_or(numeric);
    let valid = !unsigned.is_empty()
        && unsigned
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.')
        && unsigned.chars().filter(|character| *character == '.').count() <= 1
        && unsigned.chars().any(|character| character.is_ascii_digit());
    if !valid {
        return Err(self.error(format!("非法 transform 参数 '{trimmed}'")));
    }
    let parsed = numeric
        .parse::<f32>()
        .map_err(|_| self.error(format!("非法 transform 数值 '{trimmed}'")))?;
    if !parsed.is_finite() {
        return Err(self.error(format!("非法 transform 非有限值 '{trimmed}'")));
    }
    Ok(if parsed == 0.0 { 0.0 } else { parsed })
}
```

在 `expand_style` 中增加展开，并在 `Style` 字面量中加入 `transform: #transform,`：

```rust
let transform = expand_optional(style.transform.map(|transform| {
    let x = expand_float(transform.x);
    let y = expand_float(transform.y);
    quote! { rgui_lang::Transform::Translate { x: #x, y: #y } }
}));
```

- [x] **Step 5: 生成并锁定期望诊断，随后复跑全部宏测试**

Run: `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail`

检查生成的每个 `style_transform_*.stderr`：必须包含 `transform` 属性语境与对应声明错误，且不存在成功编译迹象；只提交真实生成的编译诊断内容，不手写宽松断言。

Run: `cargo test -p rgui-lang --test style_transform_macro`

Expected: PASS，全部合法格式、空白、符号、小数、裸数字、`px`、单/双参数、`-0.0` 归一化与重复声明通过。

Run: `cargo test -p rgui-lang --test compile_fail`

Expected: PASS，全部非法夹具编译失败且输出匹配已锁定 `.stderr`。

Run: `cargo test -p rgui-lang --test style_macro`

Expected: PASS，既有样式宏规则不回归。

---

## Task 3：`LayoutNode.translate`、最终视觉累计与定位/滚动/粘性/固定不变量

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Create: `rgui-lang/tests/layout_transform_translate.rs`

**Interfaces:**
- Consumes: Task 1 的 `Style.transform` 与 `Transform`；既有 `NormalizedStyle::from_style`、`compute_scrolled_base_borders`、`compute_scroll_metrics`、`compute_applied_scroll_offsets`、`precompute_sticky_displacements`、`apply_visual_geometry`、`LayoutNode` 与 `LayoutBuilder::append_node`。
- Produces: `LayoutNode.translate: Point` 自身归一化值；视觉阶段按 `scrolled_base + relative_offset + sticky + inherited translate + own translate` 计算最终几何，非固定后代累计祖先 translate，`Position::Fixed` 重置祖先累计并保留自身 translate；滚动与粘性求解输入不含 translate。

- [x] **Step 1: 先写嵌套传播、正常流不变量与 `LayoutNode.translate` 失败测试**

创建 `rgui-lang/tests/layout_transform_translate.rs`，先加入：

```rust
use std::collections::BTreeMap;

use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_point(actual: Point, expected: Point) {
    assert!((actual.x - expected.x).abs() <= 1e-3);
    assert!((actual.y - expected.y).abs() <= 1e-3);
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!((actual.x - expected.x).abs() <= 1e-3);
    assert!((actual.y - expected.y).abs() <= 1e-3);
    assert!((actual.width - expected.width).abs() <= 1e-3);
    assert!((actual.height - expected.height).abs() <= 1e-3);
}

#[test]
fn nested_translate_propagates_and_records_only_own_translate() {
    let base = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .a { width: 120px; height: 80px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .b { width: 90px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .c { width: 40px; height: 20px; flex-shrink: 0; }
        .sibling { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let shifted = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .a { width: 120px; height: 80px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(10px, 5px); }
        .b { width: 90px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-3px, 7px); }
        .c { width: 40px; height: 20px; flex-shrink: 0; transform: translate(4.5px, -2.5px); }
        .sibling { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="a" class="a">
                <Column id="b" class="b">
                    <Panel id="c" class="c" />
                </Column>
            </Column>
            <Panel id="sibling" class="sibling" />
        </Column>
    };
    let target = RenderTarget::new(200, 120);
    let baseline = compute_layout(&view_node, &base, target);
    let tree = compute_layout(&view_node, &shifted, target);

    assert_eq!(tree.nodes().len(), baseline.nodes().len());
    for id in ["root", "a", "b", "c", "sibling"] {
        let before = node_by_id(&baseline, id);
        let after = node_by_id(&tree, id);
        assert_eq!(after.id, before.id);
        assert_eq!(after.parent, before.parent);
        assert_eq!(after.children, before.children);
        assert_eq!(after.source_path, before.source_path);
        assert_eq!(after.position, before.position);
        assert_eq!(after.z_index, before.z_index);
        assert_eq!(after.stacking_context, before.stacking_context);
        assert_eq!(after.stacking_order, before.stacking_order);
        assert_eq!(after.border_box.width, before.border_box.width);
        assert_eq!(after.border_box.height, before.border_box.height);
    }

    assert_point(node_by_id(&tree, "root").translate, Point::new(0.0, 0.0));
    assert_point(node_by_id(&tree, "a").translate, Point::new(10.0, 5.0));
    assert_point(node_by_id(&tree, "b").translate, Point::new(-3.0, 7.0));
    assert_point(node_by_id(&tree, "c").translate, Point::new(4.5, -2.5));
    assert_rect(node_by_id(&tree, "a").border_box, Rect::new(10.0, 5.0, 120.0, 80.0));
    assert_rect(node_by_id(&tree, "b").border_box, Rect::new(7.0, 12.0, 90.0, 30.0));
    assert_rect(node_by_id(&tree, "c").border_box, Rect::new(11.5, 9.5, 40.0, 20.0));
    assert_rect(
        node_by_id(&tree, "sibling").border_box,
        node_by_id(&baseline, "sibling").border_box,
    );
}
```

- [x] **Step 2: 追加相对/绝对、滚动范围/偏移与粘性求解输入测试**

继续在 `layout_transform_translate.rs` 加入：

```rust
#[test]
fn absolute_and_relative_descendants_add_translate_without_changing_solution_inputs() {
    let style_sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .anchor { position: relative; left: 20px; top: 10px; width: 180px; height: 100px; flex-shrink: 0; transform: translate(25px, 15px); }
        .relative_child { position: relative; left: 12px; top: -4px; width: 40px; height: 20px; flex-shrink: 0; transform: translate(-2px, 6px); }
        .absolute_child { position: absolute; left: 30px; top: 20px; width: 50px; height: 24px; transform: translate(4px, -3px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative_child" class="relative_child" />
                <Panel id="absolute_child" class="absolute_child" />
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &style_sheet, RenderTarget::new(240, 160));
    let anchor = node_by_id(&tree, "anchor");
    let relative = node_by_id(&tree, "relative_child");
    let absolute = node_by_id(&tree, "absolute_child");

    assert_point(anchor.relative_offset, Point::new(20.0, 10.0));
    assert_point(relative.relative_offset, Point::new(12.0, -4.0));
    assert_point(absolute.relative_offset, Point::new(0.0, 0.0));
    assert_rect(anchor.border_box, Rect::new(45.0, 25.0, 180.0, 100.0));
    assert_rect(relative.border_box, Rect::new(75.0, 42.0, 40.0, 20.0));
    assert_rect(absolute.border_box, Rect::new(79.0, 42.0, 50.0, 24.0));
}

#[test]
fn scroll_range_and_requested_offset_exclude_translate_and_sticky_remains_additive() {
    let sheet = style! { "
        .root { width: 160px; height: 200px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 100px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .tall { width: 60px; height: 160px; flex-shrink: 0; transform: translate(0px, 300px); }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; transform: translate(5px, 7px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroll" class="scroll">
                <Panel id="tall" class="tall" />
                <Panel id="sticky" class="sticky" />
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(160, 200));
    let path = node_by_id(&tree, "scroll").source_path.clone();
    let requested = BTreeMap::from([(path.clone(), ScrollOffset { x: 0.0, y: 500.0 })]);
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(160, 200),
        &requested,
    );
    let applied = scrolled.applied_scroll_offset(&path).unwrap();
    assert!((applied.y - 80.0).abs() <= 1e-3);
    assert_eq!(node_by_id(&scrolled, "tall").translate, Point::new(0.0, 300.0));
    assert_eq!(node_by_id(&scrolled, "sticky").relative_offset, Point::new(0.0, 0.0));
    assert!(node_by_id(&scrolled, "sticky").border_box.x.is_finite());
    assert!(node_by_id(&scrolled, "sticky").border_box.y.is_finite());
}
```

这里的滚动范围为固定容器高度 `100` 与正常流内容底边 `160 + 20` 的差值 `80`；`tall` 的 `translate(0, 300)` 只进入最终视觉，不增加滚动范围。`sticky` 使用未平移输入求解，最终几何再叠加自身 `translate(5, 7)` 与祖先位移。

- [x] **Step 3: 追固定边界与嵌套固定失败测试**

继续加入：

```rust
#[test]
fn fixed_boundary_resets_ancestor_translate_and_nested_fixed_isolates_outer_translate() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 260px; height: 160px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(40px, 30px); }
        .fixed_main { position: fixed; left: 50px; top: 40px; width: 120px; height: 90px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; transform: translate(5px, -3px); }
        .fixed_child { width: 30px; height: 20px; flex-shrink: 0; transform: translate(2px, 1px); }
        .nested_fixed { position: fixed; left: 200px; top: 80px; width: 50px; height: 30px; transform: translate(-4px, 7px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Column id="fixed_main" class="fixed_main">
                    <Panel id="fixed_child" class="fixed_child" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Column>
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let fixed_main = node_by_id(&tree, "fixed_main");
    let fixed_child = node_by_id(&tree, "fixed_child");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_eq!(fixed_main.position, rgui_lang::Position::Fixed);
    assert_eq!(fixed_main.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_rect(fixed_main.border_box, Rect::new(55.0, 37.0, 120.0, 90.0));
    assert_rect(fixed_child.border_box, Rect::new(57.0, 38.0, 30.0, 20.0));
    assert_rect(nested_fixed.border_box, Rect::new(196.0, 87.0, 50.0, 30.0));
    assert_eq!(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_point(fixed_main.translate, Point::new(5.0, -3.0));
    assert_point(nested_fixed.translate, Point::new(-4.0, 7.0));
}
```

- [x] **Step 4: 运行布局测试确认按预期失败**

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: FAIL，`LayoutNode` 缺少 `translate` 字段，且平移未进入最终视觉几何。

- [x] **Step 5: 实现归一化字段与唯一视觉累计阶段**

在 `rgui-lang/src/layout.rs` 导入 `Transform`，增加归一化 helper，并让 `-0.0` 归零：

```rust
fn normalize_signed(value: f32) -> f32 {
    if value.is_finite() {
        let clamped = value.clamp(-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT);
        if clamped == 0.0 { 0.0 } else { clamped }
    } else {
        0.0
    }
}

fn normalize_transform(value: Option<Transform>) -> Point {
    match value {
        Some(Transform::Translate { x, y }) => Point::new(normalize_signed(x), normalize_signed(y)),
        None => Point::new(0.0, 0.0),
    }
}
```

在 `NormalizedStyle` 增加 `translate: Point`，在 `NormalizedStyle::from_style` 中设置 `translate: normalize_transform(style.transform)`。

在 `LayoutNode` 的 `relative_offset` 后加入 `pub translate: Point,`；在 `NodeVisualMeta` 增加 `translate: Point`；在 `LayoutBuilder::append_node` 以 `translate: norm.translate` 初始化节点，并把 `translate: norm.translate` 写入视觉元数据。`LayoutNode.translate` 始终只写节点自身归一化值。

在 `apply_visual_geometry` 中保留 `scrolled_base` 为滚动基底，并把累计改写为确定顺序：

```rust
let is_fixed = node.position == Position::Fixed;
let sticky = sticky_displacements.get(index).copied().unwrap_or_default();
let own_translate_x = f64::from(meta.translate.x);
let own_translate_y = f64::from(meta.translate.y);
let (accumulated_x, accumulated_y) = if is_fixed {
    (own_translate_x, own_translate_y)
} else {
    (
        parent_x + f64::from(node.relative_offset.x) + sticky.x + own_translate_x,
        parent_y + f64::from(node.relative_offset.y) + sticky.y + own_translate_y,
    )
};
```

`final_border` 继续以 `clamped_coordinate(f64::from(base_border.x) + accumulated_x)` 计算，`final_content` 继续由 `clamped_content_box(final_border, meta.padding)` 推导。`effective_clip` 在 `is_fixed` 时使用 `viewport_clip`，并把累计后的 `(accumulated_x, accumulated_y)` 与 `child_clip` 传给子树；固定子节点在自身处理时再次丢弃继承累计并只使用自身 `translate`。不要在 `compute_scroll_metrics`、`compute_applied_scroll_offsets`、`compute_scrolled_base_borders` 或 `precompute_sticky_displacements` 中加入 `translate`。

- [x] **Step 6: 复跑传播、定位组合与既有布局回归**

Run: `cargo test -p rgui-lang --test layout_transform_translate`

Expected: PASS，嵌套累计、相对/绝对后代、滚动范围、粘性求解与固定边界全部通过。

Run: `cargo test -p rgui-lang --test layout_relative_positioning`

Run: `cargo test -p rgui-lang --test layout_absolute_positioning`

Run: `cargo test -p rgui-lang --test layout_sticky_positioning`

Run: `cargo test -p rgui-lang --test layout_fixed_positioning`

Run: `cargo test -p rgui-lang --test layout_scroll_container`

Expected: 全部 PASS，既有定位、滚动与零平移基线不回归。

---

## Task 4：裁剪、可见性、显示列表、命中测试与固定子树逃逸

**Files:**
- Modify: `rgui-lang/src/layout.rs`（仅在 Task 3 实现暴露裁剪/可见性/固定子树缺口时修正视觉阶段）
- Create: `rgui-lang/tests/layout_transform_clipping.rs`

**Interfaces:**
- Consumes: Task 3 的最终视觉 `border_box`、`content_box`、`translate` 累计、固定边界重置、`clip_rect`、`visible` 与 `stacking_order`；既有 `LayoutTree::display_list`、`hit_test`、`ClipAxes::clipped_by`、`Command`/`Clip`。
- Produces: 平移后的最终边框/内容盒、祖先最终边框裁剪非固定后代、固定子树逃逸、裁剪与可见性/显示/命中统一、移出不可见不可命中与移回恢复证据。

- [x] **Step 1: 先写盒更新、祖先裁剪、可见性与命中一致性失败测试**

创建 `rgui-lang/tests/layout_transform_clipping.rs`：

```rust
use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn command_clip(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

#[test]
fn translate_updates_final_boxes_and_clips_non_fixed_descendants_by_final_ancestor_border() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 100px; height: 80px; overflow: clip; flex-shrink: 0; align-items: flex-start; background-color: #111111; transform: translate(20px, 10px); }
        .child { width: 80px; height: 40px; flex-shrink: 0; background-color: #ff0000; transform: translate(90px, 20px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");
    assert_eq!(clip.border_box, Rect::new(20.0, 10.0, 100.0, 80.0));
    assert_eq!(clip.content_box, clip.border_box);
    assert_eq!(clip.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_eq!(child.border_box, Rect::new(110.0, 30.0, 80.0, 40.0));
    assert_eq!(child.clip_rect, clip.border_box);
    assert!(child.visible);
    assert_geometry_safe(&tree);
    let list = tree.display_list();
    let child_command = list
        .commands
        .iter()
        .find(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == child.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == child.border_box,
        })
        .expect("visible translated child must emit a command");
    assert_eq!(command_clip(child_command), Some(Clip::new(child.clip_rect)));
    assert_eq!(tree.hit_test(Point::new(120.0, 40.0)), Some(child.id));
    assert_ne!(tree.hit_test(Point::new(30.0, 20.0)), Some(child.id));
}
```

在同一文件补充辅助函数与移出/移回测试：

```rust
fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.height.is_finite());
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

#[test]
fn translated_node_moves_out_of_effective_clip_then_back_and_visibility_recovers() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let outside = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 80px; overflow: hidden; flex-shrink: 0; transform: translate(20px, 10px); }
        .child { width: 30px; height: 20px; flex-shrink: 0; transform: translate(300px, 20px); }
    " };
    let back = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 80px; overflow: hidden; flex-shrink: 0; transform: translate(20px, 10px); }
        .child { width: 30px; height: 20px; flex-shrink: 0; transform: translate(10px, 20px); }
    " };
    let out_tree = compute_layout(&view_node, &outside, RenderTarget::new(320, 200));
    let out_child = node_by_id(&out_tree, "child");
    assert!(!out_child.visible);
    assert_eq!(out_child.clip_rect, node_by_id(&out_tree, "clip").border_box);
    assert!(out_tree.display_list().commands.iter().all(|command| match command {
        DrawCommand::FillRect(fill) => fill.rect != out_child.border_box,
        DrawCommand::StrokeRect(stroke) => stroke.rect != out_child.border_box,
    }));
    assert_ne!(out_tree.hit_test(Point::new(35.0, 35.0)), Some(out_child.id));

    let back_tree = compute_layout(&view_node, &back, RenderTarget::new(320, 200));
    let back_child = node_by_id(&back_tree, "child");
    assert!(back_child.visible);
    assert_eq!(back_tree.hit_test(Point::new(35.0, 35.0)), Some(back_child.id));
    assert_geometry_safe(&back_tree);
}
```

- [x] **Step 2: 追加固定子树逃逸与层叠/显示/命中一致测试**

继续在 `layout_transform_clipping.rs` 加入：

```rust
#[test]
fn translated_clip_ancestor_clips_flow_but_not_fixed_subtree_and_order_is_unchanged() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 80px; height: 60px; overflow: clip; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #202020; transform: translate(30px, 20px); }
        .flow { width: 140px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .fixed_escape { position: fixed; left: 240px; top: 150px; width: 50px; height: 30px; z-index: 2; background-color: #00ff00; transform: translate(-5px, -4px); }
        .top { position: absolute; left: 55px; top: 35px; width: 70px; height: 40px; z-index: 1; background-color: #0000ff; transform: translate(6px, 4px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip">
                <Panel id="flow" class="flow" />
                <Panel id="fixed_escape" class="fixed_escape" />
            </Column>
            <Panel id="top" class="top" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let flow = node_by_id(&tree, "flow");
    let fixed = node_by_id(&tree, "fixed_escape");
    let top = node_by_id(&tree, "top");
    assert_eq!(flow.clip_rect, clip.border_box);
    assert_eq!(fixed.border_box, Rect::new(235.0, 146.0, 50.0, 30.0));
    assert_eq!(fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(fixed.visible);
    assert_eq!(tree.hit_test(Point::new(245.0, 155.0)), Some(fixed.id));
    assert!(top.stacking_order < fixed.stacking_order);
    let list = tree.display_list();
    let fill_order: Vec<Rect> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.rect),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    let top_index = fill_order.iter().position(|rect| *rect == top.border_box).unwrap();
    let fixed_index = fill_order.iter().position(|rect| *rect == fixed.border_box).unwrap();
    assert!(top_index < fixed_index);
    assert_geometry_safe(&tree);
}
```

说明：`fixed_escape` 保留自身 `translate(-5, -4)` 并与外层祖先平移/裁剪隔离；`top` 按既有正 `z-index` 顺序先于 `z-index: 2` 绘制，平移不创建或改变层叠上下文。

- [x] **Step 3: 追加裁剪边距与逐轴溢出组合测试**

继续加入：

```rust
#[test]
fn translate_composes_with_per_axis_clip_margin_without_changing_overflow_modes() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip_x { width: 80px; height: 70px; overflow-x: clip; overflow-y: hidden; overflow-clip-margin: 6px; flex-shrink: 0; transform: translate(20px, 10px); }
        .child { width: 40px; height: 30px; flex-shrink: 0; transform: translate(90px, 0px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_x" class="clip_x"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip_x = node_by_id(&tree, "clip_x");
    let child = node_by_id(&tree, "child");
    assert_eq!(clip_x.overflow_x, rgui_lang::Overflow::Clip);
    assert_eq!(clip_x.overflow_y, rgui_lang::Overflow::Hidden);
    assert_eq!(child.border_box, Rect::new(110.0, 10.0, 40.0, 30.0));
    assert_eq!(child.clip_rect.x, 44.0);
    assert_eq!(child.clip_rect.width, 56.0);
    assert_eq!(child.clip_rect.y, 10.0);
    assert_eq!(child.clip_rect.height, 70.0);
    assert!(child.visible);
    assert_geometry_safe(&tree);
}
```

- [x] **Step 4: 运行裁剪与查询测试确认按预期失败**

Run: `cargo test -p rgui-lang --test layout_transform_clipping`

Expected: 在 Task 3 完成默认视觉累计后，仍需确认固定裁剪逃逸、移出可见性或显示/命中命令断言是否全部通过；任何失败都必须先在 `apply_visual_geometry` 的 `effective_clip`/`child_clip`/`final_border` 路径修复根因，再复跑。

- [x] **Step 5: 最小实现检查与查询层约束**

确认 `apply_visual_geometry` 使用节点最终 `final_border` 生成 `child_clip`，`is_fixed` 时 `effective_clip = viewport_clip`，`visible` 由最终边框、有效裁剪、正面积与有限内容盒共同决定；确认 `LayoutTree::display_list` 只读取 `visible`、`stacking_order`、`border_box`、`clip_rect`，`hit_test` 只读取 `visible`、`stacking_order`、`clip_rect`、`border_box`，不添加 transform 解析、累计或裁剪重算。

Run: `cargo test -p rgui-lang --test layout_transform_clipping`

Expected: PASS，盒更新、祖先裁剪、固定逃逸、逐轴裁剪边距、显示列表与命中断言全部通过。

Run: `cargo test -p rgui-lang --test hit_testing`

Run: `cargo test -p rgui-lang --test layout_overflow_clipping`

Run: `cargo test -p rgui-lang --test layout_overflow_clip`

Expected: 全部 PASS，既有命中与裁剪基线不回归。

---

## Task 5：数值安全、重复布局确定性与 CPU/GPU 双后端一致性

**Files:**
- Modify: `rgui-lang/src/layout.rs`（仅在数值或确定性测试暴露缺口时修复）
- Create: `rgui-lang/tests/layout_transform_numeric.rs`
- Create: `apps/rgui-vertical-slice/tests/transform_translate.rs`

**Interfaces:**
- Consumes: Task 1–4 的 `Transform`、`Style.transform`、`LayoutNode.translate`、最终视觉几何、`normalize_signed`、`clamped_coordinate`、`clamped_content_box`、`compute_layout`、`compute_layout_with_scroll_offsets`、`DisplayList`、`CpuRenderer` 与 `GpuRenderer`。
- Produces: 非有限/极端/负零归一化、有限几何不变量、零视口与极端嵌套无 panic、重复布局逐项一致、CPU/GPU 同帧容差一致及零平移基线证据。

- [x] **Step 1: 先写数值归一化与确定性失败测试**

创建 `rgui-lang/tests/layout_transform_numeric.rs`：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, view, Length, Selector, SelectorPart, Style, StyleRule, StyleSheet,
    Transform, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn translated_sheet(x: f32, y: f32) -> StyleSheet {
    StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                width: Some(Length::Px(30.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Translate { x, y }),
                ..Style::default()
            },
        ),
    ])
}

fn assert_geometry_safe(tree: &rgui_lang::LayoutTree) {
    for node in tree.nodes() {
        assert!(node.translate.x.is_finite() && node.translate.y.is_finite());
        assert!(node.border_box.x.is_finite() && node.border_box.y.is_finite());
        assert!(node.content_box.x.is_finite() && node.content_box.y.is_finite());
        assert!(node.clip_rect.x.is_finite() && node.clip_rect.y.is_finite());
        assert!(node.border_box.width.is_finite() && node.border_box.height.is_finite());
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
        for coordinate in [
            node.translate.x,
            node.translate.y,
            node.border_box.x,
            node.border_box.y,
            node.clip_rect.x,
            node.clip_rect.y,
        ] {
            assert!(!coordinate.is_sign_negative() || coordinate != 0.0);
        }
    }
}

#[test]
fn non_finite_negative_zero_and_extreme_values_are_normalized_and_repeatable() {
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="child" class="child" /></Row>
    };
    let cases = [
        (f32::NAN, f32::INFINITY),
        (f32::NEG_INFINITY, -0.0),
        (-0.0, 0.0),
        (f32::MAX, -f32::MAX),
        (f32::MIN, f32::MAX / 2.0),
    ];
    for (x, y) in cases {
        let sheet = translated_sheet(x, y);
        let first = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
        let second = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
        assert_eq!(first, second);
        assert_geometry_safe(&first);
        let child = first
            .nodes()
            .iter()
            .find(|node| node.source_id.as_deref() == Some("child"))
            .unwrap();
        assert!(child.translate.x.abs() <= f32::MAX / 4.0);
        assert!(child.translate.y.abs() <= f32::MAX / 4.0);
        if x == 0.0 || x == -0.0 {
            assert_eq!(child.translate.x.to_bits(), 0.0_f32.to_bits());
        }
        if y == 0.0 || y == -0.0 {
            assert_eq!(child.translate.y.to_bits(), 0.0_f32.to_bits());
        }
    }
}

#[test]
fn zero_viewport_and_extreme_nested_tree_do_not_panic_and_are_deterministic() {
    let sheet = style! { "
        .root { width: 120px; height: 80px; flex-direction: column; align-items: flex-start; }
        .n1 { width: 110px; height: 70px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(10px, -4px); }
        .n2 { width: 100px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-8px, 12px); }
        .n3 { width: 90px; height: 50px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(6px, 5px); }
        .n4 { width: 80px; height: 40px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-3px, -7px); }
        .n5 { width: 70px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(4px, 2px); }
        .n6 { width: 60px; height: 20px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-2px, 9px); }
        .n7 { width: 50px; height: 15px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(1px, -1px); }
        .n8 { width: 30px; height: 10px; flex-shrink: 0; transform: translate(100px, 100px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="n1" class="n1">
                <Column id="n2" class="n2">
                    <Column id="n3" class="n3">
                        <Column id="n4" class="n4">
                            <Column id="n5" class="n5">
                                <Column id="n6" class="n6">
                                    <Column id="n7" class="n7">
                                        <Panel id="n8" class="n8" />
                                    </Column>
                                </Column>
                            </Column>
                        </Column>
                    </Column>
                </Column>
            </Column>
        </Column>
    };
    let nested = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
    let expected_own_translates = [
        ("n1", 10.0, -4.0),
        ("n2", -8.0, 12.0),
        ("n3", 6.0, 5.0),
        ("n4", -3.0, -7.0),
        ("n5", 4.0, 2.0),
        ("n6", -2.0, 9.0),
        ("n7", 1.0, -1.0),
        ("n8", 100.0, 100.0),
    ];
    for (id, x, y) in expected_own_translates {
        let node = nested
            .nodes()
            .iter()
            .find(|node| node.source_id.as_deref() == Some(id))
            .unwrap();
        assert_eq!((node.translate.x, node.translate.y), (x, y));
    }
    assert_geometry_safe(&nested);
    for target in [RenderTarget::new(0, 0), RenderTarget::new(120, 80)] {
        let first = compute_layout(&view_node, &sheet, target);
        let second = compute_layout(&view_node, &sheet, target);
        assert_eq!(first, second);
        assert_geometry_safe(&first);
    }
}
```

补充说明：`f32::MIN` 是最大负数有限值，若平台定义使测试不够直观，可使用 `-f32::MAX`；`f32::MAX / 2.0` 明确覆盖超限有限值。上述八层嵌套场景的每个节点 `translate` 只记录自身归一化值，不包含祖先累计；最终几何必须有限且重复布局逐项相等。

- [x] **Step 2: 运行数值测试确认失败**

Run: `cargo test -p rgui-lang --test layout_transform_numeric`

Expected: 在 Task 1–4 尚未完成时 FAIL 于公开 API/字段缺失；完成后再暴露 `normalize_signed` 或 `clamped_coordinate` 的负零/极值缺口并修复。

- [x] **Step 3: 补齐数值归一化与中间精度**

确认 `normalize_signed` 对非有限归零、有限值钳制、`0.0` 规范化；`clamped_coordinate` 对 `NaN` 与负零同样规范化；`apply_visual_geometry` 所有累计使用 `f64::from(f32)`，只在写入公开字段时通过 `clamped_coordinate`/`clamped_extent` 安全转换。`clamped_content_box` 继续保证内容盒不越出最终边框盒。不得通过 `unsafe`、忽略 `NaN` 或跳过坐标转换来让测试“看起来通过”。

- [x] **Step 4: 创建 CPU/GPU 同帧场景并先验证失败/基线**

创建 `apps/rgui-vertical-slice/tests/transform_translate.rs`，包含平移、相对、绝对、固定、粘性、滚动与裁剪组合：

```rust
use rgui_graphics_core::{Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

const TARGET: RenderTarget = RenderTarget::new(240, 160);

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!((actual.x - expected.x).abs() <= 1e-3);
    assert!((actual.y - expected.y).abs() <= 1e-3);
    assert!((actual.width - expected.width).abs() <= 1e-3);
    assert!((actual.height - expected.height).abs() <= 1e-3);
}

fn transform_scene() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .anchor { position: relative; left: 20px; top: 10px; width: 120px; height: 90px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; background-color: #202020; transform: translate(15px, 8px); }
        .relative { position: relative; left: 6px; top: 4px; width: 30px; height: 20px; flex-shrink: 0; background-color: #0000ff; transform: translate(-2px, 3px); }
        .absolute { position: absolute; left: 150px; top: 20px; width: 24px; height: 18px; background-color: #ffff00; transform: translate(4px, 6px); }
        .child { width: 60px; height: 20px; flex-shrink: 0; background-color: #ff0000; transform: translate(10px, 12px); }
        .fixed { position: fixed; left: 170px; top: 110px; width: 50px; height: 30px; background-color: #00ff00; transform: translate(-10px, -5px); }
        .scroller { width: 60px; height: 40px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #101010; }
        .tall { width: 40px; height: 80px; flex-shrink: 0; background-color: #00ffff; transform: translate(0px, 20px); }
        .sticky { position: sticky; top: 5px; width: 30px; height: 10px; flex-shrink: 0; background-color: #ff00ff; transform: translate(3px, 2px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative" class="relative" />
                <Panel id="child" class="child" />
                <Panel id="fixed" class="fixed" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
            </Column>
            <Panel id="absolute" class="absolute" />
        </Column>
    };
    compute_layout(&view_node, &sheet, TARGET)
}

#[test]
fn cpu_and_gpu_render_same_translated_display_list_within_existing_tolerance() {
    let tree = transform_scene();
    assert_rect(node_by_id(&tree, "anchor").border_box, Rect::new(35.0, 18.0, 120.0, 90.0));
    assert_rect(node_by_id(&tree, "child").border_box, Rect::new(45.0, 30.0, 60.0, 20.0));
    assert_rect(node_by_id(&tree, "fixed").border_box, Rect::new(160.0, 105.0, 50.0, 30.0));
    assert_eq!(node_by_id(&tree, "fixed").clip_rect, Rect::new(0.0, 0.0, 240.0, 160.0));
    let list = tree.display_list();
    let frame_bytes = TARGET.size.pixel_count() * 4;
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, TARGET);
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    let child_x = (node_by_id(&tree, "child").border_box.x + 5.0) as u32;
    let child_y = (node_by_id(&tree, "child").border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    let fixed_x = (node_by_id(&tree, "fixed").border_box.x + 5.0) as u32;
    let fixed_y = (node_by_id(&tree, "fixed").border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU transform scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, TARGET);
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.rgba8.len(), cpu.rgba8.len());
    assert_eq!(gpu_frame.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    assert_eq!(gpu_frame.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    assert!(max_diff <= 3, "transform scene max channel diff: {max_diff}");
}

fn zero_translate_baseline_scene() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .anchor { position: relative; left: 20px; top: 10px; width: 120px; height: 90px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; background-color: #202020; }
        .relative { position: relative; left: 6px; top: 4px; width: 30px; height: 20px; flex-shrink: 0; background-color: #0000ff; }
        .absolute { position: absolute; left: 150px; top: 20px; width: 24px; height: 18px; background-color: #ffff00; }
        .child { width: 60px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .fixed { position: fixed; left: 170px; top: 110px; width: 50px; height: 30px; background-color: #00ff00; }
        .scroller { width: 60px; height: 40px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #101010; }
        .tall { width: 40px; height: 80px; flex-shrink: 0; background-color: #00ffff; }
        .sticky { position: sticky; top: 5px; width: 30px; height: 10px; flex-shrink: 0; background-color: #ff00ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative" class="relative" />
                <Panel id="child" class="child" />
                <Panel id="fixed" class="fixed" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
            </Column>
            <Panel id="absolute" class="absolute" />
        </Column>
    };
    compute_layout(&view_node, &sheet, TARGET)
}

#[test]
fn zero_translate_baseline_keeps_untransformed_cpu_gpu_output() {
    let tree = zero_translate_baseline_scene();
    assert_rect(node_by_id(&tree, "anchor").border_box, Rect::new(20.0, 10.0, 120.0, 90.0));
    assert_rect(node_by_id(&tree, "child").border_box, Rect::new(20.0, 10.0, 60.0, 20.0));
    assert_rect(node_by_id(&tree, "fixed").border_box, Rect::new(170.0, 110.0, 50.0, 30.0));
    assert_eq!(node_by_id(&tree, "fixed").clip_rect, Rect::new(0.0, 0.0, 240.0, 160.0));
    let child = node_by_id(&tree, "child");
    assert_eq!((child.translate.x, child.translate.y), (0.0, 0.0));

    let list = tree.display_list();
    let frame_bytes = TARGET.size.pixel_count() * 4;
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    let child_x = (child.border_box.x + 5.0) as u32;
    let child_y = (child.border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    let fixed_x = (node_by_id(&tree, "fixed").border_box.x + 5.0) as u32;
    let fixed_y = (node_by_id(&tree, "fixed").border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU zero-translate baseline: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    assert_eq!(gpu_frame.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    assert!(max_diff <= 3, "zero-translate baseline max channel diff: {max_diff}");
}
```

零平移基线对照使用与平移场景相同的节点树、定位、滚动和裁剪，只移除全部 `transform` 声明；GPU 不可用时必须打印包含场景名的明确 `SKIP` 诊断并保留 CPU 断言，不得把跳过写成 GPU 实测通过。

- [x] **Step 5: 运行数值与双后端测试**

Run: `cargo test -p rgui-lang --test layout_transform_numeric`

Expected: PASS，非有限、负零、极值、零视口、嵌套与重复布局全部通过。

Run: `cargo test -p rgui-vertical-slice --test transform_translate`

Expected: PASS；若 GPU 初始化返回 `GpuUnavailable`，测试明确打印 `SKIP` 且 CPU 路径仍全部通过。

Run: `cargo test -p rgui-vertical-slice`

Expected: PASS，既有垂直切片与 CPU/GPU 场景不回归。

---

## Task 6：更新版本 `1.13` 文档并保持非目标边界准确

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`

**Interfaces:**
- Consumes: Task 1–5 已实际通过的 API、宏语法、布局语义、数值安全与双后端证据。
- Produces: 五份文档一致的 `1.13` 说明、合法/非法语法边界、最终视觉累计与固定隔离语义、真实验证记录及剩余非目标清单。

- [x] **Step 1: 更新语言与编译期文档**

在 `docs/language-subset.md` 增加并核对：`rgui_lang::Transform::Translate { x, y }`、`Style.transform`、独立级联、单/双参数合法语法与全部拒绝规则；明确无运行期解析器，列出 `rotate`、`scale`、`skew`、`transform-origin`、多函数、百分比、`calc`、表达式、科学计数法与非有限值均不在子集内。

- [x] **Step 2: 更新几何、架构与蓝图版本表**

在 `docs/layout-geometry.md` 记录 `LayoutNode.translate` 仅记录自身归一化值、最终视觉累计顺序、相对/绝对/粘性/滚动组合、固定边界重置、嵌套固定隔离、最终边框盒裁剪非固定后代、`clip_rect` 单一公开裁剪与显示/命中消费规则。

在 `docs/architecture.md` 说明 `rgui-macros` 编译期解析/展开、`rgui-lang` 样式/布局所有权、运行期只消费 `DisplayList` 与最终 `LayoutTree`；不得暗示存在运行期 transform 解析器或新的层叠/包含块规则。

在 `docs/framework-blueprint.md` 更新基线日期为 `2026-12-31`、第 6.1 分层能力、第 6.4 布局与几何、成熟度/版本表，新增 `1.13` 行记录受限静态 `translate`、固定隔离、裁剪/命中与双后端验证，并保留完整 CSS transform、文本、grid、增量布局等未实现差距。

- [x] **Step 3: 运行全部质量与文档一致性命令后更新 `docs/verification.md`**

先实际执行并在终端记录结果：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate --strict --no-interactive
git diff --check
```

将每条命令的真实日期、命令、退出码、结果、CPU/GPU 实际可用性、`GpuUnavailable` 显式跳过原因（如有）、最大通道差、测试数量/关键测试结果与 OpenSpec 校验结果写入 `docs/verification.md`。不得预填未执行结果或虚构数字；任何命令非零退出码必须先修复并重跑至通过。

---

## Task 7：ECC 审查、完整验证、一致性审计与交付审批请求

**Files:**
- Create: `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-review.md`
- Create: `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-consistency.md`
- Modify: `openspec/changes/layout-transform-translate-foundation/tasks.md`（仅在实际完成后勾选）
- Modify: `docs/superpowers/plans/2026-12-31-layout-transform-translate-foundation.md`（仅在实际全部验证后更新复选框与执行状态）

**Interfaces:**
- Consumes: Task 1–6 的实现、测试、文档、OpenSpec 任务、ECC 语言/安全审查、全部质量命令与交付门禁脚本。
- Produces: 零未解决发现的 ECC 代码/安全审查报告、可复现验证证据、任务/计划一致性审计、`reviewed`/`verified`/`consistency_verified` 门禁通过及 `delivery_approved` 人工审批请求。

- [x] **Step 1: 完成 ECC Rust 与安全审查**

确认首次编辑 Rust 源码前已加载 `rust-patterns` 与 `rust-testing`；完成实现后加载 `security-review`，重点检查：`Transform`/`Style`/`LayoutNode` 公开契约兼容、宏只做编译期解析且诊断不泄露可执行规则、`NaN`/无穷/负零/极值归一化与 `f64` 累计、固定边界重置与嵌套固定隔离、祖先裁剪非固定后代且固定逃逸、`display_list`/`hit_test` 不重算样式或几何、无 `unsafe`、无新增依赖、无运行期 CSS 解析器、无反向依赖边。逐项修复发现并重新运行相关测试，把范围、发现、修复和零开放项写入审查报告。

- [x] **Step 2: 运行最终质量门禁并登记真实命令证据**

依次执行并记录退出码与真实输出：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate --strict --no-interactive
git diff --check
```

只对实际执行且通过的命令使用 `record.py --kind command` 登记 `command`、`result`、`exit_code`；如果任一命令失败，修复本次变更引入的问题并重跑，不得伪造通过。

- [x] **Step 3: 更新任务与计划状态并编写一致性审计**

仅在对应实现、测试和验证实际通过后，将 `openspec/changes/layout-transform-translate-foundation/tasks.md` 与本计划中已完成步骤改为 `[x]`，并更新计划最终执行状态行。编写 `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-consistency.md`，逐项核对已批准规格、提案、设计、计划、实现、测试、五份文档与验证命令结果：`Transform` API、独立级联、受限宏语法与诊断、最终视觉累计、固定隔离、裁剪/显示/命中、非有限与确定性、双后端、`1.13` 文档与非目标全部一致，记录 `open_findings = 0`。

- [x] **Step 4: 登记审查与一致性证据，运行交付前门禁**

在真实性满足后登记：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --data '{"reviewer":"ecc","findings_resolved":true,"security_checked":true,"a11y_checked":true,"open_findings":0,"report":"docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-review.md"}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --data '{"report":"docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-consistency.md","findings_resolved":true,"open_findings":0,"checks":[]}'
```

随后按交付总控协议运行对应 `gate.py` 门禁，确认 `reviewed`、`verified`、`consistency_verified` 均通过，下一门禁为 `delivery_approved`；不得在此之前归档、同步规格、提交或宣称最终完成。

- [x] **Step 5: 创建最终交付审批请求并停下等待**

运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

向用户输出三段式汇报、`Route: T2 | OpenSpec + Superpowers + ECC`、实际变更文件、每条验证命令真实结果、最终 phase/gate 状态、剩余风险，并单独输出 `批准 <实际 token>` 后停止等待；不得自行发送批准行、模拟用户批准或提前归档。

> **执行状态：已完成并归档。**
