//! Three independent transcriptions of chapter 1, with signed source notices.
use mycel_core::protocol::parse_json_value_strict;
use reader_export::verify_sample;
use serde_json::{json, Value};
use std::{fs, path::Path};

pub const EDITIONS: &str = include_str!("../fixture/daodejing.json");
const REGISTER: &str = include_str!("../../../docs/reader/daodejing-01.sources.json");
const DOC: &str = "doc:daodejing-01";

pub fn export(dir: &Path, dataset: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let register = parse_json_value_strict(REGISTER)?;
    let pairs = parse_json_value_strict(EDITIONS)?;
    let sources = register["sources"].as_array().ok_or("Missing sources")?;
    let rows = pairs.as_array().ok_or("Missing editions")?;
    if sources.len() != 3 || rows.len() != sources.len() {
        return Err("Expected three chapter 1 transcriptions".into());
    }
    let folder = dir.join("daodejing");
    fs::create_dir_all(&folder)?;
    let prefix = format!("v1/{dataset}/daodejing");
    let mut revisions = Vec::new();
    let mut nodes = Vec::new();
    for (i, (source, pair)) in sources.iter().zip(rows).enumerate() {
        let rev = &pair["revision"];
        let patch = &pair["patch"];
        let revision_bytes = serde_json::to_vec(rev)?;
        let patch_bytes = serde_json::to_vec(patch)?;
        let replay = verify_sample(&revision_bytes, &patch_bytes)?;
        if replay.state.doc_id != DOC || replay.state.metadata.get("source") != Some(source) {
            return Err("Signed chapter 1 source differs from the register".into());
        }
        let id = replay.revision_id;
        fs::write(folder.join(format!("{i}-revision.bin")), revision_bytes)?;
        fs::write(folder.join(format!("{i}-patch.bin")), patch_bytes)?;
        let index = json!({"schema":1,"dataset":dataset,"doc_id":DOC,"revision_id":id,"objects":[
            {"id":id,"path":format!("{prefix}/{i}-revision.bin")},
            {"id":patch["patch_id"],"path":format!("{prefix}/{i}-patch.bin")}]});
        fs::write(folder.join(format!("{i}-evidence.json")), index.to_string())?;
        let view = json!({"schema":1,"dataset":dataset,"doc_id":DOC,"revision_id":id,
            "blocks":replay.state.blocks,"state_hash":replay.recomputed_state_hash,
            "evidence":format!("{prefix}/{i}-evidence.json")});
        fs::write(folder.join(format!("{i}.json")), view.to_string())?;
        revisions.push(json!({"id":id,"source_id":source["id"],"git_commit":null,
            "view":format!("{prefix}/{i}.json")}));
        nodes.push(
            json!({"revision_id":id,"parents":[],"author":null,"editor":null,
            "claimed_at":rev["timestamp"].to_string(),"observed_at":null}),
        );
    }
    let history = json!({"schema":1,"dataset":dataset,"doc_id":DOC,"nodes":nodes});
    fs::write(folder.join("history.json"), history.to_string())?;
    Ok(
        json!({"id":"daodejing","title":"道德經","sources":sources,"documents":[{
        "doc_id":DOC,"title":"第一章","revisions":revisions,"history":format!("{prefix}/history.json"),
        "profiles":[]}]}),
    )
}
