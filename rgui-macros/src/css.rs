use proc_macro2::{Literal, Span, TokenStream};
use quote::quote;
use syn::LitStr;

#[derive(Default)]
struct StyleSpec {
    display_flex: Option<bool>,
    flex_direction: Option<FlexDirection>,
    gap: Option<LengthSpec>,
    row_gap: Option<LengthSpec>,
    column_gap: Option<LengthSpec>,
    padding: Option<f32>,
    width: Option<LengthSpec>,
    height: Option<LengthSpec>,
    margin: Option<f32>,
    min_width: Option<LengthSpec>,
    max_width: Option<LengthSpec>,
    min_height: Option<LengthSpec>,
    max_height: Option<LengthSpec>,
    box_sizing: Option<BoxSizingSpec>,
    overflow: Option<OverflowSpec>,
    overflow_x: Option<OverflowSpec>,
    overflow_y: Option<OverflowSpec>,
    overflow_clip_margin: Option<f32>,
    flex_grow: Option<f32>,
    flex_shrink: Option<f32>,
    flex_basis: Option<FlexBasis>,
    justify_content: Option<JustifyContent>,
    align_items: Option<AlignItems>,
    flex_wrap: Option<FlexWrap>,
    align_content: Option<AlignContent>,
    align_self: Option<AlignSelf>,
    order: Option<i32>,
    z_index: Option<ZIndexSpec>,
    position: Option<PositionSpec>,
    top: Option<InsetSpec>,
    right: Option<InsetSpec>,
    bottom: Option<InsetSpec>,
    left: Option<InsetSpec>,
    transform: Option<Vec<TransformSpec>>,
    transform_origin: Option<TransformOriginSpec>,
    background_color: Option<(u8, u8, u8, u8)>,
    border_color: Option<(u8, u8, u8, u8)>,
    border_width: Option<f32>,
    border_radius: Option<f32>,
}

#[derive(Clone, Copy)]
enum FlexDirection {
    Row,
    Column,
}

#[derive(Clone, Copy)]
enum FlexBasis {
    Auto,
    Px(f32),
}

#[derive(Clone, Copy)]
enum LengthSpec {
    Px(f32),
    Percent(f32),
}

#[derive(Clone, Copy)]
enum BoxSizingSpec {
    BorderBox,
    ContentBox,
}

#[derive(Clone, Copy)]
enum OverflowSpec {
    Visible,
    Clip,
    Hidden,
    Scroll,
    Auto,
}

#[derive(Clone, Copy)]
enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Clone, Copy)]
enum AlignItems {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

#[derive(Clone, Copy)]
enum FlexWrap {
    Nowrap,
    Wrap,
    WrapReverse,
}

#[derive(Clone, Copy)]
enum AlignContent {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Clone, Copy)]
enum AlignSelf {
    Auto,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

#[derive(Clone, Copy)]
enum ZIndexSpec {
    Auto,
    Integer(i32),
}

#[derive(Clone, Copy)]
enum PositionSpec {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

#[derive(Clone, Copy)]
enum InsetSpec {
    Auto,
    Px(f32),
    Percent(f32),
}

#[derive(Clone, Copy)]
enum TransformSpec {
    Translate {
        x: LengthSpec,
        y: LengthSpec,
    },
    Scale {
        x: f32,
        y: f32,
    },
    Rotate {
        degrees: f32,
    },
    Skew {
        x_degrees: f32,
        y_degrees: f32,
    },
    Matrix {
        a: f32,
        b: f32,
        c: f32,
        d: f32,
        tx: f32,
        ty: f32,
    },
}

#[derive(Clone, Copy)]
struct TransformOriginSpec {
    x: LengthSpec,
    y: LengthSpec,
}

enum SelectorPart {
    Tag(&'static str),
    Id(String),
    Class(String),
}

struct ParsedRule {
    selector_segments: Vec<Vec<SelectorPart>>,
    style: StyleSpec,
}

struct CssParser<'a> {
    source: &'a str,
    position: usize,
    span: Span,
}

impl<'a> CssParser<'a> {
    fn new(source: &'a str, span: Span) -> Self {
        Self {
            source,
            position: 0,
            span,
        }
    }

    fn parse(mut self) -> syn::Result<Vec<ParsedRule>> {
        let mut rules = Vec::new();
        loop {
            self.skip_whitespace();
            if self.is_eof() {
                break;
            }
            let selector_start = self.position;
            let Some(open_offset) = self.source[self.position..].find('{') else {
                return Err(self.error("CSS 规则缺少 '{'"));
            };
            self.position += open_offset;
            let selector = self.source[selector_start..self.position].trim();
            if selector.is_empty() {
                return Err(self.error("不支持的 CSS 选择器 ''"));
            }
            let selector_segments = self.parse_selector(selector)?;
            self.position += 1;
            let style = self.parse_declarations()?;
            rules.push(ParsedRule {
                selector_segments,
                style,
            });
        }
        Ok(rules)
    }

    fn parse_selector(&self, selector: &str) -> syn::Result<Vec<Vec<SelectorPart>>> {
        if selector.chars().any(|character| {
            matches!(
                character,
                '>' | '+' | '~' | '*' | '[' | ']' | ':' | ',' | '(' | ')' | '\'' | '"' | '\\'
            )
        }) {
            return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")));
        }

        let mut segments = Vec::new();
        for segment in selector.split_whitespace() {
            let mut parts = Vec::new();
            let chars: Vec<char> = segment.chars().collect();
            let mut index = 0;
            while index < chars.len() {
                match chars[index] {
                    '.' => {
                        index += 1;
                        let start = index;
                        while index < chars.len() && is_css_name_char(chars[index]) {
                            index += 1;
                        }
                        if start == index {
                            return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")));
                        }
                        parts.push(SelectorPart::Class(chars[start..index].iter().collect()));
                    }
                    '#' => {
                        index += 1;
                        let start = index;
                        while index < chars.len() && is_css_name_char(chars[index]) {
                            index += 1;
                        }
                        if start == index {
                            return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")));
                        }
                        parts.push(SelectorPart::Id(chars[start..index].iter().collect()));
                    }
                    character if character.is_ascii_alphabetic() => {
                        let start = index;
                        while index < chars.len() && is_css_name_char(chars[index]) {
                            index += 1;
                        }
                        let name: String = chars[start..index].iter().collect();
                        let tag = match name.as_str() {
                            "Column" => "Column",
                            "Row" => "Row",
                            "Panel" => "Panel",
                            "Label" => "Label",
                            "Button" => "Button",
                            _ => {
                                return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")))
                            }
                        };
                        parts.push(SelectorPart::Tag(tag));
                    }
                    _ => {
                        return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")));
                    }
                }
            }
            if parts.is_empty() {
                return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")));
            }
            segments.push(parts);
        }
        if segments.is_empty() {
            return Err(self.error(format!("不支持的 CSS 选择器 '{selector}'")));
        }
        Ok(segments)
    }

    fn parse_declarations(&mut self) -> syn::Result<StyleSpec> {
        let mut style = StyleSpec::default();
        loop {
            self.skip_whitespace();
            if self.is_eof() {
                return Err(self.error("CSS 规则未闭合，缺少 '}'"));
            }
            if self.peek_char() == Some('}') {
                self.position += 1;
                return Ok(style);
            }

            let name_start = self.position;
            while let Some(character) = self.peek_char() {
                if matches!(character, ':' | ';' | '}' | '{') {
                    break;
                }
                self.position += character.len_utf8();
            }
            let property = self.source[name_start..self.position].trim().to_owned();
            if property.is_empty() {
                return Err(self.error("CSS 属性名不能为空"));
            }
            if self.peek_char() != Some(':') {
                if property.starts_with("skewX(") || property.starts_with("skewY(") {
                    return Err(self.error(format!(
                        "非法 transform 单轴函数 '{property}' 不能作为独立 CSS 属性，skewX(...) 与 skewY(...) 必须在同一 transform 声明内以 ASCII 空白分隔"
                    )));
                }
                return Err(self.error(format!("CSS 属性 '{property}' 缺少冒号")));
            }
            self.position += 1;

            let value_start = self.position;
            while let Some(character) = self.peek_char() {
                if matches!(character, ';' | '}') {
                    break;
                }
                self.position += character.len_utf8();
            }
            let value = self.source[value_start..self.position].trim().to_owned();
            if self.peek_char() != Some(';') {
                return Err(self.error(format!("CSS 属性 '{property}' 缺少分号")));
            }
            self.position += 1;
            self.apply_declaration(&mut style, &property, &value)?;
        }
    }

    fn apply_declaration(
        &self,
        style: &mut StyleSpec,
        property: &str,
        value: &str,
    ) -> syn::Result<()> {
        match property {
            "display" => {
                if value != "flex" {
                    return Err(self.error(format!("不支持的 CSS 属性值 '{value}'")));
                }
                style.display_flex = Some(true);
            }
            "flex-direction" => {
                style.flex_direction = Some(match value {
                    "row" => FlexDirection::Row,
                    "column" => FlexDirection::Column,
                    _ => return Err(self.error(format!("不支持的 CSS 属性值 '{value}'"))),
                });
            }
            "gap" => style.gap = Some(self.parse_length(value, property)?),
            "row-gap" => style.row_gap = Some(self.parse_length(value, property)?),
            "column-gap" => style.column_gap = Some(self.parse_length(value, property)?),
            "padding" => style.padding = Some(self.parse_pixel_length(value, property)?),
            "width" => style.width = Some(self.parse_length(value, property)?),
            "height" => style.height = Some(self.parse_length(value, property)?),
            "margin" => style.margin = Some(self.parse_pixel_length(value, property)?),
            "min-width" => style.min_width = Some(self.parse_length(value, property)?),
            "max-width" => style.max_width = Some(self.parse_length(value, property)?),
            "min-height" => style.min_height = Some(self.parse_length(value, property)?),
            "max-height" => style.max_height = Some(self.parse_length(value, property)?),
            "box-sizing" => style.box_sizing = Some(self.parse_box_sizing(value)?),
            "overflow" => {
                let overflow = self.parse_overflow(property, value)?;
                style.overflow = Some(overflow);
                style.overflow_x = Some(overflow);
                style.overflow_y = Some(overflow);
            }
            "overflow-x" => style.overflow_x = Some(self.parse_overflow(property, value)?),
            "overflow-y" => style.overflow_y = Some(self.parse_overflow(property, value)?),
            "overflow-clip-margin" => {
                style.overflow_clip_margin = Some(self.parse_clip_margin(value)?)
            }
            "flex-grow" => style.flex_grow = Some(self.parse_weight(value)?),
            "flex-shrink" => style.flex_shrink = Some(self.parse_weight(value)?),
            "flex-basis" => {
                style.flex_basis = Some(if value == "auto" {
                    FlexBasis::Auto
                } else {
                    FlexBasis::Px(self.parse_pixel_length(value, property)?)
                });
            }
            "justify-content" => {
                style.justify_content = Some(match value {
                    "flex-start" => JustifyContent::FlexStart,
                    "flex-end" => JustifyContent::FlexEnd,
                    "center" => JustifyContent::Center,
                    "space-between" => JustifyContent::SpaceBetween,
                    "space-around" => JustifyContent::SpaceAround,
                    "space-evenly" => JustifyContent::SpaceEvenly,
                    _ => {
                        return Err(self.error(format!("不支持的 justify-content 值 '{value}'")));
                    }
                });
            }
            "align-items" => {
                style.align_items = Some(match value {
                    "stretch" => AlignItems::Stretch,
                    "flex-start" => AlignItems::FlexStart,
                    "flex-end" => AlignItems::FlexEnd,
                    "center" => AlignItems::Center,
                    _ => return Err(self.error(format!("不支持的 align-items 值 '{value}'"))),
                });
            }
            "flex-wrap" => {
                style.flex_wrap = Some(match value {
                    "nowrap" => FlexWrap::Nowrap,
                    "wrap" => FlexWrap::Wrap,
                    "wrap-reverse" => FlexWrap::WrapReverse,
                    _ => return Err(self.error(format!("不支持的 flex-wrap 值 '{value}'"))),
                });
            }
            "align-content" => {
                style.align_content = Some(match value {
                    "stretch" => AlignContent::Stretch,
                    "flex-start" => AlignContent::FlexStart,
                    "flex-end" => AlignContent::FlexEnd,
                    "center" => AlignContent::Center,
                    "space-between" => AlignContent::SpaceBetween,
                    "space-around" => AlignContent::SpaceAround,
                    "space-evenly" => AlignContent::SpaceEvenly,
                    _ => {
                        return Err(self.error(format!("不支持的 align-content 值 '{value}'")));
                    }
                });
            }
            "align-self" => {
                style.align_self = Some(match value {
                    "auto" => AlignSelf::Auto,
                    "stretch" => AlignSelf::Stretch,
                    "flex-start" => AlignSelf::FlexStart,
                    "flex-end" => AlignSelf::FlexEnd,
                    "center" => AlignSelf::Center,
                    _ => return Err(self.error(format!("不支持的 align-self 值 '{value}'"))),
                });
            }
            "order" => style.order = Some(self.parse_order(value)?),
            "z-index" => style.z_index = Some(self.parse_z_index(value)?),
            "position" => style.position = Some(self.parse_position(value)?),
            "top" => style.top = Some(self.parse_inset(value, property)?),
            "right" => style.right = Some(self.parse_inset(value, property)?),
            "bottom" => style.bottom = Some(self.parse_inset(value, property)?),
            "left" => style.left = Some(self.parse_inset(value, property)?),
            "transform" => style.transform = Some(self.parse_transform_list(value)?),
            "transform-origin" => {
                style.transform_origin = Some(self.parse_transform_origin(value)?);
            }
            "background-color" => style.background_color = Some(self.parse_color(value)?),
            "border-color" => style.border_color = Some(self.parse_color(value)?),
            "border-width" => style.border_width = Some(self.parse_pixel_length(value, property)?),
            "border-radius" => {
                style.border_radius = Some(self.parse_pixel_length(value, property)?)
            }
            _ => return Err(self.error(format!("不支持的 CSS 属性 '{property}'"))),
        }
        Ok(())
    }

    fn parse_length(&self, value: &str, _property: &str) -> syn::Result<LengthSpec> {
        let (numeric, percent) = if let Some(numeric) = value.strip_suffix('%') {
            (numeric, true)
        } else if let Some(numeric) = value.strip_suffix("px") {
            (numeric, false)
        } else {
            (value, false)
        };
        let valid_digits = !numeric.is_empty()
            && numeric
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && numeric
                .chars()
                .filter(|character| *character == '.')
                .count()
                <= 1
            && numeric.chars().any(|character| character.is_ascii_digit());
        if !valid_digits {
            return Err(self.error(format!("非法长度 '{value}'")));
        }
        let parsed = numeric
            .parse::<f32>()
            .map_err(|_| self.error(format!("非法长度 '{value}'")))?;
        if !parsed.is_finite() || parsed < 0.0 {
            return Err(self.error(format!("非法长度 '{value}'")));
        }
        Ok(if percent {
            LengthSpec::Percent(parsed)
        } else {
            LengthSpec::Px(parsed)
        })
    }

    fn parse_pixel_length(&self, value: &str, property: &str) -> syn::Result<f32> {
        match self.parse_length(value, property)? {
            LengthSpec::Px(parsed) => Ok(parsed),
            LengthSpec::Percent(_) => Err(self.error(format!("非法长度 '{value}'"))),
        }
    }

    fn parse_box_sizing(&self, value: &str) -> syn::Result<BoxSizingSpec> {
        match value {
            "border-box" => Ok(BoxSizingSpec::BorderBox),
            "content-box" => Ok(BoxSizingSpec::ContentBox),
            _ => Err(self.error(format!("不支持的 box-sizing 值 '{value}'"))),
        }
    }

    fn parse_overflow(&self, property: &str, value: &str) -> syn::Result<OverflowSpec> {
        match value {
            "visible" => Ok(OverflowSpec::Visible),
            "clip" => Ok(OverflowSpec::Clip),
            "hidden" => Ok(OverflowSpec::Hidden),
            "scroll" => Ok(OverflowSpec::Scroll),
            "auto" => Ok(OverflowSpec::Auto),
            _ => Err(self.error(format!("不支持的 {property} 值 '{value}'"))),
        }
    }

    fn parse_clip_margin(&self, value: &str) -> syn::Result<f32> {
        let numeric = value.strip_suffix("px").unwrap_or(value);
        let valid_digits = !numeric.is_empty()
            && numeric
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && numeric
                .chars()
                .filter(|character| *character == '.')
                .count()
                <= 1
            && numeric.chars().any(|character| character.is_ascii_digit());
        if !valid_digits {
            return Err(self.error(format!("非法 overflow-clip-margin 值 '{value}'")));
        }
        let parsed = numeric
            .parse::<f32>()
            .map_err(|_| self.error(format!("非法 overflow-clip-margin 值 '{value}'")))?;
        if !parsed.is_finite() || parsed < 0.0 {
            return Err(self.error(format!("非法 overflow-clip-margin 值 '{value}'")));
        }
        Ok(if parsed == 0.0 { 0.0 } else { parsed })
    }

    fn parse_weight(&self, value: &str) -> syn::Result<f32> {
        let valid_digits = !value.is_empty()
            && value
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && value.chars().filter(|character| *character == '.').count() <= 1
            && value.chars().any(|character| character.is_ascii_digit());
        if !valid_digits {
            return Err(self.error(format!("非法权重 '{value}'")));
        }
        let parsed = value
            .parse::<f32>()
            .map_err(|_| self.error(format!("非法权重 '{value}'")))?;
        if !parsed.is_finite() || parsed < 0.0 {
            return Err(self.error(format!("非法权重 '{value}'")));
        }
        Ok(parsed)
    }

    fn parse_order(&self, value: &str) -> syn::Result<i32> {
        let mut characters = value.chars();
        let first = characters.next();
        let has_valid_sign = matches!(first, Some('+' | '-'));
        let digit_part = if has_valid_sign { &value[1..] } else { value };
        let valid_digits = !digit_part.is_empty()
            && digit_part
                .chars()
                .all(|character| character.is_ascii_digit());
        if !valid_digits {
            return Err(self.error(format!("非法 order '{value}'")));
        }
        value
            .parse::<i32>()
            .map_err(|_| self.error(format!("非法 order '{value}'")))
    }

    fn parse_z_index(&self, value: &str) -> syn::Result<ZIndexSpec> {
        if value == "auto" {
            return Ok(ZIndexSpec::Auto);
        }
        let mut characters = value.chars();
        let first = characters.next();
        let has_valid_sign = matches!(first, Some('+' | '-'));
        let digit_part = if has_valid_sign { &value[1..] } else { value };
        let valid_digits = !digit_part.is_empty()
            && digit_part
                .chars()
                .all(|character| character.is_ascii_digit());
        if !valid_digits {
            return Err(self.error(format!("非法 z-index '{value}'")));
        }
        value
            .parse::<i32>()
            .map(ZIndexSpec::Integer)
            .map_err(|_| self.error(format!("非法 z-index '{value}'")))
    }

    fn parse_position(&self, value: &str) -> syn::Result<PositionSpec> {
        match value {
            "static" => Ok(PositionSpec::Static),
            "relative" => Ok(PositionSpec::Relative),
            "absolute" => Ok(PositionSpec::Absolute),
            "fixed" => Ok(PositionSpec::Fixed),
            "sticky" => Ok(PositionSpec::Sticky),
            _ => Err(self.error(format!("不支持的 position 值 '{value}'"))),
        }
    }

    fn parse_inset(&self, value: &str, property: &str) -> syn::Result<InsetSpec> {
        if value == "auto" {
            return Ok(InsetSpec::Auto);
        }
        let (numeric, percent) = if let Some(numeric) = value.strip_suffix('%') {
            (numeric, true)
        } else if let Some(numeric) = value.strip_suffix("px") {
            (numeric, false)
        } else {
            (value, false)
        };
        let signed = numeric.strip_prefix(['+', '-']).unwrap_or(numeric);
        let valid_digits = !signed.is_empty()
            && signed
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && signed.chars().filter(|character| *character == '.').count() <= 1
            && signed.chars().any(|character| character.is_ascii_digit());
        if !valid_digits {
            return Err(self.error(format!("非法 {property} 值 '{value}'")));
        }
        let parsed = numeric
            .parse::<f32>()
            .map_err(|_| self.error(format!("非法 {property} 值 '{value}'")))?;
        if !parsed.is_finite() {
            return Err(self.error(format!("非法 {property} 值 '{value}'")));
        }
        let parsed = if parsed == 0.0 { 0.0 } else { parsed };
        Ok(if percent {
            InsetSpec::Percent(parsed)
        } else {
            InsetSpec::Px(parsed)
        })
    }

    fn parse_transform_list(&self, value: &str) -> syn::Result<Vec<TransformSpec>> {
        let trimmed = value.trim_matches(|character: char| character.is_ascii_whitespace());
        if trimmed.is_empty() {
            return Err(self.error(format!(
                "非法 transform 列表语法 '{value}'，至少需要 1 个函数"
            )));
        }

        let mut calls = Vec::new();
        let mut rest = trimmed;
        while !rest.is_empty() {
            let name_end = rest
                .find(|character: char| !character.is_ascii_alphabetic())
                .unwrap_or(rest.len());
            let name = &rest[..name_end];
            let after_name = &rest[name_end..];
            let supported_name = matches!(
                name,
                "translate"
                    | "translateX"
                    | "translateY"
                    | "scale"
                    | "scaleX"
                    | "scaleY"
                    | "rotate"
                    | "skew"
                    | "skewX"
                    | "skewY"
                    | "matrix"
            );
            if !supported_name || !after_name.starts_with('(') {
                if let Some(error) = self.transform_axis_name_error(value) {
                    return Err(error);
                }
                let lower_name = name.to_ascii_lowercase();
                if lower_name == "matrix"
                    && after_name
                        .get(..2)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("3d"))
                {
                    return Err(self.error(format!(
                        "不支持的 transform matrix3d 值 '{trimmed}'，仅支持小写 matrix(a, b, c, d, tx, ty)"
                    )));
                }
                if name.eq_ignore_ascii_case("matrix") && after_name.starts_with('(') {
                    return Err(self.error(format!(
                        "非法 transform matrix 函数语法 '{value}'，函数名必须为小写 matrix(...)"
                    )));
                }
                let transform_like = ["translate", "scale", "rotate", "skew", "matrix"]
                    .iter()
                    .any(|function| lower_name.starts_with(function));
                if calls.is_empty() || (calls.len() == 1 && !transform_like) {
                    return Ok(vec![self.parse_transform(value)?]);
                }
                return Err(self.error(format!(
                    "非法 transform 列表函数 '{trimmed}'，仅支持小写 translate/translateX/translateY/scale/scaleX/scaleY/rotate/skew/skewX/skewY/matrix 调用且函数名必须紧跟左括号"
                )));
            }

            let mut depth = 0usize;
            let close = after_name.char_indices().find_map(|(offset, character)| {
                match character {
                    '(' => depth += 1,
                    ')' => {
                        depth = depth.saturating_sub(1);
                        return (depth == 0).then_some(name_end + offset);
                    }
                    _ => {}
                }
                None
            });
            let Some(close) = close else {
                if calls.is_empty() {
                    return Ok(vec![self.parse_transform(value)?]);
                }
                return Err(self.error(format!(
                    "非法 transform 列表语法 '{trimmed}'，函数调用缺少右括号或括号不匹配"
                )));
            };
            calls.push(&rest[..=close]);
            if calls.len() > 8 {
                return Err(self.error(format!(
                    "非法 transform 列表数量 '{trimmed}'，最多支持 8 个函数"
                )));
            }

            rest = &rest[close + 1..];
            if rest.is_empty() {
                break;
            }
            let without_separator =
                rest.trim_start_matches(|character: char| character.is_ascii_whitespace());
            if without_separator.len() == rest.len() {
                return Err(self.error(format!(
                    "非法 transform 列表分隔 '{trimmed}'，函数之间必须以至少一个 ASCII 空白分隔"
                )));
            }
            rest = without_separator;
            if rest.starts_with(',') || rest.starts_with(';') {
                return Err(self.error(format!(
                    "非法 transform 列表分隔 '{trimmed}'，禁止逗号、空项或尾随逗号"
                )));
            }
            if rest.starts_with(')') {
                return Err(self.error(format!(
                    "非法 transform 列表语法 '{trimmed}'，存在多余右括号"
                )));
            }
        }

        if calls.len() == 1 {
            return Ok(vec![self.parse_transform(value)?]);
        }
        calls
            .into_iter()
            .map(|call| self.parse_transform(call))
            .collect()
    }

    fn parse_transform(&self, value: &str) -> syn::Result<TransformSpec> {
        let trimmed = value.trim_matches(|character: char| character.is_ascii_whitespace());
        if let Some(error) = self.transform_axis_name_error(trimmed) {
            return Err(error);
        }
        if let Some(rest) = trimmed.strip_prefix("matrix(") {
            let (a, b, c, d, tx, ty) = self.parse_transform_matrix(rest, value)?;
            return Ok(TransformSpec::Matrix { a, b, c, d, tx, ty });
        }
        if trimmed
            .get(..6)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("matrix"))
        {
            let suffix = &trimmed[6..];
            if suffix
                .get(..2)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("3d"))
            {
                return Err(self.error(format!(
                    "不支持的 transform matrix3d 值 '{value}'，仅支持小写 matrix(a, b, c, d, tx, ty)"
                )));
            }
            if suffix.starts_with('(') {
                return Err(self.error(format!(
                    "非法 transform matrix 函数语法 '{value}'，函数名必须为小写 matrix(...)"
                )));
            }
            if suffix.starts_with(|character: char| character.is_ascii_whitespace()) {
                return Err(self.error(format!(
                    "非法 transform matrix 函数语法 '{value}'，函数名与左括号之间不能有空白"
                )));
            }
        }
        if let Some(rest) = trimmed.strip_prefix("skewX(") {
            let x_degrees = self.parse_transform_skew_axis(rest, value, "skewX")?;
            return Ok(TransformSpec::Skew {
                x_degrees,
                y_degrees: 0.0,
            });
        }
        if let Some(rest) = trimmed.strip_prefix("skewY(") {
            let y_degrees = self.parse_transform_skew_axis(rest, value, "skewY")?;
            return Ok(TransformSpec::Skew {
                x_degrees: 0.0,
                y_degrees,
            });
        }
        if let Some(rest) = trimmed.strip_prefix("skew(") {
            let (x_degrees, y_degrees) = self.parse_transform_skew(rest, value)?;
            return Ok(TransformSpec::Skew {
                x_degrees,
                y_degrees,
            });
        }
        if trimmed
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("skew"))
        {
            let suffix = &trimmed[4..];
            if suffix.starts_with('(') {
                return Err(self.error(format!(
                    "非法 transform skew 函数语法 '{value}'，函数名必须为小写 skew(...)"
                )));
            }
            if suffix.starts_with(|character: char| character.is_ascii_whitespace()) {
                return Err(self.error(format!(
                    "非法 transform skew 函数语法 '{value}'，函数名与左括号之间不能有空白"
                )));
            }
            if suffix.chars().next().is_some_and(|character| {
                character.is_ascii_alphabetic() || matches!(character, '_' | '3')
            }) {
                return Err(self.error(format!(
                    "非法 transform skew 函数语法 '{value}'，函数名必须严格区分大小写并仅支持 skew(...)、skewX(...) 或 skewY(...)"
                )));
            }
        }
        if let Some(rest) = trimmed.strip_prefix("rotate(") {
            let degrees = self.parse_transform_rotate(rest, value)?;
            return Ok(TransformSpec::Rotate { degrees });
        }
        if trimmed
            .get(..6)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("rotate"))
        {
            let suffix = &trimmed[6..];
            if suffix.is_empty()
                || suffix.starts_with('(')
                || suffix.starts_with(|character: char| character.is_ascii_whitespace())
            {
                return Err(self.error(format!(
                    "非法 transform rotate 函数语法 '{value}'，必须为小写 rotate(...)"
                )));
            }
        }
        if let Some(rest) = trimmed.strip_prefix("translateX(") {
            let x =
                self.parse_transform_axis_argument(rest, value, "translateX", |raw, full| {
                    self.parse_translate_coordinate(raw, full)
                })?;
            return Ok(TransformSpec::Translate {
                x,
                y: LengthSpec::Px(0.0),
            });
        }
        if let Some(rest) = trimmed.strip_prefix("translateY(") {
            let y =
                self.parse_transform_axis_argument(rest, value, "translateY", |raw, full| {
                    self.parse_translate_coordinate(raw, full)
                })?;
            return Ok(TransformSpec::Translate {
                x: LengthSpec::Px(0.0),
                y,
            });
        }
        if let Some(rest) = trimmed.strip_prefix("scaleX(") {
            let x = self.parse_transform_axis_argument(rest, value, "scaleX", |raw, _| {
                self.parse_scale_argument(raw, "transform scaleX")
            })?;
            return Ok(TransformSpec::Scale { x, y: 1.0 });
        }
        if let Some(rest) = trimmed.strip_prefix("scaleY(") {
            let y = self.parse_transform_axis_argument(rest, value, "scaleY", |raw, _| {
                self.parse_scale_argument(raw, "transform scaleY")
            })?;
            return Ok(TransformSpec::Scale { x: 1.0, y });
        }
        if let Some(rest) = trimmed.strip_prefix("scale(") {
            let Some(body) = rest.strip_suffix(')') else {
                return Err(self.error(format!("非法 transform 语法 '{value}'")));
            };
            if body.contains('(') || body.contains(')') {
                return Err(self.error(format!("非法 transform 语法 '{value}'")));
            }
            let arguments: Vec<&str> = body.split(',').collect();
            if arguments.is_empty() || arguments.len() > 2 {
                return Err(self.error(format!("非法 transform 参数数量 '{value}'")));
            }
            let x = self.parse_scale_argument(arguments[0], "transform")?;
            let y = match arguments.get(1) {
                Some(argument) => self.parse_scale_argument(argument, "transform")?,
                None => x,
            };
            return Ok(TransformSpec::Scale { x, y });
        }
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
            None => LengthSpec::Px(0.0),
        };
        Ok(TransformSpec::Translate { x, y })
    }

    fn transform_axis_name_error(&self, value: &str) -> Option<syn::Error> {
        const AXIS_FUNCTIONS: [&str; 4] = ["translateX", "translateY", "scaleX", "scaleY"];
        let trimmed = value.trim_matches(|character: char| character.is_ascii_whitespace());
        AXIS_FUNCTIONS.iter().find_map(|axis| {
            let prefix = trimmed.get(..axis.len())?;
            if !prefix.eq_ignore_ascii_case(axis) {
                return None;
            }
            let suffix = &trimmed[axis.len()..];
            if trimmed.starts_with(axis) && suffix.starts_with('(') {
                return None;
            }
            let message = if !trimmed.starts_with(axis) {
                format!(
                    "非法 transform {axis} 函数语法 '{value}'，函数名必须严格区分大小写并仅支持小写 {axis}(...)"
                )
            } else if suffix.starts_with(|character: char| character.is_ascii_whitespace())
                && suffix
                    .trim_start_matches(|character: char| character.is_ascii_whitespace())
                    .starts_with('(')
            {
                format!(
                    "非法 transform {axis} 函数语法 '{value}'，函数名必须紧邻左括号 \"(\"，不能有空白"
                )
            } else {
                format!(
                    "非法 transform {axis} 函数语法 '{value}'，必须为小写 {axis}(...)，函数名必须紧邻左括号且严格区分大小写"
                )
            };
            Some(self.error(message))
        })
    }

    fn parse_transform_axis_argument<T>(
        &self,
        rest: &str,
        full_value: &str,
        axis: &str,
        parser: impl FnOnce(&str, &str) -> syn::Result<T>,
    ) -> syn::Result<T> {
        let Some(body) = rest.strip_suffix(')') else {
            return Err(self.error(format!(
                "非法 transform {axis} 语法 '{full_value}'，缺少右括号、括号或额外 token"
            )));
        };
        if body.contains('(') || body.contains(')') {
            return Err(self.error(format!(
                "非法 transform {axis} 语法 '{full_value}'，不允许嵌套括号、表达式或额外 token"
            )));
        }
        if body.contains(',') {
            return Err(self.error(format!(
                "非法 transform {axis} 参数数量 '{full_value}'，只接受恰好 1 个无逗号参数"
            )));
        }
        let trimmed_body = body.trim_matches(|character: char| character.is_ascii_whitespace());
        if trimmed_body.is_empty() {
            return Err(self.error(format!(
                "非法 transform {axis} 参数为空 '{full_value}'，必须提供恰好 1 个参数"
            )));
        }
        parser(trimmed_body, full_value).map_err(|error| {
            self.error(format!(
                "非法 transform {axis} 参数 '{full_value}'：{error}"
            ))
        })
    }

    fn parse_transform_skew_axis(
        &self,
        rest: &str,
        full_value: &str,
        axis: &str,
    ) -> syn::Result<f32> {
        let Some(body) = rest.strip_suffix(')') else {
            return Err(self.error(format!(
                "非法 transform {axis} 语法 '{full_value}'，缺少右括号、括号或额外 token"
            )));
        };
        if body.contains('(') || body.contains(')') {
            return Err(self.error(format!(
                "非法 transform {axis} 语法 '{full_value}'，不允许嵌套括号、表达式或额外 token"
            )));
        }
        if body.contains(',') {
            return Err(self.error(format!(
                "非法 transform {axis} 参数数量 '{full_value}'，只接受恰好 1 个无逗号 deg 参数"
            )));
        }
        let trimmed_body = body.trim_matches(|character: char| character.is_ascii_whitespace());
        if trimmed_body.is_empty() {
            return Err(self.error(format!(
                "非法 transform {axis} 参数为空 '{full_value}'，必须提供 1 个 deg 角度"
            )));
        }
        self.parse_transform_skew_angle(trimmed_body, full_value)
            .map_err(|error| {
                self.error(format!(
                    "非法 transform {axis} 角度 '{full_value}'：{error}"
                ))
            })
    }

    fn parse_transform_matrix(
        &self,
        rest: &str,
        full_value: &str,
    ) -> syn::Result<(f32, f32, f32, f32, f32, f32)> {
        let Some(body) = rest.strip_suffix(')') else {
            return Err(self.error(format!(
                "非法 transform matrix 语法 '{full_value}'，缺少右括号、括号或额外 token"
            )));
        };
        if body.contains('(') || body.contains(')') {
            return Err(self.error(format!(
                "非法 transform matrix 语法 '{full_value}'，不允许嵌套括号/表达式或额外 token"
            )));
        }
        let trimmed_body = body.trim_matches(|character: char| character.is_ascii_whitespace());
        if trimmed_body.is_empty() {
            return Err(self.error(format!(
                "非法 transform matrix 参数数量 '{full_value}'，必须恰好 6 个逗号分隔参数"
            )));
        }
        let arguments: Vec<&str> = body.split(',').collect();
        if arguments.len() != 6 {
            return Err(self.error(format!(
                "非法 transform matrix 参数数量 '{full_value}'，必须恰好 6 个逗号分隔参数，禁止缺失逗号、空项或尾随逗号"
            )));
        }
        if arguments.iter().any(|argument| {
            argument
                .trim_matches(|character: char| character.is_ascii_whitespace())
                .is_empty()
        }) {
            return Err(self.error(format!(
                "非法 transform matrix 参数为空 '{full_value}'，六个参数均不能为空"
            )));
        }
        let a = self.parse_plain_decimal(arguments[0], "transform matrix")?;
        let b = self.parse_plain_decimal(arguments[1], "transform matrix")?;
        let c = self.parse_plain_decimal(arguments[2], "transform matrix")?;
        let d = self.parse_plain_decimal(arguments[3], "transform matrix")?;
        let tx = self.parse_plain_decimal(arguments[4], "transform matrix")?;
        let ty = self.parse_plain_decimal(arguments[5], "transform matrix")?;
        Ok((a, b, c, d, tx, ty))
    }

    fn parse_transform_skew(&self, rest: &str, full_value: &str) -> syn::Result<(f32, f32)> {
        let Some(body) = rest.strip_suffix(')') else {
            return Err(self.error(format!(
                "非法 transform skew 语法 '{full_value}'，缺少右括号、括号或额外 token"
            )));
        };
        if body.contains('(') || body.contains(')') {
            return Err(self.error(format!(
                "非法 transform skew 语法 '{full_value}'，不允许嵌套括号/表达式或额外 token"
            )));
        }
        let arguments: Vec<&str> = body.split(',').collect();
        if arguments.iter().any(|argument| {
            argument
                .trim_matches(|c: char| c.is_ascii_whitespace())
                .is_empty()
        }) {
            return Err(self.error(format!(
                "非法 transform skew 参数为空 '{full_value}'，仅支持 1 或 2 个角度"
            )));
        }
        if arguments.len() > 2 {
            return Err(self.error(format!(
                "非法 transform skew 参数数量 '{full_value}'，仅支持 1 或 2 个角度"
            )));
        }
        let x_degrees = self.parse_transform_skew_angle(arguments[0], full_value)?;
        let y_degrees = match arguments.get(1) {
            Some(argument) => self.parse_transform_skew_angle(argument, full_value)?,
            None => 0.0,
        };
        Ok((x_degrees, y_degrees))
    }

    fn parse_transform_skew_angle(&self, raw: &str, full_value: &str) -> syn::Result<f32> {
        let body = raw.trim_matches(|character: char| character.is_ascii_whitespace());
        if body.is_empty() {
            return Err(self.error(format!("非法 transform skew 参数为空 '{full_value}'")));
        }
        let Some(numeric_raw) = body.strip_suffix("deg") else {
            return Err(self.skew_suffix_error(body, full_value));
        };
        if numeric_raw.is_empty() {
            return Err(self.error(format!(
                "非法 transform skew 角度 '{full_value}'，deg 前缺少数值"
            )));
        }
        if numeric_raw
            .chars()
            .last()
            .is_some_and(|character| character.is_ascii_whitespace())
        {
            return Err(self.error(format!(
                "非法 transform skew 角度 '{full_value}'，数值与 deg 必须紧邻，不能有空白"
            )));
        }
        let lower = numeric_raw.to_ascii_lowercase();
        let unsigned_lower = lower.strip_prefix(['+', '-']).unwrap_or(&lower);
        if matches!(unsigned_lower, "nan" | "inf" | "infinity") {
            return Err(self.error(format!("非法 transform skew 非有限值 '{body}'")));
        }
        if numeric_raw
            .chars()
            .any(|character| character.is_ascii_whitespace())
            || unsigned_lower
                .chars()
                .any(|character| character.is_ascii_alphabetic())
        {
            return Err(self.error(format!(
                "非法 transform skew 数值/表达式 '{body}'，仅支持十进制角度并禁止计算表达式、缺失逗号或科学计数法"
            )));
        }
        self.parse_plain_decimal(numeric_raw, "transform skew")
    }

    fn skew_suffix_error(&self, body: &str, full_value: &str) -> syn::Error {
        let lower = body.to_ascii_lowercase();
        let unsigned = lower.strip_prefix(['+', '-']).unwrap_or(&lower);
        if matches!(unsigned, "nan" | "inf" | "infinity") {
            return self.error(format!("非法 transform skew 非有限值 '{body}'"));
        }
        if lower.ends_with("deg") {
            return self.error(format!(
                "非法 transform skew 单位 '{body}'，单位必须为小写 deg"
            ));
        }
        if ["rad", "turn", "grad", "%"]
            .iter()
            .any(|unit| lower.ends_with(unit))
        {
            return self.error(format!("非法 transform skew 单位 '{body}'，仅支持小写 deg"));
        }
        self.error(format!(
            "非法 transform skew 角度 '{full_value}'，必须带紧邻的小写 deg 单位"
        ))
    }

    fn parse_transform_rotate(&self, rest: &str, full_value: &str) -> syn::Result<f32> {
        let Some(body) = rest.strip_suffix(')') else {
            return Err(self.error(format!(
                "非法 transform rotate 语法 '{full_value}'，缺少右括号或包含额外 token"
            )));
        };
        if body.contains('(') || body.contains(')') || body.contains(',') {
            return Err(self.error(format!(
                "非法 transform rotate 表达式 '{full_value}'，仅支持单个十进制角度加 deg"
            )));
        }
        let body = body.trim_matches(|character: char| character.is_ascii_whitespace());
        if body.is_empty() {
            return Err(self.error("非法 transform rotate 参数，角度不能为空"));
        }
        let Some(numeric_raw) = body.strip_suffix("deg") else {
            return Err(self.rotate_suffix_error(body, full_value));
        };
        if numeric_raw.is_empty() {
            return Err(self.error(format!(
                "非法 transform rotate 角度 '{full_value}'，deg 前缺少数值"
            )));
        }
        if numeric_raw
            .chars()
            .last()
            .is_some_and(|character| character.is_ascii_whitespace())
        {
            return Err(self.error(format!(
                "非法 transform rotate 角度 '{full_value}'，数值与 deg 必须紧邻"
            )));
        }
        let lower = numeric_raw.to_ascii_lowercase();
        let unsigned_lower = lower.strip_prefix(['+', '-']).unwrap_or(&lower);
        if matches!(unsigned_lower, "nan" | "inf" | "infinity") {
            return Err(self.error(format!("非法 transform rotate 非有限值 '{body}'")));
        }
        if numeric_raw
            .chars()
            .any(|character| character.is_ascii_whitespace())
            || unsigned_lower
                .chars()
                .any(|character| character.is_ascii_alphabetic())
        {
            return Err(self.error(format!(
                "非法 transform rotate 数值 '{body}'，仅支持十进制角度并禁止表达式或科学计数法"
            )));
        }
        let degrees = self.parse_plain_decimal(numeric_raw, "transform rotate")?;
        normalize_rotate_degrees(f64::from(degrees))
            .ok_or_else(|| self.error(format!("非法 transform rotate 非有限值 '{body}'")))
    }

    fn rotate_suffix_error(&self, body: &str, full_value: &str) -> syn::Error {
        let lower = body.to_ascii_lowercase();
        let unsigned = lower.strip_prefix(['+', '-']).unwrap_or(&lower);
        if matches!(unsigned, "nan" | "inf" | "infinity") {
            return self.error(format!("非法 transform rotate 非有限值 '{body}'"));
        }
        if lower.ends_with("deg") {
            return self.error(format!(
                "非法 transform rotate 单位 '{body}'，单位必须为小写 deg"
            ));
        }
        if ["rad", "turn", "grad", "%"]
            .iter()
            .any(|unit| lower.ends_with(unit))
        {
            return self.error(format!(
                "非法 transform rotate 单位 '{body}'，仅支持小写 deg"
            ));
        }
        self.error(format!(
            "非法 transform rotate 角度 '{full_value}'，必须带小写 deg 单位"
        ))
    }

    fn parse_transform_origin(&self, value: &str) -> syn::Result<TransformOriginSpec> {
        let arguments: Vec<&str> = value.split_ascii_whitespace().collect();
        if arguments.len() != 2 {
            return Err(self.error(format!("非法 transform-origin 参数 '{value}'")));
        }
        Ok(TransformOriginSpec {
            x: self.parse_origin_coordinate(arguments[0], value)?,
            y: self.parse_origin_coordinate(arguments[1], value)?,
        })
    }

    fn parse_origin_coordinate(&self, raw: &str, full_value: &str) -> syn::Result<LengthSpec> {
        let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
        let percent_numeric = trimmed.strip_suffix('%');
        let numeric = percent_numeric
            .or_else(|| trimmed.strip_suffix("px"))
            .unwrap_or(trimmed);
        let parsed = self
            .parse_plain_decimal(numeric, "transform-origin")
            .map_err(|_| self.error(format!("非法 transform-origin 坐标 '{full_value}'")))?;
        Ok(if percent_numeric.is_some() {
            LengthSpec::Percent(parsed)
        } else {
            LengthSpec::Px(parsed)
        })
    }

    fn parse_scale_argument(&self, raw: &str, property: &str) -> syn::Result<f32> {
        let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
        let Some(number) = trimmed.strip_suffix('%') else {
            return self.parse_plain_decimal(trimmed, property);
        };
        let invalid_number = || self.error(format!("非法 {property} 数值 '{trimmed}'"));
        if number
            .chars()
            .any(|character| character.is_ascii_whitespace())
        {
            return Err(invalid_number());
        }
        let unsigned = number.strip_prefix(['+', '-']).unwrap_or(number);
        let valid = !unsigned.is_empty()
            && unsigned
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && unsigned
                .chars()
                .filter(|character| *character == '.')
                .count()
                <= 1
            && unsigned.chars().any(|character| character.is_ascii_digit());
        if !valid {
            return Err(invalid_number());
        }
        let percent = number.parse::<f64>().map_err(|_| invalid_number())?;
        if !percent.is_finite() {
            return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
        }
        let parsed = (percent / 100.0) as f32;
        if !parsed.is_finite() {
            return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
        }
        Ok(if parsed == 0.0 { 0.0 } else { parsed })
    }

    fn parse_plain_decimal(&self, raw: &str, property: &str) -> syn::Result<f32> {
        let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
        let unsigned = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
        let valid = !unsigned.is_empty()
            && unsigned
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && unsigned
                .chars()
                .filter(|character| *character == '.')
                .count()
                <= 1
            && unsigned.chars().any(|character| character.is_ascii_digit());
        if !valid {
            return Err(self.error(format!("非法 {property} 数值 '{trimmed}'")));
        }
        let parsed = trimmed
            .parse::<f32>()
            .map_err(|_| self.error(format!("非法 {property} 数值 '{trimmed}'")))?;
        if !parsed.is_finite() {
            return Err(self.error(format!("非法 {property} 非有限值 '{trimmed}'")));
        }
        Ok(if parsed == 0.0 { 0.0 } else { parsed })
    }

    fn parse_translate_coordinate(&self, raw: &str, full_value: &str) -> syn::Result<LengthSpec> {
        let trimmed = raw.trim_matches(|character: char| character.is_ascii_whitespace());
        if trimmed.is_empty() {
            return Err(self.error(format!("非法 transform 参数 '{full_value}'")));
        }
        let percent_numeric = trimmed.strip_suffix('%');
        let numeric = percent_numeric
            .or_else(|| trimmed.strip_suffix("px"))
            .unwrap_or(trimmed);
        let unsigned = numeric.strip_prefix(['+', '-']).unwrap_or(numeric);
        let valid = !unsigned.is_empty()
            && unsigned
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && unsigned
                .chars()
                .filter(|character| *character == '.')
                .count()
                <= 1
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
        let parsed = if parsed == 0.0 { 0.0 } else { parsed };
        Ok(if percent_numeric.is_some() {
            LengthSpec::Percent(parsed)
        } else {
            LengthSpec::Px(parsed)
        })
    }

    fn parse_color(&self, value: &str) -> syn::Result<(u8, u8, u8, u8)> {
        if value == "transparent" {
            return Ok((0, 0, 0, 0));
        }
        let Some(hex) = value.strip_prefix('#') else {
            return Err(self.error(format!("非法颜色 '{value}'")));
        };
        if !matches!(hex.len(), 6 | 8)
            || !hex.chars().all(|character| character.is_ascii_hexdigit())
        {
            return Err(self.error(format!("非法颜色 '{value}'")));
        }
        let parse_channel = |range: std::ops::Range<usize>| -> syn::Result<u8> {
            u8::from_str_radix(&hex[range], 16)
                .map_err(|_| self.error(format!("非法颜色 '{value}'")))
        };
        let red = parse_channel(0..2)?;
        let green = parse_channel(2..4)?;
        let blue = parse_channel(4..6)?;
        let alpha = if hex.len() == 8 {
            parse_channel(6..8)?
        } else {
            255
        };
        Ok((red, green, blue, alpha))
    }

    fn skip_whitespace(&mut self) {
        while let Some(character) = self.peek_char() {
            if !character.is_whitespace() {
                break;
            }
            self.position += character.len_utf8();
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }

    fn is_eof(&self) -> bool {
        self.position >= self.source.len()
    }

    fn error(&self, message: impl Into<String>) -> syn::Error {
        syn::Error::new(self.span, message.into())
    }
}

fn is_css_name_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let literal = syn::parse2::<LitStr>(input)?;
    let source = literal.value();
    let parser = CssParser::new(&source, literal.span());
    let rules = parser.parse()?;
    let rule_tokens = rules.into_iter().map(expand_rule);
    Ok(quote! {
        rgui_lang::StyleSheet::new(vec![#(#rule_tokens),*])
    })
}

fn expand_rule(rule: ParsedRule) -> TokenStream {
    let selector = expand_selector(&rule.selector_segments);
    let style = expand_style(&rule.style);
    quote! {
        rgui_lang::StyleRule {
            selector: #selector,
            style: #style,
        }
    }
}

fn expand_selector(segments: &[Vec<SelectorPart>]) -> TokenStream {
    let segments = segments.iter().map(|segment| {
        let parts = segment.iter().map(|part| match part {
            SelectorPart::Tag(tag) => {
                let tag = syn::Ident::new(tag, Span::call_site());
                quote! { rgui_lang::SelectorPart::Tag(rgui_lang::Tag::#tag) }
            }
            SelectorPart::Id(id) => quote! {
                rgui_lang::SelectorPart::Id(::std::string::String::from(#id))
            },
            SelectorPart::Class(class) => quote! {
                rgui_lang::SelectorPart::Class(::std::string::String::from(#class))
            },
        });
        quote! { vec![#(#parts),*] }
    });
    quote! {
        rgui_lang::Selector { segments: vec![#(#segments),*] }
    }
}

fn expand_style(style: &StyleSpec) -> TokenStream {
    let display_flex = expand_optional(style.display_flex.map(|value| quote! { #value }));
    let flex_direction = expand_optional(style.flex_direction.map(|direction| match direction {
        FlexDirection::Row => quote! { rgui_lang::FlexDirection::Row },
        FlexDirection::Column => quote! { rgui_lang::FlexDirection::Column },
    }));
    let gap = expand_optional(style.gap.map(expand_length));
    let row_gap = expand_optional(style.row_gap.map(expand_length));
    let column_gap = expand_optional(style.column_gap.map(expand_length));
    let padding = expand_optional(style.padding.map(expand_float));
    let width = expand_optional(style.width.map(expand_length));
    let height = expand_optional(style.height.map(expand_length));
    let margin = expand_optional(style.margin.map(expand_float));
    let min_width = expand_optional(style.min_width.map(expand_length));
    let max_width = expand_optional(style.max_width.map(expand_length));
    let min_height = expand_optional(style.min_height.map(expand_length));
    let max_height = expand_optional(style.max_height.map(expand_length));
    let box_sizing = expand_optional(style.box_sizing.map(|sizing| match sizing {
        BoxSizingSpec::BorderBox => quote! { rgui_lang::BoxSizing::BorderBox },
        BoxSizingSpec::ContentBox => quote! { rgui_lang::BoxSizing::ContentBox },
    }));
    let overflow = expand_optional(style.overflow.map(expand_overflow));
    let overflow_x = expand_optional(style.overflow_x.map(expand_overflow));
    let overflow_y = expand_optional(style.overflow_y.map(expand_overflow));
    let overflow_clip_margin = expand_optional(style.overflow_clip_margin.map(expand_float));
    let flex_grow = expand_optional(style.flex_grow.map(expand_float));
    let flex_shrink = expand_optional(style.flex_shrink.map(expand_float));
    let flex_basis = expand_optional(style.flex_basis.map(|basis| match basis {
        FlexBasis::Auto => quote! { rgui_lang::FlexBasis::Auto },
        FlexBasis::Px(value) => {
            let value = expand_float(value);
            quote! { rgui_lang::FlexBasis::Px(#value) }
        }
    }));
    let justify_content = expand_optional(style.justify_content.map(|justify| match justify {
        JustifyContent::FlexStart => quote! { rgui_lang::JustifyContent::FlexStart },
        JustifyContent::FlexEnd => quote! { rgui_lang::JustifyContent::FlexEnd },
        JustifyContent::Center => quote! { rgui_lang::JustifyContent::Center },
        JustifyContent::SpaceBetween => quote! { rgui_lang::JustifyContent::SpaceBetween },
        JustifyContent::SpaceAround => quote! { rgui_lang::JustifyContent::SpaceAround },
        JustifyContent::SpaceEvenly => quote! { rgui_lang::JustifyContent::SpaceEvenly },
    }));
    let align_items = expand_optional(style.align_items.map(|align| match align {
        AlignItems::Stretch => quote! { rgui_lang::AlignItems::Stretch },
        AlignItems::FlexStart => quote! { rgui_lang::AlignItems::FlexStart },
        AlignItems::FlexEnd => quote! { rgui_lang::AlignItems::FlexEnd },
        AlignItems::Center => quote! { rgui_lang::AlignItems::Center },
    }));
    let flex_wrap = expand_optional(style.flex_wrap.map(|flex_wrap| match flex_wrap {
        FlexWrap::Nowrap => quote! { rgui_lang::FlexWrap::Nowrap },
        FlexWrap::Wrap => quote! { rgui_lang::FlexWrap::Wrap },
        FlexWrap::WrapReverse => quote! { rgui_lang::FlexWrap::WrapReverse },
    }));
    let align_content = expand_optional(style.align_content.map(
        |align_content| match align_content {
            AlignContent::Stretch => quote! { rgui_lang::AlignContent::Stretch },
            AlignContent::FlexStart => quote! { rgui_lang::AlignContent::FlexStart },
            AlignContent::FlexEnd => quote! { rgui_lang::AlignContent::FlexEnd },
            AlignContent::Center => quote! { rgui_lang::AlignContent::Center },
            AlignContent::SpaceBetween => quote! { rgui_lang::AlignContent::SpaceBetween },
            AlignContent::SpaceAround => quote! { rgui_lang::AlignContent::SpaceAround },
            AlignContent::SpaceEvenly => quote! { rgui_lang::AlignContent::SpaceEvenly },
        },
    ));
    let align_self = expand_optional(style.align_self.map(|align_self| match align_self {
        AlignSelf::Auto => quote! { rgui_lang::AlignSelf::Auto },
        AlignSelf::Stretch => quote! { rgui_lang::AlignSelf::Stretch },
        AlignSelf::FlexStart => quote! { rgui_lang::AlignSelf::FlexStart },
        AlignSelf::FlexEnd => quote! { rgui_lang::AlignSelf::FlexEnd },
        AlignSelf::Center => quote! { rgui_lang::AlignSelf::Center },
    }));
    let order = expand_optional(style.order.map(|order| {
        let literal = Literal::i32_suffixed(order);
        quote! { #literal }
    }));
    let z_index = expand_optional(style.z_index.map(|z_index| match z_index {
        ZIndexSpec::Auto => quote! { rgui_lang::ZIndex::Auto },
        ZIndexSpec::Integer(value) => {
            let literal = Literal::i32_suffixed(value);
            quote! { rgui_lang::ZIndex::Integer(#literal) }
        }
    }));
    let position = expand_optional(style.position.map(|position| match position {
        PositionSpec::Static => quote! { rgui_lang::Position::Static },
        PositionSpec::Relative => quote! { rgui_lang::Position::Relative },
        PositionSpec::Absolute => quote! { rgui_lang::Position::Absolute },
        PositionSpec::Fixed => quote! { rgui_lang::Position::Fixed },
        PositionSpec::Sticky => quote! { rgui_lang::Position::Sticky },
    }));
    let top = expand_optional(style.top.map(expand_inset));
    let right = expand_optional(style.right.map(expand_inset));
    let bottom = expand_optional(style.bottom.map(expand_inset));
    let left = expand_optional(style.left.map(expand_inset));
    let transform = expand_optional(style.transform.as_ref().map(|transforms| {
        if let [transform] = transforms.as_slice() {
            return match *transform {
                TransformSpec::Translate { x, y } => {
                    let x = expand_length(x);
                    let y = expand_length(y);
                    quote! { rgui_lang::Transform::Translate { x: #x, y: #y } }
                }
                TransformSpec::Scale { x, y } => {
                    let x = expand_float(x);
                    let y = expand_float(y);
                    quote! { rgui_lang::Transform::Scale { x: #x, y: #y } }
                }
                TransformSpec::Rotate { degrees } => {
                    let degrees = expand_float(degrees);
                    quote! { rgui_lang::Transform::Rotate { degrees: #degrees } }
                }
                TransformSpec::Skew {
                    x_degrees,
                    y_degrees,
                } => {
                    let x_degrees = expand_float(x_degrees);
                    let y_degrees = expand_float(y_degrees);
                    quote! {
                        rgui_lang::Transform::Skew {
                            x_degrees: #x_degrees,
                            y_degrees: #y_degrees,
                        }
                    }
                }
                TransformSpec::Matrix { a, b, c, d, tx, ty } => {
                    let a = expand_float(a);
                    let b = expand_float(b);
                    let c = expand_float(c);
                    let d = expand_float(d);
                    let tx = expand_float(tx);
                    let ty = expand_float(ty);
                    quote! {
                        rgui_lang::Transform::Matrix {
                            a: #a,
                            b: #b,
                            c: #c,
                            d: #d,
                            tx: #tx,
                            ty: #ty,
                        }
                    }
                }
            };
        }
        let functions = transforms.iter().copied().map(|transform| match transform {
            TransformSpec::Translate { x, y } => {
                let x = expand_length(x);
                let y = expand_length(y);
                quote! { rgui_lang::TransformFunction::Translate { x: #x, y: #y } }
            }
            TransformSpec::Scale { x, y } => {
                let x = expand_float(x);
                let y = expand_float(y);
                quote! { rgui_lang::TransformFunction::Scale { x: #x, y: #y } }
            }
            TransformSpec::Rotate { degrees } => {
                let degrees = expand_float(degrees);
                quote! { rgui_lang::TransformFunction::Rotate { degrees: #degrees } }
            }
            TransformSpec::Skew {
                x_degrees,
                y_degrees,
            } => {
                let x_degrees = expand_float(x_degrees);
                let y_degrees = expand_float(y_degrees);
                quote! {
                    rgui_lang::TransformFunction::Skew {
                        x_degrees: #x_degrees,
                        y_degrees: #y_degrees,
                    }
                }
            }
            TransformSpec::Matrix { a, b, c, d, tx, ty } => {
                let a = expand_float(a);
                let b = expand_float(b);
                let c = expand_float(c);
                let d = expand_float(d);
                let tx = expand_float(tx);
                let ty = expand_float(ty);
                quote! {
                    rgui_lang::TransformFunction::Matrix {
                        a: #a,
                        b: #b,
                        c: #c,
                        d: #d,
                        tx: #tx,
                        ty: #ty,
                    }
                }
            }
        });
        quote! {
            rgui_lang::Transform::List(
                rgui_lang::TransformList::new(&[#(#functions),*])
                    .unwrap_or_else(|_| unreachable!("style! transform 列表已在编译期校验"))
            )
        }
    }));
    let transform_origin = expand_optional(style.transform_origin.map(|origin| {
        let x = expand_length(origin.x);
        let y = expand_length(origin.y);
        quote! { rgui_lang::TransformOrigin { x: #x, y: #y } }
    }));
    let background_color = expand_optional(style.background_color.map(expand_color));
    let border_color = expand_optional(style.border_color.map(expand_color));
    let border_width = expand_optional(style.border_width.map(expand_float));
    let border_radius = expand_optional(style.border_radius.map(expand_float));
    quote! {
        rgui_lang::Style {
            display_flex: #display_flex,
            flex_direction: #flex_direction,
            gap: #gap,
            row_gap: #row_gap,
            column_gap: #column_gap,
            padding: #padding,
            width: #width,
            height: #height,
            margin: #margin,
            min_width: #min_width,
            max_width: #max_width,
            min_height: #min_height,
            max_height: #max_height,
            box_sizing: #box_sizing,
            overflow: #overflow,
            overflow_x: #overflow_x,
            overflow_y: #overflow_y,
            overflow_clip_margin: #overflow_clip_margin,
            flex_grow: #flex_grow,
            flex_shrink: #flex_shrink,
            flex_basis: #flex_basis,
            justify_content: #justify_content,
            align_items: #align_items,
            flex_wrap: #flex_wrap,
            align_content: #align_content,
            align_self: #align_self,
            order: #order,
            z_index: #z_index,
            position: #position,
            top: #top,
            right: #right,
            bottom: #bottom,
            left: #left,
            transform: #transform,
            transform_origin: #transform_origin,
            background_color: #background_color,
            border_color: #border_color,
            border_width: #border_width,
            border_radius: #border_radius,
        }
    }
}

fn expand_optional(value: Option<TokenStream>) -> TokenStream {
    match value {
        Some(value) => quote! { ::std::option::Option::Some(#value) },
        None => quote! { ::std::option::Option::None },
    }
}

fn expand_overflow(overflow: OverflowSpec) -> TokenStream {
    match overflow {
        OverflowSpec::Visible => quote! { rgui_lang::Overflow::Visible },
        OverflowSpec::Clip => quote! { rgui_lang::Overflow::Clip },
        OverflowSpec::Hidden => quote! { rgui_lang::Overflow::Hidden },
        OverflowSpec::Scroll => quote! { rgui_lang::Overflow::Scroll },
        OverflowSpec::Auto => quote! { rgui_lang::Overflow::Auto },
    }
}

fn expand_float(value: f32) -> TokenStream {
    let literal = Literal::f32_suffixed(value);
    quote! { #literal }
}

fn normalize_rotate_degrees(degrees: f64) -> Option<f32> {
    let wrapped = degrees.rem_euclid(360.0);
    let normalized = if wrapped == 360.0 {
        0.0
    } else if wrapped > 180.0 {
        wrapped - 360.0
    } else {
        wrapped
    };
    let normalized = if normalized == 0.0 { 0.0 } else { normalized };
    let normalized = normalized as f32;
    normalized
        .is_finite()
        .then_some(if normalized == 0.0 { 0.0 } else { normalized })
}

fn expand_length(length: LengthSpec) -> TokenStream {
    match length {
        LengthSpec::Px(value) => {
            let value = expand_float(value);
            quote! { rgui_lang::Length::Px(#value) }
        }
        LengthSpec::Percent(value) => {
            let value = expand_float(value);
            quote! { rgui_lang::Length::Percent(#value) }
        }
    }
}

fn expand_inset(inset: InsetSpec) -> TokenStream {
    match inset {
        InsetSpec::Auto => quote! { rgui_lang::Inset::Auto },
        InsetSpec::Px(value) => {
            let value = expand_float(value);
            quote! { rgui_lang::Inset::Px(#value) }
        }
        InsetSpec::Percent(value) => {
            let value = expand_float(value);
            quote! { rgui_lang::Inset::Percent(#value) }
        }
    }
}

fn expand_color((red, green, blue, alpha): (u8, u8, u8, u8)) -> TokenStream {
    quote! { rgui_graphics_core::Color::rgba(#red, #green, #blue, #alpha) }
}
