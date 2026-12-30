# Reader decisions and revision history

[R0.10 roadmap](../../READER-ROADMAP.en.md#r0--foundation) · [Reader API](../../READER-API.en.md#4-look-up-a-profile) · [Protocol §10](../../PROTOCOL.en.md#10-view-and-acceptance)

A reader opens **𠮷野。** under North Bank and **吉野。** under South Bank. Both revisions still exist in the same history. Which one can the reader cite? Either one, by its fixed revision and block. To describe a group's position, the reader also needs the governing profile, the time and the evidence for that decision.

## R0.10 Reading the labels

| Question | Label | Evidence needed |
| --- | --- | --- |
| Where does this branch end? | Structural tip | Within the stated document history and time boundary, the revision has no included descendant. Follow every parent edge, including merge parents. Qualify the claim as local to the available graph when edges are unresolved. |
| Which tips can enter selection? | Eligible head | Apply [§10.1.2](../../PROTOCOL.en.md#1012-eligible-heads) to the fully verified revisions for this document at or before the effective time. Check signatures, dependencies and replayed state. A later invalid edit cannot displace a verified tip. |
| What did this run return? | Selected revision | The selector returned this revision ID for the stated input set, profile settings and time. The result may follow from a tie-break with zero support. |
| Which version governs this reading? | Accepted head under a fixed profile | The active fixed profile for this document family reproducibly selects that eligible revision from verified objects. Identify the protocol profile, publish its parameters and retain the decision trace. Scope the claim to that profile, dataset and time. |
| What is awaiting a decision? | Pending proposal | An explicit review record or a published review rule identifies this revision as still awaiting a decision for the group at that time. A branch, missing support or loss in selection alone proves no review status. |

These labels answer independent questions. A proposed edit can be a structural tip. An older version can remain a valid citation after gaining a descendant. A maintainer's signed View supplies evidence for selection. Authorship, a valid signature or one View alone cannot establish group approval.

### Acceptance and support

[Protocol §3.4](../../PROTOCOL.en.md#34-accepted-head-is-profile-governed-not-global-truth) defines acceptance relative to the governing profile. Under v0.1, the selector ranks eligible heads by weighted support, then newer revision timestamp, then lexicographically smaller revision ID. A conforming result can therefore be the profile's accepted head with zero support. Show the support separately. Never describe a tie-break as a vote, infer consensus from the winner or invent a minimum vote count.

For an active acceptance claim, bind the document to the fixed v0.1 `policy_hash` and use the same verified objects, published parameters and effective time as the recorded decision. Keep the candidate scores, selected ID and underlying evidence available for audit. A static export describes that snapshot. A browser replay of one selected revision checks its text and ancestry only. If the profile binding or decision evidence is missing, label the result **selected** and limit the explanation to what the export establishes.

### A fork at four times

The [fictional groups](../../apps/reader/README.md#fictional-groups) share `doc:places`. In the [signed sample](../../apps/reader-export/fixture/groups.json), A is 𠮷野。 (`rev:046a3a5…`) and B is 吉野。 (`rev:a9cac13…`). Both descend directly from 古𠮷野。 (`rev:4150638…`). These are abbreviated IDs for display.

| Effective time (Unix seconds) | Structural tips | North Bank selection | South Bank selection | What changed |
| --- | --- | --- | --- | --- |
| 1700000010 | Original | Original | Original | Only the original exists within the boundary. |
| 1700000030 | A, B | A | A | Both tips score zero. Their timestamps match, so A's smaller ID decides. |
| 1700000040 | A, B | A | B | Two signed Views enter the time window. Each group counts a different maintainer and gives its chosen tip weight one. |
| 1700000050 | A, B | A | B | The published preview uses this boundary. Both tips remain visible in history. |

To reproduce the table, run the [Reader export](../../apps/reader/README.md#run-from-the-repository-root). In a temporary copy of `v1/<dataset>/groups.json`, set both profiles' `effective_selection_time` to each row in turn. Call [Core's `inspect_heads_from_path`](../../crates/mycel-core/src/head.rs) on the same copy for `doc:places` with `Some("north")` and `Some("south")`. Compare the eligible IDs, scores and selected IDs. The [exporter](../../apps/reader-export/src/groups.rs) separately replays each revision and requires one supported winner per group for the published preview.

**Preview boundary.** The two Reader aliases `north` and `south` share a single `policy_hash` and differ in their admitted maintainer keys. They illustrate alternative selector configurations. They cannot identify two independent v0.1 protocol profiles. Keep both results labeled as fictional selections. Before presenting two distinct accepted heads, supply distinct fixed protocol profile identities, matching signed Views and reproducible decisions for the same history.

### Display rules

- A fixed link resolves its exact revision and block even when a profile changes. Never redirect a citation to a selected tip.
- Report a pending list only for the assessed group and time. In [Reader API v1](../../READER-API.en.md#4-look-up-a-profile), `pending: null` means unassessed, `[]` means assessed with none pending, and listed IDs identify documented pending revisions. The fictional preview exports `null` for both groups.
- Reserve `no_consensus` for an explicit agreement rule. Use `no_eligible_head` when no candidate qualifies and `blocked` when activation is delayed or frozen for all remaining candidates. A missing dependency or failed verification is a separate evidence problem. Never substitute the newest revision for an absent selection.
- Keep object checks separate from state verification and avoid unsupported tie-break explanations. The [Core audit](../../READER-CORE-API-AUDIT.en.md#r02-gaps-and-reader-impact) records both limits. R0.11 covers the expected outcomes when support or review status changes.
