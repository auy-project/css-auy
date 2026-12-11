//! Parser, validação e codegen de `tw!`, sem depender da toolchain de macro.
//!
//! As tabelas e a política vêm de `tw_tables`, gerado a partir de
//! `spec/tailwind.toml`. Nenhum token é aceito em runtime.

use proc_macro2::{TokenStream, TokenTree};
use quote::quote;

use crate::tw_tables::{
    FOCUS_VARIANT, FOCUS_VISIBLE_VARIANT, LIST_NONE, NO_ARBITRARY, NO_IMPORTANT, NO_LIST_NONE,
    NO_TRANSITION_ALL, NO_USER_SELECT_NONE, OUTLINE_NONE, OUTLINE_NONE_REQUIRES_FOCUS_VISIBLE,
    OUTLINE_PREFIX, PREFER_FOCUS_VISIBLE, TRANSITION_ALL, USER_SELECT_NONE, is_allowed, is_variant,
    nearest_utility, nearest_variant,
};

/// Erro local a um token da lista de classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwDiagnostic {
    /// Token exatamente como escrito no literal.
    pub token: String,
    /// Primeiro byte do token no literal.
    pub start: usize,
    /// Byte imediatamente depois do token.
    pub end: usize,
    /// Motivo da rejeição.
    pub reason: String,
    /// Sugestão determinística, quando houver.
    pub nearest: Option<String>,
}

impl TwDiagnostic {
    /// Renderiza token, posição, motivo e sugestão em uma única mensagem.
    #[must_use]
    pub fn render(&self) -> String {
        let Self {
            token,
            start,
            end,
            reason,
            nearest,
        } = self;
        nearest.as_ref().map_or_else(
            || format!("`{token}` (bytes {start}..{end}): {reason}"),
            |value| {
                format!(
                    "`{token}` (bytes {start}..{end}): {reason}; tokens próximos: {value}; \
                     para adicionar, edite spec/tailwind.toml"
                )
            },
        )
    }
}

/// Expande `tw!`: expressão `TwClass` ou `compile_error!` com os diagnósticos.
#[must_use]
pub fn expand(input: TokenStream) -> TokenStream {
    let literal = match parse_literal(input) {
        Ok(value) => value,
        Err(message) => return compile_error(&message),
    };
    match validate(&literal) {
        Ok(()) => quote! { ::css_auy::tw::__tw_class_from_literal(#literal) },
        Err(diagnostics) => {
            let mut message = String::new();
            for diagnostic in diagnostics {
                if !message.is_empty() {
                    message.push_str("; ");
                }
                message.push_str(&diagnostic.render());
            }
            compile_error(&message)
        }
    }
}

/// Valida uma lista de classes já decodificada; devolve todos os erros locais.
#[allow(
    clippy::too_many_lines,
    reason = "validador linear: um ramo por regra da política"
)]
pub fn validate(value: &str) -> Result<(), Vec<TwDiagnostic>> {
    let tokens = tokenize(value);
    if tokens.is_empty() {
        return Err(vec![diagnostic("", 0, 0, "lista de classes vazia", None)]);
    }
    let focus_outline = has_focus_visible_outline(&tokens);
    let mut diagnostics = Vec::new();

    for (token, start, end) in &tokens {
        if NO_IMPORTANT && token.contains('!') {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "`!` (important) é proibido pela política",
                None,
            ));
        }
        if NO_ARBITRARY && (token.contains('[') || token.contains(']')) {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "valor arbitrário `[...]` é proibido pela política",
                None,
            ));
        }
        if (NO_IMPORTANT && token.contains('!')) || (NO_ARBITRARY && token.contains('[')) {
            continue;
        }

        let (prefix, raw_base) = match token.rsplit_once(':') {
            Some((prefix, base)) => (Some(prefix), base),
            None => (None, token.as_str()),
        };
        if let Some(prefix) = prefix {
            for variant in prefix.split(':') {
                if variant.is_empty() {
                    diagnostics.push(diagnostic(
                        token,
                        *start,
                        *end,
                        "variante vazia na cadeia",
                        None,
                    ));
                } else if PREFER_FOCUS_VISIBLE && variant == FOCUS_VARIANT {
                    diagnostics.push(diagnostic(
                        token,
                        *start,
                        *end,
                        "use `focus-visible:` no lugar de `focus:`",
                        Some(FOCUS_VISIBLE_VARIANT),
                    ));
                } else if !is_variant(variant) {
                    diagnostics.push(diagnostic(
                        token,
                        *start,
                        *end,
                        "variante fora da allowlist",
                        nearest_variant(variant),
                    ));
                }
            }
        }

        let base = raw_base.strip_prefix('-').unwrap_or(raw_base);
        if base.is_empty() {
            diagnostics.push(diagnostic(token, *start, *end, "utility vazia", None));
            continue;
        }
        if NO_TRANSITION_ALL && base == TRANSITION_ALL {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "`transition-all` é proibido pela política",
                None,
            ));
            continue;
        }
        if NO_LIST_NONE && base == LIST_NONE {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "`list-none` é proibido pela política",
                None,
            ));
            continue;
        }
        if NO_USER_SELECT_NONE && base == USER_SELECT_NONE {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "`user-select-none` é proibido pela política",
                None,
            ));
            continue;
        }
        if OUTLINE_NONE_REQUIRES_FOCUS_VISIBLE && base == OUTLINE_NONE && !focus_outline {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "`outline-none` exige um irmão `focus-visible:outline-*`",
                None,
            ));
            continue;
        }
        if !is_allowed(base) {
            diagnostics.push(diagnostic(
                token,
                *start,
                *end,
                "utility não existe na allowlist",
                nearest_utility(base),
            ));
        }
    }

    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

fn compile_error(message: &str) -> TokenStream {
    quote! { compile_error!(#message) }
}

fn diagnostic(
    token: &str,
    start: usize,
    end: usize,
    reason: &str,
    nearest: Option<&str>,
) -> TwDiagnostic {
    TwDiagnostic {
        token: token.to_owned(),
        start,
        end,
        reason: reason.to_owned(),
        nearest: nearest.map(str::to_owned),
    }
}

fn tokenize(value: &str) -> Vec<(String, usize, usize)> {
    let mut tokens = Vec::new();
    let mut begin: Option<usize> = None;
    let mut finish = 0usize;
    for (index, char) in value.char_indices() {
        if char.is_whitespace() {
            if let Some(start) = begin.take()
                && let Some(text) = value.get(start..finish)
            {
                tokens.push((text.to_owned(), start, finish));
            }
        } else {
            if begin.is_none() {
                begin = Some(index);
            }
            finish = index.saturating_add(char.len_utf8());
        }
    }
    if let Some(start) = begin.take()
        && let Some(text) = value.get(start..finish)
    {
        tokens.push((text.to_owned(), start, finish));
    }
    tokens
}

fn has_focus_visible_outline(tokens: &[(String, usize, usize)]) -> bool {
    tokens.iter().any(|(token, _, _)| {
        let Some((prefix, base)) = token.rsplit_once(':') else {
            return false;
        };
        let utility = base.strip_prefix('-').unwrap_or(base);
        prefix
            .split(':')
            .any(|variant| variant == FOCUS_VISIBLE_VARIANT)
            && utility.starts_with(OUTLINE_PREFIX)
            && utility != OUTLINE_NONE
    })
}

fn parse_literal(input: TokenStream) -> Result<String, String> {
    let mut trees = input.into_iter();
    let Some(first) = trees.next() else {
        return Err("`tw!` aceita apenas um literal `&str`: nenhum argumento recebido".into());
    };
    if trees.next().is_some() {
        return Err("`tw!` aceita apenas um literal `&str`: argumentos extras".into());
    }
    let TokenTree::Literal(literal) = first else {
        return Err("`tw!` aceita apenas um literal `&str`, não uma expressão".into());
    };
    decode_literal(&literal.to_string())
}

fn raw_hashes(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('r')?;
    let hashes = rest.chars().take_while(|&char| char == '#').count();
    let after = rest.get(hashes..)?;
    if after.starts_with('"') {
        Some(hashes)
    } else {
        None
    }
}

fn decode_literal(text: &str) -> Result<String, String> {
    if let Some(hashes) = raw_hashes(text) {
        let body = text
            .get(hashes.saturating_add(2)..)
            .ok_or_else(|| "literal raw sem conteúdo".to_owned())?;
        let mut closing = String::from("\"");
        for _ in 0..hashes {
            closing.push('#');
        }
        let end = body
            .rfind(&closing)
            .ok_or_else(|| "literal raw sem fechamento".to_owned())?;
        return body
            .get(..end)
            .map(str::to_owned)
            .ok_or_else(|| "literal raw inválido".to_owned());
    }
    let inner = text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| format!("`tw!` aceita apenas um literal `&str`, recebido `{text}`"))?;
    unescape(inner)
}

fn hex_value(char: Option<char>) -> Result<u32, String> {
    char.map_or_else(
        || Err("escape hexadecimal incompleto".to_owned()),
        |value| {
            value
                .to_digit(16)
                .ok_or_else(|| format!("dígito hexadecimal inválido: `{value}`"))
        },
    )
}

fn unicode_escape(chars: &mut core::str::Chars<'_>) -> Result<char, String> {
    if chars.next() != Some('{') {
        return Err("escape `\\u` exige `{...}`".to_owned());
    }
    let mut digits = String::new();
    loop {
        match chars.next() {
            Some('}') => break,
            Some(value) if value.is_ascii_hexdigit() => digits.push(value),
            Some(value) => {
                return Err(format!("caractere inválido em escape `\\u`: `{value}`"));
            }
            None => return Err("escape `\\u` incompleto".to_owned()),
        }
    }
    let code =
        u32::from_str_radix(&digits, 16).map_err(|_| "escape `\\u` sem dígitos".to_owned())?;
    char::from_u32(code).ok_or_else(|| format!("ponto de código inválido: U+{code:X}"))
}

fn unescape(inner: &str) -> Result<String, String> {
    let mut output = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(char) = chars.next() {
        if char != '\\' {
            output.push(char);
            continue;
        }
        let Some(escaped) = chars.next() else {
            return Err("escape pendente no literal".to_owned());
        };
        match escaped {
            '0' => output.push('\0'),
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            '\\' => output.push('\\'),
            '"' => output.push('"'),
            '\'' => output.push('\''),
            'x' => {
                let high = hex_value(chars.next())?;
                let low = hex_value(chars.next())?;
                let byte = high.saturating_mul(16).saturating_add(low);
                let value = u8::try_from(byte).map_err(|_| "escape `\\x` inválido".to_owned())?;
                output.push(char::from(value));
            }
            'u' => output.push(unicode_escape(&mut chars)?),
            other => return Err(format!("escape `\\{other}` não suportado em `tw!`")),
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use proc_macro2::{Literal, TokenTree};
    use quote::quote;

    use super::{TwDiagnostic, expand, validate};

    fn errors(value: &str) -> Vec<TwDiagnostic> {
        validate(value).unwrap_err()
    }

    fn literal(value: &str) -> proc_macro2::TokenStream {
        TokenTree::Literal(Literal::string(value)).into()
    }

    #[test]
    fn accepts_curated_example_and_negative_utility() {
        assert!(
            validate(
                "inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm \
             transition-colors hover:bg-zinc-800"
            )
            .is_ok()
        );
        assert!(validate("-mt-2 focus-visible:outline-2 outline-none").is_ok());
    }

    #[test]
    fn rejects_every_forbidden_construct() {
        assert!(
            errors("!px-4")
                .iter()
                .any(|item| item.reason.contains("important"))
        );
        assert!(
            errors("w-[4px]")
                .iter()
                .any(|item| item.reason.contains("arbitrário"))
        );
        assert!(
            errors("transition-all")
                .iter()
                .any(|item| item.reason.contains("transition-all"))
        );
        assert!(
            errors("list-none")
                .iter()
                .any(|item| item.reason.contains("list-none"))
        );
        assert!(
            errors("user-select-none")
                .iter()
                .any(|item| item.reason.contains("user-select"))
        );
        assert!(
            errors("outline-none")
                .iter()
                .any(|item| item.reason.contains("focus-visible"))
        );
        assert!(
            errors("focus:bg-zinc-800")
                .iter()
                .any(|item| item.reason.contains("focus-visible"))
        );
        assert!(
            errors("no-such-variant:flex flex")
                .iter()
                .any(|item| item.reason.contains("variante"))
        );
        assert!(
            errors("py-2.5x")
                .iter()
                .any(|item| item.reason.contains("allowlist"))
        );
    }

    #[test]
    fn diagnostic_reports_position_and_nearest() {
        let found = errors("px-4 py-2.5x");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].token, "py-2.5x");
        assert_eq!((found[0].start, found[0].end), (5, 12));
        assert_eq!(found[0].nearest.as_deref(), Some("py-2.5"));
        let rendered = found[0].render();
        assert!(rendered.contains("bytes 5..12"), "{rendered}");
        assert!(rendered.contains("spec/tailwind.toml"), "{rendered}");
    }

    #[test]
    fn non_literal_input_is_rejected() {
        let emitted = expand(quote! { runtime_value }).to_string();
        assert!(emitted.contains("literal"), "{emitted}");
        let emitted = expand(quote! { "px-4", "py-2" }).to_string();
        assert!(emitted.contains("argumentos extras"), "{emitted}");
        let emitted = expand(literal("px-4")).to_string();
        assert!(emitted.contains("__tw_class_from_literal"), "{emitted}");
    }

    #[test]
    fn raw_and_escaped_literals_are_decoded() {
        assert!(expand(literal("px-4\tpy-2")).to_string().contains("px-4"));
        assert!(expand(quote! { r"px-4 py-2" }).to_string().contains("py-2"));
    }
}
