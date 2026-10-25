# Fixed const SHA rotations: actual Fourcans native compile

The isolated fixed-shift prototype cuts a fresh Store + Fourcans native build
from **273.141 to 139.613 seconds (−48.89%)** in one matched pair. Total child CPU
falls **296.637 to 159.696 seconds (−46.16%)**. The native application shared
library is byte-identical between arms. This is build-time evidence, not a Wasm,
runtime instruction, or throughput result; the prototype remains unselected.

| Native operation | Control wall (s) | Fixed shifts wall (s) | Change | Control child CPU (s) | Fixed shifts child CPU (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fresh Store + actual Fourcans library build | 273.141 | 139.613 | −48.89% | 296.637 | 159.696 |
| Separate four-contract + Candid printer compile | 25.813 | 10.537 | −59.18% | 25.502 | 10.432 |

The diagnostic printer forces root/module value/object contracts before calling
the existing `root::candid()`. Its compile time is separate from the actual
application build and is not the canonical builder's ordinary Candid-only
printer cost. Both diagnostic executables are byte-identical, SHA-256
`43a8c7837c0e803852165ac71ddbf5af36834b4818b42ca2500086b1ede1a9dd`.
Both native application `.so` files are byte-identical, SHA-256
`c9573a2c56f650a6ed63ee5c02896fdbd1469c437835d32ccfa2196612cdd96f`.
The libraries' metadata/rlib hashes differ, as expected from changed const MIR.

## Matched inputs and actual outputs

The source base is main `f776794d`, without NativeMap, descriptor caching, the
rejected Cell candidate, or singleton replacement. Replay code is frozen at
`c8861fe9` in the isolated `perf/rrt-const-sha` worktree. No SDK/RRT product source,
application source, workflow JSON, endpoint, DTO, graph traversal, or contract
framing changes. The only treatment is the same ten fixed rotation rewrites in
the copied SHA dependency described by the [cheap probe](experiments/const-sha/README.md).

Both arms use the pinned nightly 2026-10-15, host
`x86_64-unknown-linux-gnu`, release opt-level 3, thin LTO, one codegen unit,
panic unwind, overflow/debug assertions off, incremental zero and 16 jobs.
Fourcans has its ordinary empty feature set; Store has default/derive/principal.
The exclusive target is `rrt/tmp/perf-round2/targets/const-sha`. Both checksum
freshness and content fingerprints are enabled. This is a single control →
candidate pair on a shared host, without statistical repeatability claims.

The exact application feature graph warms in 0.214 seconds, with all **193/193
artifacts fresh**. Each measured arm then cleans Store and Fourcans before
building the actual `rrt/bench/fourcans` library. Both required artifacts report
`fresh=false`. The same nine artifacts rebuild in both arms; the candidate also
rebuilds the changed SHA library. Other artifacts are fresh. Artifact addresses
come from Cargo's JSON stream. Captured SHA rmeta/rlib hashes differ between
arms, ruling out reuse of the unchanged SHA artifact as an explanation.

All **535 guarded input files** match throughout each arm. All **14 generated
workflow Rust/source-map files** match byte hashes. The authoritative seven JSON
definitions are unchanged. A CLI Cargo patch selects the copied dependency;
the isolated lockfile differs only by removing the registry source/checksum from
that selected package. The original lockfile and complete selected copy are
restored to the control after the run. No registry source is modified.

The fresh DID is identical between arms and to the saved canonical phase4
Fourcans DID: 14,927 bytes, SHA-256
`dbca73f4f658e29917626ff0801ca62f7e8e7e5983762df6243f919bfd36c272`.
The diagnostic output also matches exactly:

| Contract | Exact digest |
| --- | --- |
| Root value | `b5cfcb5ff1cb2f5578dfdda11558ffff94b6d930aaaa2368753e892a3511cd39` |
| Root object | `c1b8adc3f1fb229a2871cd5060a725cd3f59930a51cd224a584657acf2f7700d` |
| Module value | `8c2aa6d5d8a6e3fcfeef6897071db61c97815cc6c22de5bf702e32a95b52f3cb` |
| Module object | `c8e8794510e5be7f6812aadf65db6af6b11834bd57530962de6b4b3d859cf2cc` |

Graph limits remain depth 256 and 16,384 visits. Graph acceptance/traversal and
the framed `ContractHash` source are unchanged. The earlier 24 const digest
checks, independent hashlib framing checks, and small actual-root pair remain
separate evidence. The larger benefit here does not project a fixed saving onto
every application or a complete native-plus-Wasm canonical build.

## Preserved initial attempt and decision boundary

The first dependency-only warmup took 54.064 seconds, but missed part of the
application's host/build-script graph. Its first control build took 279.478
seconds. The additional diagnostic printer failed after 6.775 seconds because
its default long-const-evaluation lint denied forcing the large public contracts.
No candidate ran in that attempt. Those logs/timings are preserved and excluded.
The corrected research printer allows that lint, as the application already
does; no evaluation limits or graph limits are changed. Warming the exact app
graph then resolves the cache mismatch before the measured pair above.

The result warrants considering a minimal SHA-256 dependency fork, with the
declared license text, attribution and [verified provenance](const-sha-license-provenance-2026-10-19.md).
It does not select a product implementation. A product candidate still needs
Store graph/static regression gates and matching canonical artifact outputs.
No Wasm, runtime benchmark, or full SDK/RRT behavior qualification was run here.

The [packet receipt](experiments/const-sha/evidence/four-native/receipt.json)
indexes six files plus 63 raw archive members. It preserves the exact compiler
input contents, commands, flags, timings, fresh-artifact records, dependency
hashes, generated output, DID/contracts, identical native binaries, and failed
attempt. [Machine comparison](experiments/const-sha/evidence/four-native/comparison.json)
contains unrounded values. The exclusive target remains warm and idle.
