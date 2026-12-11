//! Tabelas derivadas de `spec/css.toml`. Nunca editar os arquivos gerados: rode
//! `python3 tools/gen_css_spec.py`.

#[rustfmt::skip]
mod contrast_grey;
#[rustfmt::skip]
mod luminance;
#[rustfmt::skip]
mod table;

pub use contrast_grey::GREY_CONTRAST;
pub use luminance::{LINEAR, linear};
pub use table::{
    A11Y_RULES, A11yRule, AA_BP, AAA_BP, AESTHETIC_LAYERS, ALLOWED_UNITS, BOLD_WEIGHT,
    DEFAULT_LAYERS, ELEMENTS, ElementSpec, FONT_WEIGHTS, LARGE_BOLD_CENTIPX, LARGE_BP,
    LARGE_NORMAL_CENTIPX, MEDIA_LAYERS, NAMESPACE, PRINT_ONLY_UNITS, PROPERTIES, PropertySpec,
    REQUIRED_LAYERS, TOKENS, TYPE_SCALES, TokenSpec,
};
