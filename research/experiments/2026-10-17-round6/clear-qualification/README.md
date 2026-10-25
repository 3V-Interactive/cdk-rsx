# Targeted collection publication and release qualification

Small successor of the reviewed Round5 two-Wasm fixture. The existing SDK,
root wiring, source/archive guards, build target and owned PocketIC cleanup are
reused; historical inputs are pinned in `source-parent.json`. This is source,
not execution evidence. Measurement owns all builds and runs.

Only three demonstrated gaps are added:

| Mechanism | Committed state and late-trap work | Successful retry and KEEP |
|---|---|---|
| Shared 64-slot release batch | HashMap/HashSet start with 128 keys; after clearing 1+7, clear 112 | Eight Hash survivors and 23 ordered survivors; exact 79 references |
| Fitting fixed Map leaf | 31 even scalar keys, then remove key 20; insert 1 and replace 22 | Exact 31 key/value pairs, including reused payload hole |
| Radix captured child slot | 65 dense siblings; edge 254 is sorted index 64; add/remove five long descendants | Exact 66 keys after child promotion and 41-byte prefix collapse |

Hash IDs 0..111 collide; IDs 112..127 form the other 16 groups in the existing
16-level path. The candidate's release walk queues 65 private slots for the
trapped HashMap operation (64+1), and 120 for HashSet (64+56). These counts are
source-derived, not runtime tracing. Mixed short/3000-byte values retain ordinary
allocation fallback, duplicate references and exact ownership checks. The Map
clear case remains 48 entries with budgets 8 then 17. Zero-budget, full drain
and refill checks remain.

The scalar Map is one new owner-private attachment. Radix reuses the cleared
`inline_unit` attachment; the root is unchanged. All traps happen after normal
scope finalization. Queries independently verify exact surviving keys/payloads;
the host compares Store state/capacities and complete stable bytes before retry.
KEEP checks the same compiled contract and newly bound runtime. Retained evidence
is logical values, references, counters and capacity, not a complete Wasm image.
Native tests separately cover custom codecs, every node capacity and malformed
allocator calls. Existing final27 fixtures cover scratch-window use, conversions,
inline/external values, ownership and startup; no duplicate cases are added.

Set `RSX_COLLECTION_QUALIFICATION_OUT` to a fresh directory under
`research/artifacts/`; after a measurement grant, use the unchanged `build.sh`
and `run.py` workflow. No canonical benchmark or production hook is changed.
