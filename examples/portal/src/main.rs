//! Escreve o artefato canônico `app.css` no diretório atual.

fn main() -> std::io::Result<()> {
    std::fs::write("app.css", portal::app::static_sheet().as_str())
}
