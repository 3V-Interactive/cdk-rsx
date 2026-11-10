# IC certification hashing backend

Vendored `ic-certification` 3.2.0 (Apache-2.0), from the crates.io archive
whose SHA-256 is `754e3037360152de7e5f2bd0ccf51db8864b6a03c5a2b4ffc6a65286c0e2ffa7`.
The published VCS pin is DFINITY `response-verification` commit
`37c1565e04ac0fdd449619e5e25f51b985d98c05`, `packages/ic-certification`.
`PROVENANCE.json` records every copied upstream source hash. The original license
and upstream tests are retained. `VENDOR-INTEGRATION.patch` records the exact
changes as a zero-context diff; apply it with `git apply --unidiff-zero`.

The only production changes replace RustCrypto's `sha2::Sha256` with the
optimized Newstack `cdk-rsx-crypto-hash::Sha256` and its checked update API.
Hash input remains the one-byte domain length, original `ic-hashtree-*` domain
and original node bytes. SHA-256 is mandatory here: it authenticates IC
certification trees even when a leaf carries a BLAKE3 Rechain block hash.
Tree representation, CBOR witnesses, lookup behavior and protocol digests are
unchanged. No schema registry or compatibility path is added.

`backend_vectors` checks empty, fork, labeled, leaf and pruned nodes with
independent Python `hashlib.sha256` digests around padding/block boundaries.
The upstream IC specification tree and CBOR vectors remain unchanged.

This dependency belongs to the harness workspaces. The standalone `cdk-rsx`
SDK keeps its own dependency graph and is not changed by this fork.
