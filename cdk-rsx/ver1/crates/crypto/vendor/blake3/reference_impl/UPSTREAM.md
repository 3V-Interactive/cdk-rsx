# BLAKE3 Rust reference implementation for development tests

This is the unmodified Rust reference implementation from
[BLAKE3-team/BLAKE3 at commit `f3149ec5bb5449af877ba20377a11008ff499fa2`](https://github.com/BLAKE3-team/BLAKE3/tree/f3149ec5bb5449af877ba20377a11008ff499fa2/reference_impl).
It restores the `reference_impl` dev-dependency used by the vendored BLAKE3
unit tests. The package name `reference_impl`, version `0.0.0`, edition and
library path are preserved. It is test support under the benchmark tree;
no garbled-circuit core, canister, or SDK runtime dependency is added here.

The sole local manifest addition is an empty `[workspace]` table, which lets
this copied development crate resolve independently of the crypto workspace.
The Rust source and `LICENSE_CC0` are byte-for-byte upstream copies. The
upstream reference manifest has no SPDX `license` field; this copy preserves
that manifest metadata and includes the upstream CC0 1.0 license text.

| Local file | Exact upstream URL | Upstream SHA-256 | Local SHA-256 |
| --- | --- | --- | --- |
| `Cargo.toml` | [source](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/f3149ec5bb5449af877ba20377a11008ff499fa2/reference_impl/Cargo.toml) | `46f2bba28450a258b90a8cc6959d9064beda7d48eeb2a36c07909d7d0ee1bb9f` | `34bece2f46a6762c3496e523ea9d66a03ad18a411f9bda691fcba2f79b0afb2a` |
| `reference_impl.rs` | [source](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/f3149ec5bb5449af877ba20377a11008ff499fa2/reference_impl/reference_impl.rs) | `6e89a18be72e3c4d838644e1796e04d896cb4a16bd7bb803d4380d7a363fbfd2` | `6e89a18be72e3c4d838644e1796e04d896cb4a16bd7bb803d4380d7a363fbfd2` |
| `LICENSE_CC0` | [source](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/f3149ec5bb5449af877ba20377a11008ff499fa2/LICENSE_CC0) | `a2010f343487d3f7618affe54f789f5487602331c0a8d03f49e9a7c547cf0499` | `a2010f343487d3f7618affe54f789f5487602331c0a8d03f49e9a7c547cf0499` |

Wire this only as a vendored BLAKE3 development dependency:

```toml
[dev-dependencies.reference_impl]
path = "reference_impl"
```

No Cargo command, compilation, or test execution was performed while fetching
these sources. The root build owner runs the vendor and prepared-prefix tests.

The 2026-11-10 SDK reorganization restored the upstream-local `reference_impl`
placement. Reference implementation, Cargo manifest and license bytes remain
unchanged; only this development dependency location changed.
