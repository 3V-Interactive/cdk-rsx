# Rechain certificate byte fields

The Round 3 DAO build warned about treating the certificate, CBOR witness
and tip hash as lists of individual bytes. The SDK now serializes those
three `Vec<u8>` fields through the existing Wire bytes adapter. The public
method, field names and enum tags stay the same. The generated client
describes the fields as byte buffers. This is an IC Wire 0.34.0 change to
the Serde visitation and descriptor for those fields.
[Round 3 evidence](../xx2-grants-dao.md#skill-input) ·
[Rechain Wire DTO](../../../../../cdk-rsx/crates/cdk-rsx-rechain/src/wire.rs)

The crate test compares the old list-shaped data and the byte-buffer data
in the complete SDK reply tuple, including all three tip states. It tests
lengths on both sides of the 127/128-byte prefix boundary, an ordinary
certificate and witness, and the full 32-byte tip hash. Both Rust decoders
read the other representation and the emitted reply bytes are equal.
The 512-node control accepts the byte-buffer form in both directions and
rejects the per-byte visits in the old form. All 60 Rechain unit tests
and four doctests passed with the pinned compiler.
[Native tests](../../../../../cdk-rsx/crates/cdk-rsx-rechain/src/tests.rs)

## Installed clients

The maintained-timer DAO was built from the original SDK and from the SDK
with the three field attributes. Its Rust application source was identical.
On each server, the old and new generated types decoded the same seven raw
tip replies. Both verifiers checked the BLS signatures, reconstructed the
signed canister witness, and matched the tip to the independently checked
award chain. Deferred publication, populated KEEP and invalid-proof
refusals also passed within each installed build.
[DAO changes and reusable runner](dao-reactor.md#reusable-host)

| Installed server | Prepared Wasm SHA-256 | Wire descriptor SHA-256 |
| --- | --- | --- |
| List fields | `a9a3f044059a2fb6d7ad3e1768928d7f236951e879bfe776918dfc18429ad8c4` | `2f18f11148ebab1650d6d07d9eb71801e479c708049ef95aac061791d365ea5b` |
| Byte-buffer fields | `bd548468fad7aca50a48ca6a4cce65a1404654b93a7f5496407a8cc0db84a4e1` | `085a2b0e2a69c92668c988213324f7582a3aea36f78aa0c7a5bfaee31ef5fb5a` |

The candidate came from the isolated runtime source commit
`66110fd8f8b0493dd52aa7cc2e43de038ce42c8d`. Its source inventory SHA-256
was `d51d4eda96cdddc5730b91200b3d8290558df19cd480b0b4becfff3c9eedebf5`.
Both runs used PocketIC 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The proof covers client/server interchange and same-build KEEP.

## IC source review

Reviewed the separate IC source checkout at Git object
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The Wasmtime host in
`rs/embedders/src/wasmtime_embedder/system_api.rs` exposes an available
query certificate through presence, size and a checked byte copy. The same
module validates the replicated certified-data write and its size.
`rs/embedders/src/wasmtime_embedder/linker.rs` charges the fixed presence
and size work and meters the supplied byte counts for copying and publishing.

The SDK calls the same IC imports with the same lengths and publishes the
same 32-byte root. Rechain constructs the CBOR witness and assembles the
same buffers before the reply encoder sees the changed field attributes.
The production change acts at the reply encoding and generated client boundary.
This source review is distinct from measurement on the pinned PocketIC
binary. [Facade IC API](../../../../../cdk-rsx/crates/cdk-rsx/src/api.rs#L330) ·
[Certification publisher](../../../../../cdk-rsx/crates/cdk-rsx-rechain/src/ic.rs)

## Matched Heavy16

The maintained CI adapter ran both clean source trees on the pinned
PocketIC binary. The isolated runtime change was limited to
`cdk-rsx-rechain/src/wire.rs`, SHA-256
`833dbe2c900c8cf338d261eb1e45c60fe41ecd8dd8d0bc0b9d66ebf43d7bd663`.
Both audits passed with 18,000 root workflows, 1,200 child workflows,
594,000 steps, 180,000 endpoint messages, 1,024 verified canonical blocks,
and zero rejected ingress calls or traps. The repository comparator matched
the workload, policy-normalized compiler context, and exact work and
reported no warnings. [Heavy16 runner](../../../../../benches/rrt/README.md) ·
[Comparison contract](../../../../../docs/ci-benchmarks.md#baselines-and-summaries)

| Measured value | Both builds |
| --- | ---: |
| Complete replicated instructions | 95,979,379,853 |
| Heap-page instructions | 47,787,360,000 |
| Simulated completion time | 28,800 ms |
| Workflow latency p95 | 11,400 ms |
| Grown Wasm memory capacity | 504,365,056 bytes |
| Grown stable memory capacity | 0 bytes |
| Physical calls | 2,418 |

Prepared Wasm size was 2,397,275 bytes at baseline and 2,396,603 bytes with
the byte fields. The measurements cover the complete Heavy16 workload.
The separate native node-budget probe covers the certificate codec change.

| Build | Baseline | Byte fields |
| --- | --- | --- |
| Unified commit | `596b948f650616eb6d84cb03a4ed9ec4d0be8386` | `66110fd8f8b0493dd52aa7cc2e43de038ce42c8d` |
| SDK tree | `5806afa790fd483c89e95bfda4b924c821860b27` | `e0368611e0e7957b69c26159056d5e6aa218a193` |
| Prepared Wasm SHA-256 | `f0f92095d18c6bee6cf4f553ece9107665093bac460b804a89492d57ba8e41ef` | `83c0e4747dcea466881d594f8983ae7e543ed8f29a91bc26d234c1bba84c7bd3` |
| Source closure SHA-256 | `e478c7ea084e198c413f1d9fa0df388d6f75ee26c7914cc5b25d1db4dd7e28ca` | `734b9d8b70439d4ef4bae1f6497d910670d3ac4b30673637cfd156535d34d59b` |

Comparison receipt SHA-256
`64fe33fc0df0b739fa2ed53c20c7a2df568ddc67499e5e5f9b8bacec3d984662`.
