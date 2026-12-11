//! Codegen do enum de classes compartilhado por `classes!` e `css!`.

use proc_macro2::{Delimiter, Ident, Span, TokenStream};
use quote::quote;

use crate::parser::{Parser, kebab_case, validate_rust_ident};

/// Declaração de enum de classes, já validada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassDecl {
    /// Visibilidade emitida (`""`, `"pub"` ou `"pub(crate)"`).
    pub visibility: String,
    /// Nome do enum.
    pub enum_name: String,
    /// Variantes na ordem de declaração.
    pub variants: Vec<String>,
}

/// Parse `pub enum Class { Card, Button }`, com visibilidade opcional.
pub fn parse(input: &mut Parser, allow_visibility: bool) -> Result<ClassDecl, String> {
    let visibility = if allow_visibility {
        parse_visibility(input)?
    } else {
        String::new()
    };
    if !input.eat_keyword("enum") {
        return Err("esperado `enum` na declaração de classes".to_owned());
    }
    let mut decl = parse_block(input)?;
    decl.visibility = visibility;
    Ok(decl)
}

/// Parse `Class { Card, Button }` dentro de `css!`.
pub fn parse_block(input: &mut Parser) -> Result<ClassDecl, String> {
    let enum_name = input.expect_ident("nome do enum de classes")?;
    validate_rust_ident(&enum_name, "nome do enum de classes")?;
    let mut body = input.expect_group(Delimiter::Brace, "corpo do enum de classes")?;
    let mut variants = Vec::new();
    while !body.is_empty() {
        let variant = body.expect_ident("variante de classe")?;
        validate_rust_ident(&variant, "variante de classe")?;
        if variants.contains(&variant) {
            return Err(format!("variante de classe duplicada: `{variant}`"));
        }
        variants.push(variant);
        if !body.eat_punct(',') {
            break;
        }
    }
    body.finish("corpo do enum de classes")?;
    if variants.is_empty() {
        return Err("enum de classes sem variantes".to_owned());
    }
    Ok(ClassDecl {
        visibility: String::new(),
        enum_name,
        variants,
    })
}

/// Visibilidade `pub`, `pub(crate)` ou vazia.
pub fn parse_visibility(input: &mut Parser) -> Result<String, String> {
    if !input.eat_keyword("pub") {
        return Ok(String::new());
    }
    if let Some(mut scope) = input.eat_group(Delimiter::Parenthesis) {
        let name = scope.expect_ident("escopo de `pub`")?;
        if name != "crate" && name != "self" && name != "super" {
            return Err(format!("escopo de visibilidade inválido: `{name}`"));
        }
        scope.finish("escopo de `pub`")?;
        return Ok(format!("pub({name})"));
    }
    Ok("pub".to_owned())
}

/// Emite o enum, `ALL`, `as_str()` e as duas implementações de `ClassToken`.
#[must_use]
pub fn expand(decl: &ClassDecl) -> TokenStream {
    let visibility = visibility_tokens(&decl.visibility);
    let enum_name = Ident::new(&decl.enum_name, Span::call_site());
    let variants: Vec<Ident> = decl
        .variants
        .iter()
        .map(|name| Ident::new(name, Span::call_site()))
        .collect();
    let all = variants.clone();
    let as_str_arms: Vec<TokenStream> = decl
        .variants
        .iter()
        .zip(variants.iter())
        .map(|(name, variant)| {
            let rendered = kebab_case(name);
            quote! { Self::#variant => #rendered }
        })
        .collect();
    let variant_tokens = quote! { #(#variants),* };
    let all_tokens = quote! { #(Self::#all),* };
    let as_str_tokens = quote! { #(#as_str_arms),* };
    let count = variants.len();
    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #visibility enum #enum_name {
            #variant_tokens
        }

        impl #enum_name {
            /// Todas as variantes, na ordem de declaração.
            #[allow(clippy::panic, reason = "variantes vêm do literal validado pela macro")]
            pub const ALL: [Self; #count] = [#all_tokens];

            /// Nome CSS da variante, em kebab-case.
            pub const fn as_str(self) -> &'static str {
                match self {
                    #as_str_tokens
                }
            }
        }

        impl ::css_auy::ClassToken for #enum_name {
            fn as_str(self) -> &'static str {
                <Self>::as_str(self)
            }
        }

        #[cfg(feature = "document")]
        impl ::html_auy::ClassToken for #enum_name {
            fn as_str(self) -> &'static str {
                <Self>::as_str(self)
            }
        }
    }
}

/// Converte a visibilidade textual em tokens Rust.
#[must_use]
pub fn visibility_tokens(visibility: &str) -> TokenStream {
    match visibility {
        "pub" => quote! { pub },
        "pub(crate)" => quote! { pub(crate) },
        "pub(self)" => quote! { pub(self) },
        "pub(super)" => quote! { pub(super) },
        _ => TokenStream::new(),
    }
}

#[cfg(test)]
mod tests {
    use proc_macro2::Span;

    use super::{ClassDecl, expand};

    #[test]
    fn expand_has_expected_shape() {
        let decl = ClassDecl {
            visibility: "pub".to_owned(),
            enum_name: "Class".to_owned(),
            variants: vec!["Card".to_owned(), "ButtonPrimary".to_owned()],
        };
        let emitted = expand(&decl).to_string();
        assert!(emitted.contains("enum Class"));
        assert!(emitted.contains("button-primary"));
        assert!(emitted.contains("ClassToken"));
        let _span = Span::call_site();
    }
}
