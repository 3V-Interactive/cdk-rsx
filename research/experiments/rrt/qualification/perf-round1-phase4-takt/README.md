# Combined phase-four Takt actual IC qualification

All **16 unchanged lifecycle checks pass** against frozen combined runtime and
build tools `3a2c1606ce0dbcf23fadbaeb92777dd63c060ead`. The typed native runner
returns zero; actual PocketIC execution takes 7.943 host seconds. This is
lifecycle evidence, separate from the full Fourcans and Chat performance runs.

The existing fixture covers typed `u64` to `u128` conversion, history and
namespace preservation, changed typed-root KEEP, rejected incompatible memory
contracts, preservation of the old program after failed upgrade, same-version
definition graph blocking, absolute waits and restoring an expired wait on its
original definition. It also verifies unresolved external addresses pin their
definition; task timeout retains the exact ReadOnly request address through
KEEP; a late reply settles that original address; an early reply retains its
physical handler until exit; a handler without a reply becomes unknown; and a
trapped callback does not cancel its sibling.

The deliberate `SchemaMismatch`, unresolved-address upgrade rejection and late
callback trap are qualification cases. They are not failures in a performance
workload. All 16 Boolean assertions and the actual errors remain in the
[unchanged raw report](ic-report.json).

## Source and artifacts

The full outer guard captures **497 inputs** across the SDK, Reactor, Rechain,
Takt, generator, fixture, native runner, JSON, build tools and configuration. It
supplements the historical fixture builder's narrower 326-input guard. Both
guards stay unchanged through the builds, and all outer files are rechecked
when archiving. The complete source text is preserved in `outer-source.json.gz`.

| Canonical fixture | Feature | Wasm bytes | SHA-256 |
| --- | --- | ---: | --- |
| V1 | default | 2,631,992 | `df13dc207aed0c75a85b0bcc8ddcfe35ab78ef35e2aa4d5ea99e280e883908ea` |
| V2 | revision-two | 3,172,440 | `b16a032ad97c6edac64a0994fc83eb9af5f2ceb0e3e6e8ecfb1fac81b107e2a4` |
| Incompatible | incompatible | 2,632,068 | `d026c5aef7c41b8210fa90495c13f0a8f60f62a423f04439bde24fa3c0c4cbfc` |
| Changed definition | changed-definition | 2,632,116 | `5d7c109d75e1d8024faa39b237695570eed706e584e95ac116158d7d721cf5cb` |

All four full canonical builds use 16 jobs and both required Cargo controls:
`CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and
`CARGO_BUILD_FINGERPRINT=content`. All six output hashes per canonical marker
are verified. [artifacts.tar.gz](artifacts.tar.gz) preserves the four Wasms,
Candid, memory/inspection/build/toolchain metadata and original hash manifests.
No provisional interface screen is used for this gate.

The native runner executable, source and manifest match the previously qualified
16-case runner. It links PocketIC/Candid/JSON/hash libraries and no canister SDK.
The only whole-lockfile delta adds a Reactor dependency to the unrelated
`rrt-reactor-ic` runner; every other resolved package and the Takt runner's
dependency closure is unchanged. [The reuse proof](phase4-takt-runner-reuse.json)
records the exact hashes and delta. The host wrapper changes only its repository,
temporary and log paths, and reaps its own pinned PocketIC 16 server.

## Build time and parallel handoff

The full build-orchestration interval takes 678.604 host seconds, separately
from the 7.943-second IC execution. V1 and V2 use the warm Chat target serially.
The final two variants run concurrently in distinct exclusively owned targets:
incompatible in the idle Fourcans target and changed definition in the freed
Chat target. No live target is cloned and no running compiler is restarted.

| Fixture | Tool / native / Wasm Cargo stage times | mtime-to-content dirty units | Package-cache wait messages |
| --- | --- | ---: | ---: |
| V1 | 0.16 s / 1m20s / 1m47s | 12 | 0 |
| V2 | 0.15 s / 1m31s / 1m54s | 0 | 0 |
| Incompatible | 27.11 s / 1m23s / 2m10s | 236 | 1 |
| Changed definition | 0.84 s / 37.11 s / 1m08s | 0 | 1 |

The package-cache waits have unknown duration and remain included in the stage
times; neither concurrent build reports a target-directory lock wait. Independent
process observations record 241.901 seconds for incompatible and 107.127 seconds
for changed definition, with at most 250 ms polling delay. The original parent's
sequential wait order overstates the changed-definition completion time; both
raw observations are retained. These unequal cache states are not a matched
compilation-speed comparison.

Only the waiting serial orchestration parent was paused while its live V2 child
continued unchanged. After that child finished, the parent was intentionally
terminated to prevent duplicate later builds. Its recorded return code −15 is
this handoff, not a compiler or source failure. The original launch, handoff,
logs, successful parallel launch and end guards are all retained.

[The receipt](receipt.json) hashes every archived evidence file and records all
16 checks, source/artifact identities, build stages, process timing and runner
reuse. The fixture uses scalar fitting inline payloads. Owning ByteSlot/NativeSlice
aliases, scalar/external ValueSlot fallback, late publication rollback, bounded
reclamation and two KEEP operations have separate [ValueSlot actual IC
evidence](../../../../ver1/research/experiments/value-slot-ic/receipt.json).
These selected gates do not establish every possible RRT API behavior or a
twofold Motoko throughput result.
