# Encoding candidate native qualification — 30 October 2026

Frozen factory `a12169723a693b501cddffd4295ed4ce266c2cb9`, unchanged SDK
`74b4e6c93212dd927525aeb70a293509b557fb8d` passes the focused native gate:

- Reactor Tripwire: 63 tests pass, including all integer-width transitions,
  exact full-domain values, malformed width/row geometry, principal tails,
  lazy payload admission, queue ownership, retries and response handling.
- Fourcans Tripwire workload: 36 tests pass; the explicit corpus printer is
  intentionally ignored. Its frozen producer corpus still has exactly 75
  cases and 4,324 bytes, SHA-256
  `6018091a16aabd1d171cd8575969875e13418f65f96c7a4dbb8c383ad55b0bba`.
- Locked offline metadata resolves 41 local packages, all inside the independent
  factory/SDK worktrees. All 1,103 sampled tracked source hashes remain exact
  before and after the gates; both worktree statuses are clean.

The first run on `919991ed` passed 62 tests but the independent request-vector
fixture retained a final 47-byte length assertion after its expected bytes had
already been updated correctly to the 30-byte compact row. Correcting that one
assertion produced `a1216972`; the runtime source is identical. The initial
failure and source hashes are preserved separately.

The pinned environment enabled checksum/content freshness. The root explicitly
leased `/dev/shm/newstack-rrt-parity-20261027/target`; the lane used unique
`/dev/shm/tripwire-opt-20261030-encoding-native` temporary storage. The lease was
returned to the root immediately after completion, with no remaining lane
Cargo/build process. These are native gates; canonical codegen, Wasm size,
PocketIC callback behavior and matched Heavy16 remain parent-owned gates.

See [the machine-readable summary](candidate-b-native-summary.json),
[Reactor log](candidate-b-reactor-native.log),
[Fourcans log](candidate-b-fourcans-native.log),
[metadata](candidate-b-metadata.json),
[source hashes](candidate-b-source-before.json), and
[preserved initial failure](candidate-b-reactor-native-initial-failure.log).

Static formatting and `git diff --check` pass. The factory documentation checker
reports 16 preexisting missing links to ignored crypto benchmark outputs; it
reports no broken link in the changed guide. Source review by the IC reviewer
passes complete domains, bounded shape, Notify ID omission, raw/typed geometry,
cumulative payload partitioning and preservation of admission/retry behavior.
