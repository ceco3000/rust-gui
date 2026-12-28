use proc_macro2::{Literal, Span, TokenStream};
use quote::quote;
use syn::LitStr;

#[derive(Default)]
struct StyleSpec {
    display_flex: Option<bool>,
    flex_direction: Option<FlexDirection>,
    gap: Option<f32>,
    padding: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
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
            "gap" => style.gap = Some(self.parse_length(value)?),
            "padding" => style.padding = Some(self.parse_length(value)?),
            "width" => style.width = Some(self.parse_length(value)?),
            "height" => style.height = Some(self.parse_length(value)?),
            "background-color" => style.background_color = Some(self.parse_color(value)?),
            "border-color" => style.border_color = Some(self.parse_color(value)?),
            "border-width" => style.border_width = Some(self.parse_length(value)?),
            "border-radius" => style.border_radius = Some(self.parse_length(value)?),
            _ => return Err(self.error(format!("不支持的 CSS 属性 '{property}'"))),
        }
        Ok(())
    }

    fn parse_length(&self, value: &str) -> syn::Result<f32> {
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
            return Err(self.error(format!("非法长度 '{value}'")));
        }
        let parsed = numeric
            .parse::<f32>()
            .map_err(|_| self.error(format!("非法长度 '{value}'")))?;
        if !parsed.is_finite() || parsed < 0.0 {
            return Err(self.error(format!("非法长度 '{value}'")));
        }
        Ok(parsed)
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
    let gap = expand_optional(style.gap.map(expand_float));
    let padding = expand_optional(style.padding.map(expand_float));
    let width = expand_optional(style.width.map(expand_float));
    let height = expand_optional(style.height.map(expand_float));
    let background_color = expand_optional(style.background_color.map(expand_color));
    let border_color = expand_optional(style.border_color.map(expand_color));
    let border_width = expand_optional(style.border_width.map(expand_float));
    let border_radius = expand_optional(style.border_radius.map(expand_float));
    quote! {
        rgui_lang::Style {
            display_flex: #display_flex,
            flex_direction: #flex_direction,
            gap: #gap,
            padding: #padding,
            width: #width,
            height: #height,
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

fn expand_float(value: f32) -> TokenStream {
    let literal = Literal::f32_suffixed(value);
    quote! { #literal }
}

fn expand_color((red, green, blue, alpha): (u8, u8, u8, u8)) -> TokenStream {
    quote! { rgui_graphics_core::Color::rgba(#red, #green, #blue, #alpha) }
}
