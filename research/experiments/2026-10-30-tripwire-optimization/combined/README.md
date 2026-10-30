# Provisional combined Tripwire candidate — 30 October 2026

The proper sparse factory worktree is
`/srv/shared/code/newstack/playground/tripwire-opt-20261030/combined`, at
`9c58a3e8339656e9016a00bb55665a6a255290e6`. Its real nested SDK worktree is at
`5f59c5b6d464869ff4b0b7f900ed3320c77f2e00`. Both Git roots were verified before
checkout/edit operations. The factory copies the control's exact sparse
patterns, keeping required workspace/configuration/build inputs without copying
the full research archive. SDK source is checked out locally; only compiler and
dependency caches are symlinked.

| Component | Source |
| --- | --- |
| Factory baseline | `4287cf9c7680e91be74684c70c40682d68f9fc65` |
| Selected compact transport | `a12169723a693b501cddffd4295ed4ce266c2cb9` |
| Provisional normalized ingress | `1fb8676b0678c05395c0bd565d8f09b6a1f98022` |
| Selected checked slice copier | `fa4477a44f7fcede7c7ca6b6d27b2b714ef02ec7` |
| Generic stack helper | `110c5c84711fb1c7c97e801d65359cb303ea2d93` |
| Composed SDK (helper on selected copier) | `5f59c5b6d464869ff4b0b7f900ed3320c77f2e00` |

The factory cherry-picks encoding and ingress, then replaces the application
`AdmissionReply` owner with the generic SDK `StackEncoded<10>`. Both the endpoint
and response helper return that carrier. The same `AdmissionPacketArgs` now
uses `encode_stack::<10>()`; no application buffer type remains. The composition
also removes unnecessary braces around the existing reply profile expression.
Its committed gitlink records the complete composed SDK pin.

The compact transport's three source/test files match the selected encoding
candidate exactly. The admission rules and ingress differential tests match the
standalone ingress candidate exactly. Request normalization, source/error order,
full external Nat domain, owner `Busy`/capacity rules, canonical receipt bytes
and problem tags retain their reviewed behavior. The 64 KiB retained chunk
policy remains; the rejected 4,048-byte experiment is excluded. Source proofs
are in [the composition receipt](source-composition.json),
[the minimal application adaptation](application-adaptation.patch) and
[the SDK patch over the selected copier](sdk-composition.patch).

Independent [composition review](../review/combined-source-review.json) passes.
The [actual composed native gate](native-summary.json) passes 169
tests/doctests: 107 SDK Tripwire/derive, 44 Fourcans Tripwire and 18 Fourcans Wire.
This includes all eight ingress differential/owner cases, the 75-recipe frozen
producer corpus, all seven graphs and composed history/replay/root-rebind tests.
The existing corpus-printing test is the only ignored test; the actual frozen
comparison passes. No failure or source correction occurred. Full locked/offline
metadata resolves 31 SDK and 41 RRT local packages beneath the intended root.
All 1,027 checked RRT/SDK source and configuration hashes remain unchanged; both
Git roots remain clean. [Source hashes](native-source-before.json) and separate
[SDK](native-sdk.log), [Tripwire](native-tripwire.log) and [Wire](native-wire.log)
logs preserve the gate.

Commands used while holding the parent's exclusive target lease:

```sh
export CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target
export TMPDIR=/dev/shm/tripwire-opt-20261030-combined-native
source /srv/shared/code/newstack/tools/env.sh
cargo metadata --manifest-path cdk-rsx/ver1/Cargo.toml --offline --locked --format-version=1
cargo metadata --manifest-path rrt/Cargo.toml --offline --locked --format-version=1
cargo test --manifest-path cdk-rsx/ver1/Cargo.toml -p cdk-rsx-tripwire -p cdk-rsx-tripwire-derive --offline --locked
cargo test --manifest-path rrt/Cargo.toml -p rrt-fourcans-canister --features tripwire-workload --offline --locked
cargo test --manifest-path rrt/Cargo.toml -p rrt-fourcans-canister --offline --locked
```

The target lease was released immediately after final source verification. The
parent owns canonical building, complete Heavy16 instructions/cycles/work and
recovery qualification on the actual composition. This provisional source does
not inherit its components' artifact measurements. All standalone candidates
remain frozen.
