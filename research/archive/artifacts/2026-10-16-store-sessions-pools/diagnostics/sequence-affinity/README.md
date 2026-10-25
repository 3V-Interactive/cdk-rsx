# Sequence allocation-class affinity experiment

This is a native diagnostic of an isolated copied Store. Production was unchanged
when the experiment ran. Among 50 compiled source/config inputs, only
`collections/sequence.rs` differs: private index allocation requests
`max(256, chunk_bytes<T>())`, while logical radix reads/writes remain 256 bytes.
The source therefore lets compatible index and payload allocations use the same
resource-owned pool class. The manifest pins copied inputs, identical diagnostic
harnesses, distinct native binaries and all output files.

The 24 operations reuse the exact root, ascending 512-entry construction,
snapshot and Store-reopen traces from `region-probe/` and `ring-overwrite/`.
`comparison.json` joins the qualified pre-pool baseline, current pooled production
(`final`) and isolated affinity candidate. Ordered CSVs retain operation phases,
requested byte ranges and 4-KiB/64-KiB regions; Ring CSVs also identify each push.
These are **native backing requests, not IC instructions or observed mappings**.

| Exact case | Pooled production | Affinity experiment |
|---|---|---|
| Retained 100k Ring overwrite32 | Extra dirty regions 269 and 271 | Region 271 only |
| Stable 100k Ring overwrite32 | Extra dirty regions 13 and 14 | Region 14 only |
| Retained 100k Ring overwrite32 body | 63 reads, 117 writes | 59 reads, 117 writes |
| Stable 100k Ring overwrite32 body | 65 reads, 117 writes | 61 reads, 117 writes |
| Retained 100k midpoint read | Three additional 64-KiB regions | Two |
| Stable 10k midpoint read | Two reads of 4-KiB page 9 | Four distinct sequence pages |
| Stable 100k midpoint read | Three additional 64-KiB regions | Two |
| 100k Ring allocated bytes | 966,144 | 965,888 |

The u64 fixture removes one pool control block and retains the same net physical
allocation count/bytes across overwrite32. The universal policy was nevertheless
**rejected** after the separate `../affinity-footprint/` experiment: at 32,000
fixed64 or inline64 entries, physical bytes rise 3.166%, and 32 distributed
indexed reads touch 37 versus 67 distinct 4-KiB regions. Their radix reads alone
spread from three 4-KiB regions to 33. Request counts and bytes are unchanged.

This directory preserves that universal experiment unchanged. A separate bounded
candidate under `../affinity-bounded/` shares index/chunk classes only for chunk
sizes from 256 through 512 bytes; other profiles retain compact indexes. Actual
IC results and native layout evidence remain separate qualification: requested
regions cannot by themselves establish the IC charge for those accesses.
