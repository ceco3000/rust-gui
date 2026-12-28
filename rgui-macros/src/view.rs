use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use quote::quote;
use syn::LitStr;

#[derive(Clone, Copy)]
enum TagName {
    Column,
    Row,
    Panel,
    Label,
    Button,
}

impl TagName {
    fn parse(ident: &Ident) -> syn::Result<Self> {
        match ident.to_string().as_str() {
            "Column" => Ok(Self::Column),
            "Row" => Ok(Self::Row),
            "Panel" => Ok(Self::Panel),
            "Label" => Ok(Self::Label),
            "Button" => Ok(Self::Button),
            other => Err(syn::Error::new(
                ident.span(),
                format!("不支持的标签 '{other}'"),
            )),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Column => "Column",
            Self::Row => "Row",
            Self::Panel => "Panel",
            Self::Label => "Label",
            Self::Button => "Button",
        }
    }

    const fn allows_children(self) -> bool {
        matches!(self, Self::Column | Self::Row | Self::Panel)
    }

    const fn requires_label(self) -> bool {
        matches!(self, Self::Label | Self::Button)
    }
}

enum AttrValue {
    Static(LitStr),
    Dynamic(TokenStream),
}

enum ParsedAttr {
    Class(AttrValue),
    Id(AttrValue),
    Label(AttrValue),
    OnClick(AttrValue),
}

enum AttrKind {
    Class,
    Id,
    Label,
    OnClick,
}

impl AttrKind {
    fn into_parsed(self, value: AttrValue) -> ParsedAttr {
        match self {
            Self::Class => ParsedAttr::Class(value),
            Self::Id => ParsedAttr::Id(value),
            Self::Label => ParsedAttr::Label(value),
            Self::OnClick => ParsedAttr::OnClick(value),
        }
    }
}

enum ParsedChild {
    Node(ParsedElement),
    Expr(TokenStream),
}

struct ParsedElement {
    tag: TagName,
    attrs: Vec<ParsedAttr>,
    children: Vec<ParsedChild>,
}

struct ViewParser {
    tokens: Vec<TokenTree>,
    position: usize,
}

impl ViewParser {
    fn new(input: TokenStream) -> Self {
        Self {
            tokens: input.into_iter().collect(),
            position: 0,
        }
    }

    fn parse(mut self) -> syn::Result<ParsedElement> {
        if self.tokens.is_empty() {
            return Err(syn::Error::new(Span::call_site(), "view! 需要一个根标签"));
        }
        let element = self.parse_element()?;
        if let Some(token) = self.peek().cloned() {
            return Err(syn::Error::new(token.span(), "view! 只允许一个根标签"));
        }
        Ok(element)
    }

    fn parse_element(&mut self) -> syn::Result<ParsedElement> {
        let start_span = self.current_span();
        if !self.peek_punct('<') {
            return Err(syn::Error::new(start_span, "view! 标签必须以 '<' 开始"));
        }
        self.position += 1;

        let tag_ident = self
            .next_ident()
            .ok_or_else(|| syn::Error::new(self.current_span(), "view! 标签名必须是标识符"))?;
        let tag_name = tag_ident.to_string();
        let tag = TagName::parse(&tag_ident)?;

        let mut attrs = Vec::new();
        let self_closing = loop {
            if self.peek_punct('>') {
                self.position += 1;
                break false;
            }
            if self.peek_punct('/') && self.peek_punct_at(1, '>') {
                self.position += 2;
                break true;
            }
            if self.peek().is_none() {
                return Err(syn::Error::new(
                    tag_ident.span(),
                    format!("标签 <{tag_name}> 缺少 '>'"),
                ));
            }
            attrs.push(self.parse_attr()?);
        };

        let mut children = Vec::new();
        if !self_closing {
            loop {
                if self.peek_closing_tag() {
                    self.position += 2;
                    let close_ident = self.next_ident().ok_or_else(|| {
                        syn::Error::new(self.current_span(), "view! 闭合标签缺少标签名")
                    })?;
                    self.expect_punct('>', "view! 闭合标签缺少 '>'")?;
                    if close_ident != tag_name {
                        return Err(syn::Error::new(
                            close_ident.span(),
                            format!("闭合标签 </{}> 与 <{}> 不匹配", close_ident, tag_name),
                        ));
                    }
                    break;
                }

                if !tag.allows_children() {
                    return Err(syn::Error::new(
                        self.current_span(),
                        format!("<{tag_name}> 不能包含子节点"),
                    ));
                }

                match self.peek().cloned() {
                    Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                        self.position += 1;
                        children.push(ParsedChild::Expr(group.stream()));
                    }
                    Some(TokenTree::Punct(punct)) if punct.as_char() == '<' => {
                        children.push(ParsedChild::Node(self.parse_element()?));
                    }
                    Some(token) => {
                        return Err(syn::Error::new(
                            token.span(),
                            format!("<{tag_name}> 的子节点只能是标签或 {{...}} 表达式"),
                        ));
                    }
                    None => {
                        return Err(syn::Error::new(
                            tag_ident.span(),
                            format!("标签 <{tag_name}> 缺少闭合标签 </{tag_name}>"),
                        ));
                    }
                }
            }
        }

        if tag.requires_label()
            && !attrs
                .iter()
                .any(|attr| matches!(attr, ParsedAttr::Label(_)))
        {
            return Err(syn::Error::new(
                tag_ident.span(),
                format!("<{tag_name}> 必须提供 label 属性"),
            ));
        }

        Ok(ParsedElement {
            tag,
            attrs,
            children,
        })
    }

    fn parse_attr(&mut self) -> syn::Result<ParsedAttr> {
        let first = self
            .next_ident()
            .ok_or_else(|| syn::Error::new(self.current_span(), "view! 属性名必须是标识符"))?;
        let attr_span = first.span();
        let mut name = first.to_string();
        while self.peek_punct('-') {
            if matches!(
                self.tokens.get(self.position + 1),
                Some(TokenTree::Ident(_))
            ) {
                self.position += 1;
                let next = self
                    .next_ident()
                    .ok_or_else(|| syn::Error::new(attr_span, "view! 属性名不完整"))?;
                name.push('-');
                name.push_str(&next.to_string());
            } else {
                break;
            }
        }

        let attr_kind = match name.as_str() {
            "class" => AttrKind::Class,
            "id" => AttrKind::Id,
            "label" => AttrKind::Label,
            "on-click" => AttrKind::OnClick,
            _ => {
                return Err(syn::Error::new(attr_span, format!("不支持的属性 '{name}'")));
            }
        };

        if !self.peek_punct('=') {
            return Err(syn::Error::new(
                attr_span,
                format!("属性 '{name}' 缺少 '='"),
            ));
        }
        self.position += 1;
        let value = self.parse_attr_value(&name, attr_span)?;

        Ok(attr_kind.into_parsed(value))
    }

    fn parse_attr_value(&mut self, name: &str, attr_span: Span) -> syn::Result<AttrValue> {
        match self.peek().cloned() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                self.position += 1;
                Ok(AttrValue::Dynamic(group.stream()))
            }
            Some(TokenTree::Literal(literal)) => {
                let span = literal.span();
                let tokens: TokenStream = TokenTree::Literal(literal).into();
                let value = syn::parse2::<LitStr>(tokens).map_err(|_| {
                    syn::Error::new(
                        span,
                        format!("属性 '{name}' 的值必须是字符串字面量或 {{...}} 表达式"),
                    )
                })?;
                self.position += 1;
                Ok(AttrValue::Static(value))
            }
            Some(token) => Err(syn::Error::new(
                token.span(),
                format!("属性 '{name}' 的值必须是字符串字面量或 {{...}} 表达式"),
            )),
            None => Err(syn::Error::new(attr_span, format!("属性 '{name}' 缺少值"))),
        }
    }

    fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.position)
    }

    fn current_span(&self) -> Span {
        self.peek().map_or_else(Span::call_site, TokenTree::span)
    }

    fn next_ident(&mut self) -> Option<Ident> {
        match self.peek().cloned() {
            Some(TokenTree::Ident(ident)) => {
                self.position += 1;
                Some(ident)
            }
            _ => None,
        }
    }

    fn peek_punct(&self, character: char) -> bool {
        matches!(self.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == character)
    }

    fn peek_punct_at(&self, offset: usize, character: char) -> bool {
        matches!(
            self.tokens.get(self.position + offset),
            Some(TokenTree::Punct(punct)) if punct.as_char() == character
        )
    }

    fn expect_punct(&mut self, character: char, message: &str) -> syn::Result<()> {
        if self.peek_punct(character) {
            self.position += 1;
            Ok(())
        } else {
            Err(syn::Error::new(self.current_span(), message))
        }
    }

    fn peek_closing_tag(&self) -> bool {
        self.peek_punct('<') && self.peek_punct_at(1, '/')
    }
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let element = ViewParser::new(input).parse()?;
    Ok(expand_element(&element))
}

fn expand_element(element: &ParsedElement) -> TokenStream {
    let tag = Ident::new(element.tag.as_str(), Span::call_site());
    let mut expression = quote! { rgui_lang::ViewNode::new(rgui_lang::Tag::#tag) };

    for attr in &element.attrs {
        expression = match attr {
            ParsedAttr::Class(value) => match value {
                AttrValue::Static(literal) => quote! { #expression.class_str(#literal) },
                AttrValue::Dynamic(tokens) => quote! { #expression.class_dynamic(#tokens) },
            },
            ParsedAttr::Id(value) => match value {
                AttrValue::Static(literal) => quote! { #expression.id(#literal) },
                AttrValue::Dynamic(tokens) => quote! { #expression.id(#tokens) },
            },
            ParsedAttr::Label(value) => match value {
                AttrValue::Static(literal) => quote! { #expression.label_static(#literal) },
                AttrValue::Dynamic(tokens) => quote! { #expression.label_dynamic(#tokens) },
            },
            ParsedAttr::OnClick(value) => {
                let message = match value {
                    AttrValue::Static(literal) => quote! { #literal },
                    AttrValue::Dynamic(tokens) => quote! { #tokens },
                };
                quote! {
                    #expression.event(rgui_lang::EventBinding {
                        name: "click",
                        message: #message,
                    })
                }
            }
        };
    }

    for child in &element.children {
        let child = match child {
            ParsedChild::Node(node) => expand_element(node),
            ParsedChild::Expr(tokens) => quote! { #tokens },
        };
        expression = quote! {
            #expression.extend_child(
                rgui_lang::IntoViewChildren::into_children(#child)
            )
        };
    }

    expression
}
