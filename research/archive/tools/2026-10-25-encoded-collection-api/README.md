# Encoded collection API benchmark tools

This packet preserves the original inventory, source audits, shard planner,
merger, report publisher and their tests from cdk-rsx revision `4c13c749`.
[source-files.json](source-files.json) records the full revision, original paths,
Git blob identities, modes and SHA-256 hashes. Files under `bench/` retain their
original bytes and relative layout; `json_io.py` is an archival copy of the
shared helper that remains in the current benchmark tools. The original
`compare-collections.py` also preserves the removed optional native Store trace
mode; its ordinary offline comparison publisher remains maintained under `bench/tools/`.

These tools target the removed encoded collection API: scoped `binding/*.rs`,
the per-collection canisters and the compiled `api` runner. Those implementations
are absent from the current SDK. The packet preserves source and synthetic
tests, rather than a runnable current measurement suite or fresh qualification.
No wrappers remain at the retired live paths.

Use the [current benchmark entry points](../../../../bench/README.md),
[measurement guide](https://github.com/Neutrinomic/cdk-rsx/blob/481bafd811cc34abb6536f446e7f21c49e73026c/docs/benchmarks.md) and
[recorded results](../../../benchmarks/README.md) for maintained work.
