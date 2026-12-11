use css_auy::css;

fn main() {
    let _ = css! {
        palette Var {
            low = oklch(0.5 0 0),
            lower = oklch(0.52 0 0),
        }
        base { body { text: (low, lower); } }
    };
}
