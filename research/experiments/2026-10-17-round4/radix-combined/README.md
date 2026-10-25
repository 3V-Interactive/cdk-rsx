# Selected Radix composition

This is the exact union of the independently reviewed and screened inline-value
candidate `c27112cf` (run `035719`) and const-specialized value traversal
`ec1ce5ab` (run `035920`). The latter screen reports 18 improving cases,
288 unchanged and no regressions; key and pair controls match the baseline.
Selection remains provisional until final combined qualification. Exact combined
patch `8089474939b1ba085edb1dc860af7b6310bc67a026ebd07004258afe41156cf3`
passed independent source review; the frozen manifest records the earlier
pre-review state.

The complete four-file `candidate.patch` applies directly to baseline commit
`c2ae4faafac5f7b7628dd02a4d23709540953718`. Alternatively apply the frozen inline
patch, then `composition-from-inline.patch`. Do not apply both the full combined
patch and its inputs. `manifest.json` pins the exact patches and file hashes.

The merge was mechanical: the inline candidate's `RadixCursor` implementation
matched the baseline byte-for-byte, so that tail was replaced with the reviewed
specialized implementation. Its preceding inline representation/value-reader
changes remain intact. Binding and both test files were copied unchanged from
their selected inputs. Pinned formatting checks pass.

Terminal presence remains `frame.node.value: Option<ValueRef>`, populated by
the inline-aware node decoder's explicit presence flag. The traversal never
tests the payload words for nonzero values. Its `WITH_KEY = false` specialization
passes the same payload reference to the compiled value reader while returning
an empty result-key vector. Thus zero-width/all-zero inline values and ordinary
fallback descriptors use the same decoding contract as the inline candidate.
Revision/admission checks, key bounds and reference ownership are unchanged.

This composition adds no new algorithm, benchmark workload, public API or
runtime switch. The measurement lane owns the combined native gate, final
Wasm builds, lifecycle/rollback qualification and complete benchmark matrix.
Neither individual screen establishes the combined result by itself.
