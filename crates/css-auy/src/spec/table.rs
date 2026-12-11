//! Gerado por `tools/gen_css_spec.py`. Não editar.
#![allow(missing_docs, reason = "tabela derivada da spec; a documentação vive em spec/css.toml")]

pub const NAMESPACE: &str = "auy";
#[rustfmt::skip]
pub const DEFAULT_LAYERS: &[&str] = &[
    "tokens", "reset", "base", "components", "state", "utilities", "a11y", "print",
];
#[rustfmt::skip]
pub const AESTHETIC_LAYERS: &[&str] = &[
    "tokens", "reset", "base", "components", "state", "utilities",
];
#[rustfmt::skip]
pub const REQUIRED_LAYERS: &[&str] = &[
    "a11y",
];
#[rustfmt::skip]
pub const MEDIA_LAYERS: &[&str] = &[
    "print",
];
#[rustfmt::skip]
pub const ALLOWED_UNITS: &[&str] = &[
    "rem", "em", "ch", "pct", "fr", "dvh",
];
#[rustfmt::skip]
pub const PRINT_ONLY_UNITS: &[&str] = &[
    "px",
];
pub const AAA_BP: u32 = 700;
pub const AA_BP: u32 = 450;
pub const LARGE_BP: u32 = 300;
pub const LARGE_NORMAL_CENTIPX: u32 = 2400;
pub const LARGE_BOLD_CENTIPX: u32 = 1866;
pub const BOLD_WEIGHT: u32 = 700;
#[rustfmt::skip]
pub const FONT_WEIGHTS: &[&str] = &[
    "thin", "extra-light", "light", "normal", "medium", "semi-bold", "bold", "extra-bold",
    "black",
];
#[rustfmt::skip]
pub const TYPE_SCALES: &[&str] = &[
    "xs", "sm", "body", "lg", "xl", "2xl", "3xl",
];

pub struct PropertySpec {
    pub name: &'static str,
    pub kind: &'static str,
    pub scopes: &'static [&'static str],
}

#[rustfmt::skip]
pub const PROPERTIES: &[PropertySpec] = &[
    PropertySpec {
        name: "align-items",
        kind: "Enum",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "animation-duration",
        kind: "Duration",
        scopes: &["a11y"],
    },
    PropertySpec {
        name: "background",
        kind: "Var",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "block-size",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "border-color",
        kind: "Var",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "border-radius",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "border-width",
        kind: "Length",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "color",
        kind: "Pair",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "display",
        kind: "Enum",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "flex-wrap",
        kind: "Enum",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "font-size",
        kind: "Scale",
        scopes: &["reset", "base", "components", "state", "print"],
    },
    PropertySpec {
        name: "font-weight",
        kind: "Weight",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "gap",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "inline-size",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "justify-content",
        kind: "Enum",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "line-height",
        kind: "Ratio",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "margin-block",
        kind: "Length",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "margin-inline",
        kind: "Length",
        scopes: &["reset", "base", "components", "state", "print"],
    },
    PropertySpec {
        name: "max-inline-size",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "min-block-size",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "min-inline-size",
        kind: "Length",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "opacity",
        kind: "Ratio",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "outline",
        kind: "Outline",
        scopes: &["a11y"],
    },
    PropertySpec {
        name: "outline-color",
        kind: "Var",
        scopes: &["a11y"],
    },
    PropertySpec {
        name: "outline-offset",
        kind: "Length",
        scopes: &["a11y"],
    },
    PropertySpec {
        name: "padding-block",
        kind: "Length",
        scopes: &["reset", "base", "components", "state"],
    },
    PropertySpec {
        name: "padding-inline",
        kind: "Length",
        scopes: &["reset", "base", "components", "state", "print"],
    },
    PropertySpec {
        name: "scroll-behavior",
        kind: "Enum",
        scopes: &["a11y"],
    },
    PropertySpec {
        name: "text-align",
        kind: "Enum",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "transition-duration",
        kind: "Duration",
        scopes: &["base", "components", "state"],
    },
    PropertySpec {
        name: "white-space",
        kind: "Enum",
        scopes: &["base", "components", "state"],
    },
];

pub struct ElementSpec {
    pub ident: &'static str,
    pub tag: &'static str,
}

#[rustfmt::skip]
pub const ELEMENTS: &[ElementSpec] = &[
    ElementSpec { ident: "A", tag: "a" },
    ElementSpec { ident: "Abbr", tag: "abbr" },
    ElementSpec { ident: "Article", tag: "article" },
    ElementSpec { ident: "Aside", tag: "aside" },
    ElementSpec { ident: "Blockquote", tag: "blockquote" },
    ElementSpec { ident: "Body", tag: "body" },
    ElementSpec { ident: "Button", tag: "button" },
    ElementSpec { ident: "Caption", tag: "caption" },
    ElementSpec { ident: "Code", tag: "code" },
    ElementSpec { ident: "Dd", tag: "dd" },
    ElementSpec { ident: "Details", tag: "details" },
    ElementSpec { ident: "Div", tag: "div" },
    ElementSpec { ident: "Dl", tag: "dl" },
    ElementSpec { ident: "Dt", tag: "dt" },
    ElementSpec { ident: "Em", tag: "em" },
    ElementSpec { ident: "Fieldset", tag: "fieldset" },
    ElementSpec { ident: "Figcaption", tag: "figcaption" },
    ElementSpec { ident: "Figure", tag: "figure" },
    ElementSpec { ident: "Footer", tag: "footer" },
    ElementSpec { ident: "Form", tag: "form" },
    ElementSpec { ident: "H1", tag: "h1" },
    ElementSpec { ident: "H2", tag: "h2" },
    ElementSpec { ident: "H3", tag: "h3" },
    ElementSpec { ident: "H4", tag: "h4" },
    ElementSpec { ident: "H5", tag: "h5" },
    ElementSpec { ident: "H6", tag: "h6" },
    ElementSpec { ident: "Header", tag: "header" },
    ElementSpec { ident: "Hr", tag: "hr" },
    ElementSpec { ident: "Input", tag: "input" },
    ElementSpec { ident: "Label", tag: "label" },
    ElementSpec { ident: "Legend", tag: "legend" },
    ElementSpec { ident: "Li", tag: "li" },
    ElementSpec { ident: "Main", tag: "main" },
    ElementSpec { ident: "Nav", tag: "nav" },
    ElementSpec { ident: "Ol", tag: "ol" },
    ElementSpec { ident: "P", tag: "p" },
    ElementSpec { ident: "Pre", tag: "pre" },
    ElementSpec { ident: "Section", tag: "section" },
    ElementSpec { ident: "Select", tag: "select" },
    ElementSpec { ident: "Small", tag: "small" },
    ElementSpec { ident: "Span", tag: "span" },
    ElementSpec { ident: "Strong", tag: "strong" },
    ElementSpec { ident: "Summary", tag: "summary" },
    ElementSpec { ident: "Table", tag: "table" },
    ElementSpec { ident: "Tbody", tag: "tbody" },
    ElementSpec { ident: "Td", tag: "td" },
    ElementSpec { ident: "Tfoot", tag: "tfoot" },
    ElementSpec { ident: "Th", tag: "th" },
    ElementSpec { ident: "Thead", tag: "thead" },
    ElementSpec { ident: "Tr", tag: "tr" },
    ElementSpec { ident: "Ul", tag: "ul" },
];

pub struct TokenSpec {
    pub name: &'static str,
    pub var_name: &'static str,
    pub syntax: &'static str,
    pub inherits: bool,
    pub initial: &'static str,
}

#[rustfmt::skip]
pub const TOKENS: &[TokenSpec] = &[
    TokenSpec {
        name: "focus-ring",
        var_name: "--auy-focus-ring",
        syntax: "<color>",
        inherits: true,
        initial: "#1b1b1b",
    },
    TokenSpec {
        name: "focus-ring-width",
        var_name: "--auy-focus-ring-width",
        syntax: "<length>",
        inherits: false,
        initial: "0.125rem",
    },
    TokenSpec {
        name: "focus-offset",
        var_name: "--auy-focus-offset",
        syntax: "<length>",
        inherits: false,
        initial: "0.125rem",
    },
    TokenSpec {
        name: "contrast-ring-width",
        var_name: "--auy-contrast-ring-width",
        syntax: "<length>",
        inherits: false,
        initial: "0.25rem",
    },
    TokenSpec {
        name: "font-xs",
        var_name: "--auy-font-xs",
        syntax: "<length>",
        inherits: true,
        initial: "0.75rem",
    },
    TokenSpec {
        name: "font-sm",
        var_name: "--auy-font-sm",
        syntax: "<length>",
        inherits: true,
        initial: "0.875rem",
    },
    TokenSpec {
        name: "font-body",
        var_name: "--auy-font-body",
        syntax: "<length>",
        inherits: true,
        initial: "1rem",
    },
    TokenSpec {
        name: "font-lg",
        var_name: "--auy-font-lg",
        syntax: "<length>",
        inherits: true,
        initial: "1.125rem",
    },
    TokenSpec {
        name: "font-xl",
        var_name: "--auy-font-xl",
        syntax: "<length>",
        inherits: true,
        initial: "1.25rem",
    },
    TokenSpec {
        name: "font-2xl",
        var_name: "--auy-font-2xl",
        syntax: "<length>",
        inherits: true,
        initial: "1.5rem",
    },
    TokenSpec {
        name: "font-3xl",
        var_name: "--auy-font-3xl",
        syntax: "<length>",
        inherits: true,
        initial: "2rem",
    },
];

pub struct A11yRule {
    pub id: &'static str,
    pub media: &'static str,
    pub selector: &'static str,
    pub criteria: &'static [&'static str],
    pub declarations: &'static [(&'static str, &'static str)],
}

#[rustfmt::skip]
pub const A11Y_RULES: &[A11yRule] = &[
    A11yRule {
        id: "focus-visible",
        media: "",
        selector: ":focus-visible",
        criteria: &["2.4.7", "2.4.11"],
        declarations: &[
            ("outline", "var(--auy-focus-ring-width) solid var(--auy-focus-ring)"),
            ("outline-offset", "var(--auy-focus-offset)"),
        ],
    },
    A11yRule {
        id: "forced-colors",
        media: "forced-colors: active",
        selector: ":focus-visible",
        criteria: &["1.4.3", "1.4.6"],
        declarations: &[
            ("outline-color", "CanvasText"),
        ],
    },
    A11yRule {
        id: "prefers-contrast-more",
        media: "prefers-contrast: more",
        selector: ":focus-visible",
        criteria: &["1.4.6"],
        declarations: &[
            ("outline", "var(--auy-contrast-ring-width) solid var(--auy-focus-ring)"),
        ],
    },
    A11yRule {
        id: "prefers-reduced-motion",
        media: "prefers-reduced-motion: reduce",
        selector: "*",
        criteria: &["2.3.3"],
        declarations: &[
            ("scroll-behavior", "auto"),
            ("animation-duration", "0s"),
            ("transition-duration", "0s"),
        ],
    },
];
