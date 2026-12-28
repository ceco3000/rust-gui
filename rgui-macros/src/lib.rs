use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;

mod css;
mod script;
mod view;

#[proc_macro]
pub fn style(input: TokenStream) -> TokenStream {
    expand_or_error(css::expand(TokenStream2::from(input)))
}

#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    expand_or_error(view::expand(TokenStream2::from(input)))
}

#[proc_macro]
pub fn script(input: TokenStream) -> TokenStream {
    expand_or_error(script::expand(TokenStream2::from(input)))
}

fn expand_or_error(result: syn::Result<TokenStream2>) -> TokenStream {
    match result {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}
