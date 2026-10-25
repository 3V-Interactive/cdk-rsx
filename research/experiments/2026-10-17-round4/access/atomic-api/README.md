# Atomic API name cleanup — unapplied research

The parent binding-cache candidate was rejected; this cleanup is not applied to
production. It remains source-reviewed research only.

This one-line patch applies **after** the unchanged reviewed binding-cache source
`189ebfb6b201b77cf12d24f0b75c145b544b3b897e1db26339a5e08c946032c5`.
It must not replace the source used for the standalone warm/query comparison.
Only the final composition would include it, if the cache is selected.

The pinned compiler's integer-atomic macro defines `fetch_update` as an inline
alias whose entire body is `self.try_update(set_order, fetch_order, f)` (local
`atomic.rs`, lines 3723–3742). The renamed method is stable since Rust 1.95.0;
`fetch_update` is deprecated in 1.99.0. Both take the same success/load orderings
and optional-update closure, return the previous value on success, and leave the
counter unchanged when `checked_add` returns `None`. Its CAS retry behavior is
identical because both calls invoke the same implementation.

The replacement preserves `Relaxed` orderings, the `checked_add` closure and the
`Error::Overflow` mapping. No lifetime, identity or persistence behavior changes.
Independent source review passed the exact patch and all manifest hashes.
No new test is needed solely for this alias rename; final composition native and
IC qualification must use the cleaned source. No Cargo/build or canonical edit
was performed here. Exact file/patch/toolchain hashes are in `source-manifest.json`.
