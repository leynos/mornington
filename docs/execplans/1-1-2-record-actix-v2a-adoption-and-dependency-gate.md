# 1.1.2 Record the shared `actix-v2a` adoption boundary and dependency gate

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: DRAFT (design review applied; awaiting owner approval)

Branch: `1-1-2-record-actix-v2a-adoption-and-dependency-gate`

Roadmap item: `1.1.2` in `docs/roadmap.md`.

## Purpose / big picture

Mornington is a discussion and provenance service: a durable, navigable forum
for agent swarms and their human collaborators. It is not an agent runtime.
`actix-v2a` is a separate shared Rust library
(<https://github.com/leynos/actix-v2a>, package name `actix_v2a`) that holds
reusable helper code for services built on the Actix web framework. Roadmap
task 1.1.2 asks which of that library's helpers Mornington reuses, which are
postponed, and which exact upstream commit makes the reused helpers real.

Today the answer is unrecorded. The roadmap cites an upstream requirements pull
request, and later tasks (`1.2.2` and `2.1.1`) list 1.1.2 as a prerequisite, so
an implementer could assume that scoped mutation, error and correlation helpers
exist. Most do not: the cited pull request merged documentation only.

After this work a reader can open one Architectural Decision Record (ADR),
`docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md`, and see every
upstream helper group marked as selected, deferred or rejected, with the pinned
upstream commit. A maintainer can run `make test` and watch each selected
helper being exercised at exactly that commit through a real Actix request
pipeline. A later change that moves the pin without updating the ADR, or that
names any upstream item outside the selected set, fails `make test`.

No Mornington runtime behaviour changes. `src/` is not edited and the binary
still prints its greeting. The first-release long-poll contract, atomic records
and server-side authorization are preserved; this task only records and guards
a dependency boundary.

Terms used below. A *helper group* (or *capability*) is a set of upstream
public items serving one purpose. *Selected* means Mornington may reuse it at
the recorded commit. *Deferred* means Mornington does not use it yet, either
because upstream has not implemented it or because Mornington has not adopted
it. *Rejected* means upstream implements it and Mornington must not use it. The
*pin* is the 40-character Git commit named by the `rev` key in `Cargo.toml`.
The *allowlist* is the list of upstream item names belonging to selected
groups. A *characterization test* records what third-party code actually does,
so a change in that behaviour is noticed.

Out of scope, stated once: any change under `src/`; any Mornington HTTP route,
`web/` module, error type or request-identifier middleware; promoting
`actix_v2a` to a production dependency; implementing `413`, `429` or
`Retry-After` handling; choosing OpenAPI tooling; changing the toolchain or
upgrading existing dependencies; any change to the upstream repository,
including filing issues; Server-Sent Events; storage, identity or delegation
code; frontend code; and repairing the 1.1.1 roadmap sub-checkbox or its plan
header. Storage fixture parity, reopen and replay checks, authority negative
cases, browser checks and long-poll qualification therefore do not apply here;
they belong to the roadmap tasks that introduce those behaviours.

## Constraints

- Implementation begins only after the project owner explicitly approves this
  plan. Silence is not approval.
- `src/` is not modified. `actix_v2a` enters `[dev-dependencies]` only.
- A design-only upstream change is not a usable dependency. A capability is
  selected only when its public items exist at the pinned commit and a
  Mornington test exercises them there.
- Shared helpers must not replace Mornington's atomic records (design §4.2):
  the creation identity and canonical request fingerprint live in the same
  record as the post. No upstream type is persisted or serialized by
  Mornington, and no upstream function computes a stored value.
- Shared helpers must not introduce Server-Sent Events (SSE). Design §7.1
  keeps bounded JSON long polling for the reasons recorded in
  [ADR 0003](../adrs/adr-0003-bounded-json-long-polling.md). No item of
  `actix_v2a::sse` may be named.
- Reply ancestry stays a tree and cross-references stay separate; derived
  projections stay replayable; acknowledged writes stay durable behind the
  behavioural storage ports of ADR 0001. This task touches none of them.
- Authorization is enforced server-side. Neither an error helper nor any
  identifier in a response establishes identity or authority.
- `docs/adrs/adr-0001-behavioural-storage-ports.md` is not edited. The
  completed ExecPlan for 1.1.1 is historical and is not edited.
- The roadmap checkbox for 1.1.2 stays unchecked until the owner accepts the
  ADR and every acceptance item below has passing evidence.
- This plan does not change the scope of roadmap tasks `1.2.2` or `2.1.1`.
  The ADR may permit later reuse; it may not require it.
- Repository rules in `AGENTS.md` apply. Every module starts with a `//!`
  comment; no file exceeds 400 lines; every assertion macro, including those
  from `pretty_assertions`, carries a message; no lint is silenced except by an
  item-scoped `#[expect(..., reason = "...")]`; tests never start a cold build
  or an online installation; prose uses en-GB-oxendict spelling and avoids
  first-person and second-person pronouns.
- Dependencies use caret requirements. The single authorized exception is the
  Git `rev` pin for `actix_v2a`, because the crate is unreleased and marked
  `publish = false`. The entry also carries `version = "0.1.0"`, so Cargo
  rejects a commit whose package version is incompatible.
- No compatibility machinery is introduced. Nothing here is released, and no
  deployed consumer or persisted format exists.

## Tolerances (exception triggers)

The comparison base is `origin/main` at `405a906`. Limits measure net lines
(additions minus deletions) and are enforced independently; spare capacity in
one category does not offset another. This ExecPlan file is excluded from every
count. `Cargo.lock` and `tests/snapshots/*.snap` are generated and excluded
from line counts, but both are reviewed.

Classification is by whole file. Code: `tests/**/*.rs` and
`tests/features/*.feature`. Configuration: `Cargo.toml` and `.gitignore`.
Documentation: `docs/**` except `docs/execplans/**`.

```sh
git diff --numstat origin/main...HEAD -- 'tests/**/*.rs' 'tests/features/*.feature'
git diff --numstat origin/main...HEAD -- Cargo.toml .gitignore
git diff --numstat origin/main...HEAD -- docs ':(exclude)docs/execplans'
git diff --name-only origin/main...HEAD -- . ':(exclude)docs/execplans' \
  ':(exclude)Cargo.lock' ':(exclude)tests/snapshots' | wc -l
```

Files expected, fifteen in total: `tests/actix_v2a_capability.rs`,
`tests/actix_v2a_adoption_bdd.rs`, `tests/actix_v2a_gate.rs`,
`tests/actix_v2a_support/mod.rs`, `tests/actix_v2a_support/probe.rs`,
`tests/actix_v2a_support/pin.rs`, `tests/actix_v2a_support/allowlist.rs`,
`tests/features/actix_v2a_adoption.feature`, `Cargo.toml`, `.gitignore`,
`docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md`,
`docs/mornington-design.md`, `docs/developers-guide.md`,
`docs/repository-layout.md` and `docs/roadmap.md`. The planning-phase edit to
`docs/contents.md` is a sixteenth file and gains one further line.

- Files: more than 17 non-ExecPlan files stops the work.
- Code: more than 620 net lines stops the work. The estimate is 480:
  capability tables (about 170), the probe configuration (about 50), the
  behavioural test and feature file (about 80), and the gate with its two
  support modules (about 180). The 30% contingency covers `rstest` fixture
  cases, which the existing contract tests show grow faster than logic.
- Configuration: more than 30 net lines stops the work. The estimate is 15.
- Documentation: more than 420 net lines stops the work. The estimate is 320:
  the ADR (about 220), the developers' guide (about 60), the design (about 20),
  the layout, index and roadmap (about 20).
- Dependency weight: if the pin adds more than 250 packages to `Cargo.lock`
  (95 today), or needs a system library or compiler the build tools do not
  already provide, stop and report the measurement.
- Interface: any change under `src/`, or any public API, stops the work.
- Dependencies: only the development dependencies listed in
  `Interfaces and dependencies` are authorized. Any other crate, any production
  dependency, an upgrade of an existing dependency, or a change to
  `rust-toolchain.toml` stops the work.
- Architecture: selecting a helper that Mornington would persist, any use of
  SSE, or any need to edit ADR 0001 stops the work.
- Iterations: three failed attempts at the same gate stop the work.
- Time: a milestone exceeding four hours of active work, excluding compile
  queueing, stops the work.
- Ambiguity: an `EP-M0` result that contradicts a disposition in Table 1
  stops the work for an owner decision.

## Risks

- Risk: upstream at the pin does not compile under Mornington's older
  toolchain (`nightly-2026-11-06`; upstream develops on `nightly-2026-12-02`).
  Severity: high. Likelihood: low. Mitigation: `EP-M0` question Q1 measures it
  first. On failure, stop; a toolchain update is the owner's decision.
- Risk: the dependency tree is heavy. Upstream has no Cargo features, so
  `actix-web` 4 with default features, `utoipa` 6 and others all arrive, and
  `utoipa` enters the tree before any OpenAPI tooling decision. Severity:
  medium. Likelihood: certain. Mitigation: Q1 records the package and build
  time delta against the tolerance, and the ADR records the weight.
- Risk: the shared error envelope does not meet design §7 in full. This is
  known from source, not hypothetical: see `L-err`. Severity: medium.
  Likelihood: certain. Mitigation: `CAP-ERR` is selected for its seven mapped
  codes only. O4 defers the remaining gaps to upstream task 4.1.2.
- Risk: `rstest-bdd` steps cannot await an Actix test service. Severity: low.
  Likelihood: medium. Mitigation: Q2 measures it; the fallback is plain
  `rstest` with the same assertions.
- Risk: a later pin bump silently changes wire output or adds an eighth
  `ErrorCode`, which is `#[non_exhaustive]` and so invisible to a test.
  Severity: medium. Likelihood: medium. Mitigation: the status table and
  snapshot run on every bump, and the bump procedure requires reading the
  upstream diff of `src/error.rs` and `src/http/error.rs`.
- Risk: the gate passes vacuously, because the real tree contains few uses.
  Severity: medium. Likelihood: high. Mitigation: each gate function is pure
  and is exercised with violating fixtures; see `Verification plan`.
- Risk: the pinned commit becomes unreachable, since upstream has no tags.
  Severity: medium. Likelihood: low. Mitigation: owner action O5 tags it.
- Risk: `cargo audit` matches registry crates, not a Git-sourced package, so
  `actix_v2a` itself is not covered by advisories. Severity: low. Likelihood:
  certain. Mitigation: record it in the ADR; its registry dependencies are
  covered by `make audit`.
- Risk: Dependabot proposes a change to the `rev` pin. Severity: low.
  Likelihood: low; its Cargo updater moves only version-like tags. Mitigation:
  the gate fails any bump that leaves the ADR unchanged. A Dependabot `ignore`
  entry is a contingency and would need an owner decision, because
  `tests/dependabot_contract.rs` constrains that file.

## Progress

- [x] (2026-12-25 02:13Z) Confirmed task, branch and base; surveyed the
  scaffold with CodeGraph and two read-only reconnaissance sub-agents;
  inspected upstream at `f535f24`; drafted this plan and indexed it in
  `docs/contents.md`.
- [x] (2026-12-25 02:24Z) Applied the three-reviewer design review; see
  `Revision note`.
- [x] 2026-12-30. Recorded O2, O3 and O4 in D9.
- [ ] STOP: owner approves the plan (O1) before implementation.
- [ ] `EP-M0` feasibility probe answers Q1 and Q2; tree restored.
- [ ] `EP-M1` selected helpers exercised at the pinned commit.
- [ ] `EP-M2` ADR 0002 written as `Proposed` and the gate enforced.
- [ ] STOP: owner accepts the ADR (O6).
- [ ] `EP-M3` documentation and delivery closure; roadmap entry reconciled.

## Surprises & discoveries

- Observation: upstream pull request 92 is merged (commit `e1aedb4`,
  2026-09-21) but changed only seven documentation files. Evidence:
  `gh pr view 92 -R leynos/actix-v2a --json files`; upstream `docs/roadmap.md`
  lists tasks `3.1.1` to `4.2.2` as unchecked at `f535f24`. Impact: scoped
  mutation, validation detail and correlation propagation are deferred, not
  selected.
- Observation: Mornington is a greeting scaffold. `src/lib.rs` exposes
  `greet()`; there are no ports, HTTP code, error types or Actix dependency.
  Evidence: CodeGraph symbol search and module summary at `405a906`. Impact:
  the "ports" in the roadmap wording are the design's planned ports (design §4,
  Table 3) and planned modules (design §3); the mapping uses those names.
- Observation: upstream's `IdempotencyRecord` keeps an HTTP response body
  snapshot and has no actor or target scope. Evidence: upstream
  `src/idempotency/record.rs`. Impact: it conflicts with design §4.2 and with
  redaction, so it is rejected.
- Observation: upstream's trace identifier is a field of its error type, and
  upstream ADR 0004 says correlation identifiers "must not … impersonate
  distributed trace IDs". Evidence: upstream `src/error.rs`, ADR 0004. Impact:
  the trace field is not Mornington's request identifier; see D2.
- Observation: `make all` does not run `markdownlint`, `nixie` or `audit`.
  Evidence: the `Makefile` `all` recipe. Impact: they are separate gates.
- Observation: roadmap 1.1.1 is checked, yet its nested sub-item checkbox is
  unchecked and its plan header still reads `APPROVED`. Evidence:
  `docs/roadmap.md` lines 35 to 36; pull request 89 merged the deliverable.
  Impact: none here. It is reported to the owner as O7 and left untouched.
- Observation: no upstream adoption issue exists for Mornington. The sibling
  services Wildside and Corbusier each have one (their issues 505 and 188).
  Evidence: issue searches on both repositories. Impact: follow-up F1.

## Decision log

- D1. Decision: treat `actix_v2a` as a transport-edge library. Its types
  never cross into the domain and are never serialized or persisted by
  Mornington. In particular, the domain will define its own idempotency-key
  type; the edge converts through `IdempotencyKey::as_uuid()`. Rationale: this
  mirrors the rule that only adapter modules name RouchDB types (design §3) and
  keeps "shared helpers do not replace atomic records" checkable. Upstream's
  key type normalizes several textual UUID forms and derives serialization, so
  letting it into a record would make upstream's normalization part of a stored
  identity. The rejected alternative, reusing `canonicalize_and_hash` for the
  stored fingerprint, would couple a persisted format to an unreleased,
  unversioned algorithm; it can be revisited when upstream task 3.1.1 ships
  versioned fingerprints. Date/Author: 2026-12-25, planning agent; owner
  approval pending.
- D2. Decision: propose two selected helper groups, `CAP-KEY` and `CAP-ERR`.
  The trace field belongs to `CAP-ERR` and Mornington leaves it unset; the
  design's request identifier belongs to deferred `CAP-CORR`. Rationale: these
  are the only implemented items in the roadmap's three categories. Treating
  the trace field as the request identifier would commit a wire contract that
  upstream intends to keep distinct. Selection remains a hypothesis until
  `EP-M1` passes. Date/Author: 2026-12-25, planning agent and architecture
  review. See D9 for acceptance of the proposed scope.
- D3. Decision: add `actix_v2a` as a development dependency pinned by `rev`
  to exactly `f535f24e5e7715eede6f31553e1a830cf0f6adde`. Rationale: the roadmap
  requires exercising helpers "at the exact implemented revision", which needs
  compilation against that commit, while no production code uses it yet. A
  branch or tag was rejected because it does not identify one reviewed commit.
  Any other commit is an owner decision. Date/Author: 2026-12-25, planning
  agent.
- D4. Decision: no Verus proof and no Kani harness in this task; one small
  `proptest` property covers the scanner. Rationale: see
  `Formal verification decision`. Date/Author: 2026-12-25, planning agent.
- D5. Decision: enforce the boundary with one default-deny allowlist scan,
  not a Clippy `disallowed-types` list. Rationale: a deny list guards only what
  someone remembered to list, cannot cover constants or struct literals, and
  must name each of about 23 SSE items; an unresolvable configured path may
  also warn on the library target, where the development dependency is absent.
  An allowlist rejects everything unselected, including items a later pin adds,
  and needs no configuration change. The trade-off is a text scan with stated
  limits. Date/Author: 2026-12-25, verification review.
- D6. Decision: if `EP-M0` returns no-go, deliver the ADR with every group
  deferred and add no dependency. Rationale: the roadmap allows deferred
  helpers to remain open. Date/Author: 2026-12-25, planning agent.
- D7. Decision: the gate compares the manifest `rev` with the ADR, which the
  developers' guide otherwise discourages for routine pins. Rationale: that
  guidance concerns pins Dependabot owns. This pin is a policy boundary
  recorded in an ADR, so lockstep is intended; the test compares two repository
  files and embeds no commit of its own. `Cargo.lock` is not compared, because
  the gates do not pass `--locked` and Cargo would rewrite it to agree.
  Date/Author: 2026-12-25, delivery and architecture review.
- D8. Decision: keep `googletest`, `pretty_assertions`, `insta` and
  `rstest-bdd` despite review advice to drop them. Rationale: the commissioning
  brief for this plan requires them where applicable. Each is given one stated
  use in `Interfaces and dependencies`, and `rstest-bdd` is conditional on Q2.
  The owner may strike any of them at O1. Date/Author: 2026-12-25, planning
  agent.
- D9. On 2026-12-30 the owner accepted the development dependency exception
  and the scope of both helper groups (O2–O4). Accept all UUID spellings
  covered by `L-key` so clients can retry with an equivalent spelling without
  creating a second identity. Normalize before deriving the record ID. The
  dependency still requires a successful `EP-M0` under the existing tolerances.
  D6 applies if that probe fails.

## Outcomes & retrospective

Not started. At completion, record which dispositions the evidence confirmed,
the measured dependency weight, the final pin, and whether D1 and D5 survived.
Reconcile each discovery with the terms of reference, the design and the ADR
before setting the status to `COMPLETE`.

## Context and orientation

The inspected base is `origin/main` at `405a906`. Mornington is one Cargo
package (`mornington`, edition 2024, `publish = false`) with no `[workspace]`.
`src/lib.rs` and `src/main.rs` total 23 lines. `tests/` holds about 6,800 lines
of contract tests that read repository files and assert pinned values;
`tests/dependabot_contract.rs` and `tests/build_tools_support/mod.rs` show the
convention followed here. `[dependencies]` is empty. Development dependencies
are `cap-std` 3.4.6, `include_dir` 0.7.4, `regex` 1.13.1, `rstest` 0.26.1,
`tempfile` 3.27.0, `proptest` 1.12.0, `serde` 1 and `serde-saphyr` 2.
`rstest-bdd`, `googletest`, `pretty_assertions`, `insta` and `actix-web` are
absent. No `tools/kani` or `tools/verus` directory exists, and the `Makefile`
has no prover target.

Gate targets, verified in the `Makefile`: `make all` runs `check-fmt`, `lint`,
`typecheck`, `test`, `test-workflow-contracts` and `spelling` in order.
`make markdownlint` runs `markdownlint-cli2` and then `spelling`. `make nixie`
validates Mermaid diagrams. `make audit` runs `cargo audit`. `make fmt`
rewrites Rust, Python and Markdown formatting. `make test` accepts
`TEST_FLAGS`, which defaults to `--all-targets --all-features`.

The upstream library was inspected at commit
`f535f24e5e7715eede6f31553e1a830cf0f6adde` (head of `main`, committed
2026-12-24). It is package `actix_v2a` version `0.1.0`, edition 2024,
`publish = false`, with no tags, releases, Cargo features or build script. It
depends on `actix-web` 4, `serde`, `serde_json`, `sha2`, `uuid`, `url`,
`base64` and `utoipa` 6. Its public modules are `error`, `http`, `idempotency`,
`openapi`, `pagination` and `sse`, and `src/lib.rs` re-exports their items at
the crate root. Its roadmap phases 3 ("Shared mutation contracts") and 4
("Shared HTTP integration helpers") are wholly unimplemented. Upstream ADR 0002
is "Accepted as a design boundary. Implementation remains outstanding";
upstream ADRs 0003 and 0004 are "Proposed".

Mornington's design names six storage ports (§4, Table 3): `ConversationStore`,
`ThreadProjection`, `AuthorityStore`, `SessionTokenStore`, `ChangeSource` and
`LogicalArchive`. It names planned modules (§3): `conversation/`, `authority/`,
`observation/`, `storage/rouchdb/`, `identity/`, `web/`, `cli/` and
`config.rs`. None exists yet.

| Identifier    | Upstream items at `f535f24`                                                                                                                                 | Planned Mornington owner                   | Disposition | Reason or upstream task                                                                  |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ | ----------- | ---------------------------------------------------------------------------------------- |
| `CAP-KEY`     | `IDEMPOTENCY_KEY_HEADER`, `IdempotencyKey`, `IdempotencyKeyValidationError`, `extract_idempotency_key`, `map_idempotency_key_error`                         | `web/`, feeding `ConversationStore` (§4.2) | Selected    | Implemented. UUID only; a missing header is `Ok(None)`. `IdempotencyKey::random` barred. |
| `CAP-ERR`     | `Error`, `ErrorCode`, `ErrorValidationError`, `TRACE_ID_HEADER`, `http::error::ApiResult`, the `ResponseError` and `From<actix_web::Error>` implementations | `web/` (§7)                                | Selected    | Seven mapped codes only. Trace field left unset. See `L-err` for limits.                 |
| `CAP-SCOPE`   | None: scoped identities and versioned fingerprints                                                                                                          | `conversation/`, `ConversationStore`       | Deferred    | Upstream `3.1.1`, not implemented.                                                       |
| `CAP-RESERVE` | None: reservation, completion, replay and recovery                                                                                                          | `ConversationStore`, `AuthorityStore`      | Deferred    | Upstream `3.1.2`, `3.1.3`, not implemented.                                              |
| `CAP-HARNESS` | None: mutation conformance harness                                                                                                                          | `storage/rouchdb/` tests                   | Deferred    | Upstream `3.2.1`, not implemented.                                                       |
| `CAP-OUTCOME` | None: required-key extraction, mutation HTTP outcomes, telemetry                                                                                            | `web/`                                     | Deferred    | Upstream `3.2.2`, `3.2.3`, not implemented.                                              |
| `CAP-DETAIL`  | None: structured validation details, status-preserving error conversion                                                                                     | `web/`                                     | Deferred    | Upstream `4.1.1`, `4.1.2`. Covers `413`, `429` and `Retry-After`.                        |
| `CAP-CORR`    | None: read-or-create request correlation                                                                                                                    | `web/` (§7 "request ID")                   | Deferred    | Upstream `4.2.1`, not implemented.                                                       |
| `CAP-HASH`    | `canonicalize_and_hash`, `PayloadHash`, `PayloadHashError`                                                                                                  | `conversation/` (§4.2 fingerprint)         | Deferred    | Implemented, not adopted: unversioned and would be persisted (D1).                       |
| `CAP-REPLAY`  | `ReplayMetadata`, `IDEMPOTENCY_CONFLICT_MESSAGE`                                                                                                            | `web/`                                     | Deferred    | Implemented, not adopted: follows upstream `3.1.3` and `3.2.2`.                          |
| `CAP-PAGE`    | `Cursor`, `CursorError`, `Direction`, `PageParams`, `PageParamsError`, `Paginated`, `PaginationLinks`, `DEFAULT_LIMIT`, `MAX_LIMIT`                         | `ThreadProjection`, `web/` (§5.2)          | Deferred    | Implemented, not adopted: outside this task; cursors are unprotected Base64.             |
| `CAP-OPENAPI` | `ErrorSchema`, `ErrorCodeSchema`, `ReplayMetadataSchema`                                                                                                    | `web/` (§7)                                | Deferred    | Implemented, not adopted: follows the phase 2 OpenAPI tooling choice.                    |
| `CAP-RECORD`  | `IdempotencyRecord`, `ResponseSnapshot`, `IdempotencyLookupQuery`, `IdempotencyLookupResult`, `MutationType`, `MutationTypeValidationError`                 | None                                       | Rejected    | Would replace atomic records and retain response bodies past redaction.                  |
| `CAP-SSE`     | Every item re-exported from `actix_v2a::sse`                                                                                                                | None                                       | Rejected    | Design §7.1 keeps long polling.                                                          |

*Table 1: Proposed disposition of every upstream helper group.*

There are fourteen identifiers. Every item `src/lib.rs` re-exports appears in
exactly one row. Because the gate is default-deny, deferred and rejected items
are guarded identically; the difference is only in what a later ADR amendment
may do. A deferred group is re-selected only when upstream ships its task in a
release or reviewed commit and an amendment records fresh evidence. Upstream
task `4.2.2` publishes the adoption revision for the phase 3 and 4 work.

Budget survey. The only earlier plan, 1.1.1, set a zero-code tolerance and
three documents and never revised a limit, so no comparable code-budget history
exists. The estimates in `Tolerances` come from the sizes of
`tests/dependabot_contract.rs`, `tests/build_tools_support/mod.rs` (278 lines)
and ADR 0001 (80 lines, which omits sections this ADR needs).

Documents to read before implementing: `docs/terms-of-reference.md` §8.3 ("The
presence of upstream documentation is not integration evidence");
`docs/mornington-design.md` §§3, 4, 4.2, 7 and 7.1;
`docs/adrs/adr-0001-behavioural-storage-ports.md`;
`docs/documentation-style-guide.md` (ADR naming, sections and template);
`docs/developers-guide.md` ("Workflow pins and Dependabot");
`docs/rust-testing-with-rstest-fixtures.md`; and
`docs/reliable-testing-in-rust-via-dependency-injection.md`. `docs/polonius.md`
and `docs/rust-doctest-dry-guide.md` were checked and do not bear on this work:
no borrow-sensitive code or doctest is planned.

Skills to load when implementing: `rust-router` first, then `rust-unit-testing`
for fixtures and assertions, `proptest` for the scanner property,
`arch-supply-chain` for the pin, `arch-decision-records` for the ADR,
`domain-web-services` for the Actix probe, `nextest` if a test needs
configuration, and `en-gb-oxendict` for prose. The `kani` and `verus` skills
were consulted for this plan and are not needed for implementation (D4).
CodeGraph, the repository's semantic code-navigation service, is the tool for
exploring code.

## Conformance basis

Upstream artefacts, all at `405a906` unless stated:

- `docs/roadmap.md` item 1.1.2 (lines 44 to 53) and dependants 1.2.2, 2.1.1.
- `docs/terms-of-reference.md` §8.3 and success criterion G4 (§7).
- `docs/mornington-design.md` §§3, 4, 4.2, 7 and 7.1.
- `docs/adrs/adr-0001-behavioural-storage-ports.md`.
- `docs/execplans/1-1-1-first-release-acceptance-envelope-and-decision-owners.md`
  lines 165 to 168, which assign the capability decision to this task.
- Upstream `actix-v2a` at `f535f24`: `docs/roadmap.md`,
  `docs/shared-mutation-contract-design.md`, ADRs 0002 to 0004, and `src/`.

No requirement identifiers exist upstream of this plan; these are derived.

- `REQ-adr`: an ADR records reuse and every explicitly deferred capability.
- `REQ-map`: each helper group maps to a planned Mornington port or module.
- `REQ-rev`: the ADR names the exact implemented commit for selected groups.
- `REQ-exercise`: each selected helper is exercised at that commit before
  reuse.
- `REQ-design-only`: a capability that exists only as upstream design is
  never usable as if selected.
- `REQ-atomic`: shared helpers do not replace atomic records.
- `REQ-longpoll`: shared helpers do not introduce SSE.
- `GAP-unrecorded`: no ADR, pin or evidence exists today.
- `GAP-wire`: the shared envelope does not cover design §7 in full.

```plaintext
REQ-exercise, GAP-wire    -> EP-M1 -> tests/actix_v2a_capability.rs, tests/actix_v2a_adoption_bdd.rs
REQ-adr, REQ-map          -> EP-M2 -> ADR 0002 + actix_v2a_gate::adr_names_every_capability
REQ-rev                   -> EP-M2 -> actix_v2a_gate::manifest_pin_matches_adr
REQ-design-only,
REQ-atomic, REQ-longpoll  -> EP-M2 -> actix_v2a_gate::only_selected_items_are_named
GAP-unrecorded            -> EP-M1 (pin), EP-M2 (ADR), EP-M3 (design and guide)
```

## Verification plan

### Abstract model

Let `I` be the finite set of item names re-exported by upstream at commit `r`,
partitioned by Table 1 into selected `S`, deferred `D` and rejected `X`. The
repository states the pin twice: `m` in `Cargo.toml` and `a` in the ADR. Let
`F` be the set of Rust source files under `src/` and `tests/`, `P ⊆ F` the
files permitted to name the crate, and `names(f)` the upstream item names a
file imports.

Preconditions: the manifest declares `actix_v2a` exactly once, on one line. A
malformed manifest or ADR is a test failure with a diagnostic, never a skip.

### Invariants and lemmas

- `INV-pin`: `m = a`; `m` is 40 lowercase hexadecimal characters; the
  manifest entry has `git`, `rev` and `version` and neither `branch` nor `tag`.
  Establishes `REQ-rev`.
- `INV-allowed`: for every `f` in `F`, if `f` mentions `actix_v2a` then `f`
  is in `P`, every mention is inside a `use actix_v2a::…;` statement without a
  glob, alias or `self`, `names(f) ⊆ S`, and `f` does not contain
  `IdempotencyKey::random`. Establishes `REQ-design-only`, `REQ-atomic`,
  `REQ-longpoll` and D1.
- `INV-recorded`: the ADR contains each of the fourteen identifiers.
  Establishes `REQ-adr`; the correctness of each row is a review obligation.
- `L-key`: a missing header yields `Ok(None)`. One UUID in hyphenated,
  upper-case, simple, braced or URN form yields the same key, whose `as_uuid()`
  is that UUID and whose text is the lower-case hyphenated form. An empty
  header yields `EmptyKey`; a non-UUID, whitespace-padded, comma-joined,
  repeated or non-visible-ASCII header yields `InvalidKey`. Both errors map to
  status `400` with code `invalid_request`.
- `L-err`: each of the seven `ErrorCode` values produces its documented
  status and a JSON body with `code` and `message`. Converting an Actix `500` or
  `503` error replaces the message with a fixed text. Converting an Actix
  `413` or `429` error keeps the status but reports code `invalid_request` and
  copies the Actix message verbatim. No public API sets another status or adds a
  `Retry-After` header. An error the framework raises before the handler runs,
  such as an oversized body, does not use the envelope.
- `L-trace`: with no trace identifier set, the body has no `traceId` and the
  response has no `trace-id` header. This is the only state Mornington uses. As
  characterization: a set identifier is trimmed and appears in both; a blank
  one is refused; one containing a control character appears in the body but
  not the header.

### Axioms (trusted, not verified here)

- `AXIOM-cargo`: Cargo resolves a `rev` dependency to exactly that commit and
  checks the `version` key against the fetched manifest. Source: the Cargo
  Book, "Specifying dependencies from `git` repositories".
- `AXIOM-upstream`: UUID parsing and Actix's own response machinery are
  correct. Their internals are not re-tested.
- `AXIOM-actix-test`: `actix_web::test` drives the same service pipeline as a
  network listener for headers, status and body.
- `AXIOM-codes`: `ErrorCode` has exactly seven variants at the pin. It is
  `#[non_exhaustive]`, so this is checked by reading upstream at each bump.
- `AXIOM-scan`: Rust source reaches an external crate's items only by naming
  the crate. A macro that hides the name would evade the scan; none exists in
  this repository.

### Methods per obligation

- Obligation: `INV-pin`. Method: parameterized `rstest` cases over a pure
  function, then one test on the real files. Rationale: two strings and a
  finite set of malformations. Domain: agreeing pair; short commit; upper-case
  commit; `branch` present; `tag` present; `version` absent; dependency absent;
  dependency declared twice; ADR line absent; ADR differs. Artefact:
  `tests/actix_v2a_support/pin.rs`, `tests/actix_v2a_gate.rs`. Evidence: red,
  then green, as in `EP-M2`. Non-vacuity: nine faulty fixtures must each return
  their own error variant, and the acceptance check edits the ADR's commit and
  observes the real test fail.
- Obligation: `INV-allowed`. Method: a pure scanner with `rstest` fixtures,
  one `proptest` property, and one test over the real tree read through
  `cap_std`. Rationale: a predicate over text; the fixtures cover the
  enumerated evasions and the property covers arbitrary surrounding text.
  Domain: a permitted import; an unselected item (`canonicalize_and_hash`); an
  SSE item; a glob import; an alias; an inline `actix_v2a::Error` path; a nested
  `actix_v2a::sse::…` path; `IdempotencyKey::random`; a mention in a file
  outside `P`. Property: for generated text and a generated non-permitted path,
  inserting the crate name always yields a violation, and text without it never
  does. Artefact: `tests/actix_v2a_support/allowlist.rs`. Non-vacuity: eight
  violating fixtures are each reported with their rule; the property's
  generator is unfiltered. Residual gaps: the scan is textual, so it cannot see
  through a macro (`AXIOM-scan`), and it treats a mention in a comment as a
  mention. Prose therefore writes the hyphenated name `actix-v2a`.
- Obligation: `INV-recorded`. Method: one test that the ADR text contains
  each identifier. Rationale: deliberately shallow; a Markdown table is not
  parsed, because `make fmt` reflows it. Non-vacuity: a fixture lacking one
  identifier is rejected by name.
- Obligation: `L-key`, `L-err`, `L-trace`. Method: `rstest` tables calling
  the real crate, tests through an `actix_web::test` service, and one `insta`
  snapshot paired with semantic assertions. Rationale: finite documented
  contracts at a third-party boundary; the roadmap demands execution. Artefact:
  `tests/actix_v2a_capability.rs`, `tests/actix_v2a_adoption_bdd.rs`. Evidence:
  these are characterization tests of code that already exists, so a
  failing-first stage is not available. The substitute is an expectation
  mutation per lemma: change one expected value, run, record the failing test
  name and message, and revert. Non-vacuity: every case asserts a concrete
  status, header or body value, and unhappy cases outnumber happy ones.

### Formal verification decision

Neither Verus nor Kani is warranted. This task introduces no contractual
business logic: `INV-pin` and `INV-recorded` are agreements between files, and
the lemmas describe third-party behaviour, whose internals are axioms. A proof
would restate a table. The one function with an open input domain is the text
scanner, and a property test is the proportionate method for it: its failure
mode is a missed pattern, which sampling surfaces and which a proof over an
informal grammar of Rust source would not.

The decision still constrains the design. Roadmap `1.2.2` will introduce the
logic that may deserve proof, namely deriving a record identity from actor,
operation, target and key. D1 keeps that derivation in Mornington, so a later
proof would concern code Mornington owns. One hypothesis is noted for that task
without prescribing its model: the encoding fed to the digest should be
injective over its inputs. It is not proved, assumed or scaffolded here.

### Suggested BDD features

`rstest-bdd` is not yet configured. `EP-M1` adopts it only if Q2 passes;
otherwise the same scenarios run as plain `rstest` tests through the same
service, and the feature file is not added. Proposed path:
`tests/features/actix_v2a_adoption.feature`, linked to `REQ-exercise` and
`EP-M1`. The scenarios cover only what a request pipeline adds to the tables.

```gherkin
Feature: Selected shared helpers behave as recorded at the pinned commit
  Scenario: A well-formed idempotency key reaches the handler
    Given a probe service using the shared key and error helpers
    When a POST arrives with one Idempotency-Key header holding a UUID
    Then the response status is 200
    And the handler observed that UUID

  Scenario Outline: A defective idempotency key is refused by the helper
    Given a probe service using the shared key and error helpers
    When a POST arrives with <header state>
    Then the response status is 400
    And the body code is "invalid_request"

    Examples:
      | header state                     |
      | an empty Idempotency-Key header  |
      | a non-UUID Idempotency-Key value |
      | two Idempotency-Key headers      |

  Scenario: A conflict uses the envelope and carries no trace identifier
    Given a probe handler that returns a shared conflict error
    When a POST arrives with a valid idempotency key
    Then the response status is 409
    And the body code is "conflict"
    And the response has no "trace-id" header

  Scenario: A converted internal failure is redacted
    Given a probe handler that converts an internal Actix error
    When a POST arrives with a valid idempotency key
    Then the response status is 500
    And the body message is "Internal server error"
    And the body has no details
```

A missing header is not a scenario: upstream returns `Ok(None)`, and that is
asserted directly in the table. Requiring a key is Mornington policy for a
later task.

## Plan of work

### `EP-M0` feasibility probe (prototype, always reverted)

The probe answers two questions and leaves no change behind. Its edits are
restored with `git restore Cargo.toml Cargo.lock` and removal of the scratch
test file; only transcripts are kept, in `Artefacts and notes`.

- Q1: does `actix_v2a` at the pin build as a development dependency under
  `nightly-2026-11-06` with the repository's flags? Add the entry, run
  `make typecheck`, and record the number of packages added to `Cargo.lock`,
  the wall-clock time, whether a C compiler or system library was needed, and
  the result of `make audit`.
- Q2: does one `#[scenario]` whose steps await
  `actix_web::test::call_service` pass under `make test`, beside `rstest`
  0.26.1? Record the resolved `rstest-bdd` versions.

Go requires Q1 to pass within the dependency-weight tolerance. A Q2 failure
selects the plain-`rstest` fallback. A Q1 failure triggers D6 and an owner
escalation. The behaviours once listed as open questions about `413`, `429` and
`Retry-After` are already known from source and stated in `L-err`.

### `EP-M1` selected helpers exercised at the pinned commit

Assigned: `REQ-exercise`, `GAP-wire`, and the pin half of `GAP-unrecorded`; D2,
D3, D8.

Add the development dependencies to `Cargo.toml`, with the `actix_v2a` entry on
one line, and run `cargo fetch` so `Cargo.lock` gains the Git source. Create
`tests/actix_v2a_support/mod.rs` and `probe.rs`. The probe is a function
`configure(cfg: &mut actix_web::web::ServiceConfig)` registering one
`POST /probe` route; a service fixture is avoided because
`actix_web::test::init_service` returns a type that cannot be named. The
handler returns `ApiResult<_>`, extracts the key with
`extract_idempotency_key`, maps a key error with `map_idempotency_key_error`,
and returns a small JSON success or an error selected by a query parameter: a
shared conflict, or `Error::from` applied to an internal Actix error.

Write `tests/actix_v2a_capability.rs` as `rstest` tables for `L-key`, `L-err`
and `L-trace`, each test declared with `#[actix_web::test]` where it awaits.
One further test posts a body larger than a `JsonConfig` limit and asserts that
the response is not the shared envelope. Write
`tests/actix_v2a_adoption_bdd.rs`, with the feature file if Q2 passed. Capture
the JSON bodies of the seven codes in one `insta` snapshot; the same test
asserts each status and `code` value explicitly, so the snapshot adds drift
detection, not the specification. Add `*.snap.new` to `.gitignore`.

Then perform the three expectation mutations and record them. This milestone
leaves the gate unwritten, so the pin is not yet guarded.

### `EP-M2` ADR 0002 recorded and the gate enforced

Assigned: `REQ-adr`, `REQ-map`, `REQ-rev`, `REQ-design-only`, `REQ-atomic`,
`REQ-longpoll`, and the ADR half of `GAP-unrecorded`; D1, D5, D7.

Red: write `tests/actix_v2a_support/pin.rs` and `allowlist.rs` with function
bodies that accept every input, and `tests/actix_v2a_gate.rs` with all fixture
cases and the three real-tree tests. Run the gate: the faulty fixtures fail
because nothing is rejected, and `manifest_pin_matches_adr` fails because the
ADR is missing. Green: implement the two functions, then write the ADR.
Refactor: keep each function under the complexity ceiling by splitting per rule.

Write `docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md`. Follow the
style guide's template, not the form of ADR 0001, which predates it. The title
is
`# Architectural decision record (ADR) 0002: Shared actix-v2a adoption boundary`.
Sections, in order: `Status` (`Proposed`), `Date`,
`Context and problem statement`, `Decision drivers`, `Requirements` (with
`Functional requirements` and `Technical requirements` subheadings),
`Options considered`, `Decision outcome / proposed direction`,
`Goals and non-goals`, `Known risks and limitations`, `Outstanding decisions`,
and `Architectural rationale`. Captions go below tables in italics. References
to upstream pull request 92, upstream ADRs and the Cargo Book are numbered
footnotes.

The options to compare are: adopt the selected groups at a pinned commit
(chosen); defer every group until upstream phases 3 and 4 ship; copy the
helpers into Mornington; and write Mornington-owned equivalents. The decision
section must contain the line `Pinned revision: <40-hex>` on its own, the
disposition table from Table 1 as confirmed by `EP-M1`, the boundary rule of
D1, the measured limits from `L-key` and `L-err`, the dependency weight from
Q1, the statement that roadmap `1.2.2` proceeds on Mornington-owned atomic
records without waiting for upstream, the statement that a later task may, and
need not, promote the dependency for selected groups only, and the bump
procedure. Record O2–O4 in the ADR and distinguish the accepted scope from the
capabilities that passed qualification.

Finish with the acceptance check for `INV-pin`: alter one character of the
ADR's pinned revision, run the gate, record the failure, and revert.

STOP after this milestone. The owner reviews the ADR (O6).

### `EP-M3` documentation and delivery closure

Update `docs/mornington-design.md`: a short paragraph in §3 stating the
boundary and linking the ADR, and a sentence in §4.2 that shared helpers supply
neither record identity nor fingerprint. In §7 describe the seven-code scope
and deferred gaps in O4 if `CAP-ERR` qualifies. If D6 applies, record the
deferral instead. Link the ADR in either case.

Add a "Shared `actix-v2a` adoption boundary" section to
`docs/developers-guide.md`: the reuse policy (owner: the planned `web/` module;
types never cross into the domain; no second error body schema, though one
`web/` responder may add headers to the shared error); how to extend the
allowlist (amend the ADR first); the bump procedure; the sentence from D7 that
this pin is a policy boundary; and the conventions for the new tooling, namely
feature files under `tests/features/`, snapshots under `tests/snapshots/`, and
reviewing a `.snap.new` file by reading it and renaming it.

Add the ADR to `docs/contents.md` under "Product definition and design". In
`docs/repository-layout.md`, correct the stale `docs/adr-*.md` path to
`docs/adrs/` and add `tests/features/` and `tests/snapshots/`.
`docs/users-guide.md` needs no change, because no behaviour visible to an
application user changes; say so in the pull request.

After O6, set the ADR status to `Accepted` with the date and a one-line
summary, tick roadmap item 1.1.2 and its nested sub-item, and change nothing
else in `docs/roadmap.md`. Run every gate, complete `Outcomes & retrospective`,
and set this plan's status to `COMPLETE`.

## Milestones and plateaus

- `EP-M0`. Outcome: a recorded go or no-go with the tree unchanged.
  Requirements: none discharged. Evidence: Q1 and Q2 transcripts. Conformance:
  no file committed; tolerance for dependency weight checked; no upstream
  assumption falsified, or D6 invoked. Recovery: `git restore`. Remaining:
  everything. Compatibility: none.
- `EP-M1`. Outcome: the pin exists and each selected helper has passing
  tests. Requirements: `REQ-exercise`, `GAP-wire`. Evidence: the focused
  command passes; three mutation transcripts; `make all` and `make audit` exit
  `0`. Conformance: requirements met; `src/` untouched; only authorized
  development dependencies; no upstream type persisted; no SSE item named;
  trace links current. Recovery: revert the milestone commit; nothing depends
  on it. Remaining: no ADR and no gate. Compatibility: none.
- `EP-M2`. Outcome: the ADR records the boundary and the gate enforces it.
  Requirements: `REQ-adr`, `REQ-map`, `REQ-rev`, `REQ-design-only`,
  `REQ-atomic`, `REQ-longpoll`. Evidence: `actix_v2a_gate` passes; the altered
  ADR commit fails it; `make all`, `make markdownlint`, `make nixie` exit `0`.
  Conformance: dispositions match Table 1 or a logged deviation; the design is
  still followed; ADR 0001 untouched; no public interface; no trust boundary or
  persisted format changed; trace links current. Recovery: revert the commit;
  `EP-M1` remains valid. Remaining: cross-references and owner acceptance.
  Compatibility: none.
- `EP-M3`. Outcome: documentation agrees and the roadmap is reconciled.
  Requirements: `GAP-unrecorded` closed. Evidence: every gate exits `0`; the
  ADR is `Accepted`. Conformance: no document contradicts the ADR; roadmap
  dependants unchanged in scope; trace links current. Recovery: revert the
  documentation commit. Remaining: none. Compatibility: none.

## Concrete steps

Run from the repository root. Capture output without hiding exit codes.

```sh
set -o pipefail
branch=$(git branch --show-current)
log() { printf '/tmp/%s-mornington-%s.out' "$1" "$branch"; }
```

Focused commands go through the `Makefile`, so they use the same compiler flags
and build cache as the gates. Each also runs the doctest step.

```sh
make test TEST_FLAGS='--all-features --test actix_v2a_capability --test actix_v2a_adoption_bdd' \
  2>&1 | tee "$(log test-capability)"
make test TEST_FLAGS='--all-features --test actix_v2a_gate' 2>&1 | tee "$(log test-gate)"
```

```plaintext
EP-M1 green:    capability and adoption binaries pass; record the case counts
EP-M1 mutation: one expected value changed per lemma -> that case fails by name
EP-M2 red:      faulty fixtures and manifest_pin_matches_adr fail
EP-M2 green:    every actix_v2a_gate case passes; record the case count
```

Snapshot handling is not interactive. A first run writes
`tests/snapshots/*.snap.new`; read it, rename it to `.snap`, and rerun. The
gates run with `INSTA_UPDATE=no`, so an unexpected difference fails.

Milestone gates, run sequentially and never in parallel for this worktree:

```sh
make fmt           2>&1 | tee "$(log fmt)"
make all           2>&1 | tee "$(log all)"
make markdownlint  2>&1 | tee "$(log markdownlint)"
make nixie         2>&1 | tee "$(log nixie)"
make audit         2>&1 | tee "$(log audit)"
git diff --check
```

Each must exit `0`. `make all` covers `check-fmt`, `lint`, `typecheck`, `test`,
`test-workflow-contracts` and `spelling`. A build that prints
`[build-limits] ... waiting for a compile slot` is queued, not hung. No proof
command, host check or container check applies to this task. Steps that need
the network are `cargo fetch` of the Git source, `make audit`, and any `gh`
query of upstream; the human-only actions are O1 to O7 below.

## Validation and acceptance

The work is accepted when all of the following are observed.

- `docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md` exists in the
  style-guide form and names all fourteen identifiers with a disposition.
- The three test binaries pass, with the mutation and red evidence recorded.
- Changing one character of the ADR's pinned revision makes
  `manifest_pin_matches_adr` fail with a message naming both values.
- Adding `use actix_v2a::canonicalize_and_hash;` to a test file makes
  `only_selected_items_are_named` fail naming that item; the edit is reverted.
- `make all`, `make markdownlint`, `make nixie` and `make audit` exit `0`.
- `git diff --stat origin/main...HEAD -- src` is empty.
- The design links the ADR; the developers' guide documents the reuse policy
  and bump procedure; `docs/contents.md` indexes the ADR.
- The owner has accepted the ADR, after which the roadmap entry is ticked.

Decisions and actions reserved for the owner. O2–O4 are settled. O1 and O6
remain separate approval gates.

- O1: approve this plan or request changes. Blocks everything. Recorded in
  `Progress` and `Revision note`.
- O2 (accepted). Permit the unreleased `actix_v2a` Git revision in D3 as a
  development dependency, including the transitive cost of `actix-web` and
  `utoipa`. The exception to the registry caret convention covers only that pin.
- O3 (accepted). Require UUID-only HTTP idempotency keys. Accept hyphenated,
  simple, braced and URN forms, including upper-case hexadecimal digits.
  Normalize to lower-case hyphenated text as specified in `L-key`.
- O4 (accepted). Use the shared `CAP-ERR` envelope (`code`, `message`, optional
  `details`) for its seven mapped codes. Defer shared handling of `413`, `429`
  and `Retry-After` to upstream task 4.1.2. Design §7 still requires them.
- O5: tag commit `f535f24` in `leynos/actix-v2a` so it stays reachable. Does
  not block. Expected result: `git ls-remote --tags` lists the tag.
- O6: accept the ADR after `EP-M2`. Blocks `EP-M3`. Expected result: a review
  approval or comment on the pull request; the implementer then sets the status
  to `Accepted`.
- O7: decide whether to tidy the 1.1.1 roadmap sub-checkbox and plan header.
  Does not block and is not done here.

Mark the pull request ready and merge it only after the required checks pass:
`gh pr view --json mergeStateStatus` reports `CLEAN`.

Follow-up outside this task: F1, open a Mornington adoption issue on
`leynos/actix-v2a` naming the prerequisite upstream tasks, as exists for
Wildside and Corbusier.

## Idempotence and recovery

Every step is repeatable. `cargo fetch` with an unchanged manifest leaves
`Cargo.lock` unchanged. The gate tests read files and write nothing. Snapshot
runs write only under `tests/snapshots/`. Each temporary fault (the three
expectation mutations, the altered ADR commit, the forbidden import) is
reverted with `git restore`; confirm with `git status --short` that the tree is
clean afterwards. Each milestone is one or more commits that revert cleanly in
reverse order; no database, host or credential is involved. If `/tmp` or the
disk fills, stop and report.

## Artefacts and notes

Reconnaissance evidence obtained during planning (not implementation results):

```plaintext
upstream main head:   f535f24e5e7715eede6f31553e1a830cf0f6adde (2026-12-24)
upstream PR 92:       MERGED 2026-09-21, merge e1aedb4, 7 files, all under docs/
upstream tags:        none; releases: none; package actix_v2a 0.1.0, publish = false
upstream roadmap:     3.1.1-3.2.3 and 4.1.1-4.2.2 all "[ ]"
mornington base:      405a906; [dependencies] empty; src/ 23 lines; Cargo.lock 95 packages
```

Upstream behaviour read from source at `f535f24`, to be confirmed by `EP-M1`:

```plaintext
src/idempotency/http.rs   missing header -> Ok(None); repeated header -> InvalidKey
src/idempotency/key.rs    Uuid::parse_str accepts several forms; stores parsed.to_string()
src/http/error.rs         413 and 429 have no ErrorCode -> code invalid_request, status kept
src/error.rs              with_http_status is pub(crate); ErrorCode is #[non_exhaustive]
src/http/error.rs         error_response sets only the trace-id header
```

`EP-M0` transcripts, red, green and mutation evidence are to be added here as
they are produced.

## Interfaces and dependencies

No public interface is added. Test-only items, all under `tests/`:

```rust
// tests/actix_v2a_support/pin.rs
pub(crate) fn pinned_revision(manifest: &str, adr: &str) -> Result<String, PinError>;

// tests/actix_v2a_support/allowlist.rs
pub(crate) const SELECTED_ITEMS: &[&str];
pub(crate) fn violations<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<Violation<'a>>;

// tests/actix_v2a_support/probe.rs
pub(crate) fn configure(cfg: &mut actix_web::web::ServiceConfig);
```

`PinError` is a plain enum with `Debug` and one variant per malformation listed
under `INV-pin`. `Violation` carries the file path and a `Rule` enum:
`OutsidePermittedFiles`, `NotInUseStatement`, `GlobOrAlias`,
`UnselectedItem(name)` and `RandomKey`. `SELECTED_ITEMS` is the single
machine-readable statement of the selected set; the ADR table is its prose
counterpart, and a reviewer checks that they agree.

Reuse policy: these helpers serve the `actix-v2a` gate only. They are not a
general manifest parser or import linter; `tests/build_standard_support`
remains the owner of build-standard parsing. When a later task adds a `web/`
module, it extends the permitted-file predicate in `allowlist.rs` after
amending the ADR.

Authorized development dependencies (caret requirements; exact resolved
versions recorded in `EP-M0`):

- `actix_v2a`, the subject of the task, declared with the `git` key set to
  `https://github.com/leynos/actix-v2a`, the `rev` key set to the pin, and
  `version = "0.1.0"`.
- `actix-web = "4"`: to build the probe and header maps. Its features cannot
  be trimmed, because upstream's requirement unifies with it.
- `serde_json = "1"`: to inspect response bodies.
- `googletest`: matcher assertions on response structure, such as a JSON
  field being absent, returned through `verify_that!` in `Result` tests.
- `pretty_assertions`: readable differences when a whole JSON body differs.
- `insta`: one snapshot of the seven envelope bodies, so a pin bump that
  alters wire output is visible in review.
- `rstest-bdd` and `rstest-bdd-macros` `0.6`, with
  `strict-compile-time-validation`: the feature above, only if Q2 passes.

Existing `rstest`, `proptest`, `regex` and `cap-std` are reused for tables, the
scanner property, parsing and file access. `mockall`, `trybuild`, Kani and
Verus are not used.

Pin bump procedure, to be recorded in the developers' guide: change `rev`; run
`cargo fetch`; read the upstream differences in `src/lib.rs`, `src/error.rs`,
`src/http/error.rs` and `src/idempotency/`; re-verify Table 1 against the new
commit; update the ADR's pinned revision and any changed disposition; review
snapshot differences; and run every gate.

## Revision note

- 2026-12-25: initial draft from reconnaissance at `405a906` and upstream
  `f535f24`.
- 2026-12-25: applied a three-reviewer design review (verification,
  architecture and supply chain, delivery and documentation). The gate shrank
  to a manifest-to-ADR pin check and one default-deny allowlist scan; the
  Clippy deny list, the lockfile comparison and Markdown table parsing were
  dropped (D5, D7). `CAP-TRACE` was folded into `CAP-ERR` so the trace field is
  not taken for request correlation (D2). D1 now keeps upstream's key type out
  of the domain. Table 1 covers every upstream re-export and names the planned
  Mornington owner. Lemmas were corrected against upstream source, including
  key normalization and the `413` and `429` behaviour. The red stage for
  third-party characterization became expectation mutation, and `EP-M0` is
  always reverted. An out-of-scope statement, owner stop points and blocking
  relationships were added, and statements that altered the scope of roadmap
  `1.2.2` and `2.1.1` were removed. Review advice to drop four test libraries
  was declined for the reason in D8. Remaining work is unchanged in order:
  approval, `EP-M0`, `EP-M1`, `EP-M2`, owner acceptance, `EP-M3`.
- 2026-12-30. Recorded O2–O4 and the UUID normalization rule. O1 remains
  open. Implementation has not started.
