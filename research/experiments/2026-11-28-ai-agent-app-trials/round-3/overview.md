# Round 3 application follow-ups

The six original agents each continued their app in a fresh ignored folder,
`playground/xx1-round3/` through `playground/xx6-round3/`. Earlier source and
artifacts were available as references and retained in their original folders.
Each lane records what it reused and which convention or maintained canister
informed its day-two work. [Wave review](../round-2/wave-review.md) ·
[Reference apps and conventions](../app-trials.md#reference-apps-and-conventions)

## Source and method

The frozen SDK, guides, and maintained reference files came from unified
commit `4c57b5943ff45130649d3e46429c7601939cbaa8`, SDK tree
`087b314d4f2d7a8b0a4a1b9f403a340497304803`. All 2,001 archived files matched
their Git blobs. PocketIC 16.1.0 had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
All lanes used pinned tooling, isolated Cargo targets and dependency caches,
and fresh artifact and result folders. The prior caches seeded dependencies.
These are returning agents continuing a known codebase. Any local timings
describe the run that produced them.

IC Wire 0.34.0 was the required application and peer protocol. The forum,
maintenance and archive exercises keep V1 generated clients available while
the V2 behavior changes. A rebuilt application and a preserved older client
give separate evidence for lifecycle and schema compatibility.
[Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

## Installed app checks

| App | Day-two result |
| --- | --- |
| Forum | V1 and V2 use the same versioned reply-ID rules. The largest legal post and reply fit exact caps of 2,124 and 2,013 bytes. Oversized text inside those caps gets a typed refusal. Valid frames one byte over the cap trap before argument copy, and later writes receive the expected IDs. Populated KEEP and both client directions passed. [Forum](xx1-forum.md) |
| Grants DAO | The host verified signed empty, populated, restored and new tips against the serving PocketIC subnet key and independently checked award bodies and parent links. A mismatched witness and a changed tip hash both failed verification. During a burst, the previous certified prefix stayed valid and the timer later published the exact newest award. [Grants DAO](xx2-grants-dao.md) |
| Marketplace | Normal and reconciled payments both reach one Takt `RecordSale` operation. Each case has one debit and one attempt. Paid status remains after Takt actually removes the execution snapshot. KEEP rejects unresolved payment and preserves the sale before and after expiry. [Marketplace](xx3-marketplace.md) |
| Maintenance desk | A single V1-to-V2 Hylix reindex adds the manager's bounded assignment/due queue. Exact ordering, cutoff and tie cursor passed. `SetNull` moves rows between assigned and unassigned ranges, `Restrict` still protects the property, and the old generated client still reads the tenant view. A second KEEP preserves the new index. [Maintenance](xx4-maintenance.md) |
| Tool library | A trapped update retires and reuses a shelf block and attempts to recycle an active slot. The original ticket, slot generation, availability, and all 196,608 stable bytes survive. Normal reuse rejects the stale ticket, and populated KEEP and fresh writes pass. Two fresh PocketIC sessions agreed. [Tool library](xx5-tool-library.md) |
| History archive | A deliberately late V2 restore trap leaves the original V1 module, all 196,608 stable bytes, and the partial upload at offset 65,536 intact. Valid V2 installs and the V1 client resumes and publishes the exact 262,144-byte replacement. [Archive](xx6-archive.md) |

## What to carry into agent guidance

- Keep the forum's declared byte cap and measured Rust allocation allowance
  together in the method example. The first 16 KiB allowance refused
  a near-2 KiB request. The passing pair used a 48 KiB allowance and checked
  exact maximum requests, a typed business refusal, and a distinct outer
  request-limit trap. Direct `ic-wire` 0.34.0 derives also worked through
  the installed V1/V2 paths. [Forum request budget](xx1-forum.md)
- Test the actual generated restore branch when an app adds a predecessor.
  Maintenance checked natively, then its first V2 wasm64 compilation failed
  to infer the default generic parameter on `v1::Memory::CONTRACT`. The
  maintained fixture's fully qualified
  `<v1::Memory as ModuleMemory>::CONTRACT` resolved it. [Maintenance authoring](xx4-maintenance.md)
- Give Takt authors a small example in which delivery and reconciliation
  converge on one local durable business write. In a lifetime test, read
  the raw workflow snapshot at expiry to distinguish deletion from a
  status view that filters expired results. [Marketplace recipe](xx3-marketplace.md)
- Use the shared Reactor IC controller for Rechain timers. Basic Rechain
  starts Reactor and registers Rechain on the same scheduler at install
  and restore. This DAO trial used an experimental local timer adapter
  to exercise deferred certification. It checks a signed prefix against
  its exact index until the latest tip is published. The canonical build
  also emitted opaque-byte lints for Rechain's certificate, witness
  and hash fields, which are described as `list<u8>`. A change to those
  public representations needs a client compatibility check. [Basic Rechain startup](../../../../tests/canisters/rrt-rechain-basic/src/lib.rs#L77) ·
  [DAO integration](xx2-grants-dao.md)
- A rollback probe needs an observable late write and both logical and
  physical checks. The Minima and Hylix tests verify actual state mutation
  before trapping, compare stable bytes after rejection, then perform
  normal writes and KEEP. [Minima trap](xx5-tool-library.md) ·
  [Hylix restore trap](xx6-archive.md)

## Separate build-root control

Moving only Cargo's home and target paths changed the compiler identity in
two builds with identical source inventories, Wire descriptors and ordered
logical remap destinations. Same-artifact KEEP passed. KEEP across those
build roots rejected in both directions and preserved all 33 Quickstart
scores and write access. [Build-root control](build-roots.md)

The follow-up covers the maintained Reactor path, bounded requests, Wasm
restore, cross-root qualification and the certificate byte fields.
[Fixes and qualification](handling/overview.md)
