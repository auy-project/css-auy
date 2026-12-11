//! `audit::document`: defeitos reais em markup portal-like, casos negativos e JSON estável.

#![cfg(feature = "document")]
#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes: falha é panic e helpers usam unwrap"
)]
#![allow(
    missing_docs,
    reason = "arquivo de teste é compilado vazio sem a feature document"
)]

use css_auy::audit::{AuditPolicy, DocumentContext, DocumentReport, DocumentRuleId, document};
use css_auy::document::DocumentErrorKind;
use css_auy::token::Var;
use css_auy::{
    CalcProperty, Class, Color, Decl, Display, Expr, Initial, LayerId, Len, Selector, State,
    StyleSheet, Syntax, TextPair, Token, TokenName,
};

fn var(name: &'static str) -> Var {
    Var::new(TokenName::new(name).unwrap())
}

fn text_pair() -> TextPair {
    TextPair::new(Color::new(12, 18, 30), Color::new(248, 248, 248)).unwrap()
}

fn surface_sheet(initial: Color) -> StyleSheet {
    StyleSheet::new().palette([Token::new(
        TokenName::new("surface").unwrap(),
        Syntax::Color,
        true,
        Initial::color(initial),
    )])
}

fn rule(
    sheet: StyleSheet,
    layer: LayerId,
    class: &'static str,
    declarations: impl IntoIterator<Item = Decl>,
) -> StyleSheet {
    sheet
        .rule(
            layer,
            Selector::class(Class::new(class).unwrap()),
            declarations,
        )
        .unwrap()
}

fn ids(report: &DocumentReport) -> Vec<&'static str> {
    report
        .findings()
        .iter()
        .map(|finding| finding.rule.as_str())
        .collect()
}

#[test]
fn portal_markup_finds_real_defects() {
    let sheet = rule(
        rule(
            StyleSheet::new(),
            LayerId::COMPONENTS,
            "grid",
            [Decl::display(Display::Grid)],
        ),
        LayerId::COMPONENTS,
        "cta",
        [Decl::background(var("surface"))],
    );
    let sheet = rule(
        sheet,
        LayerId::COMPONENTS,
        "unused",
        [Decl::display(Display::Block)],
    );
    let markup = "<!doctype html><html><body>\n<main>\n<table class=\"grid\"><tr><td>Data</td></tr></table>\n<button class=\"cta ghost\">Save</button>\n</main>\n</body></html>";
    let context = DocumentContext::new(markup);
    let report = document(&sheet, &context);
    let found = ids(&report);
    assert!(found.contains(&"class_without_rule"), "{found:?}");
    assert!(found.contains(&"rule_without_class"), "{found:?}");
    assert!(found.contains(&"table_layout_broken"), "{found:?}");
    assert!(found.contains(&"focusable_without_indicator"), "{found:?}");
    assert!(!found.contains(&"list_semantics_lost"), "{found:?}");
    assert!(!found.contains(&"text_pair_conflict"), "{found:?}");
    assert!(!found.contains(&"target_below_min"), "{found:?}");
    let ghost = report
        .findings()
        .iter()
        .find(|finding| finding.rule == DocumentRuleId::ClassWithoutRule)
        .unwrap();
    assert_eq!((ghost.line, ghost.column), (4, 20));
}

#[test]
fn negative_cases_do_not_fire() {
    let sheet = rule(
        StyleSheet::new(),
        LayerId::BASE,
        "list",
        [Decl::display(Display::Block)],
    );
    let sheet = rule(
        sheet,
        LayerId::BASE,
        "table-style",
        [Decl::display(Display::Block)],
    );
    let sheet = rule(
        sheet,
        LayerId::BASE,
        "cta",
        [
            Decl::background(var("surface")),
            Decl::min_inline_size(Len::new(150)),
        ],
    );
    let sheet = sheet
        .rule(
            LayerId::STATE,
            Selector::class(Class::new("cta").unwrap())
                .state(State::FocusVisible)
                .unwrap(),
            [Decl::border_color(var("focus-ring"))],
        )
        .unwrap();
    let markup = "<div><ul class=\"list\"><li>Item</li></ul><table class=\"table-style\"><tr><td>Data</td></tr></table><button class=\"cta u-p-4\">Save</button></div>";
    let context = DocumentContext::new(markup).tailwind_prefix("u-");
    let report = document(&sheet, &context);
    assert!(report.findings().is_empty(), "{}", report.to_json());
}

#[test]
fn calc_only_class_is_registered() {
    let sheet = StyleSheet::new()
        .calc_rule(
            LayerId::COMPONENTS,
            Selector::class(Class::new("calc-only").unwrap()),
            CalcProperty::Gap,
            Expr::value(Len::new(100)),
        )
        .unwrap();
    let context = DocumentContext::new("<div class=\"calc-only\">texto</div>");
    let report = document(&sheet, &context);
    assert!(report.findings().is_empty(), "{}", report.to_json());
}

#[test]
fn tailwind_css_classes_are_not_false_positives() {
    let markup = "<button class=\"hover:bg-sky-700 w-[2px]\">Save</button>";
    let context = DocumentContext::new(markup).tailwind(
        ".hover\\:bg-sky-700:hover { background: #0284c7; } .w-\\[2px\\] { width: 2px; }",
    );
    let report = document(&StyleSheet::new(), &context);
    let found = ids(&report);
    assert!(!found.contains(&"class_without_rule"), "{found:?}");
    assert!(found.contains(&"focusable_without_indicator"), "{found:?}");
}

#[test]
fn list_semantics_lost_only_on_decided_loss() {
    let sheet = rule(
        StyleSheet::new(),
        LayerId::BASE,
        "hidden-list",
        [Decl::display(Display::None)],
    );
    let report = document(
        &sheet,
        &DocumentContext::new("<ul class=\"hidden-list\"></ul>"),
    );
    assert_eq!(ids(&report), ["list_semantics_lost"]);
}

#[test]
fn text_pair_conflict_compares_declared_background_colors() {
    let markup = "<div class=\"panel\"><span class=\"label\">Label</span></div>";

    let matching = rule(
        rule(
            surface_sheet(text_pair().background()),
            LayerId::BASE,
            "panel",
            [Decl::background(var("surface"))],
        ),
        LayerId::BASE,
        "label",
        [Decl::color(text_pair(), var("ink"))],
    );
    let report = document(&matching, &DocumentContext::new(markup));
    assert!(report.findings().is_empty(), "{}", report.to_json());

    let dark_pair = TextPair::new(Color::new(255, 255, 255), Color::new(0, 0, 0)).unwrap();
    let mismatched = rule(
        rule(
            surface_sheet(Color::new(255, 255, 255)),
            LayerId::BASE,
            "panel",
            [Decl::background(var("surface"))],
        ),
        LayerId::BASE,
        "label",
        [Decl::color(dark_pair, var("ink"))],
    );
    let report = document(&mismatched, &DocumentContext::new(markup));
    assert_eq!(ids(&report), ["text_pair_conflict"]);
}

#[test]
fn target_below_min_only_on_interactive_elements() {
    let sheet = rule(
        StyleSheet::new(),
        LayerId::BASE,
        "hit",
        [Decl::min_block_size(Len::new(100))],
    );
    let report = document(
        &sheet,
        &DocumentContext::new("<button class=\"hit\">Go</button>"),
    );
    assert_eq!(
        ids(&report),
        ["focusable_without_indicator", "target_below_min"]
    );

    let report = document(&sheet, &DocumentContext::new("<div class=\"hit\">Go</div>"));
    assert!(report.findings().is_empty(), "{}", report.to_json());
}

#[test]
fn json_output_is_deterministic() {
    let sheet = rule(
        StyleSheet::new(),
        LayerId::BASE,
        "small",
        [Decl::min_inline_size(Len::new(80))],
    );
    let context = DocumentContext::new("<button class=\"small missing\">Go</button>");
    let first = document(&sheet, &context);
    let second = document(&sheet, &context);
    let json = first.to_json();
    assert_eq!(json, second.to_json());
    assert_eq!(
        json,
        "{\"findings\":[{\"rule\":\"class_without_rule\",\"line\":1,\"column\":22,\"message\":\"class `.missing` has no rule in the sheet\"},{\"rule\":\"focusable_without_indicator\",\"line\":1,\"column\":1,\"message\":\"focusable element has no :focus-visible indicator\"},{\"rule\":\"target_below_min\",\"line\":1,\"column\":1,\"message\":\"class `.small` declares a target below 24px\"}],\"errors\":[]}"
    );
}

#[test]
fn policy_limits_are_errors_with_span() {
    let policy = AuditPolicy {
        max_input: 8,
        ..AuditPolicy::default()
    };
    let error = DocumentContext::try_new("<p>too long</p>", &policy).unwrap_err();
    assert_eq!(error.kind, DocumentErrorKind::InputTooLarge);
    assert_eq!((error.line, error.column), (1, 1));

    let policy = AuditPolicy {
        max_depth: 1,
        ..AuditPolicy::default()
    };
    let error =
        DocumentContext::try_new("<div><div><div>x</div></div></div>", &policy).unwrap_err();
    assert_eq!(error.kind, DocumentErrorKind::DepthLimit);
    assert_eq!((error.line, error.column), (1, 1));
}
