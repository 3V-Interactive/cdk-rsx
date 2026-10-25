# Candid cost investigation of the historical wasm32 app table

The archived table measures complete generated endpoint instructions only. There is no request-decode, response-encode, body, or phase timer in the raw samples. No Candid percentage can be computed honestly from this evidence.

All four original binaries remain on disk and match the published artifact hashes; see artifact-investigation.json. Name sections survive. No SDK rebuild is required to inspect or instrument these frozen artifacts.

RSX checkout/preview decoding is inside a shared named argument<(u64, Vec<u64>, u64)> helper, which also loads/copies and later destroys the argument buffer. RSX transfer decoding is inlined in its export. Upstream checkout/preview retains decode_args_with_config; its transfer decoder is inlined. All controls retain a named Decision reply encoder for transfer/checkout. Preview encoding is inlined in all four controls.

A suitable follow-up is a benchmark-only Wasm rewriter pinned to these hashes and exact reviewed call sites. Record Candid decoding from decoder construction through decoder teardown, and encoding from builder construction through builder teardown. Keep argument allocation/copy and reply append/reply/output-buffer disposal separately labeled. Do not classify the surrounding argument helper or whole-minus-body as Candid. Use stack-neutral probes and appended globals, preserving all original memory/data/locals semantics; validate every successful request executes one complete decode and encode observation.

Run the exact archived transfer-distributed32, checkout-distributed32 and preview-distributed32 actions at 100,000 accounts and inventory entries plus 10,000 receipts, one trial initially. Population happens in earlier updates; restore the populated snapshot before each sequence, perform one untimed no-op and no queries inside the 32 updates. Decode/encode percentages are sum(phase)/sum(observed complete endpoint) over all calls. Preserve original totals, original-v-instrumented outcomes/state, and the small instrumentation/basic-block precharge caveat. These are IC metered serialization costs including attributable allocation and memory tracking, not CPU-only serialization work.

This investigation performed no builds or measurements and changed no SDK or benchmark source.
