use css_auy::css;

fn main() {
    let _ = css! {
        classes Class { Card, Button }
        palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250) }
        components { Card => { background: surface; } }
    };
}
