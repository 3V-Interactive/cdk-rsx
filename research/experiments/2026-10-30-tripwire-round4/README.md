# Tripwire round 4: repeated work and packet bytes

Reduce complete Heavy16 instructions and charged cycles while keeping installed
Wasm close to the selected 3,659,913-byte image. Preserve exact work, durable
state, authentication, admission, ordering, retry identities and scoped access.
The [previous selection](../../benchmarks/heavy16/bench-2026-10-30-tripwire-round3.md)
owns its recorded numbers; this round builds a fresh isolated control from
factory `bb17d953` and SDK `d0e53afc`.

Independent experiments:

- [Clock](clock/): lazily reuse IC time inside one synchronous Reactor turn.
  Keep the scheduler's injectable clock and instruction counter unchanged.
- [Metadata](metadata/): store an identical route once per selected batch,
  without changing frame selection or introducing a route registry.
- [Compression](compression/): bound and compress the outer peer packet;
  compare byte savings against encoding, decoding and scratch costs.
- [Receive workspace](compression-fast/): keep safe LZ4 and place copied IC
  input and decoded output in one bounded temporary allocation.
- [Independent IC review](review/): check source assumptions, frozen server
  tariffs, artifact identities and complete result accounting.

Proper sparse worktrees isolate each source; the SDK is an independent checkout.
One owner leases the warm Cargo target. At most two full Heavy16 runs execute
concurrently, all using frozen PocketIC `6a9a75ad`. Native checks precede the
canonical build and complete benchmark. Contract changes require matching fresh
peers: no legacy decoder, migration or format negotiation is introduced.

Select factory `b4cc74d1` / SDK `d0e53afc`: clock reuse, safe LZ4 and the receive
workspace. The [complete report](../../benchmarks/heavy16/bench-2026-10-30-tripwire-round4.md)
owns the six matched results and tradeoffs. This is the balanced instruction and
cycle choice; clock alone has lower instructions. Common-route rows stay outside
the runtime because their small standalone gain does not justify a second row
representation alongside compression. Their union with LZ4 was not measured.

[Actual IC qualification](final-qualification/README.md) passes five lifecycle
and fifteen callback checks on separately identified images. These cover fresh
installs and selected-image drained KEEP, not old peer-contract upgrades.
[The selection record](selection.json) ties those gates to the final raw audit.
The [evidence index](evidence/README.md) locates compressed receipts, complete
source archives and byte-verified local raw captures. Candidate handoff notes
retain their historical pending scopes; this report and selection supersede them.
