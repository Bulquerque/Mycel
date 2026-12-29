use super::*;
use serde_json::json;

fn run_copy(case: &str, extra_outcomes: &[&str], assertions: Vec<Value>) -> (Value, Value) {
    let workspace = SimWorkspace::new("sim-evidence");
    let path = format!("sim/tests/{case}.example.json");
    let mut test = load_json_value(&workspace.path().join(&path));
    let topology_path = test["topology"].as_str().unwrap().to_owned();
    let mut topology = load_json_value(&workspace.path().join(&topology_path));
    for id in extra_outcomes {
        for input in [&mut test, &mut topology] {
            input["expected_outcomes"]
                .as_array_mut()
                .unwrap()
                .push(json!(id));
        }
    }
    test["assertions"]
        .as_array_mut()
        .unwrap()
        .extend(assertions);
    write_json_fixture(&workspace, &path, &test);
    write_json_fixture(&workspace, &topology_path, &topology);
    let output = workspace.run(&["sim", "run", &path, "--json"]);
    assert_exit_code(&output, 0);
    let summary = parse_json_stdout(&output);
    let report = load_report(&summary);
    assert_eq!(summary["result"], report["result"]);
    assert_eq!(summary["checks"], report["summary"]["checks"]);
    assert_eq!(
        summary["matched_expected_outcomes"],
        report["summary"]["matched_expected_outcomes"]
    );
    validate_generated_report(&summary);
    (summary, report)
}

fn check_status(summary: &Value, kind: &str, id: &str, status: &str) {
    let checks = summary["checks"].as_array().unwrap();
    assert!(
        checks
            .iter()
            .any(|c| c["kind"] == kind && c["id"] == id && c["status"] == status),
        "expected {kind} {id} to be {status}: {checks:?}"
    );
}

#[test]
fn declaring_a_view_does_not_put_one_in_the_reader_store() {
    let (summary, report) = run_copy(
        "three-peer-consistency",
        &["governance-view-received"],
        vec![],
    );
    assert_eq!(summary["result"], "fail");
    assert_eq!(
        summary["matched_expected_outcomes"],
        json!([
            "sync-success",
            "matching-object-sets",
            "matching-replay-results",
            "matching-accepted-heads"
        ])
    );
    check_status(&summary, "outcome", "governance-view-received", "failed");
    assert!(report["failures"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["failure_id"]
            .as_str()
            .unwrap()
            .contains("governance-view-received")));
}

#[test]
fn unchecked_required_assertions_block_an_otherwise_successful_run() {
    for (id, status) in [
        ("unknown-required", "unsupported"),
        ("resync-idempotent", "skipped"),
        ("snapshot-received", "failed"),
    ] {
        let (summary, _) = run_copy(
            "three-peer-consistency",
            &[],
            vec![json!({"assertion_id":id, "description":"additional check", "severity":"error"})],
        );
        assert_eq!(summary["result"], "fail", "{id}");
        check_status(&summary, "assertion", id, status);
        check_status(&summary, "outcome", "sync-success", "matched");
    }
}

#[test]
fn negative_run_only_credits_the_observed_rejection() {
    let (summary, report) = run_copy(
        "session-duplicate-hello",
        &[
            "unknown-sender-rejected",
            "matching-replay-results",
            "matching-accepted-heads",
        ],
        vec![],
    );
    assert_eq!(summary["result"], "fail");
    assert_eq!(
        summary["matched_expected_outcomes"],
        json!(["duplicate-hello-rejected", "no-invalid-index-write"])
    );
    check_status(&summary, "assertion", "duplicate-hello-rejected", "matched");
    for id in ["matching-replay-results", "matching-accepted-heads"] {
        check_status(&summary, "outcome", id, "skipped");
    }
    assert!(report["events"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["action"] == "compare-replay-results" && e["outcome"] == "skipped"));
}

#[test]
fn placeholder_rejection_is_not_evidence_of_replay_or_a_different_fault() {
    let (summary, _) = run_copy(
        "hash-mismatch",
        &["signature-verification-failure", "matching-replay-results"],
        vec![],
    );
    assert_eq!(summary["result"], "fail");
    assert_eq!(
        summary["matched_expected_outcomes"],
        json!(["object-rejected-hash-mismatch"])
    );
    check_status(&summary, "outcome", "no-invalid-index-write", "skipped");
    check_status(&summary, "assertion", "fault-plan-present", "matched");
    check_status(&summary, "outcome", "matching-replay-results", "skipped");
}

#[test]
fn pipe_transport_does_not_claim_unobserved_recovery() {
    let (summary, _) = run_copy("localhost-multi-process", &["recovery-success"], vec![]);
    assert_eq!(summary["result"], "fail");
    check_status(&summary, "outcome", "recovery-success", "skipped");
    check_status(&summary, "outcome", "pipe-transport-verified", "matched");
}

#[test]
fn unsupported_values_do_not_inherit_an_outcome_match() {
    let (summary, _) = run_copy(
        "three-peer-consistency",
        &[],
        vec![
            json!({"assertion_id":"sync-success", "description":"value constraint", "expected":"unimplemented"}),
        ],
    );
    assert_eq!(summary["result"], "fail");
    check_status(&summary, "outcome", "sync-success", "matched");
    check_status(&summary, "assertion", "sync-success", "unsupported");
}

#[test]
fn warning_and_info_checks_keep_their_severity() {
    let (summary, report) = run_copy(
        "three-peer-consistency",
        &[],
        vec![
            json!({"assertion_id":"optional-note", "description":"informational", "severity":"info"}),
            json!({"assertion_id":"snapshot-received", "description":"optional snapshot", "severity":"warning"}),
        ],
    );
    assert_eq!(summary["result"], "partial");
    check_status(&summary, "assertion", "snapshot-received", "failed");
    check_status(&summary, "assertion", "optional-note", "unsupported");
    assert_eq!(report["failures"].as_array().unwrap().len(), 1);
    assert_eq!(report["failures"][0]["severity"], "warning");
}

#[test]
fn ordinary_runs_and_expected_rejections_report_individual_matches() {
    for (case, result) in [
        ("three-peer-consistency", "pass"),
        ("session-duplicate-hello", "fail"),
        ("session-missing-bye", "partial"),
    ] {
        let (summary, _) = run_copy(case, &[], vec![]);
        assert_eq!(summary["result"], result);
        let checks = summary["checks"].as_array().unwrap();
        assert!(checks.iter().any(|c| c["kind"] == "assertion"));
        assert!(
            checks.iter().all(|c| c["status"] == "matched"),
            "{case}: {checks:?}"
        );
    }
}
