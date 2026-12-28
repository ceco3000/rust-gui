use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    BinOp, Block, Expr, ExprMethodCall, ExprPath, GenericArgument, Local, Pat, Path, PathArguments,
    QSelf, ReturnType, Stmt, Type, UnOp,
};

const LOOP_ERROR: &str = "script! 不支持循环语句，行为必须是静态有限代码";
const DYNAMIC_IDENTIFIERS: [&str; 4] = ["eval", "Function", "import", "require"];

pub(crate) fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let block = parse_script(input)?;
    Ok(quote! { #block })
}

fn parse_script(tokens: TokenStream) -> syn::Result<Block> {
    let block = syn::parse2::<Block>(quote!({ #tokens }))?;
    validate_script(&block)?;
    Ok(block)
}

fn validate_script(block: &Block) -> syn::Result<()> {
    validate_no_loops(block)?;
    validate_dynamic_identifiers(block)?;
    validate_no_attributes(block)?;
    validate_block_statements(block)
}

struct LoopFinder {
    error: Option<syn::Error>,
}

impl LoopFinder {
    fn new() -> Self {
        Self { error: None }
    }

    fn record(&mut self, span: Span) {
        if self.error.is_none() {
            self.error = Some(syn::Error::new(span, LOOP_ERROR));
        }
    }
}

impl<'ast> Visit<'ast> for LoopFinder {
    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.record(node.while_token.span);
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.record(node.loop_token.span);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.record(node.for_token.span);
    }
}

fn validate_no_loops(block: &Block) -> syn::Result<()> {
    let mut finder = LoopFinder::new();
    finder.visit_block(block);
    match finder.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct DynamicIdentifierFinder {
    error: Option<syn::Error>,
}

impl DynamicIdentifierFinder {
    fn new() -> Self {
        Self { error: None }
    }
}

fn dynamic_identifier(ident: &Ident) -> Option<String> {
    let rendered = ident.to_string();
    let name = rendered.strip_prefix("r#").unwrap_or(&rendered);
    if DYNAMIC_IDENTIFIERS.contains(&name) {
        Some(name.to_owned())
    } else {
        None
    }
}

impl<'ast> Visit<'ast> for DynamicIdentifierFinder {
    fn visit_ident(&mut self, ident: &'ast Ident) {
        if self.error.is_none() {
            if let Some(name) = dynamic_identifier(ident) {
                self.error = Some(syn::Error::new(
                    ident.span(),
                    format!("script! 禁止动态执行标识符 '{name}'"),
                ));
            }
        }
        visit::visit_ident(self, ident);
    }
}

fn validate_dynamic_identifiers(block: &Block) -> syn::Result<()> {
    let mut finder = DynamicIdentifierFinder::new();
    finder.visit_block(block);
    match finder.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct AttributeFinder {
    error: Option<syn::Error>,
}

impl<'ast> Visit<'ast> for AttributeFinder {
    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        if self.error.is_none() {
            self.error = Some(syn::Error::new(attribute.span(), "script! 不支持属性"));
        }
    }
}

fn validate_no_attributes(block: &Block) -> syn::Result<()> {
    let mut finder = AttributeFinder { error: None };
    finder.visit_block(block);
    match finder.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn validate_block_statements(block: &Block) -> syn::Result<()> {
    for statement in &block.stmts {
        validate_statement(statement)?;
    }
    Ok(())
}

fn validate_statement(statement: &Stmt) -> syn::Result<()> {
    match statement {
        Stmt::Local(local) => validate_local(local),
        Stmt::Expr(expression, _) => validate_expression(expression),
        Stmt::Item(item) => Err(unsupported(item.span(), " item 定义")),
        Stmt::Macro(mac) => Err(unsupported(mac.mac.span(), "宏调用")),
    }
}

fn validate_local(local: &Local) -> syn::Result<()> {
    validate_pattern(&local.pat)?;
    let Some(init) = &local.init else {
        return Ok(());
    };
    if let Some((_, diverge)) = &init.diverge {
        return Err(unsupported(diverge.span(), " let-else"));
    }
    validate_expression(&init.expr)
}

fn validate_pattern(pattern: &Pat) -> syn::Result<()> {
    match pattern {
        Pat::Ident(pattern) => {
            if let Some((_, subpattern)) = &pattern.subpat {
                validate_pattern(subpattern)?;
            }
            Ok(())
        }
        Pat::Wild(_) => Ok(()),
        Pat::Paren(pattern) => validate_pattern(&pattern.pat),
        Pat::Reference(pattern) => validate_pattern(&pattern.pat),
        Pat::Tuple(pattern) => {
            for element in &pattern.elems {
                validate_pattern(element)?;
            }
            Ok(())
        }
        Pat::Type(pattern) => {
            validate_pattern(&pattern.pat)?;
            validate_type(&pattern.ty)
        }
        _ => Err(unsupported(pattern.span(), "该变量模式")),
    }
}

fn validate_type(ty: &Type) -> syn::Result<()> {
    match ty {
        Type::Path(path) => {
            if let Some(qself) = &path.qself {
                validate_qself(qself)?;
            }
            validate_path(&path.path)
        }
        Type::Reference(reference) => validate_type(&reference.elem),
        Type::Tuple(tuple) => {
            for element in &tuple.elems {
                validate_type(element)?;
            }
            Ok(())
        }
        Type::Array(array) => validate_type(&array.elem),
        Type::Slice(slice) => validate_type(&slice.elem),
        Type::Paren(paren) => validate_type(&paren.elem),
        Type::Group(group) => validate_type(&group.elem),
        _ => Err(unsupported(ty.span(), "该类型")),
    }
}

fn validate_qself(qself: &QSelf) -> syn::Result<()> {
    validate_type(&qself.ty)
}

fn validate_path(path: &Path) -> syn::Result<()> {
    for segment in &path.segments {
        validate_path_arguments(&segment.arguments)?;
    }
    Ok(())
}

fn validate_path_arguments(arguments: &PathArguments) -> syn::Result<()> {
    match arguments {
        PathArguments::None => Ok(()),
        PathArguments::AngleBracketed(arguments) => {
            for argument in &arguments.args {
                match argument {
                    GenericArgument::Lifetime(_) => {}
                    GenericArgument::Type(ty) => validate_type(ty)?,
                    GenericArgument::Const(expression) => validate_expression(expression)?,
                    _ => return Err(unsupported(argument.span(), "该泛型参数")),
                }
            }
            Ok(())
        }
        PathArguments::Parenthesized(arguments) => {
            for input in &arguments.inputs {
                validate_type(input)?;
            }
            match &arguments.output {
                ReturnType::Default => Ok(()),
                ReturnType::Type(_, ty) => validate_type(ty),
            }
        }
    }
}

fn validate_expression(expression: &Expr) -> syn::Result<()> {
    match expression {
        Expr::Assign(assign) => {
            validate_expression(&assign.left)?;
            validate_expression(&assign.right)
        }
        Expr::Binary(binary) => {
            validate_binary_operator(binary.op)?;
            validate_expression(&binary.left)?;
            validate_expression(&binary.right)
        }
        Expr::Unary(unary) => {
            if !matches!(unary.op, UnOp::Not(_) | UnOp::Neg(_)) {
                return Err(unsupported(unary.span(), "该一元运算"));
            }
            validate_expression(&unary.expr)
        }
        Expr::If(conditional) => {
            validate_expression(&conditional.cond)?;
            validate_block_statements(&conditional.then_branch)?;
            if let Some((_, else_branch)) = &conditional.else_branch {
                validate_expression(else_branch)?;
            }
            Ok(())
        }
        Expr::Block(block) => {
            if let Some(label) = &block.label {
                return Err(unsupported(label.span(), "带标签的代码块"));
            }
            validate_block_statements(&block.block)
        }
        Expr::Paren(paren) => validate_expression(&paren.expr),
        Expr::Path(path) => validate_expr_path(path),
        Expr::Lit(_) => Ok(()),
        Expr::Field(field) => validate_expression(&field.base),
        Expr::Index(index) => {
            validate_expression(&index.expr)?;
            validate_expression(&index.index)
        }
        Expr::Call(call) => {
            validate_expression(&call.func)?;
            for argument in &call.args {
                validate_expression(argument)?;
            }
            Ok(())
        }
        Expr::MethodCall(method) => validate_method_call(method),
        Expr::Reference(reference) => validate_expression(&reference.expr),
        Expr::Group(group) => validate_expression(&group.expr),
        _ => Err(unsupported(
            expression.span(),
            describe_unsupported_expression(expression),
        )),
    }
}

fn validate_expr_path(path: &ExprPath) -> syn::Result<()> {
    if let Some(qself) = &path.qself {
        validate_qself(qself)?;
    }
    validate_path(&path.path)
}

fn validate_method_call(method: &ExprMethodCall) -> syn::Result<()> {
    validate_expression(&method.receiver)?;
    if let Some(turbofish) = &method.turbofish {
        for argument in &turbofish.args {
            match argument {
                GenericArgument::Lifetime(_) => {}
                GenericArgument::Type(ty) => validate_type(ty)?,
                GenericArgument::Const(expression) => validate_expression(expression)?,
                _ => return Err(unsupported(argument.span(), "该泛型参数")),
            }
        }
    }
    for argument in &method.args {
        validate_expression(argument)?;
    }
    Ok(())
}

fn validate_binary_operator(operator: BinOp) -> syn::Result<()> {
    let allowed = matches!(
        operator,
        BinOp::Add(_)
            | BinOp::Sub(_)
            | BinOp::Mul(_)
            | BinOp::Div(_)
            | BinOp::Rem(_)
            | BinOp::Eq(_)
            | BinOp::Lt(_)
            | BinOp::Le(_)
            | BinOp::Ne(_)
            | BinOp::Ge(_)
            | BinOp::Gt(_)
            | BinOp::And(_)
            | BinOp::Or(_)
            | BinOp::AddAssign(_)
            | BinOp::SubAssign(_)
            | BinOp::MulAssign(_)
            | BinOp::DivAssign(_)
    );
    if allowed {
        Ok(())
    } else {
        Err(unsupported(operator.span(), "该二元运算"))
    }
}

fn describe_unsupported_expression(expression: &Expr) -> &'static str {
    match expression {
        Expr::Match(_) => " match 表达式",
        Expr::Closure(_) => "闭包",
        Expr::Async(_) => " async 块",
        Expr::Await(_) => " await 表达式",
        Expr::Unsafe(_) => " unsafe 块",
        Expr::Macro(_) => "宏调用",
        Expr::Struct(_) => "结构体字面量",
        Expr::Array(_) | Expr::Repeat(_) => "数组表达式",
        Expr::Tuple(_) => "元组表达式",
        Expr::Return(_) => " return 表达式",
        Expr::Break(_) => " break 表达式",
        Expr::Continue(_) => " continue 表达式",
        Expr::Cast(_) => "类型转换",
        Expr::Range(_) => "范围表达式",
        Expr::Try(_) => " ? 运算符",
        Expr::Const(_) => " const 块",
        Expr::RawAddr(_) => "裸指针取地址",
        _ => "该表达式",
    }
}

fn unsupported(span: Span, feature: &str) -> syn::Error {
    syn::Error::new(span, format!("script! 不支持{feature}"))
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::Error;

    use super::parse_script;

    fn expect_error(tokens: proc_macro2::TokenStream) -> Error {
        match parse_script(tokens) {
            Ok(_) => panic!("expected script! validation error"),
            Err(error) => error,
        }
    }

    #[test]
    fn accepts_reference_field_parentheses_and_path_calls() {
        let tokens = quote! {
            if (state.button.count < 10) {
                rgui_component_button::update(&mut state.button, event.button);
                state.button.count = (state.button.count + 1);
            } else {
                state.button.count = 0;
            }
        };
        parse_script(tokens).expect("supported script subset");
    }

    #[test]
    fn rejects_while_loops_and_dynamic_identifiers() {
        let loop_error = expect_error(quote! { while state.count < 10 { state.count += 1; } });
        assert!(loop_error
            .to_string()
            .contains("script! 不支持循环语句，行为必须是静态有限代码"));

        let dynamic_error = expect_error(quote! { eval(state.code); });
        assert!(dynamic_error
            .to_string()
            .contains("script! 禁止动态执行标识符 'eval'"));
    }

    #[test]
    fn rejects_other_loops_before_whitelist_checks() {
        for tokens in [
            quote! { loop { state.count += 1; } },
            quote! { for item in state.items { item; } },
        ] {
            let error = expect_error(tokens);
            assert_eq!(
                error.to_string(),
                "script! 不支持循环语句，行为必须是静态有限代码"
            );
        }
    }

    #[test]
    fn rejects_dynamic_names_in_any_path_or_member_position() {
        for name in ["Function", "import", "require"] {
            let tokens = match name {
                "Function" => quote! { state.Function; },
                "import" => quote! { module::import(); },
                _ => quote! { require("code"); },
            };
            let error = expect_error(tokens);
            assert!(error
                .to_string()
                .contains(&format!("script! 禁止动态执行标识符 '{name}'")));
        }
    }

    #[test]
    fn rejects_non_whitelisted_constructs() {
        for tokens in [
            quote! { match state.count { 0 => {}, _ => {} } },
            quote! { let callback = |value| value; },
            quote! { unsafe { state.count += 1; } },
            quote! { println!("count"); },
            quote! { struct Local; },
        ] {
            let error = expect_error(tokens);
            assert!(error.to_string().contains("script! 不支持"));
        }
    }

    #[test]
    fn accepts_local_bindings_and_index_access() {
        parse_script(quote! {
            let mut next: u32 = state.count + 1;
            next = state.values[0] + next;
            state.values[0] = next;
        })
        .expect("local bindings and indexing are supported");
    }
}
