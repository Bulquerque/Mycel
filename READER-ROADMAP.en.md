# Mycel Reader MVP roadmap

[English](READER-ROADMAP.en.md) · [繁體中文](READER-ROADMAP.zh-TW.md) · [简体中文](READER-ROADMAP.zh-CN.md)

**Draft v0.1 · 2027-01-01 to 2027-02-28 · Target release `mycel-reader v0.1.0`**

Can a reader compare two passages, explain whose version they are reading and verify a quotation offline? Test this with chapter 1 of the *Daodejing* and the history of Mycel’s own protocol specification. The public demo should require no installation, account or command line.

R0–R7 track the proposed Reader work separately from the [core roadmap](ROADMAP.md) and [implementation checklist](IMPLEMENTATION-CHECKLIST.en.md). Existing M3 and M4 work stays active. All dates, allocations and release labels are estimates pending the R0 API review.

## Milestones and exit tests

| 2027 | Work and estimated hours | Exit test | Reader release |
| --- | --- | --- | --- |
| Jan 1–7 | **R0 · Foundation** (12–20). Record architecture and stack choices, inventory Core APIs, define the Reader API and set up CI. Check sources and rights for three editions, import specification revisions, model two fictional groups and clarify accepted-head semantics. | One command starts the environment. The API returns both collections with source information. | — |
| Jan 8–14 | **R1 · Read** (16–24). Add collection, chapter and revision navigation, stable links, responsive layout, light and dark themes, English and Traditional Chinese. | A reader opens a link to a specific revision and reads it without a CLI. | alpha.1 |
| Jan 15–21 | **R2 · Compare** (16–24). Show inline and side-by-side block and Unicode character differences. Allow jumping between changes and optionally ignoring punctuation. | A shared link reproduces the same comparison and settings. | — |
| Jan 22–28 | **R3 · History** (20–32). Connect the timeline and revision graph to parent, child, author, editor and comparison views. | Trace a branch and merge. Distinguish recorded digital edits from hypotheses about ancient sources. | alpha.2 |
| Jan 29–Feb 4 | **R4 · Verify and cite** (24–40). Show integrity and signature details, copy a citation and export a verification bundle. | Verify offline, detect changed content and distinguish missing evidence from failed checks. A valid signature alone cannot establish historical authenticity. | — |
| Feb 5–11 | **R5 · Perspectives** (20–32). After settling acceptance rules, show each profile’s accepted revision, pending proposals and reasons. Add regression tests. | Compare two decisions over the same history. Explain disagreement and handle no consensus or no eligible head explicitly. | beta.1 |
| Feb 12–18 | **R6 · Public demo** (12–20). Add a guided introduction, source notes and a README link. Review browser support, accessibility and privacy. | A new visitor can try all core tasks from a public read-only URL. | rc.1 |
| Feb 19–28 | **R7 · Validation** (16–24). Observe at least five external readers, record confusion, fix critical issues and finish the guide, release notes and retrospective. | Review the targets below, document gaps and decide whether to release and what to pursue in v0.2. | v0.1.0 |

## Scope and capacity

Budget 136–216 Reader engineering hours over roughly eight weeks (17–27 per week), excluding Core maintenance and time waiting for testers. Reassess the optimistic Feb 14, target Feb 28 and conservative Mar 31 scenarios after reviewing offline verification, governance and integration risks.

Proposed allocation: 60% Reader, 25% Core correctness and maintenance, 10% documentation, 5% exploration. Prioritize acceptance rules, verification, Reader APIs, CI, dependencies and regressions. Defer unrelated protocol expansion. See the [feature policy](AGENTS.md#feature-policy).

Keep the MVP read-only. Revisit editing, personal profiles, arbitrary imports and full-text search in v0.2 at the earliest, then P2P controls and collaboration in v0.3. Leave AI interpretation, native apps and accounts open. Possible 2027 themes after Q1 reading and verification are Q2 import and publishing, Q3 collaboration and governance, and Q4 synchronization and distribution.

## User validation

Time each task from the prompt. Aim for at least 80% of participants to finish all core tasks unaided and zero known critical correctness issues at release.

- Explain Mycel’s purpose within 30 seconds and find a textual difference within 30 seconds.
- Trace a revision within 60 seconds and produce a verifiable citation within 60 seconds.
- Switch perspectives within 10 seconds.

Ask each reader, “What would you lose if Mycel disappeared tomorrow?” Record concrete uses and unmet needs alongside completion times. Revisit the product premise if nobody identifies a loss.
