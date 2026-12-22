//! Parser e codegen de paletas tipadas (`palette!` e o bloco `palette` de `css!`).

#![allow(
    clippy::indexing_slicing,
    clippy::option_if_let_else,
    clippy::type_complexity,
    reason = "parser de literais: índices verificados por contagem e tipos de codegen"
)]

use proc_macro2::{Delimiter, Ident, Span, TokenStream};
use quote::quote;

use crate::classes::{parse_visibility, visibility_tokens};
use crate::color::{oklch_to_srgb, parse_millionths, parse_oklch};
use crate::parser::{Parser, kebab_case, validate_rust_ident};

/// Valor de uma entrada da paleta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteValue {
    /// Cor sRGB opaca, já convertida em compilação.
    Color((u8, u8, u8)),
    /// Comprimento em centésimos de `rem`.
    Length(i32),
}

/// Entrada validada da paleta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteEntry {
    /// Nome CSS em kebab-case.
    pub name: String,
    /// Valor tipado.
    pub value: PaletteValue,
}

/// Declaração completa de uma paleta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteDecl {
    /// Visibilidade do enum.
    pub visibility: String,
    /// Nome do enum gerado.
    pub enum_name: String,
    /// Namespace declarado; a emissão usa o namespace reservado da biblioteca.
    pub namespace: String,
    /// Entradas na ordem de declaração.
    pub entries: Vec<PaletteEntry>,
}

/// Parse de `palette! { namespace = "auy"; pub enum Var { Ink = oklch(...), Md = 1rem } }`.
pub fn parse(input: &mut Parser) -> Result<PaletteDecl, String> {
    let mut namespace = "auy".to_owned();
    if input.eat_ident().as_deref() == Some("namespace") {
        input.expect_punct('=', "namespace")?;
        namespace = parse_string(&input.expect_literal("namespace")?)?;
        crate::validate_name(&namespace)
            .map_err(|_| format!("namespace inválido: `{namespace}`"))?;
        input.eat_punct(';');
    }
    let visibility = parse_visibility(input)?;
    if !input.eat_keyword("enum") {
        return Err("esperado `enum` na declaração de paleta".to_owned());
    }
    let enum_name = input.expect_ident("nome do enum de paleta")?;
    validate_rust_ident(&enum_name, "nome do enum de paleta")?;
    let mut body = input.expect_group(Delimiter::Brace, "corpo da paleta")?;
    let entries = parse_entries(&mut body, true)?;
    body.finish("corpo da paleta")?;
    input.finish("paleta")?;
    Ok(PaletteDecl {
        visibility,
        enum_name,
        namespace,
        entries,
    })
}

/// Parse do bloco `palette Var { ink = oklch(...), md = 1rem }` dentro de `css!`.
pub fn parse_block(input: &mut Parser) -> Result<(String, Vec<PaletteEntry>), String> {
    let enum_name = input.expect_ident("nome da paleta")?;
    validate_rust_ident(&enum_name, "nome da paleta")?;
    let mut body = input.expect_group(Delimiter::Brace, "corpo da paleta")?;
    let entries = parse_entries(&mut body, false)?;
    body.finish("corpo da paleta")?;
    Ok((enum_name, entries))
}

/// Parse de entradas `Nome = valor`, com nomes Rust ou nomes CSS conforme `kebab`.
pub fn parse_entries(input: &mut Parser, kebab: bool) -> Result<Vec<PaletteEntry>, String> {
    let mut entries = Vec::new();
    while !input.is_empty() {
        let raw_name = input
            .eat_name()
            .ok_or_else(|| "nome de entrada da paleta ausente".to_owned())?;
        if kebab {
            validate_rust_ident(&raw_name, "nome de entrada da paleta")?;
        } else {
            crate::validate_name(&raw_name)
                .map_err(|_| format!("nome de token inválido: `{raw_name}`"))?;
        }
        input.expect_punct('=', "entrada da paleta")?;
        let value = if input.eat_keyword("oklch") {
            let mut args = input.expect_group(Delimiter::Parenthesis, "oklch(...)")?;
            parse_oklch_call(&mut args)?
        } else {
            parse_length(input)?
        };
        let name = if kebab {
            kebab_case(&raw_name)
        } else {
            raw_name
        };
        if entries
            .iter()
            .any(|entry: &PaletteEntry| entry.name == name)
        {
            return Err(format!("entrada de paleta duplicada: `{name}`"));
        }
        entries.push(PaletteEntry { name, value });
        if !input.eat_punct(',') {
            break;
        }
    }
    if entries.is_empty() {
        return Err("paleta sem entradas".to_owned());
    }
    Ok(entries)
}

/// Parse `oklch(L C H)` com literais decimais, sem ponto flutuante.
pub fn parse_oklch_call(input: &mut Parser) -> Result<PaletteValue, String> {
    let mut numbers = Vec::new();
    while !input.is_empty() {
        let literal = input
            .eat_literal()
            .ok_or_else(|| "oklch(...) aceita apenas literais numéricos".to_owned())?;
        numbers.push(literal);
        input.eat_punct(',');
    }
    if numbers.len() != 3 {
        return Err("oklch(...) exige três números: L C H".to_owned());
    }
    let Some((l, c, h)) = parse_oklch(&numbers[0], &numbers[1], &numbers[2]) else {
        return Err(format!(
            "oklch fora da faixa: L 0..1, C 0..0.4, H 0..360 ({}, {}, {})",
            numbers[0], numbers[1], numbers[2]
        ));
    };
    Ok(PaletteValue::Color(oklch_to_srgb(l, c, h)))
}

/// Parse um comprimento em centésimos de `rem`, a única unidade da paleta.
pub fn parse_length(input: &mut Parser) -> Result<PaletteValue, String> {
    let raw = input
        .eat_name()
        .ok_or_else(|| "esperado comprimento literal na paleta".to_owned())?;
    parse_length_text(&raw)
}

/// Converte `1.25rem` em centésimos, sem `f64`.
pub fn parse_length_text(raw: &str) -> Result<PaletteValue, String> {
    let Some((number, unit)) = split_length(raw) else {
        return Err(format!("comprimento inválido na paleta: `{raw}`"));
    };
    if unit != "rem" {
        return Err(format!("a paleta aceita apenas `rem`: `{raw}`"));
    }
    let Some(millionths) = parse_millionths(number) else {
        return Err(format!("número inválido em `{raw}`"));
    };
    if millionths.rem_euclid(10_000) != 0 {
        return Err(format!("comprimento fora da resolução de 0,01rem: `{raw}`"));
    }
    let hundredths = millionths.div_euclid(10_000);
    i32::try_from(hundredths)
        .map(PaletteValue::Length)
        .map_err(|_| format!("comprimento grande demais: `{raw}`"))
}

/// Reexporta o analisador decimal para os resolvedores de `css!`.
pub fn parse_millionths_number(raw: &str) -> Option<i64> {
    parse_millionths(raw)
}

/// Interpreta um comprimento rem em centésimos; `None` se inválido.
pub fn parse_length_value(raw: &str) -> Option<i32> {
    match parse_length_text(raw) {
        Ok(PaletteValue::Length(value)) => Some(value),
        _ => None,
    }
}
fn split_length(raw: &str) -> Option<(&str, &str)> {
    let index = raw.find(|character: char| {
        !character.is_ascii_digit() && !matches!(character, '-' | '+' | '.')
    })?;
    let (number, unit) = raw.split_at(index);
    if unit == "rem"
        || unit == "em"
        || unit == "ch"
        || unit == "dvh"
        || unit == "fr"
        || unit == "ms"
    {
        Some((number, unit))
    } else {
        None
    }
}

fn parse_string(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.len() < 2 || !trimmed.starts_with('"') || !trimmed.ends_with('"') {
        return Err(format!("esperado literal de string: `{raw}`"));
    }
    Ok(trimmed[1..trimmed.len().saturating_sub(1)].to_owned())
}

/// Emite o enum da paleta, `ALL`, `TOKENS`, `as_str`, `color` e `token`.
#[must_use]
pub fn expand(decl: &PaletteDecl) -> TokenStream {
    let visibility = visibility_tokens(&decl.visibility);
    let enum_name = Ident::new(&decl.enum_name, Span::call_site());
    let variants: Vec<Ident> = decl
        .entries
        .iter()
        .map(|entry| {
            let raw = pascal_from_kebab(&entry.name);
            Ident::new(&raw, Span::call_site())
        })
        .collect();
    let all = variants.clone();
    let count = variants.len();
    let mut as_str_arms = Vec::new();
    let mut color_arms = Vec::new();
    for (entry, variant) in decl.entries.iter().zip(variants.iter()) {
        let name = entry.name.clone();
        as_str_arms.push(quote! { Self::#variant => #name });
        match entry.value {
            PaletteValue::Color((r, g, b)) => {
                color_arms.push(quote! { Self::#variant => ::css_auy::Color::new(#r, #g, #b) });
            }
            PaletteValue::Length(_) => {
                color_arms.push(quote! {
                    Self::#variant => ::core::panic!(concat!("token `", #name, "` não é cor"))
                });
            }
        }
    }
    let token_arms = decl
        .entries
        .iter()
        .zip(variants.iter())
        .map(|(entry, variant)| {
            let name = entry.name.as_str();
            let name_const = token_name_bridge(name);
            match entry.value {
                PaletteValue::Color((r, g, b)) => quote! {
                    Self::#variant => ::css_auy::Token::new(
                        #name_const,
                        ::css_auy::Syntax::Color,
                        true,
                        ::css_auy::Initial::color(::css_auy::Color::new(#r, #g, #b)),
                    )
                },
                PaletteValue::Length(value) => quote! {
                    Self::#variant => ::css_auy::Token::new(
                        #name_const,
                        ::css_auy::Syntax::Length,
                        false,
                        ::css_auy::Initial::length(::css_auy::Len::new(#value)),
                    )
                },
            }
        })
        .collect::<Vec<_>>();
    let variant_docs = vec!["Variante da paleta."; count];
    let variant_tokens = quote! { #(#variants),* };
    let all_tokens = quote! { #(Self::#all),* };
    let palette_tokens = quote! { #(Self::#variants.token()),* };
    let as_str_tokens = quote! { #(#as_str_arms),* };
    let color_tokens = quote! { #(#color_arms),* };
    let token_tokens = quote! { #(#token_arms),* };
    let docs_tokens = quote! { #(#[doc = #variant_docs])* };

    quote! {
        #[doc = "Paleta gerada por `palette!`."]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #visibility enum #enum_name {
            #docs_tokens #variant_tokens
        }

        impl #enum_name {
            /// Todas as variantes, na ordem de declaração.
            pub const ALL: [Self; #count] = [#all_tokens];

            /// Todos os tokens registrados, na ordem de declaração.
            pub const TOKENS: [::css_auy::Token; #count] = [#palette_tokens];

            /// Nome CSS do token, sem o prefixo de namespace.
            pub const fn as_str(self) -> &'static str {
                match self { #as_str_tokens }
            }

            /// Cor da entrada, quando o token tem `syntax: <color>`.
            #[allow(clippy::panic, reason = "entradas não-cor não têm cor; erro explícito no uso inválido")]
            pub const fn color(self) -> ::css_auy::Color {
                match self { #color_tokens }
            }

            /// Custom property tipada correspondente à entrada.
            #[allow(clippy::panic, reason = "nome validado pela macro, braço Err impossível")]
            pub const fn token(self) -> ::css_auy::Token {
                match self { #token_tokens }
            }
        }
    }
}

/// Ponte `const` para `TokenName::new`, cujo braço de erro é impossível após validação.
#[must_use]
pub fn token_name_bridge(name: &str) -> TokenStream {
    quote! {
        {
            #[allow(clippy::panic, reason = "nome validado pela macro, braço Err impossível")]
            const __CSS_AUY_TOKEN_NAME: ::css_auy::TokenName =
                match ::css_auy::TokenName::new(#name) {
                    Ok(name) => name,
                    Err(_) => ::core::panic!("nome de token inválido"),
                };
            __CSS_AUY_TOKEN_NAME
        }
    }
}

/// Ponte `const` para `Class::new`, cujo braço de erro é impossível após validação.
#[must_use]
pub fn class_bridge(name: &str) -> TokenStream {
    quote! {
        {
            #[allow(clippy::panic, reason = "nome validado pela macro, braço Err impossível")]
            const __CSS_AUY_CLASS: ::css_auy::Class = match ::css_auy::Class::new(#name) {
                Ok(class) => class,
                Err(_) => ::core::panic!("nome de classe inválido"),
            };
            __CSS_AUY_CLASS
        }
    }
}

fn pascal_from_kebab(raw: &str) -> String {
    raw.split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let mut out: String = first.to_uppercase().collect();
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;

    use super::{PaletteDecl, PaletteEntry, PaletteValue, expand, parse_length_text};

    #[test]
    fn palette_length_accepts_fractional_rem_in_hundredths() {
        assert_eq!(parse_length_text("1rem"), Ok(PaletteValue::Length(100)));
        assert_eq!(parse_length_text("1.25rem"), Ok(PaletteValue::Length(125)));
        assert_eq!(parse_length_text("0.5rem"), Ok(PaletteValue::Length(50)));
        assert_eq!(parse_length_text("1.2rem"), Ok(PaletteValue::Length(120)));
        assert_eq!(parse_length_text("-0.75rem"), Ok(PaletteValue::Length(-75)));
        assert!(parse_length_text("1.125rem").is_err());
        assert!(parse_length_text("1.234rem").is_err());
        assert!(parse_length_text("1.25em").is_err());
    }

    #[test]
    fn expanded_palette_has_all_contract_members() {
        let decl = PaletteDecl {
            visibility: "pub".to_owned(),
            enum_name: "Var".to_owned(),
            namespace: "auy".to_owned(),
            entries: vec![
                PaletteEntry {
                    name: "ink".to_owned(),
                    value: PaletteValue::Color((16, 16, 16)),
                },
                PaletteEntry {
                    name: "md".to_owned(),
                    value: PaletteValue::Length(100),
                },
            ],
        };
        let emitted: TokenStream = expand(&decl);
        let text = emitted.to_string();
        assert!(text.contains("ALL"));
        assert!(text.contains("TOKENS"));
        assert!(text.contains("color"));
        assert!(text.contains("token"));
    }
}
