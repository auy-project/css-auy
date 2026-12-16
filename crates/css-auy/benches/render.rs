//! A/B de render e audit do `css-auy` numa folha grande.
//!
//! `cargo bench -p css-auy --bench render`
#![expect(
    clippy::expect_used,
    reason = "bench: entradas fixas e válidas; o panic é diagnóstico"
)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use css_auy::{Class, Decl, Display, LayerId, Selector, StyleSheet};

fn sheet(count: usize) -> StyleSheet {
    let mut sheet = StyleSheet::new();
    for _ in 0..count {
        sheet = sheet
            .rule(
                LayerId::COMPONENTS,
                Selector::class(Class::new("grid").expect("classe")),
                [Decl::display(Display::Grid)],
            )
            .expect("regra válida");
    }
    sheet
}

fn render(c: &mut Criterion) {
    let sheet = sheet(2_000);
    let baseline = sheet.render().expect("render");
    c.bench_function("render_2000_rules", |b| {
        b.iter(|| {
            let css = sheet.render().expect("render");
            assert_eq!(css.as_str(), baseline.as_str());
            black_box(css)
        });
    });
    c.bench_function("audit_2000_rules", |b| {
        b.iter(|| black_box(sheet.audit()));
    });
}

criterion_group!(benches, render);
criterion_main!(benches);
