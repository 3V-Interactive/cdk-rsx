# What a pure Rechain decision makes easier to verify

A reducer can use its existing private storage and still expose a small
decision function to a verifier. In the council prototype both a tuple
projection and a custom projection over nested maps and sets matched the
original decision on all 13,601 modeled transitions. A deliberately broken
writer passed the decision check and failed the owner check. This distinction
matters when choosing what to test. The [matched Heavy16 comparison](../../../benchmarks/heavy16/bench-2026-12-16-rechain-pure.md)
measures the cost of copying a record and using a compact plan.

## Applying the findings

The experimental projection adapters and disposable apps were retired.
The [current API](../../../../cdk-rsx/crates/cdk-rsx-rechain/README.md#keep-the-decision-separate-from-the-write)
reads private data directly and carries an owned change through admission.
The measurements below retain their original source identities.

1. Keep authentication, cross-owner reads and workflow coordination in the
   thunk. Put authoritative inputs into the action. Recheck mutable facts
   after an await.
2. Read the owner's native collections in the decision function. Return
   the smallest plan that captures the intended write. Check the effect
   through independent selectors. The former `Value`, `Keys` and custom
   `Projection` variants below were controls for these experiments.
3. Put decision rules in a [TLA+ module](../../../../verification/docs/workstreams/app-kit.md)
   that both the protocol and [finite graph](../../../../verification/docs/workstreams/reducer-graph.md)
   can use. Run the real selector and dispatch when checking the whole owner.
   Read back independent fields, membership, owner links, the reply and the
   actual record. A shorter decision-only test is useful during development.
4. Keep project-specific proof drivers, storage implementations and optimization
   controls with the app. Export the SDK models to reuse their definitions
   in a different driver. Document any added premises or weaker coverage.

## What caught faults

These were disposable local apps. Each graph starts with a fixed initial
state and compares one replay prefix per projected state, with a separate
native action generator. It trusts the app's readback and replay code.
Counterexamples came from deliberately changed implementations.

| Prototype | Checked state and transitions | Fault exposed |
| --- | --- | --- |
| Council DAO | Direct, tuple and nested `Map<u8, Set<Principal>>` implementations agreed on 469 states × 29 actions. Each had 1,584 commits and 12,017 refusals. | Finalizing one motion cleared a vote in another. The custom variant changed only `apply`. |
| Payroll ledger | Four layouts matched 51 states × 19 actions each. There were 50 commits, 879 typed refusals and 40 capacity refusals. | A neighboring field changed from 99 to 100. An earlier index mutation preserved totals and replies but broke membership. |
| DEX | 251 states × 18 actions covered two directions, a three-block history and refusal order. There were 250 commits, 3,062 business refusals and 1,206 capacity refusals. | Crediting an extra token kept the reply and event intact. Rounding a dust sale up reduced the reserve product from 16,384 to 16,383. |
| Marketplace | The two-canister design explored 1,088 states. The native stock and sales owners matched 7 states × 18 actions. | A custom writer changed an unrelated stock row from 7 to 8. The comparison and an earlier installed client both caught it. The local Rust leg assumes payment confirmation. |

The DAO, DEX and marketplace were rerun with the final reducer sources.
The ledger used the guarded adapter first, then checked an app-defined
`HylixPlain` summary against the final source. Removing the marker failed
to compile. Implementing it asserts that copying and replacing the value
requires no retirement. The compiler cannot check that assertion.

An intentionally frozen account made a useful fifth test. Its only action
was a refusal, so every path led back to the initial state. The default
coverage check detected the lack of progress. With
`--min-states 1 --require-outcome refusal` the comparison checked the one
expected edge. Conversely, requiring a refusal from an infallible toggle
returned unresolved. A protocol can choose its own coverage requirements
without modifying the runner.

**The owner link matters.** A separate native control deliberately gave
a sibling reducer access to the parent. It replaced the child link after
preparation. The original child advanced to 4, the public route exposed 3
and history advanced to 1. The plan bound the original write correctly.
An app must preserve routing through dispatch and check the final selector.
Similarly a read guard over an outer record does not freeze shared cells.

## What comes from the SDK

The [Kani harness](../../../../verification/docs/workstreams/rechain-pure.md)
stages the SDK adapter and tuple projection from pinned Rust. Two independent
`RefCell` bindings stand in for Store. The native64 check had 332 successful
properties, zero failures, one unreachable library check and 11 of 11
satisfied covers. Changing the write target from the plan's owner to the
receiving wrapper failed exactly the redirect assertion. Real storage,
arbitrary custom projections, listeners and Wasm remain separate obligations.

The [Map and Set checks](../../../../verification/docs/workstreams/owner-collections.md)
covered 18 logical laws, 10 witnesses and 15 deliberate faults. Each engine
matched 55,296 native point cases and 4,608 real Rechain transfer requests
against independent logical rules, including 528 inverse dispatches per
engine. An inverse transfer can restore balances and membership while
changing an explicitly stored zero to an absent row. Check existence separately
when it matters. These results do not prove an arbitrary B-tree history.

Six installed payroll cases on Nyxus and Hylix checked a normal run, an
overlapping plan and a trap in the listener after writes. Both kinds of
trap preserved the balances, membership and original history. The next
valid transfer received sequence 1. Native tests never continued on a
trapped Store image. The generated road-closure example matched 96 decision
edges, detected an accepted duplicate and kept populated state across an
upgrade to the same image.

### Changing the app without changing the SDK

The [starter](../../../../cdk-rsx/crates/cdk-rsx-cli/templates/rechain/README.md.in)
added a tagged, optional detour. The application extended its action set
with missing, 128-byte and 129-byte detours. The same CLI matched 288
transitions over 4 states and 72 inputs, with 24 commits and 264 refusals.
Changing the length check to reject equality failed at 128. Counting Unicode
characters instead of UTF-8 bytes failed at 129. Reducing the input domain
left only three reachable states and violated the requested minimum of four.

The installed upgrade preserved the nine original records. Both clients
read all 64 records after filling the log and checked the final tip. An
additional scenario rejected a 129-byte detour without changing the number
or original bytes, then accepted a 128-byte detour with the maximum road
and reason lengths. The [builder](../../../../cdk-rsx/crates/cdk-rsx-cli/src/build.rs)
intentionally tracks 20 files from the predecessor when using `--upgrade-from`.
Nesting V2 output under V1 also included an unrelated 143-byte lock file.
Using sibling directories removed that file. Both layouts produced identical
prepared Wasm and generated clients, and the upgrade passed in both.

### Execution boundary

The IC source review used a local, modified reference checkout based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Its
`rs/embedders/src/wasm_executor.rs` lines 1168–1204 discard memory deltas on
failure. In `rs/execution_environment/src/execution/`, `common.rs` lines
1024–1079 apply successful state and `response.rs` lines 557–627 distinguish
callback and cleanup. A later trap cannot undo an earlier committed turn.
The local PocketIC 16.1.0 executable used in the installed tests had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The reference source does not identify that binary.

## Reproduce the maintained checks

Use the [root test environment](../../../../docs/testing.md), provisioned
Kani, TLC, Z3 and PocketIC. Run from a clean checkout with fresh outputs.

```sh
python3 -B tools/test.py run --suite verification --suite proof-audit
python3 -B tools/test.py run --suite tla --suite downstream
python3 -B verification/tools/rechain_pure.py all
```

The complete TLA+, downstream and static run with four component audits
passed 24 tasks. Both Rechain installed suites, the native CLI and Rechain
suites and the fuzz smoke checks passed. The smoke run exercised 34 targets
with 172 seeds and 2,176 generated cases. The installed expiry pilot rejected
a delayed transaction after receipt eviction, with no second effect. Its
separate retained-history control reproduced the duplicate without expiry.

The implementation was checked at unified commit
`c7f0a77d6aad710cf67ca87c64c4dd316c727c6b`, SDK tree
`e7f2d5ff84e526159fc5df27ca2721a58bf82164`, SDK contract inventory
`a933e37a468a3ffeb820d464bd53b746096c88a707de33663e19e2c3d0d345bd`.
The road example used local path dependencies with the pinned product
compiler. Its 454-entry source-before file had SHA-256
`f1bdb8d51b9dc2a16df2dfa7543a4b0918a36b3eb3c9b9a2a4a7772dda7e1352`.
The installed Wasm was
`fdf9c4a7bf3777ddc81c7f03fc59994564a96934e9a2845869e341c9b27274dc`.

The CLI coverage option and compact benchmark control were added at
`5dcd64e5790be4dd83a6a69f8c2756fbd04f3f48`, SDK tree
`44e6270ecc5c2f5fd3935a4568aaa002fb81ea58`. The Rechain implementation
and SDK contract inventory were unchanged. The run on this commit passed 253 tasks,
including 150 verification-tool checks, 85 source audits, eight TLA+ tasks,
five static checks, two native crate checks, the SDK and collection checks
and the registered Kani pair.

The tagged upgrade rehearsal used this second commit. The sibling builds
shared a 508-file SDK inventory with SHA-256
`e51ef8ba6427b27801c330f63cd4f18aa8ca6705cfc1bb470c1b925490729b7c`,
computed over the SDK inputs in each source-before file as in the
[benchmark](../../../benchmarks/heavy16/bench-2026-12-16-rechain-pure.md#source-and-reproduction).

| Version | Inputs | Source-before file SHA-256 | Prepared Wasm SHA-256 |
| --- | ---: | --- | --- |
| V1 | 531 | `47cd769d859cfc86ca1605a866c29565ec0d140ac5553fb465039054e01d9a04` | `0c37f7fae6c18366a6966fbf1cfa22f8b5cdddef80dc6d0d0eef0c753ccb7834` |
| V2 | 551 | `fbffc12efaec43fbf7f39ff3abd6035e0d50afd5007e2f8753cefbd928e4aafb` | `0c33de79678e789dce03bc8f311df826622f25cb613ba1cd383b4b3d3919a0ed` |

The disposable experiments started from
`5737dc437704ceff3cdbe000ccec9ba37979b0ee` with SDK tree
`e1ea02a47b4c940e7dd885d3b4bfaa5d64743d2a` plus development edits.
The final native comparisons used the SDK contract inventory above. The
following SHA-256 values each cover compact sorted JSON mapping relative
paths to file hashes, using manifests and product files from the app's
locked SDK path dependencies.

| SDK path inventory | Files | SHA-256 |
| --- | ---: | --- |
| Direct DAO | 139 | `c6d4060e5cd41837bf02f90ab4bdf8dfcd16d684197d63270a28ae51b8801cee` |
| Rechain DAO and marketplace | 256 | `34ed09d8aa2e5254edd1a4d4c0e68b23cc7acdcfa1919b00fad85aad676ae530` |
| DEX | 290 | `81213d0e0f00eae44263b558b2fbdfb7d9f8a695c21172fc54984881b4f43005` |

The six installed ledger trials predate the public marker and used a frozen
1,827-file SDK snapshot, SHA-256
`f6b6129f57786e41a40a282a2c77ee5e287e7fa6d1261ef7aa7131472f5b602d`
over sorted relative paths and file hashes. These trials describe prototype
behavior. They cannot qualify a new build or a deployed payment system.
