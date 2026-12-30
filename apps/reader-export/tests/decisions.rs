//! Use a separate signed maintainer timeline over the published A/B fork.
use mycel_core::{head::inspect_heads_from_path, protocol::parse_json_value_strict};
use reader_export::checked_replay;
use serde_json::json;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
};

#[test]
fn endorsement_withdrawal_and_unendorsed_child() -> Result<(), Box<dyn std::error::Error>> {
    let root = parse_json_value_strict(include_str!("../fixture/rev.json"))?;
    let patch = parse_json_value_strict(include_str!("../fixture/patch.json"))?;
    let fork = parse_json_value_strict(include_str!("../fixture/groups.json"))?;
    let events = parse_json_value_strict(include_str!("../fixture/decisions.json"))?;
    let revisions = [
        &root,
        &fork["revisions"][0],
        &fork["revisions"][1],
        &events["child"],
    ];
    let patches = [
        &patch,
        &fork["objects"][0],
        &fork["objects"][1],
        &events["patch"],
    ];
    let mut index = HashMap::new();
    for (rev, patch) in revisions.iter().copied().zip(patches) {
        index.insert(
            patch["patch_id"].as_str().unwrap().to_owned(),
            patch.clone(),
        );
        checked_replay(rev, &index)?;
        index.insert(rev["revision_id"].as_str().unwrap().to_owned(), rev.clone());
    }
    let [_, a, b, c] = revisions.map(|r| r["revision_id"].as_str().unwrap());
    let mut bundle = json!({"profile":events["profile"],"revisions":revisions,
        "objects":patches,"views":events["views"]});
    let dir = std::env::temp_dir().join(format!("reader-decisions-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let input = dir.join("input.json");
    for (offset, winner, scores) in [
        (30, a, [(a, 0), (b, 0)]),
        (40, b, [(a, 0), (b, 1)]),
        (50, a, [(a, 0), (b, 0)]),
        (60, a, [(a, 1), (b, 0)]),
        (70, c, [(b, 0), (c, 0)]),
        (80, b, [(b, 1), (c, 0)]),
    ] {
        bundle["profile"]["effective_selection_time"] = json!(1700000000 + offset);
        fs::write(&input, bundle.to_string())?;
        let result = inspect_heads_from_path(&input, "doc:places", None);
        assert!(result.is_ok(), "{:?}", result.errors);
        assert_eq!(
            result.selected_head.as_deref(),
            Some(winner),
            "at +{offset}"
        );
        let actual = result
            .eligible_heads
            .iter()
            .map(|h| (h.revision_id.as_str(), h.weighted_support))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(actual, BTreeMap::from(scores), "at +{offset}");
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}
