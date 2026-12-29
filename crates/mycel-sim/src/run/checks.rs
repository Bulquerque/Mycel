//! Evidence collected by the simulator drivers, independent of the case's expectations.

use std::collections::{BTreeMap, BTreeSet};

use mycel_core::sync::{SyncPullSummary, SyncPullTranscript};

use super::push_event;
use crate::model::{CheckStatus, ReportCheck, ReportEvent, ReportFailure, ReportSummary, TestCase};

// A check that never ran must not pass. Once any participating reader fails,
// later readers cannot turn that failure into a match.
#[derive(Clone, Copy, Default)]
pub(super) struct Check(Option<bool>);

impl Check {
    pub(super) fn record(&mut self, ok: bool) {
        self.0 = Some(self.0.unwrap_or(true) && ok);
    }

    fn status(self) -> CheckStatus {
        match self.0 {
            None => CheckStatus::Skipped,
            Some(true) => CheckStatus::Matched,
            Some(false) => CheckStatus::Failed,
        }
    }
}

#[derive(Default)]
pub(super) struct Observations {
    sync: Check,
    verified: Check,
    objects: Check,
    replay: Check,
    leaves: Check,
    pub pipe: Check,
    pub resync: Check,
    view: Check,
    snapshot: Check,
    incremental: Check,
    delta: Check,
    want: Check,
    recovery: Check,
    pub subset: Check,
    pub isolation: Check,
    pub subset_leaves: Check,
    started_empty: bool,
    started_partial: bool,
    incomplete: bool,
    pub missing_bye: Check,
    early_error: Check,
    session_rejections: BTreeMap<String, Check>,
    clean_index: Check,
    pub rejected_faults: BTreeSet<String>,
    pub fault_plan: Check,
}

type ByDocument = BTreeMap<String, Vec<String>>;

pub(super) struct StoreState<'a> {
    pub ids: &'a [String],
    pub hashes: &'a ByDocument,
    pub leaves: &'a ByDocument,
}

impl Observations {
    pub(super) fn record_transfer(
        &mut self,
        summary: &SyncPullSummary,
        seed: &[String],
        indexed: &[String],
    ) {
        let verified = summary.is_ok()
            && summary.verified_object_count > 0
            && summary.verified_object_count == summary.object_message_count
            && summary.stored_objects.len() == summary.verified_object_count
            && summary
                .stored_objects
                .iter()
                .all(|o| indexed.contains(&o.object_id));
        self.verified.record(verified);
        self.sync.record(verified && !indexed.is_empty());
        let received = |prefix: &str| {
            verified
                && summary
                    .stored_objects
                    .iter()
                    .any(|o| o.object_id.starts_with(prefix) && seed.contains(&o.object_id))
        };
        self.view.record(received("view:"));
        self.snapshot.record(received("snap:"));
    }

    pub(super) fn compare_reader(
        &mut self,
        node: &str,
        seed: &StoreState<'_>,
        reader: StoreState<'_>,
        ok: bool,
        failures: &mut Vec<ReportFailure>,
    ) {
        if !ok {
            self.incomplete = true;
            return;
        }
        let same_objects = !seed.ids.is_empty() && reader.ids == seed.ids;
        self.objects.record(same_objects);
        if !same_objects {
            failures.push(ReportFailure {
                failure_id: format!("object-set-mismatch:{node}"),
                node_id: Some(node.to_owned()),
                description: format!(
                    "Reader '{node}' diverged from the seed object set after sync."
                ),
                severity: Some("error".to_owned()),
            });
        }
        let matches = |expected: &ByDocument, actual: &ByDocument| {
            !expected.is_empty()
                && expected.values().all(|ids| !ids.is_empty())
                && actual == expected
        };
        self.replay.record(matches(seed.hashes, reader.hashes));
        self.leaves.record(matches(seed.leaves, reader.leaves));
    }

    fn comparison(&self, check: Check) -> Check {
        if self.incomplete && check.0 != Some(false) {
            Check::default()
        } else {
            check
        }
    }

    pub(super) fn comparison_events(
        &self,
        events: &mut Vec<ReportEvent>,
        failures: &mut Vec<ReportFailure>,
        seed: &[String],
    ) {
        for (check, action, failure_id, subject) in [
            (
                self.replay,
                "compare-replay-results",
                "replay-mismatch",
                "per-document leaf replay hashes",
            ),
            (
                self.leaves,
                "compare-accepted-heads",
                "accepted-head-mismatch",
                "per-document leaf revision IDs",
            ),
        ] {
            let (outcome, detail) = match self.comparison(check).0 {
                Some(true) => ("ok", format!("Readers matched the seed's {subject}.")),
                Some(false) => {
                    let description = format!("Reader {subject} diverged from the seed.");
                    failures.push(ReportFailure {
                        failure_id: failure_id.to_owned(),
                        node_id: None,
                        description: description.clone(),
                        severity: Some("error".to_owned()),
                    });
                    ("failed", description)
                }
                None => (
                    "skipped",
                    format!("No complete full-store comparison of {subject}."),
                ),
            };
            push_event(
                events,
                "replay",
                action,
                outcome,
                None,
                seed.to_vec(),
                Some(detail),
            );
        }
    }

    pub(super) fn record_start(&mut self, partial: bool) {
        self.started_partial |= partial;
        self.started_empty |= !partial;
    }

    pub(super) fn record_catchup(
        &mut self,
        transcript: &SyncPullTranscript,
        summary: &SyncPullSummary,
        initial: &[String],
        incremental: bool,
        recovery: bool,
    ) {
        let verified = transcript
            .messages
            .iter()
            .take(summary.verified_message_count);
        let heads = verified.clone().any(|m| m["type"] == "HEADS");
        let want = verified.clone().any(|m| m["type"] == "WANT");
        let delta = summary.is_ok()
            && summary.written_object_count > 0
            && summary.verified_object_count == summary.written_object_count
            && summary
                .stored_objects
                .iter()
                .any(|o| o.object_id.starts_with("rev:") && !initial.contains(&o.object_id));
        if incremental {
            self.incremental.record(heads && want && delta);
            self.delta.record(delta);
        }
        if recovery {
            self.want.record(want);
            self.recovery.record(want && delta);
        }
    }

    pub(super) fn record_session(
        &mut self,
        transcript: &SyncPullTranscript,
        summary: &SyncPullSummary,
        mode: Option<&str>,
        initial: &[String],
        indexed: &[String],
    ) {
        let messages = &transcript.messages;
        if mode == Some("error-before-hello") {
            self.early_error.record(
                summary.is_ok()
                    && summary.verified_message_count >= 2
                    && messages[0]["type"] == "ERROR"
                    && messages[1]["type"] == "HELLO",
            );
        }
        let count = summary.verified_message_count;
        let failed_type = messages.get(count).and_then(|m| m["type"].as_str());
        let reason = summary.errors.first().and_then(|error| {
            error.strip_prefix(&format!("message {} failed verification: ", count + 1))
        });
        let fault = mode.or(match failed_type {
            Some("VIEW_ANNOUNCE") => Some("view-announce-capability"),
            Some("SNAPSHOT_OFFER") => Some("snapshot-offer-capability"),
            _ => None,
        });
        if let Some(fault) = fault {
            if let Some((message, text)) = rejection_rule(fault) {
                self.session_rejections
                    .entry(fault.to_owned())
                    .or_default()
                    .record(
                        failed_type == Some(message) && reason.is_some_and(|r| r.contains(text)),
                    );
            }
        }
        if reason.is_none() {
            return;
        }
        // A valid prefix may already have been committed before rejection.
        let prefix: BTreeSet<_> = messages
            .iter()
            .take(count)
            .filter(|m| m["type"] == "OBJECT")
            .filter_map(|m| m["payload"]["object_id"].as_str())
            .collect();
        let mut expected: BTreeSet<_> = initial.iter().map(String::as_str).collect();
        expected.extend(summary.stored_objects.iter().map(|o| o.object_id.as_str()));
        self.clean_index.record(
            summary
                .stored_objects
                .iter()
                .all(|o| prefix.contains(o.object_id.as_str()))
                && summary.written_object_count + summary.existing_object_count
                    == summary.stored_objects.len()
                && expected == indexed.iter().map(String::as_str).collect(),
        );
    }

    fn evaluate(&self, id: &str) -> CheckStatus {
        let check = match id {
            "sync-success" => self.sync,
            "all-objects-verified" => self.verified,
            "matching-object-sets" => self.comparison(self.objects),
            "deterministic-replay" | "matching-replay-results" => self.comparison(self.replay),
            "matching-accepted-heads" => self.comparison(self.leaves),
            "multi-process-sync-success" | "pipe-transport-verified" => self.pipe,
            "view-sync-success" | "governance-view-received" => self.view,
            "snapshot-assisted-sync-success" | "snapshot-received" => self.snapshot,
            "resync-idempotent" => self.resync,
            "partial-doc-sync-success" => self.subset,
            "partial-store-stable" => self.isolation,
            "partial-accepted-heads-correct" => self.subset_leaves,
            "incremental-sync-success" => self.incremental,
            "new-objects-verified" => self.delta,
            "missing-objects-requested" | "want-requested" => self.want,
            "recovery-success" => self.recovery,
            "post-recovery-replay-success" => {
                if self.recovery.0 != Some(true) {
                    return CheckStatus::Skipped;
                }
                self.comparison(self.replay)
            }
            "mixed-reader-convergence" => {
                if !self.started_partial || !self.started_empty {
                    return CheckStatus::Skipped;
                }
                self.comparison(self.objects)
            }
            "error-before-hello-accepted" => self.early_error,
            "missing-bye-session-note" => self.missing_bye,
            "no-invalid-index-write" => self.clean_index,
            "fault-plan-present" => self.fault_plan,
            "object-rejected-hash-mismatch" => self.rejection("hash-mismatch"),
            "object-rejected-object-id-mismatch" => self.rejection("object-id-mismatch"),
            "signature-verification-failure" => self.rejection("signature-mismatch"),
            _ => {
                let Some(fault) = id
                    .strip_suffix("-rejected")
                    .filter(|f| rejection_rule(f).is_some())
                else {
                    return CheckStatus::Unsupported;
                };
                self.session_rejections
                    .get(fault)
                    .copied()
                    .unwrap_or_default()
            }
        };
        check.status()
    }

    fn rejection(&self, fault: &str) -> Check {
        Check(
            self.fault_plan
                .0
                .map(|_| self.rejected_faults.contains(fault)),
        )
    }

    pub(super) fn summarize(
        &self,
        case: &TestCase,
        requested: &[String],
        failures: &mut Vec<ReportFailure>,
        verified: usize,
        rejected: usize,
    ) -> ReportSummary {
        let mut summary = ReportSummary {
            verified_object_count: Some(verified as u64),
            rejected_object_count: Some(rejected as u64),
            ..ReportSummary::default()
        };
        for id in requested {
            let status = self.evaluate(id);
            if status == CheckStatus::Matched && !summary.matched_expected_outcomes.contains(id) {
                summary.matched_expected_outcomes.push(id.clone());
            }
            summary.checks.push(ReportCheck {
                kind: "outcome".to_owned(),
                id: id.clone(),
                status,
                severity: "error".to_owned(),
            });
        }
        for assertion in &case.assertions {
            let severity = match assertion.severity.as_deref() {
                Some("warning") => "warning",
                Some("info") => "info",
                _ => "error",
            };
            // Only boolean checks by ID have evaluators. Never silently
            // discard an explicit value that the case asks us to compare.
            let status = if assertion.expected.is_some() {
                CheckStatus::Unsupported
            } else {
                self.evaluate(&assertion.assertion_id)
            };
            summary.checks.push(ReportCheck {
                kind: "assertion".to_owned(),
                id: assertion.assertion_id.clone(),
                status,
                severity: severity.to_owned(),
            });
        }
        for check in &summary.checks {
            if check.status != CheckStatus::Matched && check.severity != "info" {
                let status = check.status.as_str();
                failures.push(ReportFailure {
                    failure_id: format!("{}:{status}:{}", check.kind, check.id),
                    node_id: None,
                    description: format!("{} '{}' was {status}.", check.kind, check.id),
                    severity: Some(check.severity.clone()),
                });
            }
        }
        summary
    }
}

// Several injected faults have identical wire diagnostics. Require both the
// exercised fault and the corresponding verifier failure on the right message.
fn rejection_rule(fault: &str) -> Option<(&'static str, &'static str)> {
    Some(match fault {
        "bye-before-hello" => ("BYE", "requires prior HELLO"),
        "heads-before-hello" => ("HEADS", "requires prior HELLO"),
        "manifest-before-hello" => ("MANIFEST", "requires prior HELLO"),
        "object-before-hello" => ("OBJECT", "requires prior HELLO"),
        "snapshot-offer-before-hello" => ("SNAPSHOT_OFFER", "requires prior HELLO"),
        "view-announce-before-hello" => ("VIEW_ANNOUNCE", "requires prior HELLO"),
        "want-before-hello" => ("WANT", "requires prior HELLO"),
        "duplicate-hello" => ("HELLO", "already received HELLO"),
        "hello-node-id-mismatch" => ("HELLO", "must equal envelope"),
        "unknown-sender" => ("HELLO", "unknown wire sender"),
        "messages-after-bye" => ("MANIFEST", "is already closed"),
        "snapshot-offer-capability" => (
            "SNAPSHOT_OFFER",
            "requires advertised capability 'snapshot-sync'",
        ),
        "view-announce-capability" => (
            "VIEW_ANNOUNCE",
            "requires advertised capability 'view-sync'",
        ),
        "want-before-manifest"
        | "snapshot-want-before-manifest"
        | "view-announce-want-before-manifest" => ("WANT", "requires prior MANIFEST or HEADS"),
        "unadvertised-revision-want-after-manifest"
        | "unadvertised-object-want-after-manifest"
        | "stale-root-want-after-heads-replace"
        | "stale-object-want-after-heads-replace"
        | "stale-snapshot-want-after-heads-replace"
        | "stale-view-want-after-heads-replace" => {
            ("WANT", "is not reachable from accepted sync roots")
        }
        "object-before-manifest"
        | "unadvertised-root-object-after-root-want"
        | "unrequested-root-object-after-manifest"
        | "unrequested-dependency-object-after-root-object"
        | "stale-dependency-object-after-heads-replace"
        | "stale-root-object-after-heads-replace" => ("OBJECT", "was not requested from"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_reader_must_match_the_seed_on_each_independent_comparison() {
        let ids = ["rev:a".to_owned()];
        let leaves = ByDocument::from([("doc:a".into(), ids.to_vec())]);
        let hashes = ByDocument::from([("doc:a".into(), vec!["hash:a".into()])]);
        let different = ByDocument::from([("doc:a".into(), vec!["hash:b".into()])]);
        let seed = StoreState {
            ids: &ids,
            leaves: &leaves,
            hashes: &hashes,
        };
        let mut observed = Observations::default();
        let mut failures = vec![];
        assert_eq!(
            observed.evaluate("matching-replay-results"),
            CheckStatus::Skipped
        );
        observed.compare_reader(
            "reader",
            &seed,
            StoreState {
                ids: &ids,
                leaves: &leaves,
                hashes: &different,
            },
            true,
            &mut failures,
        );
        assert_eq!(
            observed.evaluate("matching-object-sets"),
            CheckStatus::Matched
        );
        assert_eq!(
            observed.evaluate("matching-accepted-heads"),
            CheckStatus::Matched
        );
        assert_eq!(
            observed.evaluate("matching-replay-results"),
            CheckStatus::Failed
        );
        observed.compare_reader(
            "reader-b",
            &seed,
            StoreState {
                ids: &[],
                leaves: &ByDocument::new(),
                hashes: &hashes,
            },
            true,
            &mut failures,
        );
        assert_eq!(
            observed.evaluate("matching-object-sets"),
            CheckStatus::Failed
        );
        assert_eq!(
            observed.evaluate("matching-accepted-heads"),
            CheckStatus::Failed
        );
        assert_eq!(
            observed.evaluate("matching-replay-results"),
            CheckStatus::Failed
        );
        observed.comparison_events(&mut vec![], &mut failures, &ids);
        let ids: Vec<_> = failures.iter().map(|f| f.failure_id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "object-set-mismatch:reader-b",
                "replay-mismatch",
                "accepted-head-mismatch"
            ]
        );
    }
}
