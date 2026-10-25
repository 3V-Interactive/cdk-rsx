# Const SHA prototype: upstream provenance and missing notice

The research copies preserve the pinned package's declared `MIT OR Apache-2.0`
license metadata and its empty `LICENSE.md`. They do not contain a complete
upstream license notice. This is a source-provenance finding, not a conclusion
about licensing obligations. No product dependency has changed.

The registry package is `sha2-const-stable 0.1.0`, SHA-256
`5f179d4e11094a893b82fff208f74d448a7512f99f5a0acbd5c679b705f83ed9`.
Its `.cargo_vcs_info.json` pins commit
`ca853c8124b8bf648f0c4fca121416402434951b`. That commit exists in
[cavemanloverboy/sha2-const-stable](https://github.com/cavemanloverboy/sha2-const-stable/commit/ca853c8124b8bf648f0c4fca121416402434951b),
although the packaged manifest's repository field points to Saleem Rashid's
original repository. The fork's pinned `Cargo.toml` matches packaged
`Cargo.toml.orig` exactly, and its pinned `src/sha.rs` matches the registry source
exactly. The recorded hashes are respectively
`3da54c940c0fc6292ef73b886225b8bab8a74e95716b836ecb8909425a9d3a6f`
and `08cb7d87c92b8b08eb873db98992597e42b6d40ade202d5a972cd1afc64155cf`.

The [pinned fork license file](https://github.com/cavemanloverboy/sha2-const-stable/blob/ca853c8124b8bf648f0c4fca121416402434951b/LICENSE.md)
returns HTTP 200 with zero bytes. The current GitHub license API independently
reports size zero, empty Git blob
`e69de29bb2d1d6434b8b29ae775ad8c2e48c5391`, and `NOASSERTION` recognition.
This agrees with the packaged file; the prototype did not truncate a notice.
The fork's first tree already contains that empty blob. Its manifest identifies
Cavey Cool (`caveycool@gmail.com`) and Magnetar Fields
(`0xMAGNETAR@proton.me`) as authors. The pinned commit records
`cavemanloverboy <caveycool@gmail.com>` as author and committer.

The original [Saleem Rashid repository](https://github.com/saleemrashid/sha2-const)
also declares `MIT OR Apache-2.0`; the pre-fork version-0.1.2 manifest at
`5ad266572a7d8591617e2cbb09b69a3a980aef30` identifies
`Saleem Rashid <dev@saleemrashid.com>`. Its current recursive tree has no license
file, and its license API returns 404. These sources provide attribution and
license declarations, but no copyright notice was found to copy. No copyright
holder or year has been invented.

If the compile experiment is selected, the proposed product scope is a small
dependency fork preserving these declarations and provenance, with the standard
text for its declared license and an explicit modification notice. The product
should carry only the needed SHA-256 implementation. This is separate from
selecting the experiment on performance grounds; no new cryptographic algorithm,
digest format, contract version, or graph acceptance limit is proposed.

The [receipt](experiments/const-sha/evidence/license-provenance/receipt.json)
indexes twelve primary-source responses, their retrieval URLs/status/headers,
and an archive hash. It preserves the empty successful response as evidence.
The [compile experiment](experiments/const-sha/README.md) remains unselected.
