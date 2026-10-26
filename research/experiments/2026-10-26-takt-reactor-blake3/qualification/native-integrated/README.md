# Integrated native qualification after fixture correction

The effective focused scope passes **140 checks with no failures**:

| Package family | Rechain unit and documentation checks | Generator non-UI checks | Total |
| --- | ---: | ---: | ---: |
| RRT | 30 | 29 | 59 |
| RRts | 25 | 29 | 54 |
| HRRT | 20 | 7 | 27 |
| Total | 75 | 65 | 140 |

This is native correctness evidence. It includes no Wasm build, PocketIC run,
IC lifecycle proof or performance result. The two RRT/RRts compiler UI
harnesses, each containing five fixtures, are explicitly excluded after the
initial resource-limited attempt. No full-workspace test pass or extra runtime
package coverage is claimed. Native elapsed times in logs are not performance
measurements.

[The immutable final receipt](originals/integrated-native-qualification.json)
records RRT 59 and RRts 54 checks rerun after correction at
`bb26d3700e60618298925dd9b05b0ba75a9fe63d`. HRRT's 27 checks were completed at
`4e1ae745d8bf46c4dd753fcbb1beebd2b5882cd0`; all HRRT inputs and dependencies
in the 599-file source inventory are unchanged by the correction, so that
result is carried forward without rerunning unchanged tests. The actual
pre-fix build source differs from requested baseline
`0724e8681312bdb74fbdf601a8f3b062085217a5` only in documentation/research.
The SDK remains pinned at `33f54b62b46a6693ff6e193a752e052eaa124884` and clean.
[Source provenance](source-provenance.json) separates these identities.

The preserved [pre-fix phase](originals/before-fixture-correction.json)
records 108 passing checks and nine failures. All nine failed generated-fixture
comparisons differed only in `SIGNATURE` constants. The original assertions,
old/new signatures, executable identities and full output remain in the
logs and [named failure inventory](originals/rrt-fixture-failure-inventory.json).
The generator's validation and behavior tests exposed stale checked-in
signatures; no algorithm or runtime change was needed to fix those failures.

The generator owner used the actual pinned RRT and RRts BLAKE3 CLI binaries to
regenerate 13 fixtures per family, including contract and four fuzz fixtures.
HRRT had no checked-in generated Rust fixtures. No generated Rust was edited
by hand. The private fixture commit is recorded in provenance; its integrated
counterpart is `bb26d3700e60618298925dd9b05b0ba75a9fe63d`.
Only 26 generated `SIGNATURE` lines changed. JSON, bindings and source-map
hashes remained fixed. The copied [regeneration](fixture-regeneration/regenerated.json),
[repeat CLI check](fixture-regeneration/checked.json) and
[independent Noble BLAKE3 check](fixture-regeneration/independent-noble.json)
retain all 26 output/input identities and generation commands. The host
regeneration tool is a separate source change owned by that lane.

[Before](originals/source-before.json) and
[after](originals/source-after-fixture-correction.json) inventories record all
599 selected source/config hashes. The correction changes exactly the 26
fixture constants; every other inventory entry agrees. Post-fix native
execution verified all 599 hashes again. Root lockfiles, compiler identity,
commands, source heads and native executable hashes are retained unchanged.
Paths and executable hashes refer to the original runs; they do not assert
that an old binary or absolute checkout still exists.

Two interrupted commands remain explicit in the evidence. The initial full
RRT command completed compilation and passed 27 Rechain unit tests before the
duplicate trybuild build approached the private cache budget. A second package
selection caused another feature graph and duplicated test executables, so
its resource guard interrupted compilation. The already linked original
non-UI generator binaries were then run with recorded identities to inventory
the failures. After regeneration, ordinary locked/offline Cargo runs passed
all non-UI generator groups in both maintained ports. Resource interruptions
are not presented as compiler errors or successful UI checks.

The [copy manifest](copy-manifest.json) records every byte-for-byte receipt,
log, lockfile and script copy. One transient empty Cargo process-lock marker
is omitted; its zero-byte value and hash remain in the copied original index
and manifest. The archived incomplete-UI files are only the generated shim
source and dependency manifests, not build products. No native binaries or
cache contents are included. The separate original private Rechain packet
under `research/experiments/2026-10-26-rechain-hash-transition/` remains frozen
and unchanged.

The cleanup owner retired the explicitly released private cache after native
execution and CLI borrowing finished. [Its separate receipt](originals/cache-retirement-final.json)
preserves the exact target, successful removal and prior allocated-byte
observation. It explicitly states that file/directory counts and an independent
OS process scan were not collected; the retirement relied on owner lease
release. None of the earlier qualification receipts is rewritten after cleanup.

To check packet integrity, phase counts, source drift, failure normalization
and the fixture/oracle relationships, run:

```sh
python3 research/experiments/2026-10-26-takt-reactor-blake3/qualification/native-integrated/verify.py
```

This verifier reads only these small archived files. It performs no Cargo,
IC calls, binary execution or cache reads. Current documentation, the parent
qualification report and research navigation are maintained by the root owner.
