# Store vacant-slot free-list implementation

SDK base: `6b78ed3680314abff2bc7556d9c84885b22376a8`.
Branch: `kernel-prep/store-20261027`.
Worktree: `/srv/shared/code/newstack/playground/kernel-prep-20261027/worktrees/store`.
Implementation commit: `bd49fcbd027ee70c190ed9f32737ea8fb0c49fc4`.

This implements only the Store directory item in the authorized kernel-prep
campaign. The implementation agent ran no Cargo, rustc, builder or canister
commands. The root agent owns all build/cache leases and execution evidence.

## Representation and ordinary path

`PhysicalDirectory` now persists a `u32 free_head`. Zero means no vacant slot;
otherwise it is the vacant slot index plus one. A VACANT `Slot` reuses its
existing `pointer: usize` word for the next link. The existing `u32::MAX` slot
count bound makes the largest valid one-based link representable on wasm32 as
well as wasm64/native. There is no extra allocation per vacant slot and no
additional field in `Slot`.

Retirement validates the identity once, saves the full original Slot for typed
destruction, clears its parent, sets it VACANT and pushes it onto the list.
Creation checks global generation exhaustion first, then pops exactly one head
or appends a fully initialized live Slot. Pop replaces every field, including
the old contract, binding epoch and parent. Appending no longer writes an empty
Slot before overwriting it. Vacancy selection and head push/pop are constant
work; Vec growth on append retains its ordinary allocation/copy cost.

No directory walk, vacancy reconstruction, old-format fallback, schema registry
or migration path was added. The changed physical root participates in Store's
existing compiled directory certificate, and `backend.rs` participates in
`MODULE_POLICY`. Existing catalog admission therefore changes with this kernel
representation; application memory predecessor declarations cannot authorize
the previous directory.

## Safety and behavior review

- The checked global generation advance precedes free-head or Slot mutation.
  Exhaustion remains an ordinary registration error and the typed Box stays
  owned by `Scope::create` until it returns that error.
- Namespace, generation and vacancy checks still precede cell access. Even an
  old identity supplied with the replacement's exact address and binding epoch
  cannot access the replacement.
- Conversion retains its independent checked binding epoch. Free-list reuse
  resets that epoch to one under a fresh global generation and replaces both
  semantic and physical contracts.
- Root installation, child attachment, same-frame ownership tickets, deferred
  retirement, destructor registration and conversion code were not changed.
  `remove` returns the captured live pointer before reusing its directory word.
- Private free-list links get no new dynamic validation or normal-call sweep.
  They are maintained only by admitted Store insert/remove operations.
- Directory high-water capacity is still retained. This change removes lookup
  work; it does not compact or shrink the directory.

The campaign's read-only IC/architecture reviewer inspected the implementation,
failed-remove snapshots, cross-contract/epoch case and stress/model tests and
reported no source-level blocker. Compile, native behavior and actual-canister
qualification remain separate evidence owned by root.

## Focused tests added or strengthened

`src/tests/directory.rs` covers:

- Multiple non-prefix vacancies reused in actual retirement LIFO order, with
  surviving sibling/root data and native reopen checked.
- Stale, foreign, out-of-range and wrong-generation removals preserving the
  entire directory snapshot and subsequent reuse order.
- Stale references, including references forged with a replacement address and
  binding epoch, rejected after reuse.
- Leaf-to-Node reuse, a real owner-local Node conversion, retirement and
  Node-to-Leaf reuse, checking contract replacement and epoch reset through
  actual ownership APIs.
- 256 tail-retire/recreate cycles behind 0, 256 and 4,096 attached live siblings,
  with a fixed directory high-water and every prefix value checked afterward.
- 2,048 deterministic mixed create/replace/take/write/forgotten-orphan steps
  against a separate BTreeMap of expected attachments, identities and values.
  All retired bindings must remain stale and high-water stays bounded by the
  maximum simultaneously live modules, including an in-frame replacement.

The failed-registration test now attempts exhausted creation three times each
against an empty directory, a fully live directory and a directory with two
vacancies. It compares all directory metadata and Slot fields before/after and
uses a Drop-counted data fixture to verify typed rejected values are destroyed.
Snapshot helpers and comparison derives are test-only.

## Root-owned verification commands

Use the pinned environment and root's leased target/cache. Do not share a target
with another live build owner or rely on mtime-only reuse across worktrees.

```sh
source ver1/tools/env.sh
cargo fmt --manifest-path ver1/Cargo.toml --all -- --check
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version=1
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store --offline --locked
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-memory-abi --offline --locked
```

Repeat the campaign's focused integrated kernel cohort after combining the
independent changes. The native live-prefix test establishes behavior and
bounded retained slot count, not an IC instruction or page measurement. A
matched actual-call creation/churn probe should preserve the same live prefix
and logical work when comparing baseline/candidate.

Because the directory representation changed, actual matching-target lifecycle
qualification must install populated state, retire non-prefix modules to leave
multiple holes, reuse some holes, KEEP the same candidate contract, restore and
create/retire/reuse again. Check sibling data and stale identities across that
sequence. Exercise rejected source/kernel admission and late-trap rollback
separately. Native reopening of the same Store does not establish KEEP or IC
rollback.

## Integration documentation

Root was notified to update `docs/kernel.md` and `docs/initpath.md` when
integrating, as required by AGENTS. Keep those updates a current source map:
explain persisted vacancy reuse and avoid assigning measured creation costs
without a matching artifact/run. Historical audit evidence remains unchanged.

## Local non-build checks

`git diff --check` and staged `git diff --cached --check` passed. Own source
review found no scan left in insertion and no mutation before the global
exhaustion check. The isolated commit contains only `backend.rs`, `tests.rs` and
the new `tests/directory.rs`; the worktree is clean and source is frozen.

Root completed the formatting pass and a focused Store run before the isolated
commit. `../logs/store-native.log` records 59 passing tests across 20 unit tests,
5 binding tests, 7 catalog tests, 14 Hylix adapter tests and 13 compile-fail
doctests, with no failures or ignored tests. The log names all four new
directory tests, including cross-contract/epoch reuse and the attachment model,
and the strengthened failed-registration test. No runtime edits followed that
pass. The root-owned integrated suite will qualify the exact combined final
commit/artifact; actual-canister lifecycle and measurements are still separate.
