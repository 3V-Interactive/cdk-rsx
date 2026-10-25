# Encoded removal plus one-search preemptive insertion

Based on exact MAIN `3e3215ded04e7cbec57bfdfd2d3ca3baac404f0b`, with the
insertion experiment from `68b28c732623bb283ab32d093476e4e3b995ca4e`.
Only insertion path capture and orchestration change. The original split helper,
encoded removal/rebalancing, shared packed helpers, geometry, capacities and
public codec stay unchanged. Missing insertion searches once, captures scalar
indices and only necessary encoded nodes after proving absence, then ends every
provider loan before replaying the original preemptive t−1/t−1 splits in their
original physical allocation order. Replacement writes one value span and
allocates no path/node workspace. The previous insertion traversal is removed.

Fresh evidence: `rrt/tmp/hylix-round3-20261021/shape-removal-map/`.
Actual 3e and candidate matched byte-for-byte in 188 fixtures: complete Map
carrier, allocation sequence (size/address/generation), and persisted Arena
image. These include 176 insertion/replacement cases over four orders, 11 sizes
and capacities 31/27/7/3, plus 12 mixed-stream cases with 49,152 model operations.
The full focused native SDK suite passed 209 tests (30 docs); RRts
Common/Reactor/Rechain/Takt passed 139 (5 docs). Added checks cover owning
String/Blob keys/values and shared edges, zero-padding codecs, maximum-capacity
replacement without allocation or unchanged-value decoding, provider pins,
persisted reopen, cleanup and failure after each of four root-split writes with
whole-image/owner-ledger rollback. Existing encoded-removal fault tests pass
unchanged. All source guards matched; no result was reused.

SDK/RRT/RRts locked offline metadata resolves fully (138/180/175 packages) and
all three builder CLIs pass `--help`. No Wasm or full workload was run here.
The same-tree native diagnostic reduces comparisons 39,574→19,787 and node
visits 5,120→3,072 with identical lookup counts; this is not an IC speed claim.
Ancestor read views remain pinned until search returns; missing keys retain a
transient scalar path and selected workspaces. Recursive residency and codec
width need matched workload measurement. Keep the separately measured
bottom-up occupancy variant available: comparison selects the complete
workload, not a presumed additive improvement or a single probe scale.
