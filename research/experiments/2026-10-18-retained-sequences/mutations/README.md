# Tiled Hash clear, deletion and churn tradeoff

Fresh V1 Wasms contain the same small diagnostic endpoints over normal scoped
native HashMap access, using SDK baseline `5d7e001` versus selected tiled SDK
`2cef81c`. The primitive inline experiment is absent. This fixture changes no
Store or collection implementation and no other application logic. Population
is the same shuffled 100,000 even u64 keys, in 1,024-entry batches. Each case has
three trials restored from the populated snapshot, one untimed no-op update,
then measured body/hot instructions and observed whole-call cycle debit.

| Operation | Old body | Tiled body | Body change | Old whole-call cycles | Tiled whole-call cycles |
|---|---:|---:|---:|---:|---:|
| Clear all 100,000 entries | 6,348,082 | 12,540,348 | +97.5% | 20,428,758 | 32,813,290 |
| Delete one middle key | 659,356 | 339,337 | −48.5% | 9,068,676 | 8,428,638 |
| Delete 128 far keys | 10,272,649 | 9,152,466 | −10.9% | 30,361,680 | 28,121,314 |
| Delete/reinsert 128 far keys | 10,372,641 | 9,261,558 | −10.7% | 30,561,664 | 28,339,498 |

Every body count repeats exactly. After every operation, the client checks all
100,000 original keys, including all cleared occupancy tiles, moved deletion
clusters and untouched values. All Store allocation counters remain unchanged.
`HashMap::clear()` currently retains capacity and the same segment allocations;
it zeroes only occupancy/hash words and resets length. It does not dispose of
or rebuild the resource.

The clear regression is a genuine tradeoff. Old hash words formed one contiguous
span per segment. Tiled hashes occupy many short spans spread among keys/values,
so clearing visits a larger physical address range and performs more short fill
operations. Actual IC tracking alignment and instruction costs affect the result;
this experiment does not separate dirty-region charges from loop/fill overhead
or count physical faults. Keys and values are not individually decoded or zeroed.
The whole-call debit increase is 60.6%, smaller than the 97.5% measured-body rise.
No epoch/tombstone machinery was added to hide this cost.

The point-lookup and single-mutation gains motivate retaining this candidate for
review, with this explicit full-clear regression. Applications dominated by
repeated clear/repopulate workloads need a separate choice or a later measured
clear implementation; the candidate is not an across-the-board speedup.

[Baseline raw packet](baseline.json.gz), [candidate raw packet](candidate.json.gz)
and [all means/ranges](comparison.json) include artifact hashes, complete source
receipts and warmup/cycle balances. Original Wasm build sources are unchanged.
The small native client needed two fixes after the Wasms were frozen: an explicit
u8 operation type to match Candid nat8, and decode_args for the SDK's multiple
Candid results. Those initial diagnostics were discarded. The packet records
that only this client source changed, proves compiled canister inputs identical,
and records equal final-client/run source manifests. Both final runs install
fresh canisters. These were client fixture errors, not SDK failures.

To reproduce, apply `install.py` to isolated baseline and candidate checkouts,
then use `build.sh <checkout> <output>`; the driver is typed against the actual
Candid argument/result widths. The endpoint and service snippets remain in this
folder so no diagnostic API needs to enter ordinary applications.
