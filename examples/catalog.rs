//! Build an offline review sheet from the same files as the Rust catalog.
use base64::{Engine, engine::general_purpose::STANDARD};
use eldiron_first_light::{Catalog, placement_defaults};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut catalog = Catalog::bundled()?;
    let rules = placement_defaults()?;
    for file in catalog.sheets.values_mut() {
        *file = format!(
            "data:image/png;base64,{}",
            STANDARD.encode(fs::read(format!("assets/{file}"))?)
        );
    }
    let data = serde_json::json!({"catalog":catalog,"rules":rules});
    let page =
        include_str!("catalog.html").replace("/*DATA*/", &data.to_string().replace('<', "\\u003c"));
    fs::create_dir_all("target")?;
    fs::write("target/catalog.html", page)?;
    println!(
        "target/catalog.html • {} brushes • {} placement defaults",
        catalog.entries.len(),
        rules.len()
    );
    Ok(())
}
