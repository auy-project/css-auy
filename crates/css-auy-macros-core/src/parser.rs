//! Parser pequeno sobre `proc_macro2::TokenTree`, compartilhado por `palette!`,
//! `classes!` e `css!`. Nenhuma string cru entering a saída sem validação.

#![allow(
    clippy::arithmetic_side_effects,
    reason = "o cursor avança com saturating_add; índices de DP são limitados pelo comprimento"
)]

use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// Cursor sobre uma lista de `TokenTree`. Erros são mensagens de uma linha.
pub struct Parser {
    tokens: Vec<TokenTree>,
    position: usize,
}

impl Parser {
    /// Cria um cursor a partir de um `TokenStream`.
    #[must_use]
    pub fn new(stream: TokenStream) -> Self {
        Self {
            tokens: stream.into_iter().collect(),
            position: 0,
        }
    }

    /// `true` quando não há mais tokens.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.position >= self.tokens.len()
    }

    /// Próximo identificador, sem consumir.
    #[must_use]
    pub fn peek_ident(&self) -> Option<String> {
        match self.tokens.get(self.position) {
            Some(TokenTree::Ident(ident)) => Some(ident.to_string()),
            _ => None,
        }
    }

    /// `true` se o próximo token é a pontuação indicada.
    #[must_use]
    pub fn peek_punct(&self, character: char) -> bool {
        matches!(self.tokens.get(self.position), Some(TokenTree::Punct(punct)) if punct.as_char() == character)
    }

    /// `true` se o próximo token é um agrupamento com o delimitador indicado.
    #[must_use]
    pub fn peek_group(&self, delimiter: Delimiter) -> bool {
        matches!(self.tokens.get(self.position), Some(TokenTree::Group(group)) if group.delimiter() == delimiter)
    }

    /// Consome um identificador, se presente.
    pub fn eat_ident(&mut self) -> Option<String> {
        let value = self.peek_ident();
        if value.is_some() {
            self.position = self.position.saturating_add(1);
        }
        value
    }

    /// Consome uma palavra-chave exata.
    pub fn eat_keyword(&mut self, keyword: &str) -> bool {
        if self.peek_ident().as_deref() == Some(keyword) {
            self.position = self.position.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// Consome uma pontuação exata.
    pub fn eat_punct(&mut self, character: char) -> bool {
        if self.peek_punct(character) {
            self.position = self.position.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// Exige uma pontuação, com mensagem determinística.
    pub fn expect_punct(&mut self, character: char, what: &str) -> Result<(), String> {
        if self.eat_punct(character) {
            Ok(())
        } else {
            Err(format!("esperado `{character}` em {what}"))
        }
    }

    /// Exige um identificador, com mensagem determinística.
    pub fn expect_ident(&mut self, what: &str) -> Result<String, String> {
        self.eat_ident()
            .ok_or_else(|| format!("esperado identificador em {what}"))
    }

    /// Consome um agrupamento e devolve um cursor sobre o conteúdo dele.
    pub fn eat_group(&mut self, delimiter: Delimiter) -> Option<Self> {
        match self.tokens.get(self.position) {
            Some(TokenTree::Group(group)) if group.delimiter() == delimiter => {
                self.position = self.position.saturating_add(1);
                Some(Self::new(group.stream()))
            }
            _ => None,
        }
    }

    /// Exige um agrupamento com o delimitador indicado.
    pub fn expect_group(&mut self, delimiter: Delimiter, what: &str) -> Result<Self, String> {
        self.eat_group(delimiter)
            .ok_or_else(|| format!("esperado grupo em {what}"))
    }

    /// Consome o próximo literal e devolve o texto exato do token.
    pub fn eat_literal(&mut self) -> Option<String> {
        match self.tokens.get(self.position) {
            Some(TokenTree::Literal(literal)) => {
                self.position = self.position.saturating_add(1);
                Some(literal.to_string())
            }
            _ => None,
        }
    }

    /// Exige um literal e devolve o texto exato do token.
    pub fn expect_literal(&mut self, what: &str) -> Result<String, String> {
        self.eat_literal()
            .ok_or_else(|| format!("esperado literal em {what}"))
    }
    /// Consome uma sequência de tokens que formam um nome simples ou caminho.
    #[must_use]
    pub fn eat_name(&mut self) -> Option<String> {
        let start = self.position;
        let mut name = String::new();
        while let Some(token) = self.tokens.get(self.position) {
            match token {
                TokenTree::Ident(ident) => name.push_str(&ident.to_string()),
                TokenTree::Literal(literal) => name.push_str(&literal.to_string()),
                TokenTree::Punct(punct) if matches!(punct.as_char(), '-' | ':' | '_') => {
                    name.push(punct.as_char());
                }
                _ => break,
            }
            self.position = self.position.saturating_add(1);
        }
        if name.is_empty() {
            self.position = start;
            return None;
        }
        Some(name)
    }

    /// Consome um nome com hífens, sem incluir `:` de separadores de declaração.
    #[must_use]
    pub fn eat_hyphen_name(&mut self) -> Option<String> {
        let start = self.position;
        let mut name = String::new();
        while let Some(token) = self.tokens.get(self.position) {
            match token {
                TokenTree::Ident(ident) => name.push_str(&ident.to_string()),
                TokenTree::Literal(literal) => name.push_str(&literal.to_string()),
                TokenTree::Punct(punct) if matches!(punct.as_char(), '-' | '_') => {
                    name.push(punct.as_char());
                }
                _ => break,
            }
            self.position = self.position.saturating_add(1);
        }
        if name.is_empty() {
            self.position = start;
            return None;
        }
        Some(name)
    }
    /// Consome um caminho (`Class::Card`) preservando os tokens originais.
    pub fn eat_path(&mut self) -> Option<Vec<TokenTree>> {
        let start = self.position;
        let mut tokens = Vec::new();
        let mut seen_ident = false;
        while let Some(token) = self.tokens.get(self.position) {
            match token {
                TokenTree::Ident(_) => {
                    seen_ident = true;
                    tokens.push(token.clone());
                }
                TokenTree::Punct(punct) if punct.as_char() == ':' => tokens.push(token.clone()),
                _ => break,
            }
            self.position = self.position.saturating_add(1);
        }
        if seen_ident {
            Some(tokens)
        } else {
            self.position = start;
            None
        }
    }

    /// Exige que todos os tokens tenham sido consumidos.
    pub fn finish(&self, what: &str) -> Result<(), String> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(format!("tokens inesperados em {what}"))
        }
    }
}

/// Converte `SurfaceRaised` em `surface-raised`, preservando acrônimos simples.
#[must_use]
pub fn kebab_case(raw: &str) -> String {
    let mut out = String::new();
    for (index, character) in raw.chars().enumerate() {
        if character.is_uppercase() {
            if index > 0 {
                out.push('-');
            }
            for lower in character.to_lowercase() {
                out.push(lower);
            }
        } else {
            out.push(character);
        }
    }
    out
}

/// Converte `focus-visible` em `FocusVisible`, para nomes de variantes Rust.
#[must_use]
pub fn pascal_case(raw: &str) -> String {
    let mut out = String::new();
    let mut upper = true;
    for character in raw.chars() {
        if character == '-' || character == '_' {
            upper = true;
        } else if upper {
            for value in character.to_uppercase() {
                out.push(value);
            }
            upper = false;
        } else {
            out.push(character);
        }
    }
    out
}

/// Valida um nome que será usado como identificador Rust gerado.
pub fn validate_rust_ident(raw: &str, what: &str) -> Result<(), String> {
    let mut bytes = raw.bytes();
    let Some(first) = bytes.next() else {
        return Err(format!("{what} vazio"));
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return Err(format!("{what} inválido: `{raw}`"));
    }
    if bytes.any(|byte| !(byte.is_ascii_alphanumeric() || byte == b'_')) {
        return Err(format!("{what} inválido: `{raw}`"));
    }
    Ok(())
}
/// Distância de edição limitada, usada apenas em sugestões de diagnóstico.
#[must_use]
pub fn nearest(name: &str, candidates: &[String]) -> Option<String> {
    let mut ranked: Vec<(usize, String)> = candidates
        .iter()
        .map(|candidate| (distance(name, candidate), candidate.clone()))
        .collect();
    ranked.sort_unstable();
    ranked
        .into_iter()
        .find(|(score, candidate)| *score <= 2 && candidate != name)
        .map(|(_, candidate)| candidate)
}

fn distance(left: &str, right: &str) -> usize {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1; b.len().saturating_add(1)];
        for (j, cb) in b.iter().enumerate() {
            let replace = previous
                .get(j)
                .copied()
                .unwrap_or(0)
                .saturating_add(usize::from(ca != cb));
            let insert = current.get(j).copied().unwrap_or(0).saturating_add(1);
            let delete = previous.get(j + 1).copied().unwrap_or(0).saturating_add(1);
            if let Some(slot) = current.get_mut(j + 1) {
                *slot = replace.min(insert).min(delete);
            }
        }
        previous = current;
    }
    previous.last().copied().unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::{distance, kebab_case, nearest, pascal_case};

    #[test]
    fn cases_are_deterministic() {
        assert_eq!(kebab_case("SurfaceRaised"), "surface-raised");
        assert_eq!(pascal_case("focus-visible"), "FocusVisible");
        assert_eq!(distance("colr", "color"), 1);
        assert_eq!(
            nearest("colr", &["color".to_owned(), "gap".to_owned()]),
            Some("color".to_owned())
        );
    }
}
