# Independent Minima owner validation/runtime review

5 November 2026. **No runtime blocker found** for SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` against
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Reviewed the exact two-commit diff,
complete surrounding owner/capability paths, target staging/host source and
existing results. This review changed no runtime or runner source and launched
no compiler, verifier, canister or benchmark.

## Source correctness and scope

The candidate changes one production method, `Root::validate`, and adds one local
test in `engine-minima/src/storage.rs`. Foreign-domain rejection still occurs
first, before borrowing authority. Comparing the complete u64 owner against
`owners.len() as u64` establishes that it fits the target's usize and lies inside
the same immutably borrowed vector before direct indexing. This is sound on the
supported 32/64-bit targets; there is no intervening mutation or await. Live-entry
and generation checks and their error strings are preserved.

This ordering matters because narrowing integer casts discard high bits; the
authoritative [Rust cast rules](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast)
support that conclusion. [Wasm64 target documentation](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html)
identifies its usize as eight bytes; the actual Wasm32 fixture independently
reports 32-bit usize. Native64 source reasoning is not a Wasm64 execution result.

`CollectionId::decode` accepts fixed-width u64 identity fields, so authority-local
bounds belong in this validator. Unchanged casts in `owner`, `retire_owner` and
`validate_block` use private canonical indices: creation uses checked vector
length/free-list entries; retirement comes from the owning Collection; Block
authority is privately constructed after allocation validates its owner. This
does not prove arbitrary corrupted retained authority valid, or justify bypassing
validation for decoded identities.

No layout or wire-format field changes. `MINIMA_POLICY` covers `storage.rs`, so
its source/interpretation digest changes; it must not be described as unchanged
Minima interpretation identity. Nyxus allocator policy inputs are unchanged.
The final native log independently sums to **483 passed, zero failed, one
ignored across 28 cohorts**, including the new test. Changed-file formatting
passed; the supplied workspace-format log has four unrelated pre-existing diffs.

## Matched target evidence

Final fully recorded harness source is
`a1167de9fe2c35226dcbceb3dc712a69b4c43a6b`. Its checkout SDK remains `409a7176`;
the candidate is explicitly evaluated from authenticated immutable Git blobs,
not misrepresented as that checkout's HEAD.

- Baseline: `20261105T203243Z-minima-target-baseline-2f515c89`, evaluated SDK `409a7176`.
- Candidate: `20261105T203246Z-minima-target-fixed-c72ab89d`, evaluated SDK `16bbcc1f`.

Read-only independent checks authenticated all recorded source files against
their factory commits, SDK trees/three blobs, exact reconstructed complete
selected items, staging and both compiled artifacts. Compiler/PocketIC/Node
bytes, dependency tree and exact typed work populations match. Both source
variants return native `31`; Node Wasm32 and PocketIC return the expected
baseline/candidate checks. Node's direct-Wasm imports stub the counter; the
instruction measurements below come from PocketIC's real System API.

| Completed validations | Baseline counter | Candidate counter | Delta |
| --- | --- | --- | --- |
| 0 | 211 | 211 | 0 |
| 1 | 285 | 286 | 1 |
| 1,024 | 71,895 | 72,919 | 1,024 |
| 4,096 | 286,935 | 291,031 | 4,096 |

Every returned completed count equals its input. The metered interval contains
the same valid-identity loop, assertion and loop accounting; root construction
and retirement are outside it. The observed increment is one counter unit per
validation in these artifacts. This is a Global-allocator metadata fixture,
not full Nyxus startup, physical allocation, retention/restoration, all Minima
operations, application latency or a Wasm64 performance qualification.

Preliminary `e0385148` runs `20261105T200347Z-...-7e01d7a1` and
`20261105T201000Z-...-0ff6b5e5` separately authenticate and give the same deltas.
They lack the later Node pin and retain their original identities. The earlier
checked-conversion candidate `cb64c92` is superseded; its +7 result is not the
final candidate's cost. The intermediate Node-pinned `e7844557` pair
`20261105T202654Z-...-cd4dd4be` / `20261105T202657Z-...-c62f1889` also agrees,
and retains that earlier host-gate scope.

## IC source and binary distinction

Primary sources retrieved 5 November 2026: the current
[IC System API specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#performance-counter)
defines counter zero per message execution and permits it in query context;
the declared memory width selects pointer-width System API signatures. Queries
discard their state changes, as described in the
[interface overview](https://docs.internetcomputer.org/references/ic-interface-spec/#nomenclature).
This supports the fixture's single-query measurement interpretation, not a
CPU-time, cycle-charge or replicated-update claim.

The current IC source audited at
[`620b81c4bf6c59aa1065fe7412afcaf49e51503e`](https://github.com/dfinity/ic/blob/620b81c4bf6c59aa1065fe7412afcaf49e51503e/rs/embedders/src/wasmtime_embedder/system_api.rs#L3367)
routes instruction counter requests to `message_instructions_executed`, which
accounts for the current message's slices. This is source research, not proof
that the measured binary was built from this revision.

The measured `/home/devbox/.local/bin/pocket-ic` is identified by SHA-256
`9930ca48c613a019fb8d9bda9ffb39c204907e9244ca960508a84eee9e9af1f4`.
Both artifacts use Rust `1.101.0-nightly (7df81381d 2026-10-14)` and Node
`v24.22.1`, with their exact executable hashes recorded and rechecked.

## Host gate and RRT decision

The final hardening records canonical Node/version/bytes, clears Node
injection/shared-cache variables, seals contained dependency symlink identities
and rejects incomplete or mistyped work populations. The review identified an
outer dependency-alias gap in the intermediate helper; `a1167de9` now rechecks
the actual lookup path against the recorded directory and full tree hash.
Its regression rejects retargeting even to an identical-content directory.
The final fresh pair was independently authenticated after that repair. The
integration owner's final 14 source/receipt tests pass in 20.330 seconds.

The [RRT workspace](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/Cargo.toml), chat/fourcans manifests and RRT lock
have no Minima package. Nyxus and the Hylix engine do not depend on Minima;
Minima depends on Nyxus in the other direction. Thus this exact candidate does
not change a reachable RRT/chat/Heavy16/Nyxus allocator path or its policy inputs.
Heavy16 is not needed to qualify this isolated Minima delta. No new RRT speed,
latency or byte-identical rebuilt-Wasm result is claimed by this source review.
