# Targeted Hash inline qualification

Small successor of the reviewed Round6 two-Wasm fixture; historical input hashes
are pinned in `source-parent.json`. The same SDK, declarative root, source/archive
guards and owned PocketIC cleanup are reused. This is source, not execution
proof. Measurement owns all builds and runs.

One owner-private HashMap adds the missing committed inline case. A fixed
reference-free eight-byte key and u64 value prepare 64 distinct hash groups,
including the all-zero key/hash/value. The next call adds a true collision and
the 65th group. A late trap follows normal scope finalization; the host checks
exact pairs, Store statistics/capacities and complete stable bytes, retries the
same work, then reopens the populated map with same-artifact KEEP. Removing the
collision, restoring zero, bounded clear and refill exercise the resulting tree.
The retained assertion is logical state and capacity, not a full Wasm image.
Both executables use the selected prototype format; no historical-format
conversion is implied. Existing new12 qualifies typed application conversion.

The inherited reference-bearing clear case changes only its deterministic
geometry so either 16- or 64-group leaves exercise the full release batch. It
uses 114 keys: 50 share hash zero and 64 supply distinct nonzero hashes. Clear
budgets 1+7 then 98 leave eight survivors. Source-derived private releases are
51 short Map entries plus 14 nodes (64+1); Set releases 98 entries plus 14 nodes
(64+48). Ordinary large-value frees remain included. The partial state still has
23 ordered entries, eight HashMap/HashSet entries each, and 79 Cell references.
These queue counts are source-derived, not runtime tracing.

Existing Radix pooled/inline values, packed Map mutation, Radix parent-link
publication, ownership and all previous trap/retry/KEEP controls remain. No
paired HashSet probe is added: new12 already exercises scalar Set unit values
through actual query discard, trap/retry and KEEP, and Set shares HashMap storage.

Set `RSX_COLLECTION_QUALIFICATION_OUT` to a fresh directory under
`research/artifacts/`; after the measurement grant use `build.sh` and `run.py`.
No canonical benchmark fixture or production hook changes.
