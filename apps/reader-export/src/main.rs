//! Export both Reader collections and the fictional groups.
mod daodejing;
mod groups;
mod specification;
use mycel_core::canonical::canonical_sha256_hex;
use serde_json::json;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("provide the Reader public directory")?,
    );
    // Bump the layout version whenever resource generation changes.
    let dataset = canonical_sha256_hex(&json!([
        "reader-collections-1",
        daodejing::EDITIONS,
        specification::PINS,
        groups::REV,
        groups::PATCH,
        groups::GROUPS
    ]))?;
    let dir = root.join("v1").join(&dataset);
    fs::create_dir_all(&dir)?;
    let chapter = daodejing::export(&dir, &dataset)?;
    let demo = groups::export(&dir, &dataset)?;
    let protocol = specification::export(&dir, &dataset)?;
    let manifest = json!({
        "schema":1, "dataset":dataset, "collections":[demo,protocol,chapter]
    });
    fs::write(root.join("v1/manifest.json"), manifest.to_string())?;
    Ok(())
}
