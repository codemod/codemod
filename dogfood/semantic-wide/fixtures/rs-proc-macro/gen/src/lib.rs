use proc_macro::{TokenStream, TokenTree};

#[proc_macro]
pub fn include_hidden(_input: TokenStream) -> TokenStream {
    "mod hidden;".parse().unwrap()
}

#[proc_macro_derive(Greet)]
pub fn derive_greet(input: TokenStream) -> TokenStream {
    let mut it = input.into_iter();
    let mut name = String::new();
    while let Some(t) = it.next() {
        if let TokenTree::Ident(i) = &t {
            if i.to_string() == "struct" {
                if let Some(TokenTree::Ident(n)) = it.next() {
                    name = n.to_string();
                }
                break;
            }
        }
    }
    format!("impl crate::Greet for {name} {{}}").parse().unwrap()
}
