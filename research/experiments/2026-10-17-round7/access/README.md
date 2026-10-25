# Compact immutable descriptor admission

Baseline: `cf3cede10a7d253714afdfe66b6c6769ceaaffb4`, measured in
`2026-10-17-055802`. Status: selected after independent review, 115 passing native
executions and the 2,940-case one-trial standalone screen `2026-10-17-113939`.
Repeated combined performance and lifecycle qualification remain pending. Frozen
source, tests and measurement manifests are unchanged.

Read retains only `ResourceMeta`, placement, inbound reference count and reference
depth after the existing complete descriptor decode and validation. Its complete
ResourceId cache key and immutable Store borrow already prove identity on a hit;
a miss still performs all existing admission checks. Write and persisted layout
are unchanged. No API, payload cache, cache policy or lifetime rule is added.

Actual Wasm cache copies shrink from 280 to 112 bytes and emitted descriptor
BTree leaf allocation from 3,448 to 1,600 bytes. Helper frames also shrink, though
some cold paths gain a temporary copy. The standalone body counts are 1,841
improvements, 1,080 unchanged and 19 regressions; inner counts are 1,833, 1,080 and
27. All 27 body-or-inner regressions, including eight inner-only cases, remain
reported. No physical read or fixed IC tracking-region saving is claimed. The
full rationale, residual links and compiled evidence are in
[`2026-10-17-round7-access.md`](../../2026-10-17-collection-notes/2026-10-17-round7-access.md).

| Frozen input | SHA256 |
| --- | --- |
| `source.patch` | `f90fd23da7fca35271f8a51b0704d481c25a62ff0a1fe3ec20e37a37e96a1212` |
| `tests.patch` | `4e8a8a75a2618f088d720a73b90915e0ce5406b6c9330c25d2f1a8068610e503` |
| `tests/read_admission.rs` | `35459efcf4a988a1ced9010377576f421645d357091854c5feb30947a556e515` |

The focused test uses 70 resources to exercise the inline cache, BTree overflow
and bounded eviction. It preserves every retained fact and checks foreign Store
identities with matching local slot/serial, stale incarnations, different owners,
retirement, reclamation and descriptor reuse after reopen. Run
`cargo test -p cdk-rsx-store --test read_admission -- --nocapture` alongside the
existing Read, object, root-admission and lifecycle regressions.

`diagnostic.patch` is an optional, unexecuted native size-report overlay. It is
not part of the candidate or production test patch and must not enter a final
artifact. The actual ordinary Wasm comparison is the selected footprint evidence;
no extra diagnostic build is requested.
