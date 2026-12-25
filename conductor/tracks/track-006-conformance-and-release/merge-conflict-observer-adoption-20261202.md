# Source-only merge-conflict observer proposal

## Scope and task state

- [~] 006-MC01: prepare the additive read-only caller and local evidence.
- [ ] Complete final native checks, existing integration coordination and receiving-run verification before task or phase closure.

This proposal uses source `6e504d336121dcde91b0ae4f43cd2241e277cada`, tree
`0cfe96e9363a41beededc3bfaa37afd99c41cab9`, on `main`. It adds only
`.github/workflows/merge-conflict-reconcile.yml` and this record.
The other-open-PR cohort is the retained census classification, not a fresh
claim that every pull request is conflict-free.

The existing integrator owns CI, shared interfaces, root manifests, lockfile and registry. This is a scoped shared-CI proposal for that integrator under Track006 qualification infrastructure (M01/M18/M25); it does not start or complete a native qualification phase. Track005 PR #25 retains the overlay-proof workflow and persistence paths. PR #26 retains dependency/pre-commit configuration. No existing plan, metadata, registry or phase status is changed.

## Fixed execution boundary

Both the reusable workflow reference and `standards_revision` input select
`edithatogo/repository-standards@815472862ddc38564816363f1d7d98a9a83306dd`. The exact reusable workflow is
`.github/workflows/reusable-merge-conflict-reconcile.yml`, Git blob
`8f05c4e0f48445c1c45da0027a9f3541a2dd49f2`, SHA-256
`6d88a693cd681cbe03b426679deb68c1b780948c87e8467931eca636a46c90a4`.

The caller grants `contents: read` and `pull-requests: read`, has no local steps
or checkout, and inherits no secrets. The shared job checks out only the pinned
central source without persisted credentials. It can acquire bounded public
Git objects and construct up to two isolated proposals per invocation; it has
an actual 12-minute timeout. It does not execute this repository's application
or scientific/runtime code. Remote branch/PR writes, merges, model execution,
automatic acceptance and computer-wide installation are not authorized.

PR events, default-branch pushes, eligible workflow events, a daily check and
manual invocation wake reconciliation. The self-loop guard excludes the three
central reconciliation names; serial GitHub concurrency may coalesce pending
events. No per-event delivery guarantee is inferred.

## Local qualification and ownership

Complete current file lists were checked for #25 (`8cc13e36b3ba`), #26 (`74cfb1bc5935`).
None contains either proposed path. The explicit broader owner described above
still controls integration; this file does not claim that role or change it.

The caller passes actionlint 1.7.12 and Zizmor 1.31.1 in offline pedantic mode,
exact canonical source/boundary comparison, and whitespace validation. The same
phase2 source qualification retained 16 negative controls covering mutable or
unknown pins, mismatched source input, write permissions, inherited secrets,
local execution, timeout, concurrency, self-loop/branch guards, duplicate YAML
keys and the shared checkout. The source's 12-minute bound was verified directly.

The unchanged check_contracts.py passed before and after this addition: compiled declarations, package namespace, links, phase/profile DAG, core boundaries and the actual pinned Conductor checkout. The pinned official protocol is 7a5c560a4fdf5297be58594cc37527eb12790272. This is partial Gate G evidence only.

The contract check used CPython 3.15.2; canonical YAML checks used PyYAML 6.0.3.
This is scoped workflow qualification, not a full installed application or
cross-platform acceptance result. Existing test code and thresholds are unchanged.

## Remaining acceptance and rollback

Full Gate G remains mandatory on the final proposed tree: cargo fmt --all -- --check; cargo check --workspace --locked; cargo test --workspace --locked; cargo clippy --workspace --all-targets --locked -- -D warnings; python3 scripts/check_contracts.py. Cargo/rustc are unavailable in this preparation environment, so the four Rust commands are unexecuted and task completion remains blocked. The Python contract check is only one part of G. Genuine native-image, macOS/Windows/Linux profile, worker isolation and write-authority requirements retain their existing owners and are not established by this observer.

- [ ] Recheck the final published head, current base and exact path ownership.
- [ ] Complete the applicable native and protected checks through normal PR integration.
- [ ] Observe the receiving-default-branch workflow before declaring deployment complete.

Rollback removes only the new caller. No application data, source-adapter
cutover, native filesystem profile, archive state or external service setting
is changed by this proposal.

## Applicable context

- [AGENTS.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/AGENTS.md)
- [REQUIREMENTS.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/REQUIREMENTS.md)
- [DESIGN.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/DESIGN.md)
- [conductor/index.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/conductor/index.md)
- [conductor/workflow.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/conductor/workflow.md)
- [conductor/delivery-plan.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/conductor/delivery-plan.md)
- [conductor/tracks/track-006-conformance-and-release/spec.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/conductor/tracks/track-006-conformance-and-release/spec.md)
- [conductor/tracks/track-006-conformance-and-release/plan.md](https://github.com/edithatogo/dioryx/blob/6e504d336121dcde91b0ae4f43cd2241e277cada/conductor/tracks/track-006-conformance-and-release/plan.md)
