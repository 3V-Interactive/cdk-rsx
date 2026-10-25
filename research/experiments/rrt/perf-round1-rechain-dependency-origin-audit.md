# Retrospective Rechain dependency-origin audit

This read-only audit follows the independently established
[stale derive artifact](perf-round1-sdk-stale-derive-independent-audit.md).
It checks the 139.736-second Rechain canonical build qualified at `6b4312cb`.
No rebuild or production change was performed while the checksum fix is pending.

## Recorded facts

The qualification driver explicitly selects
`rrt/tmp/perf-round1/targets/rechain`, the same lane target recorded by its
predecessor's handoff. It does not select the shared `sdk-cache-test-target`
where the stale integrated derive was found. The session used that target for
this worktree; there is no observed evidence of another worktree writing it.
This is an operational isolation fact, not a filesystem-enforced exclusion or
proof of every historical writer.

The cached release derive's `.d` lists absolute input paths under
`worktrees/rechain/ver1/crates/cdk-rsx-store-derive`. Native and Wasm release
Store dep-info likewise names the Rechain worktree. Both debug derive variants
name that same source directory. None names the `ranked-edges` worktree observed
in the unrelated failing integration. All audited Store fingerprints select
the derive dependency; their feature set is `default, derive, principal`.

`git diff 59e3bfa1..6b4312cb -- ver1` is empty. SDK and derive source did not
change between the lane's base and its qualified application/parity source.
The release derive was last modified at 22:28:19 UTC, before the final reused
build; its ELF compiler comment matches the pinned nightly. These observations
are consistent with reuse of this lane's own earlier compilation.

| Cached release artifact | SHA-256 |
|---|---|
| Derive `c9f91b7d4400c87c` | `20257e4b091bc7c945861104fdae252130944d3a6e641a63647fa9e5651dfe3a` |
| Native Store `6dca386a91c1947b` rlib | `57cab22134ca8fcd5e14490b85337fc2d5bab23ba3276e8c38aca58c199b219d` |
| Wasm Store `1761887669db8d36` rlib | `36ffe7edf29a7378c03e30418a27bb5016c5f5177e4c5e35a872fd5721f2bd0b` |

The [audit and metadata](qualification/perf-round1-rechain-dependency-audit/audit.json)
preserve full artifact hashes, recorded input paths, Cargo fingerprints and
compressed dep-info, including the debug derive variants. No cache artifact was
deleted, replaced or rebuilt during this inspection.

## What remains uncertain

Every inspected Cargo fingerprint still uses mtime freshness. The release
derive has no DWARF debug sections, so there is no independent compilation
directory evidence inside that ELF. Dep-info and its source paths are compiler
metadata, not a content-hash attestation tying the complete historical source
to this executable. Even a dedicated target cannot retrospectively prove that
an older incompatible artifact was never introduced or reused.

The qualification's 441-file source guard establishes that its recorded source
snapshot stayed fixed. Its artifact hashes establish exactly which canonical
Wasms the actual IC suites ran. Neither fact alone proves the source identity
of every cached compiled dependency. This audit found no mismatch and no SDK
source transition in the lane, but cannot upgrade those observations into a
checksum-qualified compiled-source guarantee. The actual IC behavior results
remain observations of the recorded Wasms; source attribution carries this
explicit limit until the fixed build process or a clean rebuild establishes
it. Rebuilding was deliberately deferred to the integration owner after the
SDK checksum fix becomes available.
