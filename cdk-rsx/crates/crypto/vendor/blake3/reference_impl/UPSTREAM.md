# BLAKE3 Rust reference implementation for development tests

This is the unmodified Rust reference implementation from
[BLAKE3-team/BLAKE3 at commit `f3149ec5bb5449af877ba20377a11008ff499fa2`](https://github.com/BLAKE3-team/BLAKE3/tree/f3149ec5bb5449af877ba20377a11008ff499fa2/reference_impl).
The vendored BLAKE3 unit tests and benchmarks import it as a private source
module so the Cargo archive includes the reference implementation and its
license text.

The Rust source and `LICENSE_CC0` are byte-for-byte upstream copies.

| File | Exact upstream URL | SHA-256 |
| --- | --- | --- |
| `reference_impl.rs` | [source](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/f3149ec5bb5449af877ba20377a11008ff499fa2/reference_impl/reference_impl.rs) | `6e89a18be72e3c4d838644e1796e04d896cb4a16bd7bb803d4380d7a363fbfd2` |
| `LICENSE_CC0` | [source](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/f3149ec5bb5449af877ba20377a11008ff499fa2/LICENSE_CC0) | `a2010f343487d3f7618affe54f789f5487602331c0a8d03f49e9a7c547cf0499` |

The 2026-11-10 SDK reorganization used a development-only crate named
`reference_impl` version `0.0.0`. Its manifest added an empty workspace table
and had SHA-256 `34bece2f46a6762c3496e523ea9d66a03ad18a411f9bda691fcba2f79b0afb2a`.
The corresponding upstream manifest has SHA-256
`46f2bba28450a258b90a8cc6959d9064beda7d48eeb2a36c07909d7d0ee1bb9f`.
[Upstream manifest](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/f3149ec5bb5449af877ba20377a11008ff499fa2/reference_impl/Cargo.toml)
