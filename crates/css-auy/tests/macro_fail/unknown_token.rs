use css_auy::css;

fn main() {
    let _ = css! {
        palette Var { ink = oklch(0.24 0.02 250) }
        base { body { background: inexistente; } }
    };
}
