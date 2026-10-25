# Radix pooled payload cutoff: 1024 bytes

This narrow successor changes the selected pooled-value candidate's complete
encoded-size cutoff from 2048 to 1024 bytes. The tag format, ownership accounting,
private-read proof, routing, public APIs and ordinary fallback are unchanged.
The single constant controls both allocation selection and private descriptor
length admission. This prototype does not preserve trial-format compatibility.

The [2048-cutoff width companion](../../../../archive/artifacts/2026-10-17-round3/width-2048/timing-summary.json)
measured 144 observations over six complete encoded widths, two placements,
replacement counts 1/32 and three trials. At width 1025, allocated bytes increased
from 103936 to 173824 in both placements; retained single replacement increased
47.81% and the 32-replacement batch increased 11.91%. A 2048-byte private slot fits
only once in a 4096-byte pool slab, whereas a 1025-byte ordinary payload plus its
64-byte header fits a 2048-byte allocation. At width 1024, allocation decreased to
83712 bytes and batches improved 14.54% retained / 12.64% stable. This supports the
1024 cutoff. The companion compares the committed baseline with the selected
combination, so these numbers are not an isolated attribution to Radix code.

`candidate.patch` is incremental against the frozen 2048 candidate, not against
the committed baseline. `manifest.json` pins both parent and successor bytes.
Native tests change their slot expectations to the new boundary, test exact
1024/1025 reference-bearing replacements, and retain the larger 2048/2049 ordinary
fallback checks. The exact source/test patch passed independent review;
execution reruns, the final combined benchmark and actual IC qualification remain
required. The frozen manifest records the pre-review status.
