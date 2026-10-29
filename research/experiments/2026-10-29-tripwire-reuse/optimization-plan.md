# Workload optimization plan before edits

The matched audits report6,884,083,874 additional committed replicated instructions. Page fees increased5,228,320,000 (about76%of the delta). Timer-executor residual cost rose898,389,984; reactor_receive residual cost rose561,903,776. The old shards contain no instruction_profile objects, so source function, API count and physical-stack costs cannot be reconstructed from them. Bounded diagnostic captures are parent/reviewer-owned; all workload source remains frozen until that capture begins.

The exact per-entry data and audit hashes are in optimization-entry-deltas.json. The pinned binary explain catalog is optimization-explain.json. Its heap access/dirty rules charge80,000 per first touched/dirtied64KiB region per physical execution, with new messages/callbacks starting a new epoch; this supports the page-accounting interpretation, not a source attribution.

The two proposed finite source changes are:

1. DispatchOutput stores ok:bool plus either a raw natural-number magnitude or the existing explicit ErrorMessage in its byte field. Success then needs one output allocation instead of an intermediate Result frame plus outer frame, and one final Nat allocation on decode without first materializing the Result frame. The Result header is41bytes; adding one outer bool means40 net fewer bytes per successful reply. This changes that explicit reply schema; it remains a fresh-install benchmark with matching producers/consumers and no decoder fallback.
2. Business::record borrows the Command that was already encoded inside the private prepared Envelope.identity. OptionalCommandMessage has one variable field appended at its HEADER_LEN. The record encoder can borrow that body into the existing ActionArgs without serializing Command again. The resulting Action bytes must match the independent existing encoder exactly for Some/None, signed timestamps, long Nat magnitudes and all kinds. No block format or hash contract changes are needed for this optimization.

A small supporting change can use existing BytesView.read_in(Global) in the common owned-field helper, removing reserve+resize-zero+copy in favor of the SDK's already-reviewed direct initialization. No SDK extension is required. Further nested decoding could use a bounded Source adapter or a reviewed borrowed-range capability; it is not necessary to expand this first batch into universal serialization.

These are source-supported hypotheses chosen from the largest relevant entry buckets. No measured saving is claimed before a matched candidate run. Transport/ingress work remains owned by the other lane and targets the dominant page costs separately.


## Approved and applied first batch

The workload mix refined the priority:14,400 Fanout roots each issue12 observations, so172,800 of180,000 endpoint requests use the Observe contracts. The parent approved these byte-preserving changes rather than flattening DispatchOutput before an Observe measurement:

- ObserveNumbers borrows three stack LE magnitudes into the unchanged ObserveInputMessage schema, removing three temporary Nat owners per request.
- ObserveAdmission validates all three descriptors and minimal Nat magnitudes, with no narrowing to u64. Only the last magnitude byte constrains minimality, so its Source requests contain the copied header plus at most three single-byte reads. The application observer already ignores these values; its state read/reply work is unchanged.
- Fanout's reply conversion reads the same Nat magnitude into8-byte stack storage, checks caller and optional-metrics flag in the original decode order, and preserves the previous consumer's panic for a valid out-of-u64 total after validation.
- Business::record borrows the Command already present in its private immutable prepared identity. Independent Action encoding remains available for verification; record bytes are identical.

Main lane verified the old frozen manifest/archive/Wasm before releasing the live-source edit gate; diagnostics continue using that immutable old artifact. The four owned source files were then applied and re-frozen. Rustfmt --check and git diff --check passed. Five focused native tests were added, but this lane ran no Cargo or server. Main owns the ObserveAdmission route alias and subsequent builds.

No DispatchOutput schema flattening, SDK edit, common helper zeroing change, workflow graph change, business-state change or acknowledgement change is part of this first batch. The prepared patch is optimization-observe-prepared.patch, with original/prepared file hashes in optimization-observe-prepared.json.
