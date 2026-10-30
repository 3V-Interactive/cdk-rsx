# LZ4 evidence index, 30 October 2026

This index maps the frozen round evidence without copying its large files.
The [round report](../../../benchmarks/bench-2026-10-30-lz4-simd.md) distinguishes
microbenchmark results from complete application qualification. Archive hashes
below were checked against the files on disk when this index was written.

| Evidence | Stable report / receipt | Raw archive or persistent location |
| --- | --- | --- |
| Extraction, unchanged upstream source | [Native qualification](../extraction/qualification.json), [initial build failure](../extraction/wasm-initial-failure.log.txt), [upstream identity](../../../../compression/algo/lz4/UPSTREAM.json) | Native logs and metadata in `../extraction/` |
| Scalar microbenchmark | [Report](../bench/README.md), [summary](../bench/baseline-summary.json), [CSV](../bench/baseline.csv) | [Baseline results archive](../bench/baseline-results.tar.gz) |
| Rejected encoder E1 | [Report](../encoder/screen/README.md), [source](../encoder/screen/source.json), [comparison](../encoder/screen/comparison.json) | [Results](../encoder/screen/results.tar.gz), [screen source](../encoder/screen/source.tar.gz), [original candidate source](../encoder/candidate1/source.tar.gz) |
| Hybrid encoder E2 | [Report](../encoder/hybrid/screen/README.md), [source](../encoder/hybrid/source.json), [screen source](../encoder/hybrid/bench-source.json), [comparison](../encoder/hybrid/screen/comparison.json) | [Results](../encoder/hybrid/screen/results.tar.gz), [screen source archive](../encoder/hybrid/bench-source.tar.gz), [candidate source archive](../encoder/hybrid/source.tar.gz) |
| Rejected decoders A/B/C/D | [Report](../decoder/screens/README.md), [A/B/C comparison](../decoder/screens/comparison.json), [D comparison](../decoder/screens/d-comparison.json), [D codegen](../decoder/screens/d-wat-proof.json) | Persistent `playground/lz4-simd-20261030/decoder-{a,b,c,d}-screen-{artifact,results}-001`; no consolidated archive yet |
| Independent source and measurement review | [Source notes](../review/research.txt), [candidate review](../review/candidate-review.json), [E2 source review](../review/encoder-hybrid-source-review.json), [E2 runtime audit](../review/encoder-hybrid-micro-audit.json) | Review scripts, hashes and per-image audit receipts in `../review/` |
| Selected source and captured IC pricing | [Selected source review](../review/selected-source-review.json), [documentation followup review](../review/selected-documentation-followup-review.json), [binary/pricing recheck](../review/ic-pricing-and-binary-recheck.json) | Distinguishes current source research, explicit source differences and the frozen measured PocketIC binary |
| Old extraction-only Heavy16 | [Raw audit](../review/control-raw-audit.json), [comparison with preserved pre-extraction result](../review/control-vs-preserved-workspace.json) | Audit summaries survive; original `/dev/shm/lz4-simd-20261030/control-*` raw artifacts do not |
| Selected direct match helper | [Qualification](../selected-probe/qualification.txt), [receipt](../selected-probe/receipt.json), [actual SIMD proof](../selected-probe/compiled-simd.json) | Persistent `playground/lz4-simd-20261030/selected-match-artifacts-002` and `selected-match-correctness-002`; compact receipts in `../selected-probe/` |
| Selected lifecycle and callback safety | [Exact Heavy artifact](../final-qualification/fourcans-artifact-receipt.json), [five lifecycle checks](../final-qualification/fourcans-lifecycle/result.json), [15 callback checks](../final-qualification/callback-safety/actual-ic.json), [trap logs](../final-qualification/callback-safety/callback-trap-logs.json) | Selected `0e83f805` Heavy image and a separate callback fixture from the same frozen source; final manifests and source guards reverified |
| Fresh RRT control | [Independent raw audit](../review/control-finish-raw-audit.json) | Persistent `playground/lz4-simd-20261030/control-finish-artifacts-001` and `control-finish-results-001`; fresh raw evidence, distinct from lost earlier control files |
| Selected Heavy16 and final acceptance | [Selected raw audit](../review/selected-finish-raw-audit.json), [matched comparison](../review/control-vs-selected-finish.json), [archived source/layout comparison](../review/finish-source-comparison.json), [recovery qualification](../final-qualification/qualification.json) | Persistent `playground/lz4-simd-20261030/selected-finish-artifacts-001` and `selected-finish-results-001`; all final gates passed |
| Final procedure and source guards | [Reviewed procedure](../final-qualification/reviewed-procedure.md), [documentation-only source followup](../final-qualification/documentation-followup-945d81c5.json), [recovery/source guard receipt](../final-qualification/qualification.json) | Factory `945d81c5`, SDK `d0e53afc`; input/source/fixture/runtime guards unchanged |

`playground/` paths are relative to `/srv/shared/code/newstack`. They identify
the original build/result directories, not portable repository archives.
Lifecycle qualification covers fresh installation and KEEP with the same
current selected image. The callback fixture is separately built from that
frozen source. Memory descriptors differ from control; capacity and page-cost
comparisons do not assert identical layouts or a cross-image upgrade contract.
Existing microbenchmark archives retain the exact traces, bytes, source/host/
runtime/build receipts, cycle snapshots, oracle and corpus identified in their
reports. They exclude the large session executable; its frozen identity is
recorded. Original absolute-path receipts are retained unchanged and never
reinterpreted as fresh builds after relocation or restart.

| Archive, relative to experiment root | Bytes | SHA-256 |
| --- | ---: | --- |
| `bench/baseline-results.tar.gz` | 10,885,708 | `3eafa7d81037ac4ecbdf3a2dd24894c44b6e39d40ad90ceb657b89d41f66e0c7` |
| `encoder/candidate1/source.tar.gz` | 13,463 | `18f321152786ba64f7499294496cf9f12e441cb36dcf7adab36eddf9290949fb` |
| `encoder/screen/results.tar.gz` | 10,873,816 | `538986e3fc4b9c36960ba558849bd071526f7bb7b5ac1a75cd752d5e7570d54b` |
| `encoder/screen/source.tar.gz` | 69,876 | `bf5c435e42181fac9e0b2c10bb4a8c203733e97131aad11465e2cbb6a44a5c37` |
| `encoder/hybrid/source.tar.gz` | 13,742 | `74029cce60f73ad8e9fd49a18a239553e25dfba06ca7782dcd3166d703d69203` |
| `encoder/hybrid/bench-source.tar.gz` | 70,053 | `f81234a53cbbc0513d71ef2209174003ab06e0158094e6a32d0e4183eb7cd76d` |
| `encoder/hybrid/screen/results.tar.gz` | 10,965,464 | `f52d93e8d16279acf333a3972f042afefe545d9385dfb1d6473fc3009e722651` |

These seven existing archives total 32,892,122 bytes. Their paths may need
explicit force-add because the repository ignores archive files; this index
does not stage or repack them. The E1 and E2 result archive manifests and
verification receipts remain alongside their reports.

Preserved failed attempts are the injected `used_with_arg`/`unused_features`
[initial compiler failure](../extraction/wasm-initial-failure.log.txt), the
decoder A [sparse host-helper import failure](../decoder/screens/a-import-failure.json)
and the E2 [Unix-socket path-length guard](../encoder/hybrid/screen/launch-failure.json).
They preceded the successful unchanged-source runs documented in those reports.
SDK source remains `d0e53afc`. The final independent comparison accepts E2;
retain the upstream decoder and `fastcpy`.

[Current documentation patch](current-docs-after-acceptance.patch) records the
acceptance wording prepared against selected source `945d81c5`. It keeps
numerical results in the dated report; its publication checkbox belongs to the
separate integration/publication step.

The final [source guards](../final-qualification/input-guards-archive.json) are
archived byte-for-byte in [one archive](../final-qualification/input-guards.tar.gz);
extract it beside the original receipts when replaying their path references.
[Integration QA](../review/integration-qa.json) records source equality, current
links and separately disclosed pre-existing crypto link errors.
