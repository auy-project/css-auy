use css_auy::css;

fn main() {
    let _ = css! {
        layers [tokens, "bad;", a11y];
        base { body { line-height: 1.5; } }
    };
}
