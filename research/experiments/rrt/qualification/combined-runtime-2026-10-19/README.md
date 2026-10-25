# Combined runtime qualification

The [selection report](../../combined-runtime-selection-2026-10-19.md) explains
the decision and measurement boundaries. Selected runtime is `91db2333`, merged
as `d5a32689`. HRRT's qualified `5c5ca0b7` inputs are identical in the selected
source; persistent RRT uses the freshly measured direct-Wire-only artifact.

| Evidence | Scope |
|---|---|
| [RRT four-cell packet](rrt/README.md) | Candid control, direct Wire, admission-only and full combination; exact compressed raw pairs, source manifests, original-body proofs and independent reviews. |
| [HRRT packet](hrrt/README.md) | Selected combination and previous Candid control; complete work, counters, rounds, latency, memory and independent review. |
| [Native summary](native-summary.json) and `native/` | 202 tests plus two compile-fail checks on the full combination; separate 14-test allocator fixture correction. RRT's rejected admission tests remain historical evidence. |
| `sdk/` | 96 intervals / 856 updates, all complete samples identical to the previous selected Candid control; original-body and state checks. |
| `combined-lifecycle/` | Initial combined-source lifecycle, original host budget failure, corrected sixteen-check Takt pass and codec lifetime/KEEP pass. |
| `selected-lifecycle/` | Fresh final RRT source, four canonical canister variants, corrected host and sixteen lifecycle checks. |
| `source-freeze.json.gz` | Original 1,261-input integration freeze, prior to the RRT admission ablation. |
| `metadata-integration.json.gz` | Full native/wasm64 locked offline resolution of thirteen integration workspaces. |
| [Additional active workspace metadata](metadata-active-workspaces.json) | Fifteen benchmark/fixture workspace closures; six stale locks corrected without registry version changes. |

Compressed JSON and logs are exact copies of the producer evidence. Component
indexes retain original absolute paths and hashes as provenance; those ignored
working directories are not required to read the committed raw measurements.
Executable binaries and duplicate full source archives are intentionally omitted.
Frozen Git revisions identify the source. Component checksum lists cover their
original exports; the packet-level checksum list covers the final copied packet.

The old allocator failure was a native optimization-sensitive test assumption,
not a production allocator fix. The host scalar budget correction does not change
canister decoding or the Wire encoder. Both failures remain recorded. KEEP tests
upgrade after pending futures drain; they do not establish active-future or HRRT
heap persistence. Logical memory snapshots do not prove exact live-object or GC
closure. This qualification does not claim a full Store/collection test rerun.

The ordinary/observer selected RRT runs agree on aggregate completion and final
state, but differ in intermediate rounds and primary certified prefixes. Both
normal publication tails finish all required tips. HRRT placement matches exactly.
Instruction counts include generated wrappers, memory tracking and the small
observer overhead; cycles are separate ordinary-run measurements.
