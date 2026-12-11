//! Elementos que a folha pode estilizar. A lista é gerada da spec e conferida contra o
//! `html-auy` pelo validador; o enum aqui é a forma tipada da mesma tabela.

macro_rules! element_enum {
    ($($variant:ident => $tag:literal),+ $(,)?) => {
        /// Elemento estilizável: cada variante corresponde a uma entrada de `spec/css.toml`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Element {
            $(
                #[doc = concat!("Tag `", $tag, "`.")]
                $variant,
            )+
        }

        impl Element {
            /// Tag HTML do elemento.
            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $tag,)+
                }
            }

            /// Converte uma tag da spec no elemento tipado.
            pub fn from_tag(tag: &str) -> Option<Self> {
                match tag {
                    $($tag => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

element_enum! {
    A => "a",
    Abbr => "abbr",
    Article => "article",
    Aside => "aside",
    Blockquote => "blockquote",
    Body => "body",
    Button => "button",
    Caption => "caption",
    Code => "code",
    Dd => "dd",
    Details => "details",
    Div => "div",
    Dl => "dl",
    Dt => "dt",
    Em => "em",
    Fieldset => "fieldset",
    Figcaption => "figcaption",
    Figure => "figure",
    Footer => "footer",
    Form => "form",
    H1 => "h1",
    H2 => "h2",
    H3 => "h3",
    H4 => "h4",
    H5 => "h5",
    H6 => "h6",
    Header => "header",
    Hr => "hr",
    Input => "input",
    Label => "label",
    Legend => "legend",
    Li => "li",
    Main => "main",
    Nav => "nav",
    Ol => "ol",
    P => "p",
    Pre => "pre",
    Section => "section",
    Select => "select",
    Small => "small",
    Span => "span",
    Strong => "strong",
    Summary => "summary",
    Table => "table",
    Tbody => "tbody",
    Td => "td",
    Tfoot => "tfoot",
    Th => "th",
    Thead => "thead",
    Tr => "tr",
    Ul => "ul",
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use super::Element;
    use crate::spec::ELEMENTS;

    #[test]
    fn enum_covers_generated_table() {
        assert_eq!(ELEMENTS.len(), 51);
        for row in ELEMENTS {
            let Some(element) = Element::from_tag(row.tag) else {
                let tag = row.tag;
                panic!("elemento da spec sem variante: {tag}");
            };
            assert_eq!(element.as_str(), row.tag);
            assert_eq!(row.ident, format!("{element:?}"));
        }
    }
}
