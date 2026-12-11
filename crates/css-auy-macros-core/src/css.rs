//! Parser, validação, emissão do builder e serializador estático de `css!`.
//!
//! `expand` produz uma expressão `Result<StyleSheet, RenderError>`; `render_static`
//! produz o mesmo CSS canônico como literal `&'static str` para `css_static!`.

#![allow(
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::collapsible_if,
    clippy::format_push_string,
    clippy::if_not_else,
    clippy::let_and_return,
    clippy::let_underscore_untyped,
    clippy::manual_find,
    clippy::manual_unwrap_or,
    clippy::needless_raw_string_hashes,
    clippy::option_if_let_else,
    clippy::redundant_closure_for_method_calls,
    clippy::single_match_else,
    clippy::type_complexity,
    reason = "serializador e parser lineares: índices e somas são delimitados pela spec"
)]

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::{Delimiter, Ident, Span, TokenStream};
use quote::quote;

use crate::classes::{self, ClassDecl};
use crate::palette::{self, PaletteEntry, PaletteValue};
use crate::parser::{Parser, kebab_case, nearest, pascal_case, validate_rust_ident};
use crate::{
    A11Y_RULES, DEFAULT_LAYERS, ELEMENTS, FONT_WEIGHTS, PROPERTIES, TYPE_SCALES, validate_name,
};

/// Uma regra registrada na folha.
#[derive(Debug, Clone)]
pub struct RuleDecl {
    /// Camada de destino.
    pub layer: String,
    /// Seletor da regra.
    pub selector: SelectorDecl,
    /// Declarações na ordem de registro.
    pub declarations: Vec<DeclSpec>,
}

/// Seletor simples aceito pelo subconjunto da macro.
#[derive(Debug, Clone)]
pub enum SelectorDecl {
    /// Elemento (`body`, `article`, …).
    Element(String),
    /// Variante do enum gerado, com estado opcional.
    Class(String, Option<String>),
    /// Caminho externo (`Class::Card`) quando não há bloco `classes`.
    External(String),
}

/// Valor já resolvido contra a spec e a paleta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueSpec {
    /// Referência a uma custom property.
    Var(String),
    /// Par texto/fundo com contraste AAA provado.
    Pair(String, String),
    /// Comprimento em centésimos de `rem`.
    Length(i32),
    /// Token de escala tipográfica.
    Scale(String),
    /// Valor de um enum fechado: tipo, variante Rust e valor CSS.
    Enumerated(&'static str, String, &'static str),
    /// Número sem unidade em centésimos.
    Ratio(u32),
    /// Duração em milissegundos.
    Duration(u32),
    /// Peso da fonte: variante Rust e valor CSS.
    Weight(String, u32),
}

/// Declaração de uma regra.
#[derive(Debug, Clone)]
pub struct DeclSpec {
    /// Nome canônico da propriedade.
    pub property: String,
    /// Valor tipado.
    pub value: ValueSpec,
}

/// Folha descrita pela macro, com a paleta já resolvida.
#[derive(Debug, Clone)]
pub struct CssDecl {
    /// Ordem de camadas.
    pub layers: Vec<String>,
    /// Enum de classes gerado, quando presente.
    pub classes: Option<ClassDecl>,
    /// Entradas da paleta.
    pub palette: Vec<PaletteEntry>,
    /// Regras na ordem de registro.
    pub rules: Vec<RuleDecl>,
}

struct PropertyInfo {
    canonical: &'static str,
    kind: &'static str,
}

#[derive(Debug, Clone)]
struct RawDecl {
    property: String,
    value: String,
}

#[derive(Debug, Clone)]
struct RawRule {
    layer: String,
    selector: SelectorDecl,
    declarations: Vec<RawDecl>,
}

/// Parse completo de `css! { ... }`.
pub fn parse(input: TokenStream) -> Result<CssDecl, String> {
    let mut input = Parser::new(input);
    let mut layers = DEFAULT_LAYERS
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    if input.peek_ident().as_deref() == Some("layers") {
        input.eat_ident();
        let mut group = input.expect_group(Delimiter::Bracket, "layers [...]")?;
        layers = parse_layers(&mut group)?;
        group.finish("layers [...]")?;
        input.eat_punct(';');
    }
    validate_layers(&layers)?;

    let classes = if input.peek_ident().as_deref() == Some("classes") {
        input.eat_ident();
        Some(classes::parse_block(&mut input)?)
    } else {
        None
    };

    let palette = if input.peek_ident().as_deref() == Some("palette") {
        input.eat_ident();
        let (_, entries) = palette::parse_block(&mut input)?;
        entries
    } else {
        Vec::new()
    };

    let mut rules = Vec::new();
    while !input.is_empty() {
        let section = input.expect_ident("seção de css!")?;
        let mut body = input.expect_group(Delimiter::Brace, "corpo da seção")?;
        let is_components = section == "components";
        let layer = if is_components {
            "components"
        } else {
            section.as_str()
        };
        if !layers.iter().any(|name| name == layer) {
            return Err(format!("camada `{layer}` não declarada em layers"));
        }
        parse_rule_body(&mut body, layer, classes.as_ref(), &mut rules)?;
        body.finish(&format!("corpo da seção `{section}`"))?;
    }
    if let Some(decl) = classes.as_ref() {
        for variant in &decl.variants {
            let covered = rules.iter().any(
                |rule| matches!(&rule.selector, SelectorDecl::Class(name, _) if name == variant),
            );
            if !covered {
                return Err(format!(
                    "variante de classe sem braço: `{variant}`; `css!` exige match exaustivo"
                ));
            }
        }
    }

    let mut resolved = Vec::new();
    for rule in rules {
        let mut declarations = Vec::new();
        for raw in rule.declarations {
            declarations.push(resolve_declaration(&raw.property, &raw.value, &palette)?);
        }
        resolved.push(RuleDecl {
            layer: rule.layer,
            selector: rule.selector,
            declarations,
        });
    }

    Ok(CssDecl {
        layers,
        classes,
        palette,
        rules: resolved,
    })
}

fn parse_layers(input: &mut Parser) -> Result<Vec<String>, String> {
    let mut layers = Vec::new();
    while !input.is_empty() {
        let name = if let Some(literal) = input.eat_literal() {
            parse_string_literal(&literal)?
        } else if let Some(name) = input.eat_name() {
            name
        } else {
            return Err("nome de camada inválido".to_owned());
        };
        validate_name(&name).map_err(|_| format!("nome de camada inválido: `{name}`"))?;
        if layers.contains(&name) {
            return Err(format!("camada duplicada: `{name}`"));
        }
        layers.push(name);
        if !input.eat_punct(',') {
            break;
        }
    }
    validate_layers(&layers)?;
    Ok(layers)
}

fn validate_layers(layers: &[String]) -> Result<(), String> {
    let Some(a11y) = layers.iter().position(|name| name == "a11y") else {
        return Err("layers precisa conter `a11y`".to_owned());
    };
    for name in layers.iter().skip(a11y.saturating_add(1)) {
        if name != "print" {
            return Err(format!("camada estética `{name}` depois de `a11y`"));
        }
    }
    Ok(())
}

fn parse_rule_body(
    input: &mut Parser,
    layer: &str,
    classes: Option<&ClassDecl>,
    rules: &mut Vec<RawRule>,
) -> Result<(), String> {
    while !input.is_empty() {
        let element_name = input
            .peek_ident()
            .filter(|name| ELEMENTS.iter().any(|row| row.tag == name));
        let selector = if let Some(name) = element_name {
            input.eat_ident();
            SelectorDecl::Element(name)
        } else {
            let key = parse_component_key(input, classes)?;
            input.expect_punct('=', "=>")?;
            input.expect_punct('>', "=>")?;
            key
        };
        let has_state = matches!(selector, SelectorDecl::Class(_, Some(_)));
        let rule_layer = if has_state && layer == "components" {
            "state"
        } else {
            layer
        };
        let mut decls = input.expect_group(Delimiter::Brace, "declarações da regra")?;
        let declarations = parse_declarations(&mut decls)?;
        decls.finish("declarações da regra")?;
        check_scope(rule_layer, &selector, &declarations)?;
        rules.push(RawRule {
            layer: rule_layer.to_owned(),
            selector,
            declarations,
        });
        input.eat_punct(';');
    }
    Ok(())
}

fn parse_component_key(
    input: &mut Parser,
    classes: Option<&ClassDecl>,
) -> Result<SelectorDecl, String> {
    let name = input
        .eat_name()
        .ok_or_else(|| "chave de componente ausente".to_owned())?;
    if name.contains("::") {
        if classes.is_some() {
            return Err("com `classes`, use o nome da variante sem caminho".to_owned());
        }
        return Ok(SelectorDecl::External(name));
    }
    parse_class_key(&name, classes)
}

fn parse_class_key(raw: &str, classes: Option<&ClassDecl>) -> Result<SelectorDecl, String> {
    let (name, state) = match raw.split_once(':') {
        Some((name, state)) => (name, Some(state.to_owned())),
        None => (raw, None),
    };
    validate_rust_ident(name, "nome de classe")?;
    if let Some(state) = state.as_deref() {
        validate_state(state)?;
    }
    if let Some(decl) = classes {
        if !decl.variants.iter().any(|variant| variant == name) {
            let candidates = decl.variants.clone();
            return Err(match nearest(name, &candidates) {
                Some(near) => {
                    format!("variante de classe desconhecida: `{name}`; próxima: `{near}`")
                }
                None => format!("variante de classe desconhecida: `{name}`"),
            });
        }
    }
    Ok(SelectorDecl::Class(name.to_owned(), state))
}

fn validate_state(state: &str) -> Result<(), String> {
    const STATES: [&str; 5] = ["hover", "focus-visible", "active", "disabled", "checked"];
    if STATES.contains(&state) {
        Ok(())
    } else {
        Err(format!("estado desconhecido: `{state}`"))
    }
}

fn parse_declarations(input: &mut Parser) -> Result<Vec<RawDecl>, String> {
    let mut declarations = Vec::new();
    while !input.is_empty() {
        let property = input
            .eat_hyphen_name()
            .ok_or_else(|| "propriedade ausente".to_owned())?;
        input.expect_punct(':', "declaração")?;
        let value = if let Some(mut tuple) = input.eat_group(Delimiter::Parenthesis) {
            let first = tuple
                .eat_hyphen_name()
                .ok_or_else(|| "primeiro token do par ausente".to_owned())?;
            tuple.expect_punct(',', "par texto/fundo")?;
            let second = tuple
                .eat_hyphen_name()
                .ok_or_else(|| "segundo token do par ausente".to_owned())?;
            tuple.finish("par texto/fundo")?;
            format!("({first}, {second})")
        } else {
            input
                .eat_hyphen_name()
                .ok_or_else(|| format!("valor ausente para `{property}`"))?
        };
        declarations.push(RawDecl { property, value });
        input.eat_punct(';');
    }
    Ok(declarations)
}

fn property_info(name: &str) -> Option<PropertyInfo> {
    match name {
        "text" => Some(PropertyInfo {
            canonical: "color",
            kind: "Pair",
        }),
        "padding" => Some(PropertyInfo {
            canonical: "padding-inline",
            kind: "Length",
        }),
        "radius" => Some(PropertyInfo {
            canonical: "border-radius",
            kind: "Length",
        }),
        _ => PROPERTIES.iter().find_map(|row| {
            (row.name == name).then_some(PropertyInfo {
                canonical: row.name,
                kind: row.kind,
            })
        }),
    }
}

fn check_scope(
    layer: &str,
    selector: &SelectorDecl,
    declarations: &[RawDecl],
) -> Result<(), String> {
    let selector_ok = match layer {
        "reset" | "base" | "print" => true,
        "components" | "state" | "utilities" => !matches!(selector, SelectorDecl::Element(_)),
        _ => false,
    };
    if !selector_ok {
        return Err(format!("seletor não permitido na camada `{layer}`"));
    }
    for decl in declarations {
        if let Some(info) = property_info(&decl.property) {
            let allowed = PROPERTIES
                .iter()
                .find(|row| row.name == info.canonical)
                .is_some_and(|row| row.scopes.contains(&layer));
            if !allowed {
                return Err(format!(
                    "propriedade `{}` não é permitida em `{layer}`",
                    decl.property
                ));
            }
        }
    }
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "resolvedor linear: um ramo por tipo de propriedade da spec"
)]
fn resolve_declaration(
    property: &str,
    raw: &str,
    palette: &[PaletteEntry],
) -> Result<DeclSpec, String> {
    let info = property_info(property).ok_or_else(|| {
        let candidates = PROPERTIES
            .iter()
            .map(|row| row.name.to_owned())
            .chain(["text".to_owned(), "padding".to_owned(), "radius".to_owned()])
            .collect::<Vec<_>>();
        match nearest(property, &candidates) {
            Some(near) => format!("propriedade desconhecida: `{property}`; próxima: `{near}`"),
            None => format!("propriedade desconhecida: `{property}`"),
        }
    })?;

    let value = match info.kind {
        "Pair" => {
            let body = raw
                .strip_prefix('(')
                .and_then(|text| text.strip_suffix(')'))
                .unwrap_or(raw);
            let (fg, bg) = body.split_once(',').ok_or_else(|| {
                format!(
                    "`{}` exige um par `(foreground, background)`",
                    info.canonical
                )
            })?;
            let fg = fg.trim();
            let bg = bg.trim();
            require_color(fg, palette)?;
            require_color(bg, palette)?;
            ValueSpec::Pair(fg.to_owned(), bg.to_owned())
        }
        "Var" => {
            require_color(raw, palette)?;
            ValueSpec::Var(raw.to_owned())
        }
        "Length" => resolve_length(raw, palette)?,
        "Scale" => {
            if TYPE_SCALES.contains(&raw) {
                ValueSpec::Scale(pascal_scale(raw))
            } else {
                return Err(format!("escala tipográfica desconhecida: `{raw}`"));
            }
        }
        "Weight" => {
            let index = FONT_WEIGHTS.iter().position(|weight| *weight == raw);
            match index {
                Some(index) => {
                    let value = (index.saturating_add(1) as u32).saturating_mul(100);
                    ValueSpec::Weight(pascal_case(raw), value)
                }
                None => return Err(format!("peso desconhecido: `{raw}`")),
            }
        }
        "Ratio" => {
            let millionths = palette::parse_millionths_number(raw)
                .ok_or_else(|| format!("número inválido: `{raw}`"))?;
            ValueSpec::Ratio(u32::try_from(millionths.div_euclid(10_000)).unwrap_or(0))
        }
        "Duration" => {
            let (number, unit) = raw.split_at(
                raw.find(|c: char| !c.is_ascii_digit() && c != '.')
                    .unwrap_or(raw.len()),
            );
            if unit != "ms" {
                return Err(format!("duração em milissegundos esperada: `{raw}`"));
            }
            let millionths = palette::parse_millionths_number(number)
                .ok_or_else(|| format!("duração inválida: `{raw}`"))?;
            ValueSpec::Duration(u32::try_from(millionths.div_euclid(1_000)).unwrap_or(0))
        }
        "Enum" => {
            let (rust_type, values) = enum_values(info.canonical)
                .ok_or_else(|| format!("enum sem tabela: `{}`", info.canonical))?;
            let found = values.iter().find(|(css, _)| *css == raw);
            match found {
                Some((css, variant)) => {
                    ValueSpec::Enumerated(rust_type, (*variant).to_owned(), css)
                }
                None => {
                    let candidates = values
                        .iter()
                        .map(|(css, _)| (*css).to_owned())
                        .collect::<Vec<_>>();
                    return Err(match nearest(raw, &candidates) {
                        Some(near) => {
                            format!("valor `{}` desconhecido; próximo: `{near}`", info.canonical)
                        }
                        None => format!("valor `{}` desconhecido: `{raw}`", info.canonical),
                    });
                }
            }
        }
        other => {
            return Err(format!(
                "tipo de propriedade não suportado pela macro: `{other}`"
            ));
        }
    };

    // O par de contraste é verificado em `codec`: a macro conhece as cores da paleta.
    if let ValueSpec::Pair(fg, bg) = &value {
        let foreground = color_of(fg, palette);
        let background = color_of(bg, palette);
        let bp = crate::contrast_bp(foreground, background);
        if bp < crate::AAA_BP {
            return Err(format!(
                "par texto/fundo abaixo de AAA: contraste {bp} bp, mínimo {} bp",
                crate::AAA_BP
            ));
        }
    }

    Ok(DeclSpec {
        property: info.canonical.to_owned(),
        value,
    })
}

fn require_color(name: &str, palette: &[PaletteEntry]) -> Result<(), String> {
    let entry = palette.iter().find(|entry| entry.name == name);
    match entry {
        Some(entry) if matches!(entry.value, PaletteValue::Color(_)) => Ok(()),
        Some(_) => Err(format!("token `{name}` não é cor")),
        None => {
            let candidates = palette
                .iter()
                .map(|entry| entry.name.clone())
                .collect::<Vec<_>>();
            Err(match nearest(name, &candidates) {
                Some(near) => format!("token desconhecido: `{name}`; próximo: `{near}`"),
                None => format!("token desconhecido: `{name}`"),
            })
        }
    }
}

fn resolve_length(raw: &str, palette: &[PaletteEntry]) -> Result<ValueSpec, String> {
    if let Some(entry) = palette.iter().find(|entry| entry.name == raw) {
        return match entry.value {
            PaletteValue::Length(value) => Ok(ValueSpec::Length(value)),
            PaletteValue::Color(_) => Err(format!("token `{raw}` não é comprimento")),
        };
    }
    let builtin = match raw {
        "xs" => 25,
        "sm" => 50,
        "md" => 100,
        "lg" => 150,
        "xl" => 200,
        _ => 0,
    };
    if let Some(value) = palette::parse_length_value(raw) {
        return Ok(ValueSpec::Length(value));
    }
    if matches!(raw, "xs" | "sm" | "md" | "lg" | "xl") {
        return Ok(ValueSpec::Length(builtin));
    }
    Err(format!("comprimento desconhecido: `{raw}`"))
}

fn color_of(name: &str, palette: &[PaletteEntry]) -> (u8, u8, u8) {
    palette
        .iter()
        .find_map(|entry| match (entry.name.as_str(), entry.value) {
            (candidate, PaletteValue::Color(color)) if candidate == name => Some(color),
            _ => None,
        })
        .unwrap_or((0, 0, 0))
}

fn pascal_scale(raw: &str) -> String {
    match raw {
        "2xl" => "X2l".to_owned(),
        "3xl" => "X3l".to_owned(),
        _ => pascal_case(raw),
    }
}

fn enum_values(property: &str) -> Option<(&'static str, &'static [(&'static str, &'static str)])> {
    match property {
        "display" => Some((
            "Display",
            &[
                ("block", "Block"),
                ("inline", "Inline"),
                ("inline-block", "InlineBlock"),
                ("flex", "Flex"),
                ("inline-flex", "InlineFlex"),
                ("grid", "Grid"),
                ("none", "None"),
            ],
        )),
        "text-align" => Some((
            "TextAlign",
            &[("start", "Start"), ("end", "End"), ("center", "Center")],
        )),
        "align-items" => Some((
            "AlignItems",
            &[
                ("start", "Start"),
                ("center", "Center"),
                ("stretch", "Stretch"),
                ("baseline", "Baseline"),
            ],
        )),
        "justify-content" => Some((
            "JustifyContent",
            &[
                ("start", "Start"),
                ("end", "End"),
                ("center", "Center"),
                ("space-between", "SpaceBetween"),
                ("space-around", "SpaceAround"),
            ],
        )),
        "flex-wrap" => Some(("FlexWrap", &[("nowrap", "NoWrap"), ("wrap", "Wrap")])),
        "white-space" => Some((
            "WhiteSpace",
            &[
                ("normal", "Normal"),
                ("nowrap", "NoWrap"),
                ("pre-wrap", "PreWrap"),
                ("pre-line", "PreLine"),
            ],
        )),
        _ => None,
    }
}

fn parse_string_literal(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.len() < 2 || !trimmed.starts_with('"') || !trimmed.ends_with('"') {
        return Err(format!("literal de string esperado: `{raw}`"));
    }
    Ok(trimmed[1..trimmed.len() - 1].to_owned())
}

/// Expande para uma expressão `Result<StyleSheet, RenderError>`.
#[allow(
    clippy::too_many_lines,
    reason = "emissor linear: um ramo por tipo de valor"
)]
#[must_use]
pub fn expand(decl: &CssDecl) -> TokenStream {
    let mut chain = if decl.layers == DEFAULT_LAYERS {
        quote! { ::core::result::Result::<::css_auy::StyleSheet, ::css_auy::RenderError>::Ok(
            ::css_auy::StyleSheet::new()
        ) }
    } else {
        let layers = decl
            .layers
            .iter()
            .map(|name| name.as_str())
            .collect::<Vec<_>>();
        quote! {
            match ::css_auy::LayerOrder::new([#(::css_auy::LayerId::new(#layers).unwrap_or(::css_auy::LayerId::A11Y)),*]) {
                ::core::result::Result::Ok(order) => ::core::result::Result::<::css_auy::StyleSheet, ::css_auy::RenderError>::Ok(
                    ::css_auy::StyleSheet::with_order(order)
                ),
                ::core::result::Result::Err(_) => ::core::result::Result::Err(
                    ::css_auy::RenderError::LayerNotInOrder(::css_auy::LayerId::A11Y)
                ),
            }
        }
    };

    if !decl.palette.is_empty() {
        let tokens = decl
            .palette
            .iter()
            .map(palette_token_expr)
            .collect::<Vec<_>>();
        chain = quote! {
            #chain.and_then(|__sheet| ::core::result::Result::<_, ::css_auy::RenderError>::Ok(
                __sheet.palette([#(#tokens),*]).palette_all()
            ))
        };
    }

    for rule in &decl.rules {
        let layer = layer_expr(&rule.layer);
        let selector = selector_expr(&rule.selector);
        let declarations = rule
            .declarations
            .iter()
            .map(|d| decl_expr(d, &decl.palette))
            .collect::<Vec<_>>();
        let call = quote! {
            __sheet.rule(#layer, #selector, [#(#declarations),*])
        };
        if let Some(classes) = decl.classes.as_ref() {
            let key = match &rule.selector {
                SelectorDecl::Class(name, _) => name.clone(),
                _ => String::new(),
            };
            let key_ident = Ident::new(&key, Span::call_site());
            let enum_name = Ident::new(&classes.enum_name, Span::call_site());
            let arms = classes
                .variants
                .iter()
                .map(|variant| {
                    let variant_ident = Ident::new(variant, Span::call_site());
                    if variant == &key {
                        quote! { #enum_name::#variant_ident => #call }
                    } else {
                        quote! { #enum_name::#variant_ident => ::core::result::Result::Ok(__sheet) }
                    }
                })
                .collect::<Vec<_>>();
            chain = quote! {
                #chain.and_then(|__sheet| match #enum_name::#key_ident {
                    #(#arms),*
                })
            };
        } else {
            chain = quote! { #chain.and_then(|__sheet| #call) };
        }
    }

    let enum_decl = decl.classes.as_ref().map(classes::expand);
    quote! {{
        #enum_decl
        #chain
    }}
}

fn layer_expr(name: &str) -> TokenStream {
    match name {
        "tokens" => quote! { ::css_auy::LayerId::TOKENS },
        "reset" => quote! { ::css_auy::LayerId::RESET },
        "base" => quote! { ::css_auy::LayerId::BASE },
        "components" => quote! { ::css_auy::LayerId::COMPONENTS },
        "state" => quote! { ::css_auy::LayerId::STATE },
        "utilities" => quote! { ::css_auy::LayerId::UTILITIES },
        "a11y" => quote! { ::css_auy::LayerId::A11Y },
        "print" => quote! { ::css_auy::LayerId::PRINT },
        other => quote! { ::css_auy::LayerId::new(#other).unwrap_or(::css_auy::LayerId::BASE) },
    }
}

fn selector_expr(selector: &SelectorDecl) -> TokenStream {
    match selector {
        SelectorDecl::Element(tag) => {
            let row = ELEMENTS.iter().find(|row| row.tag == tag);
            match row {
                Some(row) => {
                    let ident = Ident::new(row.ident, Span::call_site());
                    quote! { ::css_auy::Selector::element(::css_auy::Element::#ident) }
                }
                None => {
                    let _ = tag;
                    quote! { ::css_auy::Selector::element(::css_auy::Element::Body) /* #tag */ }
                }
            }
        }
        SelectorDecl::Class(name, state) => {
            let class = palette::class_bridge(&kebab_case(name));
            match state {
                None => quote! { ::css_auy::Selector::Class(#class) },
                Some(state) => {
                    let state_ident = Ident::new(&pascal_case(state), Span::call_site());
                    quote! {
                        ::css_auy::Selector::ClassState(
                            #class,
                            ::css_auy::State::#state_ident
                        )
                    }
                }
            }
        }
        SelectorDecl::External(path) => {
            let tokens = path.parse::<TokenStream>().unwrap_or_else(|_| {
                quote! {
                    ::core::compile_error!("caminho de classe inválido")
                }
            });
            quote! {
                match ::css_auy::Class::new(::css_auy::ClassToken::as_str(#tokens)) {
                    ::core::result::Result::Ok(class) => ::css_auy::Selector::Class(class),
                    ::core::result::Result::Err(_) => ::css_auy::Selector::element(::css_auy::Element::Body),
                }
            }
        }
    }
}

fn palette_token_expr(entry: &PaletteEntry) -> TokenStream {
    let name = entry.name.as_str();
    let name_const = palette::token_name_bridge(name);
    match entry.value {
        PaletteValue::Color((r, g, b)) => quote! {
            ::css_auy::Token::new(
                #name_const,
                ::css_auy::Syntax::Color,
                true,
                ::css_auy::Initial::color(::css_auy::Color::new(#r, #g, #b)),
            )
        },
        PaletteValue::Length(value) => quote! {
            ::css_auy::Token::new(
                #name_const,
                ::css_auy::Syntax::Length,
                false,
                ::css_auy::Initial::length(::css_auy::Len::new(#value)),
            )
        },
    }
}

fn decl_expr(decl: &DeclSpec, palette: &[PaletteEntry]) -> TokenStream {
    let property = decl.property.as_str();
    let value = match &decl.value {
        ValueSpec::Var(name) => {
            let bridge = palette::token_name_bridge(name);
            match property {
                "background" => {
                    quote! { ::css_auy::Decl::background(::css_auy::Var::new(#bridge)) }
                }
                "border-color" => {
                    quote! { ::css_auy::Decl::border_color(::css_auy::Var::new(#bridge)) }
                }
                _ => quote! { ::core::compile_error!("propriedade de cor inválida") },
            }
        }
        ValueSpec::Pair(fg, bg) => {
            let (fr, fg_g, fb) = color_of(fg, palette);
            let (br, bg_g, bb) = color_of(bg, palette);
            let bridge = palette::token_name_bridge(fg);
            quote! {
                {
                    #[allow(clippy::panic, reason = "contraste verificado pela macro")]
                    const __CSS_AUY_PAIR: ::css_auy::TextPair =
                        match ::css_auy::TextPair::new(
                            ::css_auy::Color::new(#fr, #fg_g, #fb),
                            ::css_auy::Color::new(#br, #bg_g, #bb),
                        ) {
                            ::core::result::Result::Ok(pair) => pair,
                            ::core::result::Result::Err(_) => ::core::panic!("par abaixo de AAA"),
                        };
                    ::css_auy::Decl::color(__CSS_AUY_PAIR, ::css_auy::Var::new(#bridge))
                }
            }
        }
        ValueSpec::Length(value) => match property {
            "border-width" => quote! { ::css_auy::Decl::border_width(::css_auy::Len::new(#value)) },
            "border-radius" => {
                quote! { ::css_auy::Decl::border_radius(::css_auy::Len::new(#value)) }
            }
            "padding-inline" => {
                quote! { ::css_auy::Decl::padding_inline(::css_auy::Len::new(#value)) }
            }
            "padding-block" => {
                quote! { ::css_auy::Decl::padding_block(::css_auy::Len::new(#value)) }
            }
            "margin-inline" => {
                quote! { ::css_auy::Decl::margin_inline(::css_auy::Len::new(#value)) }
            }
            "margin-block" => quote! { ::css_auy::Decl::margin_block(::css_auy::Len::new(#value)) },
            "gap" => quote! { ::css_auy::Decl::gap(::css_auy::Len::new(#value)) },
            "inline-size" => quote! { ::css_auy::Decl::inline_size(::css_auy::Len::new(#value)) },
            "block-size" => quote! { ::css_auy::Decl::block_size(::css_auy::Len::new(#value)) },
            "min-inline-size" => {
                quote! { ::css_auy::Decl::min_inline_size(::css_auy::Len::new(#value)) }
            }
            "min-block-size" => {
                quote! { ::css_auy::Decl::min_block_size(::css_auy::Len::new(#value)) }
            }
            "max-inline-size" => {
                quote! { ::css_auy::Decl::max_inline_size(::css_auy::Len::new(#value)) }
            }
            _ => quote! { ::core::compile_error!("propriedade de comprimento inválida") },
        },
        ValueSpec::Scale(scale) => {
            let variant = Ident::new(scale, Span::call_site());
            quote! { ::css_auy::Decl::font_size(::css_auy::TypeScale::#variant) }
        }
        ValueSpec::Enumerated(rust_type, variant, _) => {
            let kind = Ident::new(rust_type, Span::call_site());
            let value = Ident::new(variant, Span::call_site());
            let constructor = format!("decl_{}", property.replace('-', "_"));
            let method = Ident::new(&constructor, Span::call_site());
            quote! { ::css_auy::Decl::#method(::css_auy::#kind::#value) }
        }
        ValueSpec::Ratio(value) => match property {
            "line-height" => {
                quote! { ::css_auy::Decl::line_height(::css_auy::Ratio::hundredths(#value)) }
            }
            "opacity" => quote! { ::css_auy::Decl::opacity(::css_auy::Ratio::hundredths(#value)) },
            _ => quote! { ::core::compile_error!("propriedade de razão inválida") },
        },
        ValueSpec::Duration(value) => {
            quote! { ::css_auy::Decl::transition_duration(::css_auy::Duration::millis(#value)) }
        }
        ValueSpec::Weight(variant, _) => {
            let value = Ident::new(variant, Span::call_site());
            quote! { ::css_auy::Decl::font_weight(::css_auy::Weight::#value) }
        }
    };
    value
}

/// Serializa a folha no mesmo formato canônico do emissor do builder.
#[allow(
    clippy::too_many_lines,
    reason = "serializador: uma etapa por bloco canônico"
)]
#[must_use]
pub fn render_static(decl: &CssDecl) -> String {
    let mut out = String::from("@layer ");
    for (index, layer) in decl.layers.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(layer);
    }
    out.push_str(";\n");

    let mut tokens: BTreeMap<String, String> = BTreeMap::new();
    for row in crate::TOKENS {
        let syntax = row.syntax;
        let initial = row.initial;
        let inherits = if row.inherits { "true" } else { "false" };
        let rendered = format!(
            "@property --auy-{} {{\n  syntax: \"{syntax}\";\n  inherits: {inherits};\n  initial-value: {initial};\n}}\n",
            row.name
        );
        tokens.insert(row.name.to_owned(), rendered);
    }
    for entry in &decl.palette {
        let (syntax, inherits, initial) = match entry.value {
            PaletteValue::Color((r, g, b)) => {
                ("<color>", "true", format!("#{r:02x}{g:02x}{b:02x}"))
            }
            PaletteValue::Length(value) => ("<length>", "false", render_length(value)),
        };
        let rendered = format!(
            "@property --auy-{} {{\n  syntax: \"{syntax}\";\n  inherits: {inherits};\n  initial-value: {initial};\n}}\n",
            entry.name
        );
        tokens.insert(entry.name.clone(), rendered);
    }
    for rendered in tokens.values() {
        out.push_str(rendered);
    }

    for layer in &decl.layers {
        if layer == "a11y" {
            for rule in A11Y_RULES {
                let nested = !rule.media.is_empty();
                if nested {
                    out.push_str(&format!("@media ({}) {{\n", rule.media));
                }
                let indent = if nested { 2 } else { 0 };
                let selector_pad = " ".repeat(indent);
                let decl_pad = " ".repeat(indent + 2);
                out.push_str(&format!("{selector_pad}{} {{\n", rule.selector));
                for (property, value) in rule.declarations {
                    out.push_str(&format!("{decl_pad}{property}: {value};\n"));
                }
                out.push_str(&format!("{selector_pad}}}\n"));
                if nested {
                    out.push_str("}\n");
                }
            }
        }
        let matching = decl
            .rules
            .iter()
            .filter(|rule| rule.layer == *layer)
            .collect::<Vec<_>>();
        if !matching.is_empty() && layer == "print" {
            out.push_str("@media print {\n");
        }
        for rule in matching {
            let indent = if layer == "print" { 2 } else { 0 };
            let selector_pad = " ".repeat(indent);
            let decl_pad = " ".repeat(indent + 2);
            out.push_str(&format!(
                "{selector_pad}{} {{\n",
                render_selector(&rule.selector)
            ));
            for decl in &rule.declarations {
                out.push_str(&format!(
                    "{decl_pad}{}: {};\n",
                    decl.property,
                    render_value(decl)
                ));
            }
            out.push_str(&format!("{selector_pad}}}\n"));
        }
        if decl.rules.iter().any(|rule| rule.layer == *layer) && layer == "print" {
            out.push_str("}\n");
        }
    }
    out
}

fn render_selector(selector: &SelectorDecl) -> String {
    match selector {
        SelectorDecl::Element(tag) => tag.clone(),
        SelectorDecl::Class(name, state) => {
            let css_name = kebab_case(name);
            match state {
                Some(state) => format!(".{css_name}:{state}"),
                None => format!(".{css_name}"),
            }
        }
        SelectorDecl::External(path) => {
            let name = path.rsplit("::").next().unwrap_or(path);
            format!(".{}", kebab_case(name).to_lowercase())
        }
    }
}

fn render_value(decl: &DeclSpec) -> String {
    match &decl.value {
        ValueSpec::Var(name) | ValueSpec::Pair(name, _) => format!("var(--auy-{name})"),
        ValueSpec::Length(value) => render_length(*value),
        ValueSpec::Scale(scale) => format!(
            "var(--auy-font-{})",
            scale
                .replace("X2l", "2xl")
                .replace("X3l", "3xl")
                .to_lowercase()
        ),
        ValueSpec::Enumerated(_, _, css) => (*css).to_owned(),
        ValueSpec::Ratio(value) => render_hundredths(i64::from(*value), ""),
        ValueSpec::Duration(value) => render_duration(*value),
        ValueSpec::Weight(_, value) => value.to_string(),
    }
}

fn render_length(value: i32) -> String {
    render_hundredths(i64::from(value), "rem")
}

fn render_hundredths(value: i64, suffix: &str) -> String {
    if value == 0 {
        return "0".to_owned();
    }
    let sign = if value < 0 { "-" } else { "" };
    let magnitude = value.unsigned_abs();
    let whole = magnitude / 100;
    let fraction = magnitude % 100;
    if fraction == 0 {
        format!("{sign}{whole}{suffix}")
    } else if fraction.is_multiple_of(10) {
        format!("{sign}{whole}.{}{suffix}", fraction / 10)
    } else {
        format!("{sign}{whole}.{fraction:02}{suffix}")
    }
}

fn render_duration(millis: u32) -> String {
    if millis == 0 {
        return "0s".to_owned();
    }
    let whole = millis / 1000;
    let rest = millis % 1000;
    if rest == 0 {
        format!("{whole}s")
    } else if rest.is_multiple_of(100) {
        format!("{whole}.{}s", rest / 100)
    } else if rest.is_multiple_of(10) {
        format!("{whole}.{:02}s", rest / 10)
    } else {
        format!("{whole}.{rest:03}s")
    }
}

/// Conjunto de tokens usados, para diagnósticos e testes de paridade.
#[must_use]
pub fn used_tokens(decl: &CssDecl) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    for row in crate::TOKENS {
        used.insert(row.name.to_owned());
    }
    for entry in &decl.palette {
        used.insert(entry.name.clone());
    }
    for rule in &decl.rules {
        for decl in &rule.declarations {
            match &decl.value {
                ValueSpec::Var(name) | ValueSpec::Pair(name, _) => {
                    used.insert(name.clone());
                }
                ValueSpec::Scale(scale) => {
                    used.insert(format!(
                        "font-{}",
                        scale
                            .replace("X2l", "2xl")
                            .replace("X3l", "3xl")
                            .to_lowercase()
                    ));
                }
                _ => {}
            }
        }
    }
    used
}

#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;

    use super::{parse, render_static};

    #[test]
    fn parses_documented_subset() {
        let input: TokenStream = r#"
            layers [tokens, base, components, state, a11y];
            classes Class { Card, Button }
            palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250), md = 1rem }
            base { body { text: (ink, surface); font-size: body; } }
            components { Card => { background: surface; padding: md; }; Button => { background: surface; } Card:hover => { background: surface; } }
        "#
        .parse()
        .unwrap_or_else(|_| TokenStream::new());
        let decl = match parse(input) {
            Ok(decl) => decl,
            Err(error) => panic!("parse: {error}"),
        };
        let css = render_static(&decl);
        assert!(css.starts_with("@layer tokens, base, components, state, a11y;\n"));
        assert!(css.contains("@property --auy-ink {"));
        assert!(css.contains(".card {"));
        assert!(css.contains(".card:hover {"));
        assert!(css.contains("--auy-focus-ring"));
    }

    #[test]
    fn rejects_unknown_property_and_missing_arm() {
        let input: TokenStream =
            "classes Class { Card, Button } components { Card => { colour: x; } }"
                .parse()
                .unwrap_or_else(|_| TokenStream::new());
        assert!(parse(input).is_err());
        let missing: TokenStream =
            "classes Class { Card, Button } components { Card => { background: brand; } }"
                .parse()
                .unwrap_or_else(|_| TokenStream::new());
        assert!(parse(missing).is_err());
    }
}
