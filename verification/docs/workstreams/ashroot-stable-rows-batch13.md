# Ashroot stable row ownership: batch 13 I

Source baseline: factory `a2f73e0be31653cbd35696ab50a78641a305f41a`; SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane changes verification
source only. The runtime-fix counter remains **2**.

The new conditional contract executes the actual Hylix RowStorage `get`, `put`
and `remove`, default RowStorage `edit_with`/`remove_with`, WriteMode checks,
actual Hylix public Map `insert`/`remove` wrappers, retirement, and actual
Owners/Owned/ContextLoan, provider entry, WorkingFrame and TLS cleanup. This is
a stable carrier contract, distinct from B12's Nyxus Entry and emitted-owner
cuts. Primary keys specialize to u8 and row signatures to one checked Row.
An independently implemented inverse recovers each original function's bytes.
The unused Block codec policy leaf is zero; Block encoding/decoding is actual.
No production annotations or algorithm edits are added.

Three bounded proofs check:

- Replacement reads a separate decoded old snapshot, gives fallible preparation
  the old view and real incoming Owned, installs that exact owning descriptor,
  retires its displaced payload once, frames the independent neighbor, releases
  the actual source token and completes natural brand/provider/TLS cleanup.
- Insert-mode rejection precedes the callback; callback rejection propagates its
  exact error. Both dispose only the captured uninstalled actual Owned and keep
  the old and neighboring allocations, descriptors and initialized bytes.
- Approved removal retires the actual stored owner; refused removal preserves
  it. Both frame the neighbor, end real loans and retire resources once during
  later explicit cleanup.

Incoming bytes and scalar payloads cover all u8 values; approval/refusal is
symbolic. Each of three fresh identities comes from allocation of a separate
actual initialized Box byte inside actual pending `Owners::__produce`.
Descriptors are not used as fabricated ownership permission. The fixture's Row
has one owning Block, an inert pure byte codec and explicit HylixValue retirement;
ordinary decoded Row Drop has no resource effect. Actual ContextLoan code is
unaltered; one read-only loan-counter observer is proof-side only.

The lower Map contract is an exclusive two-key Option partition with a real
encode/decode snapshot producer and exact move/return of installed/displaced
Rows. It supplies `get`, `insert_in` and `remove_entry` semantics. The actual
public Map wrappers run above it. This is **not** a proof that packed Map
algorithms satisfy that law, an induction over arbitrary map sizes, nor a
Map/Arena/allocator/Store physical ownership composition. Keys are 0 and 1,
there are at most three byte allocations, unwind is 4 and the ordinary Kani
safety checks remain enabled. The per-harness cap is 90 seconds.

A designated negative calls the byte-identical replacement helper and falsely
claims that decoded snapshot Drop retired the actual old owner. Admission
requires only that precise property to fail. Separate resealed source controls
remove actual displaced retirement and change the concrete key signature;
canonical source and the independent signature inverse must reject them.
The source-authored assertion/cover inventory includes called fixture helpers;
omission, unreachability, changed locations and resealed scope/profile/result
claims have runner unit controls. Generated logs and source copies are ignored.

Native qualification separately rebuilds three existing complete Hylix tests:
nested noncloneable owning-row refusal/replacement/removal and final destruction;
primary-key boundary/range neighbor preservation; and owning-table clear/reuse.
These use actual packed Map/Arena/Store and generated OwnedRecord code. They
are finite integration evidence, not the missing physical Map formal bridge.
A native copy of the same selected adapter source runs five finite positive
histories plus forced lower insert failure after callback approval. The actual
Map wrapper must panic with the original engine error, never return approved
output, skip normal publication and quarantine further entry. This is a caught
native fatal-boundary witness, **not rollback** or safe reuse of a partial image.

The default RowStorage callbacks exercised here are genuine library methods;
the common Hylix Database path uses separate read/preflight and commit. No
primary/index correspondence theorem, whole Database gate, projection/callback
purity certification, arbitrary owning codec/derive, backend/provider
restoration, Wasm hot TLS or installed IC theorem follows. Physical storage,
allocator and packed-map laws, pure certified codecs/projections, valid module
access and IC trap rollback remain explicit composition premises. Ordinary
returned Store errors may finish writes. Migration remains one synchronous DTS
upgrade; this work adds no journal, continuation message or denial mode.

Reproduce with `python3 verification/tools/ashroot_stable_rows.py all`; audit
an original output with `audit --output PATH --seal-sha256 SHA`. Qualification
must run from a clean committed producer with provisioned private tools and
caches. Original ignored outputs stay available for independent integration
review; generated records are not committed as evidence.

## Reviewed original cohort

Qualified producer `9161141b770a3b2354a368abb88d326be4998cda`, SDK unchanged
at the pin above. Root independently reconsumed all seven artifacts: canonical
source and inverse projections, complete independent obligations, source/stage/
tool/profile/environment/command/process records and native compiler/dependency/
executable identities. A second read-only source reviewer found no material
scope or fixture correction. Neither review performed new proof/native execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `body-8b343a16` | Resealed displaced-retirement mutation rejected | `b0f93b7aae68eeed50d380bffeb6a9abfa225c544ed4945e5e35b9e8c83d3a66` |
| `erasure-f6cf4531` | Independent key-signature inverse rejects mismatch | `68a8be13986142bad0eedeb091ae1ca14b9d6ce03a3ea5a822bc02168a26e6b5` |
| `replace-a0041d4b` | All replacement ownership checks pass | `fe60630d3ce142252e18cb9cd40835bef8c98c38530cf178af3b0d757db791b1` |
| `refusal-1e181949` | Insert/callback refusal frames stored owners | `410da8b157b63912bb2941d77078ae43afde30ba52c88832af86aa102d26bf78` |
| `remove-e28ad65c` | Approved/refused removal checks pass | `d601c6987b1fa0b5a70b51c6661e3c64a8ccf99503c8852eca4a1697dc4fce0b` |
| `snapshot-negative-ae0be1c3` | Only false snapshot-retirement claim fails | `140fb5f980201f7eb10bceda1b29b848a8b97c134211e4512a28768da75fdc09` |
| `native-ea229f26` | Three actual Hylix integrations, five selected ownership histories and fatal-boundary witness pass | `999e8ef40844d12b6521330f109d791c40dc1d69ab755d3da9620b7b70e92c51` |

Original directories have prefix `verification/tmp/ashroot-stable-rows-` under
`playground/verification-20261107-13/i-adapters/`. Original map
`verification/tmp/ashroot-stable-rows-originals.json` has SHA-256
`5ced83c811ee26df1b3acbccebb6b08e69bd41eb8287fc5abe9d7889152b3d3d`.
The positive inventory has 25 assertions/five reached covers across three
callers. Original times were 10.797/9.005/7.755 seconds; the negative took
10.873 seconds. These are bounded proof timings, not runtime costs. Ten focused
and 21 generated-owner admission tests passed. Actual packed-map/physical
ownership/full-DB refinement remains open. Reviewed output is removed during
worktree cleanup; authored source, configurations, locks and notes remain.
