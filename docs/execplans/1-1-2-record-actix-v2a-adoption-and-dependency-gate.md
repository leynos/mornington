# 1.1.2 Record the shared `actix-v2a` adoption boundary and dependency gate

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: DRAFT (design review in progress; awaiting owner approval)

Branch: `1-1-2-record-actix-v2a-adoption-and-dependency-gate`

Roadmap item: `1.1.2` in `docs/roadmap.md`.

## Purpose / big picture

Mornington is a discussion and provenance service: a durable, navigable forum
for agent swarms and their human collaborators. It is not an agent runtime.
`actix-v2a` is a separate shared Rust library
(<https://github.com/leynos/actix-v2a>, package name `actix_v2a`) that holds
reusable Actix helper code for several sibling services. Roadmap task 1.1.2
asks which of that library's helpers Mornington reuses, which are postponed,
and which exact upstream commit makes the reused helpers real.

Today the answer is unrecorded. The roadmap cites an upstream requirements pull
request, and later tasks (`1.2.2` and `2.1.1`) list 1.1.2 as a prerequisite, so
an implementer could assume that scoped mutation, error and correlation helpers
exist. Most do not: the cited pull request merged documentation only.

After this work a reader can open one Architectural Decision Record (ADR),
`docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md`, and see every
helper group marked as selected, deferred or rejected, with the pinned upstream
commit. A maintainer can run `make test` and watch each selected helper being
exercised at exactly that commit through a real Actix request pipeline. A later
change that moves the pin without updating the ADR, that names `actix_v2a`
outside the permitted modules, or that reaches for a rejected helper fails a
repository gate.

No Mornington runtime behaviour changes. `src/` is not edited. The binary still
prints its greeting. The first-release long-poll contract, atomic records and
server-side authorization are preserved; this task only records and guards a
dependency boundary.

Terms used below: a *helper group* (or *capability*) is a set of upstream
public items that serve one purpose. *Selected* means Mornington may reuse it
at the recorded commit. *Deferred* means upstream has not implemented it, or
Mornington postpones the choice, and no Mornington code may assume it.
*Rejected* means upstream implements it but Mornington must not use it. The
*pin* is the 40-character Git commit named by the `rev` key in `Cargo.toml`.

## Constraints

- Implementation begins only after the project owner explicitly approves this
  plan. Silence is not approval.
- `src/` is not modified. No production dependency is added: `actix_v2a` enters
  `[dev-dependencies]` only. Promotion to `[dependencies]` belongs to roadmap
  task `2.1.1` and requires the ADR's boundary rules.
- A design-only upstream change is not a usable dependency. A capability is
  selected only when its public items exist at the pinned commit and a
  Mornington test exercises them there.
- Shared helpers must not replace Mornington's atomic records (design §4.2):
  the creation identity and canonical request fingerprint live in the same
  record as the post, and nothing computed by `actix_v2a` is persisted or forms
  a record identity.
- Shared helpers must not introduce Server-Sent Events (SSE). Design §7.1
  keeps bounded JSON long polling. No item of `actix_v2a::sse` may be used.
- Reply ancestry stays a tree and cross-references stay separate; derived
  projections stay replayable; acknowledged writes stay durable behind the
  behavioural storage ports of ADR 001. This task touches none of them and must
  not weaken them by implication.
- Authorization is enforced server-side. An error helper or a correlation
  identifier never establishes identity or authority.
- ADR 001 (`docs/adrs/adr-0001-behavioural-storage-ports.md`) is not edited.
  The completed ExecPlan for 1.1.1 is historical and is not edited.
- The roadmap checkbox for 1.1.2 stays unchecked until the ADR is accepted by
  the owner and every acceptance item below has passing evidence.
- Repository rules in `AGENTS.md` apply: every module starts with a `//!`
  comment; no file exceeds 400 lines; every `assert!` carries a message; no
  lint is silenced except by an item-scoped `#[expect(..., reason = "...")]`;
  tests never run a cold build or an online installation; environment access is
  injected; prose uses en-GB-oxendict spelling and avoids first-person and
  second-person pronouns.
- Dependencies use caret requirements. The single authorized exception is the
  Git `rev` pin for `actix_v2a`, because the crate is unreleased and marked
  `publish = false`; the manifest also carries `version = "0.1.0"` so Cargo
  rejects a commit whose package version is incompatible.
- No compatibility machinery is introduced. Nothing here is released, and no
  deployed consumer or persisted format exists.

## Tolerances (exception triggers)

The comparison base is `origin/main` at `405a906`. Limits measure net lines
(additions minus deletions) and are enforced independently. This ExecPlan file
is excluded from every count. `Cargo.lock` and `tests/snapshots/*.snap` are
generated and excluded from line counts, but both are reviewed.

Classification is by whole file. Code: `tests/**/*.rs` and
`tests/features/*.feature`. Configuration: `Cargo.toml` and `clippy.toml`.
Documentation: `docs/**` except `docs/execplans/**`.

```sh
git diff --numstat origin/main...HEAD -- 'tests/**/*.rs' 'tests/features/*.feature'
git diff --numstat origin/main...HEAD -- Cargo.toml clippy.toml
git diff --numstat origin/main...HEAD -- docs ':(exclude)docs/execplans'
git diff --name-only origin/main...HEAD -- . ':(exclude)docs/execplans' \
  ':(exclude)Cargo.lock' ':(exclude)tests/snapshots' | wc -l
```

- Files: more than 16 non-ExecPlan files, excluding `Cargo.lock` and
  snapshot files, stops the work.
- Code: more than 750 net lines stops the work. The estimate is 560: a gate
  test (about 120), its support module (about 140), capability tests (about
  170), a behavioural test with its feature file (about 130).
- Configuration: more than 45 net lines stops the work. The estimate is 30.
- Documentation: more than 420 net lines stops the work. The estimate is 320:
  the ADR (about 220), the developers' guide (about 60), the design (about 25),
  the indexes and the roadmap (about 15).
- Interface: any change under `src/`, or any public API, stops the work.
- Dependencies: only the development dependencies listed in
  `Interfaces and dependencies` are authorized. Any other crate, any production
  dependency, or any change to `rust-toolchain.toml` stops the work.
- Architecture: selecting a helper that persists data, any use of SSE, or any
  need to edit ADR 001 stops the work.
- Iterations: three failed attempts at the same gate stop the work.
- Time: a milestone exceeding four hours of active work, excluding compile
  queueing, stops the work.
- Ambiguity: an `EP-M0` result that contradicts a proposed disposition in
  Table 1 stops the work for an owner decision. It is not resolved silently.

Budget evidence: the only earlier plan, 1.1.1, set a zero-code tolerance and
three documents, and never revised a limit. It supplies no comparable code
budget. The estimates above come from the sizes of existing contract tests
(`tests/dependabot_contract.rs` and `tests/build_tools_support/mod.rs`, 278
lines) and of ADR 001 (80 lines, which omits sections this ADR needs).

## Risks

- Risk: upstream at the pinned commit does not compile under Mornington's
  older toolchain (`nightly-2026-11-06`; upstream uses `nightly-2026-12-02`).
  Severity: high. Likelihood: low. Mitigation: `EP-M0` question Q1 measures it
  first. If it fails, stop; merging the pending toolchain update is the owner's
  decision.
- Risk: `rstest-bdd` 0.6 is incompatible with the pinned `rstest` 0.26.1.
  Severity: medium. Likelihood: medium. Mitigation: Q2 measures it. A forced
  `rstest` bump is an owner decision, not an implied permission.
- Risk: the shared error envelope cannot express design §7 statuses `413` and
  `429` with `Retry-After`, or its `traceId` field conflicts with the design's
  "request ID". Severity: medium. Likelihood: high. Mitigation: Q4
  characterizes the behaviour; the ADR records the gap and the owner decides
  O4. The fallback keeps the error helper deferred.
- Risk: a later pin bump silently changes wire output. Severity: medium.
  Likelihood: medium. Mitigation: snapshot and status-table tests run on every
  bump, and the gate requires the ADR to change with the pin.
- Risk: the gate tests pass vacuously because Mornington has no `src/web/`
  module yet. Severity: medium. Likelihood: high. Mitigation: each scanner is a
  pure function exercised with violating fixtures; see `Verification plan`.
- Risk: an unreleased `0.1.0` crate changes shape upstream. Severity: low.
  Likelihood: high. Mitigation: the commit pin isolates Mornington; Dependabot
  does not move a `rev` pin, so every bump is deliberate.
- Risk: the new dependency tree introduces an advisory. Severity: medium.
  Likelihood: low. Mitigation: `make audit` is a milestone gate.

## Progress

- [x] (2026-12-25 02:13Z) Confirmed task, branch and base; surveyed the
  scaffold with CodeGraph and two Wyvern scouts; inspected upstream at
  `f535f24`; drafted this plan.
- [ ] Apply the expert design review; see `Revision note`.
- [ ] Plan approved by the owner (O1), with decisions O2 to O4.
- [ ] `EP-M0` feasibility probe answered Q1 to Q4 with a go or no-go.
- [ ] `EP-M1` selected helpers exercised at the pinned commit.
- [ ] `EP-M2` ADR 0002 recorded and the dependency gate enforced.
- [ ] `EP-M3` documentation and delivery closure; roadmap entry reconciled.

## Surprises & discoveries

- Observation: upstream pull request 92 is merged (commit `e1aedb4`,
  2026-09-21) but changed only seven documentation files. Evidence:
  `gh pr view 92 -R leynos/actix-v2a --json files`; upstream `docs/roadmap.md`
  phases 3 and 4 list every task (`3.1.1` to `4.2.2`) as unchecked at
  `f535f24`. Impact: scoped mutation, validation detail and correlation
  propagation are deferred, not selected.
- Observation: Mornington is a greeting scaffold. `src/lib.rs` exposes
  `greet()`; there are no ports, HTTP code, error types or Actix dependency.
  Evidence: CodeGraph symbol search and module summary at `405a906`. Impact:
  the "ports" in the roadmap wording are the design's planned ports (design §4,
  Table 3), and the mapping is recorded against those names.
- Observation: upstream's stored `IdempotencyRecord` keeps an HTTP response
  body snapshot and no actor or target scope. Evidence: upstream
  `src/idempotency/record.rs`. Impact: it conflicts with design §4.2 and with
  redaction, so it is rejected, not deferred.
- Observation: `make all` does not run `markdownlint`, `nixie` or `audit`.
  Evidence: `Makefile` `all` recipe. Impact: those are separate gates here.
- Observation: roadmap 1.1.1 is checked, yet its nested sub-item checkbox is
  unchecked and its plan header still reads `APPROVED`. Evidence:
  `docs/roadmap.md` lines 35 to 36; pull request 89 merged the deliverable.
  Impact: none on this task. The completed plan is historical and is left
  untouched; the discrepancy is reported to the owner.
- Observation: no upstream adoption issue exists for Mornington, unlike
  Wildside 505 and Corbusier 188. Evidence: issue searches on both
  repositories. Impact: owner action O5.

## Decision log

- D1. Decision: treat `actix_v2a` as a transport-edge library. Only modules
  under the planned `src/web/`, and tests named `tests/actix_v2a_*`, may name
  it. Nothing it computes is persisted or forms a record identity. Rationale:
  this mirrors the existing rule that only adapter modules name RouchDB types
  (design §3), keeps Actix types out of the domain, and makes "shared helpers
  do not replace atomic records" checkable. The rejected alternative, reusing
  `canonicalize_and_hash` for the stored request fingerprint, would couple a
  persisted format to an unreleased, unversioned upstream algorithm. It can be
  revisited when upstream task 3.1.1 ships versioned fingerprints. Date/Author:
  2026-12-25, planning agent; owner approval pending.
- D2. Decision: propose three selected helper groups (`CAP-KEY`, `CAP-ERR`,
  `CAP-TRACE`), defer everything upstream has not implemented, and reject the
  stored-record and SSE surfaces; see Table 1. Rationale: these are the only
  items in the roadmap's three categories that exist at `f535f24`. Selection
  remains a hypothesis until `EP-M1` passes. Date/Author: 2026-12-25, planning
  agent; owner approval pending.
- D3. Decision: add `actix_v2a` as a development dependency pinned by `rev`.
  Rationale: the roadmap requires exercising helpers "at the exact implemented
  revision", which needs compilation against that commit, while no production
  code uses it yet. A branch or tag reference was rejected because it does not
  identify one reviewed commit. Date/Author: 2026-12-25, planning agent.
- D4. Decision: no Verus proof and no Kani harness in this task.
  Rationale: the obligations are finite tables and file-agreement checks; see
  `Formal verification decision`. Date/Author: 2026-12-25, planning agent.
- D5. Decision: enforce the rejected set with Clippy's `disallowed-types` and
  `disallowed-methods`, and the module boundary with a source scan. Rationale:
  Clippy resolves definitions, so re-exports and aliases cannot evade it, but
  it cannot express "only in this module"; the scan can. The rejected
  alternative, a scan alone, is defeated by glob imports. If Q3 shows Clippy
  cannot see the items, fall back to the scan and record the residual gap.
  Date/Author: 2026-12-25, planning agent.
- D6. Decision: if `EP-M0` returns no-go, deliver the ADR with every helper
  deferred and add no dependency. Rationale: the roadmap allows deferred
  helpers to remain open, so the task still closes honestly without reuse.
  Date/Author: 2026-12-25, planning agent.

## Outcomes & retrospective

Not started. At completion, record which dispositions the evidence confirmed,
any gap between design §7 and the shared envelope, the final pin, and whether
D1 survived. Reconcile each discovery with the terms of reference, the design
and the ADR before setting the status to `COMPLETE`.

## Context and orientation

The inspected base is `origin/main` at `405a906`. Mornington is one Cargo
package (`mornington`, edition 2024, `publish = false`) with no `[workspace]`.
`src/lib.rs` and `src/main.rs` total 23 lines. `tests/` holds about 6,800 lines
of build-standard contract tests, which read repository files and assert pinned
values; `tests/dependabot_contract.rs` and `tests/build_tools_support/mod.rs`
show the convention this plan follows. `[dependencies]` is empty. Development
dependencies are `cap-std` 3.4.6, `include_dir` 0.7.4, `regex` 1.13.1, `rstest`
0.26.1, `tempfile` 3.27.0, `proptest` 1.12.0, `serde` 1 and `serde-saphyr` 2.
`rstest-bdd`, `googletest`, `pretty_assertions`, `insta` and `actix-web` are
absent. `clippy.toml` already carries a `disallowed-methods` list, and
`Cargo.toml` denies `disallowed_methods`. No `tools/kani` or `tools/verus`
directory exists, and the `Makefile` has no prover target.

Gate targets, verified in the `Makefile`: `make all` runs `check-fmt`, `lint`,
`typecheck`, `test`, `test-workflow-contracts` and `spelling` in order.
`make markdownlint` runs `markdownlint-cli2` and then `spelling`. `make nixie`
validates Mermaid diagrams. `make audit` runs `cargo audit`. `make fmt`
rewrites Rust, Python and Markdown formatting.

The upstream library was inspected at commit
`f535f24e5e7715eede6f31553e1a830cf0f6adde` (head of `main`, committed
2026-12-24). It is package `actix_v2a` version `0.1.0`, edition 2024,
`publish = false`, with no tags, no releases and no Cargo features. It depends
on `actix-web` 4, `serde`, `serde_json`, `sha2`, `uuid`, `utoipa` 6 and others.
Its public modules are `error`, `http`, `idempotency`, `openapi`, `pagination`
and `sse`. Its roadmap phases 3 ("Shared mutation contracts") and 4 ("Shared
HTTP integration helpers") are wholly unimplemented; upstream ADR 0002 is
"Accepted as a design boundary. Implementation remains outstanding", and
upstream ADRs 0003 and 0004 are "Proposed".

Table 1. Proposed disposition of each helper group at upstream `f535f24`.

| Identifier    | Upstream items                                                                                                              | Mornington need (design)                                  | Disposition | Reason or upstream task                                                                         |
| ------------- | --------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- | ----------- | ----------------------------------------------------------------------------------------------- |
| `CAP-KEY`     | `IDEMPOTENCY_KEY_HEADER`, `IdempotencyKey`, `extract_idempotency_key`, `map_idempotency_key_error`                          | Parse the client idempotency key at the HTTP edge (§4.2)  | Selected    | Implemented. Keys are UUIDs; a missing header is `Ok(None)`, so Mornington enforces "required". |
| `CAP-ERR`     | `Error`, `ErrorCode`, `ErrorValidationError`, `http::error::ApiResult`, `ResponseError for Error`, `From<actix_web::Error>` | Consistent error responses with a stable code (§7)        | Selected    | Implemented for `400`, `401`, `403`, `404`, `409`, `503`, `500`. Gaps: `413`, `429`.            |
| `CAP-TRACE`   | `TRACE_ID_HEADER`, `Error::try_with_trace_id`, `Error::trace_id`                                                            | Request identifier on error responses (§7)                | Selected    | Implemented on errors only. It is not request correlation.                                      |
| `CAP-SCOPE`   | Scoped identities, versioned fingerprints                                                                                   | Record identity from actor, operation, target, key (§4.2) | Deferred    | Upstream `3.1.1`. Mornington owns this in roadmap `1.2.2`.                                      |
| `CAP-RESERVE` | Reservation, completion, replay, recovery                                                                                   | Uncertain-commit reconciliation (§4.2)                    | Deferred    | Upstream `3.1.2`, `3.1.3`.                                                                      |
| `CAP-HARNESS` | Mutation conformance harness                                                                                                | Memory and durable fixture parity (ADR 001)               | Deferred    | Upstream `3.2.1`.                                                                               |
| `CAP-OUTCOME` | Required-key extraction, mutation HTTP outcomes, telemetry                                                                  | Retry-safe responses (§7)                                 | Deferred    | Upstream `3.2.2`, `3.2.3`.                                                                      |
| `CAP-DETAIL`  | Validation details, error and pagination conversion                                                                         | Safe explanations (§7)                                    | Deferred    | Upstream `4.1.1`, `4.1.2`.                                                                      |
| `CAP-CORR`    | Read-or-create correlation propagation                                                                                      | Request identifier on every response (§7)                 | Deferred    | Upstream `4.2.1`. Mornington owns interim propagation in `2.1.1`.                               |
| `CAP-HASH`    | `canonicalize_and_hash`, `PayloadHash`, `MutationType`                                                                      | Canonical request fingerprint (§4.2)                      | Deferred    | Implemented but unversioned and would be persisted; see D1.                                     |
| `CAP-RECORD`  | `IdempotencyRecord`, `ResponseSnapshot`, `IdempotencyLookupQuery`, `IdempotencyLookupResult`, `ReplayMetadata`              | None                                                      | Rejected    | Would replace atomic records and retain bodies past redaction.                                  |
| `CAP-SSE`     | Every item of `actix_v2a::sse`                                                                                              | None                                                      | Rejected    | Design §7.1 keeps long polling.                                                                 |
| `CAP-PAGE`    | `Cursor`, `PageParams`, `Paginated`, `PaginationLinks`                                                                      | Keyset pagination (§5.2)                                  | Deferred    | Outside this task's three categories; cursors are unprotected Base64.                           |
| `CAP-OPENAPI` | `ErrorSchema`, `ErrorCodeSchema`, `ReplayMetadataSchema`                                                                    | OpenAPI contract (§7)                                     | Deferred    | Follows the OpenAPI tooling choice in roadmap phase 2.                                          |

The required implementation revision for the selected groups is the commit the
implementer pins in `EP-M0`: `f535f24e5e7715eede6f31553e1a830cf0f6adde`, or the
then-current upstream `main` head if the implementer re-verifies Table 1
against it and records the new commit. No implementation revision exists for
any deferred group. Each stays open until upstream ships its task in a release
or reviewed commit and a later ADR amendment selects it with fresh evidence.

Dependent scope, to be stated in the ADR: roadmap `1.2.2` builds atomic
creation identities with Mornington-owned code and does not wait for upstream
phase 3. Roadmap `2.1.1` may promote `actix_v2a` to a production dependency for
the selected groups only.

Documents to read before implementing: `docs/terms-of-reference.md` §8.3 ("The
presence of upstream documentation is not integration evidence");
`docs/mornington-design.md` §§3, 4, 4.2, 7 and 7.1;
`docs/adrs/adr-0001-behavioural-storage-ports.md`;
`docs/documentation-style-guide.md` (ADR naming, sections and template);
`docs/developers-guide.md` ("Workflow pins and Dependabot"); `docs/polonius.md`;
`docs/reliable-testing-in-rust-via-dependency-injection.md`;
`docs/rust-testing-with-rstest-fixtures.md`; and
`docs/rust-doctest-dry-guide.md`. No borrow-sensitive code or doctest is
planned, so the last four are background only.

Skills to load when implementing: `rust-router` first, then `rust-unit-testing`
for fixtures and assertions, `arch-supply-chain` for the pin,
`arch-decision-records` for the ADR, `domain-web-services` for the Actix probe
service, `nextest` if a test needs configuration, and `en-gb-oxendict` for
prose. `kani` and `verus` were consulted for this plan and are not needed for
implementation (D4). Use the CodeGraph tools for code navigation.

## Conformance basis

Upstream artefacts, all at `405a906` unless stated:

- `docs/roadmap.md` item 1.1.2 (lines 44 to 53) and dependants 1.2.2, 2.1.1.
- `docs/terms-of-reference.md` §8.3 and success criterion G4 (§7).
- `docs/mornington-design.md` §§3, 4, 4.2, 7, 7.1.
- `docs/adrs/adr-0001-behavioural-storage-ports.md`.
- `docs/execplans/1-1-1-first-release-acceptance-envelope-and-decision-owners.md`
  lines 165 to 168, which assign the capability decision to this task.
- Upstream `actix-v2a` at `f535f24`: `docs/roadmap.md`,
  `docs/shared-mutation-contract-design.md`, ADRs 0002 to 0004, and `src/`.

No requirement identifiers exist upstream of this plan, so the following are
derived here.

- `REQ-adr`: an ADR records reuse and every explicitly deferred capability.
- `REQ-map`: each helper group maps to a planned Mornington port or module.
- `REQ-rev`: the ADR names the exact implemented commit for selected groups.
- `REQ-exercise`: each selected helper is exercised at that commit before
  reuse.
- `REQ-design-only`: a capability that exists only as upstream design is
  never recorded as selected.
- `REQ-atomic`: shared helpers do not replace atomic records.
- `REQ-longpoll`: shared helpers do not introduce SSE.
- `GAP-unrecorded`: no ADR, pin or evidence exists today.
- `GAP-wire`: the shared envelope may not cover design §7 fully.

```plaintext
REQ-adr, REQ-map, REQ-rev -> EP-M2 -> docs/adrs/adr-0002-...md + actix_v2a_gate::pin_agrees
REQ-exercise              -> EP-M1 -> tests/actix_v2a_capability.rs, tests/actix_v2a_adoption_bdd.rs
REQ-design-only           -> EP-M2 -> actix_v2a_gate::register_is_consistent
REQ-atomic, REQ-longpoll  -> EP-M2 -> actix_v2a_gate::rejected_items_are_disallowed + make lint
GAP-unrecorded            -> EP-M1, EP-M2
GAP-wire                  -> EP-M0 Q4 -> EP-M1 characterization tests -> ADR "Known risks"
```

## Verification plan

### Abstract model

Let `C` be the finite set of capability identifiers in Table 1. At a commit
`r`, upstream assigns each capability a status in
`{implemented, planned, absent}`. The ADR assigns each a disposition in
`{selected, deferred, rejected}`, with `S`, `D` and `X` the three resulting
sets. The repository has three statements of the pin: `m` in `Cargo.toml`, `l`
in `Cargo.lock`, and `a` in the ADR. `U` is the set of source files that name
`actix_v2a`, and `P` is the set of permitted paths.

Preconditions: the manifest declares `actix_v2a` exactly once. A malformed
manifest, lockfile or ADR is a test failure with a diagnostic, never a skip.

### Invariants and lemmas

- `INV-pin`: `m = l = a`, each a 40-character lowercase hexadecimal commit,
  and the manifest entry has `git` and `rev` but no `branch` or `tag`.
  Establishes `REQ-rev`.
- `INV-selected`: every capability in `S` is implemented at `m` and has at
  least one passing exercise. Establishes `REQ-exercise`, `REQ-design-only`.
- `INV-register`: the ADR's disposition table lists every identifier in `C`
  exactly once; each selected row cites an existing test file; each deferred
  row cites an upstream task number or a named Mornington decision. Establishes
  `REQ-adr`, `REQ-map`.
- `INV-rejected`: no item of `X` is nameable from Mornington code without a
  lint failure. Establishes `REQ-atomic`, `REQ-longpoll`.
- `INV-boundary`: `U ⊆ P`. Establishes D1.
- `L-key`: a missing header yields no key; one well-formed UUID yields that
  key; an empty, malformed, repeated or non-UTF-8 header yields an error that
  maps to status `400` with code `invalid_request`.
- `L-err`: each of the seven `ErrorCode` values produces its documented status
  and a JSON body with `code` and `message`; a server-side Actix error is
  redacted; a client-side Actix error keeps its status.
- `L-trace`: a valid trace identifier appears in both the body and the
  `trace-id` response header; an identifier with control characters is not
  emitted as a header; a blank identifier is refused.

### Axioms (trusted, not verified here)

- `AXIOM-cargo`: Cargo resolves a `rev` dependency to exactly that commit,
  records it in `Cargo.lock`, and checks the `version` key against the fetched
  manifest. Source: the Cargo Book, "Specifying dependencies from `git`
  repositories". Depends on it: `INV-pin`.
- `AXIOM-dependabot`: Dependabot does not move a commit `rev` pin; it updates
  only version-like tags. Source: `dependabot-core` Cargo update checker.
  Depends on it: the manual bump procedure.
- `AXIOM-upstream`: UUID parsing, SHA-256 and Actix's own response machinery
  are correct. Their internals are not re-tested.
- `AXIOM-actix-test`: `actix_web::test` drives the same service pipeline as a
  network listener for headers, status and body.
- `AXIOM-clippy`: Clippy resolves a configured path to its definition, so
  re-exported names are caught. Q3 checks this against the real crate.

### Methods per obligation

- Obligation: `INV-pin`. Method: parameterized `rstest` cases over a pure
  comparison function, then one test on the real files. Rationale: three
  strings and a finite set of malformations. Domain: agreeing triple; short
  commit; uppercase commit; `branch` present; `tag` present; lockfile differs;
  ADR differs; dependency missing. Artefact: `tests/actix_v2a_gate.rs` with
  `tests/actix_v2a_support/pin.rs`. Evidence: red before the ADR exists
  (`AdrRevisionMissing`), green after. Non-vacuity: seven fixture cases must
  each return their specific error variant.
- Obligation: `INV-selected`, `L-key`, `L-err`, `L-trace`. Method: `rstest`
  tables against the real crate, behavioural scenarios through an
  `actix_web::test` service, and one `insta` snapshot of envelope JSON.
  Rationale: finite, documented contracts at a third-party boundary; the
  roadmap demands execution, not proof. Domain: the header cases in `L-key`;
  all seven codes; trace identifier valid, invalid and absent; details present
  and absent; Actix errors with statuses `400`, `413`, `429`, `500`, `503`.
  Artefact: `tests/actix_v2a_capability.rs`, `tests/actix_v2a_adoption_bdd.rs`,
  `tests/features/actix_v2a_adoption.feature`. Evidence: red is a compile
  failure `E0432` (unresolved import `actix_v2a`) before the pin is added;
  green after. Non-vacuity: every test asserts a concrete status, header or
  body value, and unhappy cases outnumber happy ones; during `EP-M1`, alter one
  expected status, observe the failure, and revert.
- Obligation: `INV-register`. Method: parameterized test parsing the ADR
  table. Rationale: a finite table. Domain: the real ADR plus fixtures with a
  duplicated identifier, a missing identifier, a selected row without a test
  path, and a deferred row without a reference. Artefact:
  `tests/actix_v2a_support/register.rs`. Evidence: red before the ADR table
  exists. Non-vacuity: the four faulty fixtures are rejected by name.
- Obligation: `INV-rejected`. Method: Clippy configuration, a contract test
  that the configuration lists every rejected path, and a recorded seeded
  fault. Rationale: the compiler-aware lint is the proportionate tool. Domain:
  every type and function of `CAP-RECORD` and `CAP-SSE`. Artefact:
  `clippy.toml`, `tests/actix_v2a_gate.rs`. Evidence: with a temporary
  `let _ = actix_v2a::render_heartbeat_frame;` in the capability test,
  `make lint` must fail with `clippy::disallowed_methods`; revert, and record
  the transcript. Non-vacuity: the seeded fault. Residual gap: constants such as
  `LAST_EVENT_ID_HEADER` cannot be disallowed by Clippy; `INV-boundary`
  confines where they could appear.
- Obligation: `INV-boundary`. Method: pure scanner over `(path, contents)`
  pairs with `rstest` fixtures, then the real `src/` and `tests/` trees read
  through `cap_std`. Rationale: a path predicate over a finite tree. Domain:
  permitted `src/web/` file; forbidden `src/conversation/` file; a glob import;
  a mention in a comment (not a violation); the real tree. Artefact:
  `tests/actix_v2a_support/boundary.rs`. Non-vacuity: the forbidden fixture
  must be reported with its path, because the real tree has no `src/web/` yet
  and would otherwise prove nothing.

### Formal verification decision

Neither Verus nor Kani is warranted. This task introduces no executable
business logic: every obligation is a finite table or an agreement between
three files, which parameterized tests discharge completely. A proof would have
to restate the table. Property testing is also unnecessary, because no
obligation ranges over an open input space; D1 deliberately keeps the one
open-domain helper (`canonicalize_and_hash`) out of the selected set.

The decision does shape the design. Roadmap `1.2.2` will introduce the
contractual logic that deserves proof, and this ADR must not obstruct it. The
following theorem statements are recorded as unproved hypotheses for that task,
not as work here; no `assume`, `admit` or trusted body is to be written to make
them compile early.

- Model: a scope is a tuple `(actor, operation, target, key)` of byte
  strings; `encode` maps a scope to bytes; a stored record carries an identity
  and a fingerprint; `classify(stored, incoming)` returns `New`, `Replay` or
  `Mismatch`.
- `T-inject`: `encode` is injective for all scopes of any length, so distinct
  scopes never share a pre-digest encoding. This needs unbounded reasoning over
  sequences and is a Verus candidate.
- `T-classify`: equal identity and equal fingerprint give `Replay`; equal
  identity and unequal fingerprint give `Mismatch`; otherwise `New`. The three
  cases are total and mutually exclusive.
- `T-version`: an identity derived under one profile version never equals one
  derived under another.

Pressure test: `T-inject` requires Mornington to own a length-delimited
encoding. Reusing upstream's unscoped, unversioned hash would leave the theorem
about code Mornington does not control, which supports D1.

### Suggested BDD features

`rstest-bdd` is not yet configured; `EP-M1` adds it, subject to Q2. If Q2
fails, the same scenarios run as plain `rstest` tests through the same service,
and the owner decides whether to adopt the runner later. Proposed path:
`tests/features/actix_v2a_adoption.feature`, linked to `REQ-exercise` and
`EP-M1`.

```gherkin
Feature: Selected shared helpers behave as recorded at the pinned commit
  Scenario: A well-formed idempotency key reaches the handler
    Given a probe service that requires an idempotency key
    When a POST arrives with one Idempotency-Key header holding a UUID
    Then the response status is 200
    And the handler observed that UUID

  Scenario Outline: A defective idempotency key is refused
    Given a probe service that requires an idempotency key
    When a POST arrives with <header state>
    Then the response status is 400
    And the body code is "invalid_request"

    Examples:
      | header state                     |
      | no Idempotency-Key header        |
      | an empty Idempotency-Key header  |
      | a non-UUID Idempotency-Key value |
      | two Idempotency-Key headers      |

  Scenario: A conflict carries the trace identifier in body and header
    Given a probe handler that fails with a conflict and trace "req-123"
    When a POST arrives with a valid idempotency key
    Then the response status is 409
    And the body code is "conflict"
    And the "trace-id" header is "req-123"

  Scenario: An internal failure is redacted
    Given a probe handler that fails with an internal Actix error
    When a POST arrives with a valid idempotency key
    Then the response status is 500
    And the body message does not contain the internal detail
```

The "no header" example is refused by the probe handler's own check, because
upstream returns `Ok(None)`. That scenario documents that requiredness is
Mornington's policy, not the helper's.

## Plan of work

### `EP-M0` feasibility probe (prototype)

The probe resolves four questions before any file is committed. It runs in the
working tree and is either promoted into `EP-M1` (go) or reverted with
`git restore Cargo.toml Cargo.lock clippy.toml` and removal of the scratch test
(no-go).

- Q1: does `actix_v2a` at the chosen commit build as a development dependency
  under `nightly-2026-11-06` with the repository's flags? Add the manifest
  entry and run `make typecheck`. Record the `Cargo.lock` source line, the
  number of added packages, and `make audit`.
- Q2: do `rstest-bdd` and `rstest-bdd-macros` resolve beside `rstest` 0.26.1?
  Record the resolved versions.
- Q3: with `actix_v2a::IdempotencyRecord` in `disallowed-types` and
  `actix_v2a::render_heartbeat_frame` in `disallowed-methods`, does `make lint`
  reject a scratch test naming each through its re-export?
- Q4: what does `Error::from(actix_web::error::ErrorPayloadTooLarge("x"))`
  return for status and code, and likewise for `ErrorTooManyRequests`? Can a
  `Retry-After` header be attached through public API?

Go requires Q1 to pass. A Q2 failure selects the plain-`rstest` fallback. A Q3
failure selects the scan fallback in D5. Q4 never blocks; its answer is
recorded in the ADR. A Q1 failure triggers D6 and an owner escalation.

### `EP-M1` selected helpers exercised at the pinned commit

Assigned: `REQ-exercise`, `GAP-unrecorded`, `GAP-wire`, D2, D3.

Red: create `tests/actix_v2a_capability.rs`, `tests/actix_v2a_adoption_bdd.rs`
and `tests/features/actix_v2a_adoption.feature` first, and run the focused
command; it must fail with `E0432` for `actix_v2a`. Green: add the development
dependencies to `Cargo.toml`, refresh `Cargo.lock` with `cargo fetch` (the
lockfile gains the Git source), and rerun. Refactor: move the probe service
builder into `tests/actix_v2a_support/probe.rs` as an `rstest` fixture returning
`Result`, so both test files share it.

The probe service is test-only: one `POST /probe` route whose handler extracts
the key with `extract_idempotency_key`, refuses a missing key itself, and
returns either a small JSON success or an injected `actix_v2a::Error`. It
proves the helpers work inside a real Actix pipeline without adding a
Mornington route. Assertions use `googletest` matchers and `pretty_assertions`
for value comparison; the envelope variants are captured in one `insta`
snapshot with no nondeterministic fields.

### `EP-M2` ADR 0002 recorded and the dependency gate enforced

Assigned: `REQ-adr`, `REQ-map`, `REQ-rev`, `REQ-design-only`, `REQ-atomic`,
`REQ-longpoll`, D1, D5.

Red: add `tests/actix_v2a_gate.rs` and
`tests/actix_v2a_support/{mod,pin, register,boundary}.rs` with their fixture
cases, and run them; the real-file tests fail because the ADR is missing.
Green: write `docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md`
following the style-guide template (Status, Date, Context and problem
statement, Decision drivers, Requirements, Options considered, Decision
outcome, Goals and non-goals, Known risks and limitations, Outstanding
decisions, Architectural rationale), and add the rejected paths to
`clippy.toml` with `disallowed_types = "deny"` in `Cargo.toml`. Perform the
seeded fault for `INV-rejected` and record its transcript.

The ADR must contain: the disposition table with one row per identifier; a line
`Pinned revision: <40-hex>` that the gate reads; the boundary rule of D1; the
mapping of selected groups to the planned `web/` module and of deferred groups
to the ports in design Table 3; the measured Q4 gaps; the statement that 1.2.2
proceeds with Mornington-owned atomic records; the bump procedure; and the
outstanding owner decisions. Its status is `Proposed` until the owner accepts
it in review, then `Accepted` with the date.

### `EP-M3` documentation and delivery closure

Update `docs/mornington-design.md`: add a short paragraph to §3 naming the
boundary and linking the ADR, a sentence in §4.2 that shared helpers do not
supply record identity, and a sentence in §7 naming the selected envelope and
its measured gaps. Add a "Shared `actix-v2a` adoption boundary" section to
`docs/developers-guide.md` with the reuse policy (owner: `web/`; permitted call
sites; no parallel envelope implementation; rejected items) and the pin bump
procedure. Add the ADR to `docs/contents.md`. Correct the stale `docs/adr-*.md`
path in `docs/repository-layout.md` and list the new test files there.
`docs/users-guide.md` needs no change, because no user-visible behaviour
changes; state this in the pull request.

After the owner accepts the ADR, tick roadmap item 1.1.2 and its nested
sub-item in `docs/roadmap.md`, and change nothing else there. Run every gate,
complete `Outcomes & retrospective`, and set the status to `COMPLETE`.

## Milestones and plateaus

- `EP-M0`. Outcome: a recorded go or no-go; the tree is unchanged on no-go.
  Requirements: none discharged. Evidence: Q1 to Q4 transcripts in
  `Artefacts and notes`. Conformance: no dependency committed without a go.
  Recovery: `git restore` as above. Remaining: everything. Compatibility: none.
- `EP-M1`. Outcome: the pin exists and every selected helper has passing
  tests. Requirements: `REQ-exercise`. Evidence: the focused test command
  passes; `make all` and `make audit` pass. Conformance: `src/` untouched; only
  authorized development dependencies; no SSE item used. Recovery: revert the
  milestone commit; nothing else depends on it. Remaining: no ADR or gate yet,
  so the pin is not yet guarded. Compatibility: none.
- `EP-M2`. Outcome: the ADR records the boundary and the gate enforces it.
  Requirements: `REQ-adr`, `REQ-map`, `REQ-rev`, `REQ-design-only`,
  `REQ-atomic`, `REQ-longpoll`. Evidence: `actix_v2a_gate` passes; the seeded
  fault fails `make lint`; `make all`, `make markdownlint`, `make nixie` pass.
  Conformance: dispositions match Table 1 or a logged deviation; ADR 001
  untouched; trace links current. Recovery: revert the commit; `EP-M1` remains
  valid. Remaining: design and guide cross-references. Compatibility: none.
- `EP-M3`. Outcome: documentation agrees and the roadmap is reconciled.
  Requirements: all. Evidence: every gate passes; the pull request is ready.
  Conformance: no upstream document contradicts the ADR. Recovery: revert the
  documentation commit. Remaining: none. Compatibility: none.

## Concrete steps

Run from the repository root. Capture output without hiding exit codes.

```sh
set -o pipefail
branch=$(git branch --show-current)
log() { printf '/tmp/%s-mornington-%s.out' "$1" "$branch"; }
make check-build-tools 2>&1 | tee "$(log check-build-tools)"
```

Focused commands:

```plaintext
EP-M1 red:   cargo nextest run --test actix_v2a_capability --test actix_v2a_adoption_bdd
             -> error[E0432]: unresolved import `actix_v2a`
EP-M1 green: same command -> all tests pass
EP-M2 red:   cargo nextest run --test actix_v2a_gate
             -> fixture cases pass; real-file cases fail naming the missing ADR
EP-M2 green: same command -> all tests pass
Snapshots:   cargo insta test --review   (only if cargo-insta is installed;
             otherwise inspect tests/snapshots/*.snap.new and rename by hand)
```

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
`[build-limits] ... waiting for a compile slot` is queued, not hung. There is
no proof command, because no proof is planned. No host-only, container or
human-only check belongs to this task; live host and container qualification
remains with roadmap phases 1.2 and 1.3.

## Validation and acceptance

The work is accepted when all of the following are observed.

- `docs/adrs/adr-0002-shared-actix-v2a-adoption-boundary.md` exists, follows
  the style guide, and lists all fourteen identifiers with a disposition.
- The three focused test binaries (`actix_v2a_capability`,
  `actix_v2a_adoption_bdd` and `actix_v2a_gate`) pass under
  `cargo nextest run`, and each failed for the stated reason before its green
  step.
- Changing the `rev` in `Cargo.toml` by one character, without touching the
  ADR, makes `actix_v2a_gate` fail with a message naming both values.
- The seeded use of a rejected item makes `make lint` fail.
- `make all`, `make markdownlint`, `make nixie` and `make audit` exit `0`.
- `git diff --stat origin/main...HEAD -- src` is empty.
- The design links the ADR; the developers' guide documents the reuse policy
  and bump procedure; `docs/contents.md` indexes the ADR.
- The owner has accepted the ADR, after which the roadmap entry is ticked.

Decisions and actions reserved for the owner:

- O1: approve this plan, or request changes.
- O2: accept a Git `rev` dependency on an unreleased crate as an exception to
  the registry caret convention, or first tag a reviewed upstream revision.
- O3: accept UUID-only idempotency keys on the HTTP API and the CLI flag
  `--idempotency-key`.
- O4: accept the shared envelope (`code`, `message`, `traceId`, optional
  `details`) as Mornington's error wire contract despite the `413` and `429`
  gaps, or keep `CAP-ERR` and `CAP-TRACE` deferred.
- O5: open a Mornington adoption issue on `leynos/actix-v2a` naming the
  prerequisite upstream tasks, as exists for Wildside and Corbusier.
- O6: accept the ADR (`Proposed` to `Accepted`), mark the pull request ready,
  and merge.

## Idempotence and recovery

Every step is repeatable. `cargo fetch` with an unchanged manifest leaves
`Cargo.lock` unchanged. The gate tests read files and write nothing. Snapshot
review writes only under `tests/snapshots/`. The seeded fault is a temporary
edit reverted with `git restore`; confirm with `git status --short` that the
tree is clean afterwards. Each milestone is one or more commits that revert
cleanly in reverse order; no database, host or credential is involved. If
`/tmp` or the disk fills, stop and report.

## Artefacts and notes

Reconnaissance evidence obtained during planning (not implementation results):

```plaintext
upstream main head:   f535f24e5e7715eede6f31553e1a830cf0f6adde (2026-12-24)
upstream PR 92:       MERGED 2026-09-21, merge e1aedb4, 7 files, all under docs/
upstream tags:        none; releases: none; package actix_v2a 0.1.0, publish = false
upstream roadmap:     3.1.1-3.2.3 and 4.1.1-4.2.2 all "[ ]"
mornington base:      405a906; [dependencies] empty; src/ 23 lines
```

`EP-M0` transcripts, red and green evidence, and the seeded-fault transcript
are to be added here as they are produced.

## Interfaces and dependencies

No public interface is added. Test-only items, all under `tests/`:

```rust
// tests/actix_v2a_support/pin.rs
pub(crate) struct PinStatements<'a> {
    pub manifest: &'a str,
    pub lockfile: &'a str,
    pub adr: &'a str,
}
pub(crate) fn agreed_revision(statements: &PinStatements<'_>) -> Result<String, PinError>;

// tests/actix_v2a_support/register.rs
pub(crate) fn parse_register(adr: &str) -> Result<Vec<RegisterRow>, RegisterError>;

// tests/actix_v2a_support/boundary.rs
pub(crate) fn boundary_violations<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<&'a str>;
```

`PinError`, `RegisterError` are `thiserror`-free plain enums with `Debug`, one
variant per malformation, so tests match on the variant. Reuse policy: these
helpers serve the `actix_v2a` gate only and are not a general manifest parser;
`tests/build_standard_support` remains the owner of build-standard parsing.

Authorized development dependencies (caret requirements; exact resolved
versions recorded in `EP-M0`):

- `actix_v2a`, the subject of the task, declared with the `git` key set to
  `https://github.com/leynos/actix-v2a`, the `rev` key set to the 40-character
  commit, and `version = "0.1.0"`.
- `actix-web = "4"`: to build the probe service and header maps; it must
  unify with upstream's requirement.
- `serde_json = "1"`: to inspect response bodies.
- `rstest-bdd` and `rstest-bdd-macros` `0.6` (with
  `strict-compile-time-validation`): behavioural scenarios; subject to Q2.
- `googletest` and `pretty_assertions`: matcher and diff assertions requested
  for this work.
- `insta`: one snapshot of the multivariant envelope JSON, so a pin bump that
  alters wire output is visible in review.

Existing `rstest`, `regex`, `cap-std` and `include_dir` are reused for tables,
parsing and file access. `proptest`, `mockall`, `trybuild`, Kani and Verus are
not used.

Pin bump procedure, to be recorded in the developers' guide: change `rev`, run
`cargo fetch`, re-verify Table 1 against the new commit, update the ADR's
pinned revision and any changed disposition, review snapshot differences, and
run every gate. Dependabot will not propose this change.

## Revision note

- 2026-12-25: initial draft from reconnaissance at `405a906` and upstream
  `f535f24`.
