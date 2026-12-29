//! R0.5 parity probe for a signed genesis revision with one patch.
use mycel_core::protocol::{parse_json_value_strict, parse_patch_object, parse_revision_object};
use mycel_core::replay::{replay_revision_from_index, RevisionReplaySummary};
use mycel_core::verify::verify_object_value_with_object_index;
use serde_json::Value;
use std::collections::HashMap;

fn read_object(bytes: &[u8]) -> Result<Value, String> {
    if bytes.len() > 64 * 1024 {
        return Err("Smoke fixture exceeds 64 KiB".into());
    }
    parse_json_value_strict(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
}

pub fn verify_sample(revision: &[u8], patch: &[u8]) -> Result<RevisionReplaySummary, String> {
    let value = read_object(revision)?;
    let patch = read_object(patch)?;
    let target = parse_revision_object(&value).map_err(|err| err.to_string())?;
    let id = parse_patch_object(&patch)
        .map_err(|err| err.to_string())?
        .patch_id;
    if !target.parents.is_empty() || target.patches.as_slice() != std::slice::from_ref(&id) {
        return Err("Expected the single patch of a genesis revision".into());
    }
    let objects = HashMap::from([(id, patch)]);
    let check = verify_object_value_with_object_index(&value, Some(&objects));
    if !check.is_ok()
        || check.signature_verification.as_deref() != Some("verified")
        || check.state_hash_verification.as_deref() != Some("verified")
    {
        return Err(format!(
            "Revision verification failed: {}",
            check.errors.join(", ")
        ));
    }
    replay_revision_from_index(&value, &objects).map_err(|err| err.to_string())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn verify(revision: &[u8], patch: &[u8], expected_patch_id: &str) -> Result<String, String> {
    if read_object(patch)?["patch_id"] != expected_patch_id {
        return Err("Patch ID differs from the evidence index".into());
    }
    serde_json::to_string(&verify_sample(revision, patch)?).map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REVISION: &[u8] = include_bytes!("../fixture/rev.json");
    const PATCH: &[u8] = include_bytes!("../fixture/patch.json");

    #[test]
    fn replays_signed_nested_text() {
        let summary = verify_sample(REVISION, PATCH).unwrap();
        assert_eq!(summary.state.blocks[0].children[0].content, "古𠮷野。");
    }

    #[test]
    fn rejects_missing_or_altered_evidence() {
        assert!(verify_sample(REVISION, b"").is_err());
        let changed = String::from_utf8_lossy(PATCH).replace('𠮷', "吉");
        assert!(verify_sample(REVISION, changed.as_bytes()).is_err());
        let mut revision = read_object(REVISION).unwrap();
        revision["signature"] = Value::String("invalid".into());
        assert!(verify_sample(revision.to_string().as_bytes(), PATCH).is_err());
    }
}
