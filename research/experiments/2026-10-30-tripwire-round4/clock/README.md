# Physical-turn clock candidate

The candidate reuses the first successful IC timestamp requested by one synchronous
`Controller::run_turn` scheduler invocation. Its lazy `Option<u64>` lives only in
the passed closure. Every later turn constructs a fresh closure; none survives an
await or enters retained memory. General SDK/executor clocks and Scheduler's
injectable `FnMut` contract stay unchanged. `performance_counter` still reads the
progressing instruction counter.

The [IC interface specification](https://legacy.internetcomputer.org/docs/references/ic-interface-spec#system-time)
guarantees constant time within one entry invocation. Current modified local IC
source separately implements `ic0_time` by returning stored `ApiType` time and
retains original time across DTS continuations. This source review is separate
from the provenance and behavior of frozen PocketIC `6a9a75ad`; exact source hashes
and scope are recorded in [source-proof.json](source-proof.json).

Two native tests cover lazy reads, zero/full-range timestamps, fresh turns, and
raw-clock/cached-clock Reactor equivalence. The protocol scenario compares exact
encoded request envelopes, readiness/step/router timestamps, absolute nanosecond
retry deadlines and expired/replied/deferred outcomes. Native execution passes in both modes: default has 48 unit tests and five
doctests; Tripwire has 67 unit tests and five doctests. Both full metadata graphs
resolve with existing manifests and no candidate source symlinks: RRT has 16
workspace members/202 packages and SDK has 31 members/140 packages.

The source is frozen at `5802b666cec70ce47aef4e30684a7e84d9d907fe` with an
unchanged SDK gitlink and clean factory/SDK worktrees. [freeze.json](freeze.json)
records hashes, metadata and native logs. The warm target lease was released.
Actual IC Profile API call counts, the canonical Wasm build, matched Heavy
qualification and actual safety gates remain with root. Native source-read
counts are not IC API measurements.

Factory base: `bb17d9535865f9c5b9f2e041a273812997bcc693`.
Independent nested SDK: `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`.
Candidate: `playground/tripwire-r4-20261030/clock` beneath the main factory root.
No SDK source change or source fingerprint reset is needed.
