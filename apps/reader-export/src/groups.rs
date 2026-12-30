//! Two fictional profiles over a single signed fork of the nested place-name sample.
use mycel_core::{head::inspect_heads_from_path, protocol::parse_json_value_strict};
use reader_export::checked_replay;
use serde_json::{json, Value};
use std::{collections::HashMap, fs, path::Path};

pub const REV: &str = include_str!("../fixture/rev.json");
pub const PATCH: &str = include_str!("../fixture/patch.json");
pub const GROUPS: &str = include_str!("../fixture/groups.json");
const DOC: &str = "doc:places";
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn selection(input: &Path, dataset: &str, profile: &str) -> Result<Value> {
    let result = inspect_heads_from_path(input, DOC, Some(profile));
    if !result.is_ok() || result.verified_revision_count != 3 || result.verified_view_count != 2 {
        return Err(format!(
            "Incomplete fictional profile {profile}: {:?}",
            result.errors
        )
        .into());
    }
    let selected = result.selected_head.ok_or("No profile selection")?;
    // A tie-break with no admitted support would misrepresent this example.
    if result.eligible_heads.len() != 2
        || !result
            .eligible_heads
            .iter()
            .all(|head| head.weighted_support == u64::from(head.revision_id == selected))
    {
        return Err("Expected exactly one supported tip".into());
    }
    Ok(json!({
        "schema":1,"dataset":dataset,"doc_id":DOC,"profile_id":profile,
        "effective_selection_time":result.effective_selection_time.ok_or("Missing selection time")?.to_string(),
        "rules":"只採計本組指定的一位維護者所簽署的意見。",
        "outcome":"selected","selected_revision_id":selected,
        "reason":"兩個候選版本中，只有這一版獲得該維護者支持。",
        "excluded":[],"pending":null
    }))
}

pub fn export(dir: &Path, dataset: &str) -> Result<Value> {
    let resource = |name: &str| format!("v1/{dataset}/{name}");
    let mut bundle = parse_json_value_strict(GROUPS)?;
    for (field, original) in [("revisions", REV), ("objects", PATCH)] {
        let rows = bundle[field].as_array_mut().ok_or("Missing fork")?;
        if rows.len() != 2 {
            return Err("Expected two branches".into());
        }
        rows.insert(0, parse_json_value_strict(original)?);
    }
    let input = dir.join("groups.json");
    fs::write(&input, bundle.to_string())?;
    let mut objects = HashMap::new();
    let mut revisions = Vec::new();
    let mut nodes = Vec::new();
    let mut genesis = Vec::new();
    for (i, prefix) in ["", "fork-a-", "fork-b-"].iter().enumerate() {
        let revision = &bundle["revisions"][i];
        let patch = &bundle["objects"][i];
        let id = revision["revision_id"]
            .as_str()
            .ok_or("Missing revision ID")?;
        let patch_id = patch["patch_id"].as_str().ok_or("Missing patch ID")?;
        let parents = if i == 0 {
            json!([])
        } else {
            json!([bundle["revisions"][0]["revision_id"]])
        };
        if revision["parents"] != parents || revision["patches"] != json!([patch_id]) {
            return Err("Invalid sample ancestry".into());
        }
        objects.insert(patch_id.to_owned(), patch.clone());
        let summary = checked_replay(revision, &objects)?;
        if summary.state.doc_id != DOC {
            return Err("Unexpected document".into());
        }
        objects.insert(id.to_owned(), revision.clone());
        let mut evidence = Vec::new();
        for (kind, key, value) in [("revision", id, revision), ("patch", patch_id, patch)] {
            let name = format!("{prefix}{kind}.bin");
            fs::write(dir.join(&name), value.to_string())?;
            evidence.push(json!({"id":key,"path":resource(&name)}));
        }
        if i == 0 {
            genesis = evidence.clone();
        } else {
            evidence.extend_from_slice(&genesis);
        }
        let index = format!("{prefix}evidence.json");
        let view = format!("{prefix}view.json");
        fs::write(
            dir.join(&index),
            json!({"schema":1,"dataset":dataset,"doc_id":DOC,
            "revision_id":id,"objects":evidence})
            .to_string(),
        )?;
        fs::write(dir.join(&view),json!({"schema":1,"dataset":dataset,"doc_id":DOC,
            "revision_id":id,"blocks":summary.state.blocks,"state_hash":summary.recomputed_state_hash,
            "evidence":resource(&index)}).to_string())?;
        nodes.push(
            json!({"revision_id":id,"parents":parents,"author":revision["author"],
            "editor":null,"claimed_at":revision["timestamp"].to_string(),"observed_at":null}),
        );
        revisions
            .push(json!({"id":id,"source_id":"fixture","git_commit":null,"view":resource(&view)}));
    }
    fs::write(
        dir.join("history.json"),
        json!({"schema":1,"dataset":dataset,"doc_id":DOC,"nodes":nodes}).to_string(),
    )?;

    let mut profiles = Vec::new();
    let mut selections = std::collections::HashSet::new();
    for (id, label) in [
        ("north", "北岸校讀社（虛構）"),
        ("south", "南岸校讀社（虛構）"),
    ] {
        let result = selection(&input, dataset, id)?;
        if !selections.insert(result["selected_revision_id"].clone()) {
            return Err("The two fictional profiles must select different tips".into());
        }
        let name = format!("{id}.json");
        fs::write(dir.join(&name), result.to_string())?;
        profiles.push(json!({"id":id,"label":label,"result":resource(&name)}));
    }
    Ok(json!({"id":"demo","title":"Fictional place names",
        "sources":[{"id":"fixture","label":"Place names","origin":"Synthetic Reader fixture",
            "transcription":"Original Unicode text","rights":"MIT"}],
        "documents":[{"doc_id":DOC,"title":"Place names","history":resource("history.json"),
            "profiles":profiles,"revisions":revisions}]}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_only_admission_swaps_the_selections() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("reader-groups-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let check = || -> Result<()> {
            export(&dir, "test")?;
            let input = dir.join("groups.json");
            let mut bundle = parse_json_value_strict(&fs::read_to_string(&input)?)?;
            let selected = |id| -> Result<Value> {
                Ok(selection(&input, "test", id)?["selected_revision_id"].clone())
            };
            let north = selected("north")?;
            let south = selected("south")?;
            assert_ne!(north, south);
            let profiles = &mut bundle["profiles"];
            let first = profiles["north"]["view_admission"].take();
            profiles["north"]["view_admission"] = profiles["south"]["view_admission"].take();
            profiles["south"]["view_admission"] = first;
            fs::write(&input, bundle.to_string())?;
            assert_eq!(selected("north")?, south);
            assert_eq!(selected("south")?, north);
            bundle["views"][0]["signature"] = json!("invalid");
            fs::write(&input, bundle.to_string())?;
            assert!(selection(&input, "test", "north").is_err());
            Ok(())
        };
        let result = check();
        fs::remove_dir_all(&dir)?;
        result
    }
}
