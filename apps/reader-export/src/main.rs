//! Export the signed sample and the pinned protocol history.
mod specification;
use mycel_core::canonical::canonical_sha256_hex;
use reader_export::verify_sample;
use serde_json::{json, Value};
use std::{env, fs, path::PathBuf};

const REV: &str = include_str!("../fixture/rev.json");
const PATCH: &str = include_str!("../fixture/patch.json");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("provide the Reader public directory")?,
    );
    let summary = verify_sample(REV.as_bytes(), PATCH.as_bytes())?;
    let rev: Value = serde_json::from_str(REV)?;
    let doc = &summary.state.doc_id;
    let id = &summary.revision_id;
    let source = json!({
        "id": "fixture", "label": "Place names", "origin": "Synthetic R0.5 fixture",
        "transcription": "Original Unicode text", "rights": "MIT"
    });
    // Include the export layout in the dataset identity. Bump it on layout changes.
    let dataset = canonical_sha256_hex(&json!([
        "reader-history-1",
        specification::PINS,
        REV,
        PATCH,
        source,
        summary.state.blocks
    ]))?;
    let prefix = format!("v1/{dataset}");
    let dir = root.join(&prefix);
    fs::create_dir_all(&dir)?;
    let resource = |name: &str| format!("{prefix}/{name}");
    let view = json!({
        "schema":1, "dataset":dataset, "doc_id":doc, "revision_id":id,
        "blocks": summary.state.blocks, "state_hash":summary.recomputed_state_hash,
        "evidence":resource("evidence.json")
    });
    let history = json!({
        "schema":1, "dataset":dataset, "doc_id":doc,
        "nodes":[{"revision_id":id, "parents":[], "author":rev["author"], "editor":null,
            "claimed_at":rev["timestamp"].to_string(), "observed_at":null}]
    });
    let evidence = json!({
        "schema":1, "dataset":dataset, "doc_id":doc, "revision_id":id,
        "objects":[{"id":id,"path":resource("revision.bin")},
                   {"id":rev["patches"][0],"path":resource("patch.bin")}]
    });
    fs::write(dir.join("revision.bin"), REV)?;
    fs::write(dir.join("patch.bin"), PATCH)?;
    fs::write(dir.join("view.json"), view.to_string())?;
    fs::write(dir.join("history.json"), history.to_string())?;
    fs::write(dir.join("evidence.json"), evidence.to_string())?;

    let protocol = specification::export(&dir, &dataset)?;
    let manifest = json!({
        "schema":1, "dataset":dataset,
        "collections":[{"id":"demo", "title":"Fictional place names","sources":[source],
            "documents":[{"doc_id":doc,"title":"Place names","history":resource("history.json"),
                "profiles":[], "revisions":[{"id":id,"source_id":"fixture","git_commit":null,
                    "view":resource("view.json")}]}]},protocol]
    });
    fs::write(root.join("v1/manifest.json"), manifest.to_string())?;
    Ok(())
}
