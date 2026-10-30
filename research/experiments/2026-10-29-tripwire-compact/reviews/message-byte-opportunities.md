# Remaining Tripwire bytes — 29 October 2026

This read-only analysis uses frozen Stage B factory `f756fca5`, SDK `4847007f`,
the [cost comparison](stage-b-comparison.json) and
[exact archived source](../evidence/b/reactor_cell.source-archive.json.gz).
Projections below are hypotheses for fresh contracts, not measured savings.
No build or source mutation was performed for this analysis.

Measured peer requests including method names are 48,324,028 Tripwire bytes
versus 19,740,758 Wire bytes: a 28,583,270-byte difference. Excluding method
names, the arguments occupy 48,287,608 versus 19,704,248 bytes. Different call
counts account for the 90-byte difference between these two comparisons.

The recorded workload sends 178,800 Requests, 178,800 Replies, 1200 Notify and
1200 Event frames. Requests expire 23 hours after admission; the successful
29.4-second model run does not exercise Expired rows. Applying the frozen
[compiled row layouts](../../../../rrt/crates/cdk-rsx-reactor/src/transport/tripwire/rows.rs)
gives this source-derived accounting:

| Row component | Bytes |
| --- | ---: |
| Two padded principals on Request/Notify | 10,800,000 |
| Payload offset/length pairs | 7,190,400 |
| Common sequence, required reader and kind | 4,680,000 |
| Request/Reply/Event completion IDs | 2,870,400 |
| Request expiry flag and timestamp | 1,609,200 |
| Total fixed rows | **27,150,000** |

The fixed rows alone exceed Wire's complete peer arguments. The other
21,137,608 Tripwire argument bytes include actual payloads and batch/segment
headers. This is not an independent raw-packet field enumeration; the measured
traffic totals and frame counts are exact, while the field breakdown follows
the frozen successful workload's schemas.

1. **Keep real principals without padding.** Two checked one-byte lengths and
   exact principal tails preserve all lengths 0..29, including the empty
   management principal. This workload's caller is the two-byte host owner and
   issuers are ten-byte canister IDs, projecting 46 fewer bytes per business
   frame, or **8,280,000 outer bytes**. Preserve both identities and their exact
   bytes; do not infer caller or issuer from the peer. A minimum fixed prefix,
   both length bounds, checked total row length and exact source slice must be
   proved before access/admission. A bounded tail still permits constant-time
   field access and a forward row iterator without an index. If a design adds
   u32 boundaries instead, subtract that new overhead from the projection.
2. **Transmit cumulative payload ends once.** The current encoder appends every
   payload field consecutively, yet transmits both its offset and length. One
   u32 end per field projects **3,595,200 fewer bytes**, plus at most one final
   implicit end per batch. Preserve start <= end <= data length before any
   admission, valid empty fields and exact final-tail behavior. Cache at most
   three segment starts during the existing validation scan so priority sorting
   does not lose original data positions. Keep the forward iterator and lazy
   final copies; do not introduce per-frame indexes or owned reconstruction.
3. **Represent absent reply metrics without their two u64 values.** Normal
   telemetry is disabled, but both output schemas send 16 zero metric bytes
   anyway: **2,860,800 bytes over 178,800 replies**. Keep Some metrics over the
   complete u64 domain and reject invalid discriminants/truncated forms. Output
   caller padding is another projected **4,827,600 bytes** before any new
   boundaries. Preserve caller checks and the existing successful reply readers
   that inspect retained Nat magnitudes without constructing owned Nats.

These changes may also reduce fixed-header reads, zero-fill work, output copies
and retained payload bytes, but instruction effects require matched actual runs.
The estimates cannot simply be added when a combined design introduces new
boundary bytes. The relevant implementation is the
[row encoder/retainer](../../../../rrt/crates/cdk-rsx-reactor/src/transport/tripwire/mod.rs)
and the [operation reply schemas/readers](../../../../rrt/bench/fourcans/src/protocol.rs).

The `512 + payload` per-frame bound and 256-byte batch allowance are admission
accounting, never transmitted bytes. Lowering them is not a serialization win;
it changes capacity policy and requires a truthful worst-case resource proof.
Average batches contain only about 148 frames, so the byte allowance is not
demonstrated to be the limiting control here.

Keep route, producer, completion kind/ID, reader capability, expiry and exact
retry identity. Common fixed scalars also explain part of the remaining gap
against Wire's variable-length integers, but narrowing them or rewriting opaque
operation identities would change their contract. Prioritize principal/span/
optional-field improvements before adding scalar-codec or routing complexity.
