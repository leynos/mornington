# 1.1.1 Record the first-release acceptance envelope and decision owners

Status: APPROVED (2026-12-21)

Branch: `1-1-1-first-release-acceptance-envelope-and-decision-owners`

## Purpose / big picture

A maintainer preparing a storage probe or a clean installation needs to know
which workload to run, which results would fail and who can settle a missing
decision. The acceptance envelope is that set of intended limits, operating
conditions and policy choices. After [roadmap item 1.1.1](../roadmap.md), a
reader starting at [terms of reference §9](../terms-of-reference.md) should
find an accountable person and either an answer or a specific stop condition
for every question. Measured capacity requires later evidence.

## Context and orientation

The planning base is `origin/main` at
`b351e1df55cb193ec5c341c5a82214f6139b19bd`. Both 1.1.1 and its selection
subtask are open. Start with [contents](../contents.md) and the
[repository layout](../repository-layout.md). CodeGraph shows that
`src/main.rs` prints a greeting. The
[developers' guide](../developers-guide.md) describes generated scaffolding.
The application in the [technical design](../mornington-design.md) is a target.
Running the starter tests cannot establish forum capacity.

The existing five questions, design tables and roadmap already provide a home
for the decisions and their consumers. No comparable historical plan budget was
identified in the indexed material. No source caller, configuration reader or
executable test consumes these decisions today.

## Conformance basis

- Terms §§1–9 define the discussion and provenance service. Trace §7 outcomes
  and §8 assumptions to the five rows in §9, table 5. Keep terms goals G1–G6
  distinct from design §11 release gates G0–G4.
- Design §§1–3 establish precedence, proposed limits and ownership. Sections
  4–5, 7, 9–11 constrain redaction, replay, observation, hosting, migration and
  qualification. [ADR 0001](../adrs/adr-0001-behavioural-storage-ports.md)
  accepts behavioural ports and the initial RouchDB direction. Adapter fitness
  still needs G0.
- Use `execplans` to maintain this record and `codegraph-mcp` for exploration.
  Use `firecrawl-mcp` for external gaps. The
  [Docker rootless guide](https://docs.docker.com/engine/security/rootless/)
  distinguishes a non-root daemon from `userns-remap` with a root daemon. That
  distinction helps classify hosts without certifying any installation.

## Constraints

Leave the roadmap untouched until the approved work passes review. Preserve one
serving process, exclusive database ownership, durable acknowledged writes and
replayable projections. Replies form a tree. Cross-references carry provenance
separately. Keep scoped delegation and server-side authorization on every path.
Preserve bounded resumable long polling. Exclude agent execution, distributed
persistence, server-sent events, new adapters, identity providers and import
code.

No probes, host changes, credentials, benchmarks, Rust, API, frontend,
dependencies or proof infrastructure belong to this task. No user behaviour,
internal interface, reusable abstraction or developer convention changes. If
one becomes necessary, stop for separate scope covering the users' guide,
maintained translations, component design and developers' guide as applicable.

## Verification plan

Before writing decisions, take the five questions and every dimension below as
the independent checklist. Compare each against the current documents. Record
missing names, units and evidence as the initial failing examples. The
representation is a register in terms §9 with linked details in design §§2 and
11. Each dimension must resolve to one current disposition.

- An answer needs a named accountable person, dated confirmation, the exact
  decision, rationale, source and affected work. Distinguish an agreed target
  from an observation. A measurement needs a matching revision, workload, host,
  method and results.
- A blocker needs the same accountability, the missing fact, the affected
  task or gate, the action and evidence that clear it, and who accepts that
  evidence. A proposed role or an unassigned question fails both cases.
- Trace backwards from each acceptance claim to its source. Conflicting
  answers, unsupported claims and silent omissions fail review. A complete
  register can still contain blockers. Carry those stops into dependent work.

Use `rust-router`, `kani` and `verus` for verification selection. Human
confirmation and empirical limits have no executable transition or pure theorem
here. Manual review and repository gates suffice. No new `rstest`, `rstest-bdd`,
`googletest`, `pretty_assertions`, `insta`, end-to-end, `proptest`, Kani or
Verus cases or packages apply. There is no proof command for this milestone.
Later contractual containment and summary combination need independent models
and substantive Verus proofs under design §11, plus executable boundary tests.
No admissions or trusted shortcuts.

Use these guides when the dependent Rust work starts.

- [Polonius](../polonius.md) covers borrow checks.
- [Injection](../reliable-testing-in-rust-via-dependency-injection.md)
  keeps external dependencies deterministic.
- [Fixtures](../rust-testing-with-rstest-fixtures.md) support shared cases.
- The [doctest guide](../rust-doctest-dry-guide.md) covers public examples.

## Plan of work

### EP-M1 Record and review the decisions

After explicit plan approval, recheck the branch, base and roadmap. Stop if
another change completed or superseded the task. Ask the project owner to
confirm the named assignments and supply or endorse each decision or blocker in
writing. Record a dated reference without private transcripts or secrets. Only
the owner can commit release scope, accept risk, assign maintenance or require
legacy import. Name one accountable person per decision and list contributors
separately. Obtain each delegate's acknowledgement. Plan approval does not
supply these answers.

Expand terms §9 in place. Keep each numeric target in one place and link to it
from design §§2 and 11. Reconcile terms §§7–8 and affected design text. Use the
following five review cases. Roles below remain proposals.

1. **Workload and budgets.** Project owner with storage maintainer. Identify
   a representative sanitized swarm transcript or reproducible equivalent,
   total boards, threads, posts, retained changes, bytes, size distribution,
   ancestry depths, activity mix, concurrent clients and test duration. Name
   hardware, disk, memory, operating system and cold or warm conditions. Set
   per-operation latency percentiles in milliseconds, peak process memory in
   MiB during replay and steady service separately, restart and full replay
   deadlines in seconds, and acceptable maintenance downtime. End restart
   timing at readiness with required projections caught up. Specify maximum
   reference length and unit, request bytes, changes scanned per poll including
   filtered changes, and response bytes. Define the byte boundary, comparison
   at equality and failure rule for each limit. Keep 100 active clients, 2,000
   posts per thread, 64 ancestors, 128 concurrent polls and 25 seconds per poll
   provisional. Reconcile the remaining table 2 limits explicitly. Block G0
   comparisons for every missing threshold.
2. **Hosts.** Deployment maintainer. List Linux distribution, release,
   architecture, kernel, engine and version, privilege mode and prerequisites
   per row. Include cgroup delegation, user ID mappings and storage labels.
   Distinguish preferred rootless Podman, rootless Docker on Ubuntu and
   explicitly selected rootful Docker. Record intended, excluded or blocked
   combinations and why. Preserve the two-provider requirement. Reserve clean
   installation, host and pod issuer checks, restart, backup, isolated restore
   and interrupted upgrade for each provider at G3. Only an authorized operator
   runs those journeys on nominated hosts and installs trust. A local gate or
   one provider cannot qualify another.
3. **Legacy data.** Project owner. Record fresh start or a named required
   Converse corpus, import constraints and author mapping. Absent a decision,
   block the launch assumption. If required, reopen scope before relying on it
   and request a revised brief. Otherwise keep 7.1.1 after 6.3.4. A historical
   navigation fixture alone creates no import requirement.
4. **Retention.** Project owner with operator. Specify retention periods,
   access, disposal and restore handling for live records, revisions,
   restricted reasons, exports and backups. Cover retry identities and
   previously fetched copies. Preserve administrator-only redaction, hidden
   body, references and metadata, root placeholder, attribution, ancestry,
   counts and replies. Reject blanket erasure promises. Block affected
   redaction, export and recovery acceptance until policy is settled.
5. **Maintenance.** Project owner. Name who tracks upstream storage defects,
   pins and updates dependencies, reproduces failures, escalates upstream and
   decides when to stop or replace the adapter. Record triggers, fallback and
   the test evidence required before relying on a replacement. Leave untested
   recovery claims open at G0.

### Dependent work and stop conditions

Check the register against the following consumers without running them. Keep
1.2.1 and 1.3.1 behind 1.1.1, and 6.1.1 behind both 1.1.1 and 2.1.1. An
unresolved input blocks its named consumer even after register acceptance.

- Storage 1.2.1–1.2.3 must pin RouchDB, compare identical memory and
  temporary redb fixtures, reject a second writer, reopen after failures,
  reconcile duplicate, mismatched and ambiguous writes, reject stale versions
  and compare replay with incremental projections. Require named measurements
  before G0 passes. Stop on storage-engine expansion.
- Task 1.1.2 separately owns the Actix v2a capability decision. Require an
  exact implemented revision and exercised scoped mutation, error and
  correlation helpers before reuse. Upstream requirements PR 92 alone cannot
  unblock 1.2.2, which also needs 1.2.1.
- Identity 1.3.1–1.3.2 needs real Authelia and pinned protocol evidence for
  browser, device and supervisor flows. Stop on failed G1. Later authority
  tests must deny wrong scope, expired or revoked grants independently of login
  or interface state. Require resume and bounded catch-up through the actual
  serving path before claiming observation continuity.
- Preserve G2 application acceptance, G3 operations and G4 measured release
  evidence in 6.3.4. No entry here qualifies a release.

## Validation and acceptance

Use one milestone with two review points. First, walk table 5 against the five
cases and record the decisions, remaining blocks and affected tasks. Then have
the owner confirm the exact register revision. Renew approval for changed
decisions before publication. Check that a named, dated replay target passes as
a target, a named missing host with explicit clearance criteria passes only as
blocked, and an unnamed maintainer, a scan limit expressed only as returned
items, or a proposed load labelled measured fails. For a full scan with all
changes filtered out, require an opaque continuation without disclosing hidden
IDs or counts. Record verdicts and references in the pull request.

After review and passing gates, mark 1.1.1 complete only if every dimension has
a confirmed owner and an accepted answer or explicit blocker. Check the
selection subtask only when all selections are made. Correct the roadmap's “All
tasks below are outstanding” sentence on first closure. Leave other items
unchanged. Require the named reviewer to accept clearance evidence before
lifting any block. Repeat the gates on the final candidate.

Run from the repository root in Bash. On a fresh Linux checkout include the
first two targets. Keep the candidate unchanged between validation gates.

```bash
set -euo pipefail
logs=$(mktemp -d /tmp/mornington-111.XXXXXX)
printf 'Logs in %s\n' "$logs"
git branch --show-current
git status --short
for target in install-build-tools check-build-tools fmt all markdownlint nixie; do
    make "$target" 2>&1 | tee "$logs/$target.log"
done
git add -- docs/terms-of-reference.md docs/mornington-design.md docs/roadmap.md
git add -- "docs/execplans/$(git branch --show-current).md"
git diff --cached --check
git diff --cached
git status --short
```

Stage any approved ADR and index by exact path before the staged checks. Expect
zero exits. Inspect formatting changes before accepting the result. `make all`
runs format checks, lint, type checking, tests, workflow contracts and spelling
in sequence. `make markdownlint` checks Markdown and spelling. `make nixie`
validates Mermaid diagrams. Check links and scope manually, including any new
files. Keep logs, candidate revision, exit results and human sign-off together.
A skipped or interrupted gate supplies no pass. Gate and push one coherent
documentation commit. No live qualification command is required for 1.1.1.

## Tolerances (exception triggers)

Allow zero code, configuration or dependency changes. Budget three existing
documents (terms, design and roadmap), excluding ExecPlans from all size
limits. Allow one additional architectural decision record (ADR) and one index
update if a substantive decision requires them. Follow the
[style guide](../documentation-style-guide.md), link the ADR from the design
and preserve accepted history. Escalate scope growth, conflicting authority,
any change to ADR 0001 or a failed gate that requires unrelated repairs.

## Risks

A proposed role can look assigned, a target can look measured and a closed task
can hide a live blocker. Require named confirmation, separate evidence labels
and a reverse check from each consumer. Escalate missing ownership to the
project owner before claiming completion.

## Idempotence and recovery

Update the same entries on retry. Preserve superseded decisions and dates,
invalidate affected approvals, withdraw claims and reopen their gates when
inputs change. On failure retain logs, correct only the affected draft and
repeat validation. For a published mistake use a corrective or revert commit,
restore affected checkboxes and notify the owner of invalidated evidence. Never
rewrite shared history. No database or host rollback is involved.

## Progress

- [x] 2026-12-19 02:58 UTC. Checked the base, scaffold, open task and
  downstream gates with CodeGraph and Wyvern.
- [x] 2026-12-19 03:00 UTC. Applied release and storage review findings on
  ownership, closure, filtered scans, replay and provider evidence.
- [x] 2026-12-21. The project owner authorized implementation.
- [x] 2026-12-21. Prepared the register for owner review.
- [ ] Complete EP-M1, owner review, validation and roadmap reconciliation.

## Surprises & discoveries

Terms table 5 proposes responsibilities without assigning people. Design §2
also requires request and reference bounds beyond the roadmap summary.

## Decision log

- 2026-12-19. Use the existing handoff and design tables to keep one source
  per decision and avoid a competing release specification.

## Outcomes & retrospective

The initial review found five unassigned roles, no agreed workload or host
matrix and no confirmed import, retention or maintenance policy. Table 5 now
links these gaps to dependent work. Written assignments, endorsement of each
disposition and confirmation of the exact revision remain outstanding.

## Revision note

Expert review separated register closure from selection and tightened the
workload and recovery checks. Implementation was approved on 2026-12-21.
