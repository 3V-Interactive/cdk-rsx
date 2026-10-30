# Combined receive and Takt row publication

Factory `4851c0849387d9cd8a1d151bc5707a93398c2498` combines accepted receive
`49225d7fb8ce62d08006c3a9694dbb81c8c87186` with exactly the three engine files from
state-copy `8567ee73553d30f5814d0a0f2eee25a3439211bd`. The SDK gitlink remains
the accepted receive revision `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`.

The [composition proof](composition.json) checks every changed path and confirms
each engine file's bytes and Git blob match the frozen state-copy source. Every
other factory file is from accepted receive. The independent SDK tree is exactly
the selected revision; its Tripwire runtime builder/source/message files remain
byte-equal to `ca57c291`. Rejected codegen runtime `08d68794` and both streaming
experiments are absent.

The proper sparse factory worktree is
`/srv/shared/code/newstack/playground/tripwire-r3-20261030/combined`, with a
separate local Git SDK worktree. Roots were verified before sparse checkout and
the index was populated with `git read-tree -mu HEAD`. Only the two compiler/
dependency caches and three existing Node dependency caches are linked.
Frozen component worktrees and the main checkout's unrelated edits are untouched.

The [before source guard](source-before.json) covers 1,882 materialized tracked
factory files and all 429 SDK files. Its normalized manifest SHA-256 is
`54e2c03b3bac646b1dbc1608fc33831163269cc5435323abe6ec561baa8b141f`; the receipt
specifies the algorithm and exact commits/tree identities. Sparse historical
research is not checked out.

The root granted this lane the shared target lease for sequential native and
canonical build work at `/dev/shm/newstack-rrt-parity-20261027/target`. The fresh
short temporary directory is `/dev/shm/r3c-tmp-20261030`. The canonical output
is `/dev/shm/tripwire-r3-20261030/combined-artifacts`. The pinned PocketIC binary
was verified by SHA-256 as
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Full locked/offline RRT metadata passed with 16 workspace members and 202 resolved
packages. Fresh combined native tests passed: 72 Takt `tripwire-workload`, 44
Fourcans `tripwire-workload` and 70 Reactor `tripwire` checks, totaling 186 passes.
The one ignored Fourcans test is the existing explicit corpus printer. This
includes failure-before-edit, Drop, retry, recovery, migration, retained transport
bytes, composed history/replay and all seven generated graphs.

The [native receipt](native-receipt.json), [Takt log](takt-tripwire.log),
[Fourcans log](fourcans-tripwire.log), [Reactor log](reactor-tripwire.log),
[metadata](native-metadata.json.gz) and [compiler identity](native-toolchain.txt)
preserve this run. [The after-native source guard](source-after-native.json)
matches the before guard, and both Git roots remain clean. No source fix was
needed.

## Canonical build

The canonical command completed with exit zero:

```sh
python3 rrt/tools/build.py --app fourcans --features tripwire-workload \
  --output /dev/shm/tripwire-r3-20261030/combined-artifacts \
  --target-dir /dev/shm/newstack-rrt-parity-20261027/target \
  --pocket-ic /srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic
```

The prepared artifact is
`/dev/shm/tripwire-r3-20261030/combined-artifacts/reactor_cell.wasm`, SHA-256
`12f01f912ba783fd001a8644b2d5a657cdf496f911b3d869cd8f24f5cf842e7a`,
3,659,913 bytes. It is +10,733 bytes (+0.29412%) versus fresh control
`6160b8fb71ebe323f89cd7cd32b1ae5a95fdf4408312ed4fd404159e5db9f695`.

Preparation, inspection, Wire checking, fresh descriptor/client generation and
matching host verifier publication passed. All 24 published output hashes were
verified. The [canonical receipt](canonical-receipt.json), [complete build log](build.log),
[final manifest](manifest.json), [builder receipt](reactor_cell.build.json),
[canonical manifest](reactor_cell.manifest.json) and [checksums](reactor_cell.SHA256SUMS)
preserve the result. The [final source guard](source-after-build.json) still
matches the original; both Git roots are clean at the frozen commits.

The CLI requested `tripwire-workload`; Cargo's normalized manifest lists both
`tripwire` and `tripwire-workload`, as that feature declares. An initial
receipt-only check expected just the CLI spelling; [the observation](receipt-check-observation.json)
records that correction. The canonical build itself passed without a source fix.

The shared target lease was released after final publication and verification.
[Actual final qualification](../final-qualification/README.md) now passes all five
Fourcans lifecycle checks on this artifact and all 15 callback checks on its
separate frozen-source probe image, including canister-log trap counts 1/1/2.
Source and generated-runtime guards remain unchanged; private test servers and
state were cleaned up. The root's fresh combined Heavy16 run remains a separate
performance gate. Individual component savings are not added to predict it.
