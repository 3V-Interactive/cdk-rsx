# What changed for downstream applications

The [original trials](README.md) found that an application could get the
same model result after its Rust behavior changed. The new checks caught
three such changes on installed canisters. One Takt decision also has a
fresh Rust proof. The result is deliberately narrow. Chat shows how an
application can satisfy the policy model while falling outside the proof's
request bounds.

The [current guide](../../../../verification/docs/downstream-app-proofs.md)
describes the commands and the remaining SDK proof work. The original
experiments remain historical. These runs used new application copies,
freshly resolved locks, the packaged CLI, separate Cargo homes and targets,
and fresh local PocketIC instances. The prototype applications remained
disposable. No live upgrade or publication was involved.

## Where the distinction mattered

**Museum loans.** The installed declaration was Reconcile. The generic
automatic-retry control still ran. Application checks could no longer
choose an Idempotent participant to produce a witness. A lifecycle property
required a successful offer and the accepted route before dispatch. A
second property excluded simultaneous dispatch and decline. The witness
reached successful dispatch. TLC checked 1,847 distinct lifecycle states.

The original phase list failed in an initial `Calling` state with an
outstanding address. The actual operation prepares a native update.
The generator can see a Rust operation, but cannot determine its transport
from that declaration. Its model includes both transports. We retained the
failed result and separately checked the expanded rule. It permits
`Calling` only with a pending address and still forbids a second issue.
The opposite claim that all retries are admitted failed as intended.

**Telescope reservations.** The local workflow no longer needs a dummy
remote task to enter the state search. In both the ordinary build and a
variant passing zero to the deadline guard, a successful release required
a completed wait and inspection. The installed timer check distinguished
the builds. The variant admitted a late approval at checkpoint 3 and kept
the second slot booked at checkpoint 4. Each lifecycle search reached 31
distinct states. Applying a retry property to this local graph returned a
structured unsupported result.

**Calibration ledger.** The installed check exercised two keys, three
roles and 18 decisions. It checked the decoded history against the two
retained rows after each update. The duplicate-cancellation variant broke
the admission rule and projection at update 16. The wrong-key variant
broke the event and projection checks on the first accepted issuance,
update 5. Rechecking the correct ledger and timer reports required a new
installation and matching observations.

**Chat.** Changing only the two safety declarations and participant
evidence increased the lifecycle search from 537 distinct states with
Reconcile to 2,296 with Idempotent. The original Reconcile refusal
witness was unreachable under Idempotent. TLC checked the single-effect
property conditionally under receipt retention. The lifecycle model also
explored an execution where the peer lost its receipt. There the second
effect refuted the single-effect invariant while a separate attempt-count
invariant still held.

The [installed replay](../../../../verification/docs/workstreams/application-replay.md)
queried receipt 1 at capacity 300 and confirmed its eviction at 301.
Reconcile refused the retry. Idempotent admitted the same blocked execution,
with the same key and saved bytes. The peer recorded the message again at
sequence 302. This refutes the peer's receipt guarantee for this schedule.
The two application claims that depended on it changed to unresolved.
Separately, an application invariant named `RequireRetry` demanded admission.
The Reconcile refusal refuted it. Every mapped checkpoint of the application's
own counterexample agreed with the fresh execution.

## What came from the SDK

The [native guard check](../../../../verification/docs/workstreams/takt-retry.md#import-one-manual-admission-guarantee)
used the museum application's installed Takt source, resolved dependency,
participant metadata and generated workflow. The CLI compared the Kani and
TLC decisions through the same admission table. It required the reachable
route and a complete set of manual guard cases, then invoked the Rust
producer and its negative control. The manual admission result concerns
one native task, eight argument bytes and the stated storage and capacity
fixture. The application still has to establish its own request and
resource bounds and correspondence to the Wasm execution.

For Museum, TLC covered 48 distinct guard states for the one compiled remote.
A fresh `--check` repeated both the Kani proof and the designated blind-retry
counterexample. The two runs had different sealed proof directories and
byte-identical application reports. Both imported the bounded native result.
Neither applied it to the installed Wasm.

The IC commit, trap and cleanup rules are reviewed mathematical models.
Their conclusions apply to the modeled transitions. No producer checked
the entire IC implementation, arbitrary Rust handlers or every peer's
retention policy. The remaining contract families have source checks and
bounded native scenarios. They have no blanket import into downstream Wasm.

## How to interpret a passing check

* The generated model answers whether a named property holds across its
  explored states. Inspect the selected policy, the reachability witness
  and the assumptions attached to that property.
* A fresh Kani run establishes the named native SDK decision within the
  fixture bounds. Check those bounds against the actual call before
  relying on the result. A policy match alone leaves that work open.
* An installed observation establishes what the built code did in that run.
  A counterexample can disprove a universal claim. Passing the schedule
  leaves other interleavings, payloads and peer implementations open.

## Initial run identities

The packaged applications came from commit
`8ab455647686eb19827bcaed7a95ac74d7ba9121`, SDK tree
`4ec016fbc157943557f81c733a35e8f7f62e046f`. We staged all 67 packages for
the prototypes and a separate 33-package closure for the [Chat rehearsal](../../../../docs/building.md#qualify-the-packaged-proof-inputs).
All 33 corresponding package digests matched. Both source archives had
SHA-256 `e1363648911bbc5d710cde55b2e44b8e9f37d514e0460c624db67999abacf305`.

The repository pins PocketIC 16.1.0 at SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The first repository replay rejected the executable on PATH. The selected
binary failed to start when it inherited a different C library from the
host. Fresh runs used its own libraries. The pin stayed unchanged.

Each build used a separate absolute source snapshot. The following
SHA-256 values identify the runs. Rebuilding in a new directory requires
a new manifest.

| Prototype or control | Source closure | Prepared Wasm |
| --- | --- | --- |
| Museum | `7e205c9da75b1ca5709f8198aaeb452809e6c41e6bf1ca112c06ce308a1933ef` | `9f8f44ac5b9b3b57a209ccbd9ddf2dd4e63435dc634f787ad13b2ead61efc5c1` |
| Calibration | `55cd9d4dce2cf3b18557c330d913f36e30893476282e22fbd737079ef1d922fd` | `d1ab2820bd8ad36b90e8260719be672de89fb5b21479a7b2ffcc2f68812779cd` |
| Repeated cancellation | `e893d9a04839582da27fb2a38069f593adabc71902030b1f8901406fa4dfd7bc` | `b352d448b77eb5d48c670f7e270df887fbe0162f1113fbf7e2af5079856b58a4` |
| Wrong event key | `a3d7e15f05c0ee62a60198def8907f1da23319876d0de843157b495a2697997a` | `6b531470c64157fd5ad98638fb7b0ac00f348228561027bf9199c59ac15da3a1` |
| Telescope | `0a03034b1cd0fbc4433c78ea4918783a8ba839576c058a3007a76b2f0588221c` | `0ba0b180645beea882b9d2f3bdc77e8fe556cb6e798f287145e3e7de78c5d2e3` |
| Late approval | `15db3b552844aca7622edec8de21fc938e88f025164fbf9290961c1860321b6d` | `5ba02c84a9b2f2e9245c40c8b3fdb72a00f52c02d537cac5d679046244827cc5` |
| Chat with Reconcile | `40c5e9e53bf99706249b6e86bf77badeeb3b8414d57754cb803aad380530544e` | `f71b15ff4d4196062d428d031e2dc09dc4af2858c9af94b299eca2f22fb062fb` |
| Chat with Idempotent | `3a80920ccc14f2944494a5a132c7d0eb6807783a24e626bc2c5c2130317ce967` | `425affb3c96fc001303a44a3df2d6a9f330701fb08defac04e1ab0a9f914d261` |

## Saved request check and final rerun

The original Chat replay supplied 37 argument bytes. The native harness
represents each request as an array of exactly eight bytes. The CLI now
compares the two lengths in `replay.nativeRequest`, including when the
terminal task has released its saved bytes. The comparison uses the full
live request. Padding or truncation would change the object under test.

We rebuilt the packaged SDK at commit
`942646961ba071732e552ef0127242980e12d857`, SDK tree
`5dd3357d2de7b23e073ec4ee4b0948783bbd8888`. The two independent stages
had the same source archive SHA-256
`522b59f563202d7496eb66d57d221ff9c908460c683b52e5372a0dae54c6df70`.
All 33 packages in the Chat closure matched their counterparts in the
full 67-package registry. The six prototype and control builds reproduced
the results above, including both fresh ledger and timer rechecks.

For the combined Chat run we used the packaged Reconcile command with both
`--takt-producer` and `--replay-scenario`. The Kani guard passed and the
sender returned `UnsafeRetry`. The overall check exited nonzero with
`outside-fixture` and `imported: false`. Museum still imported the bounded
native result when checking the policy without an installed replay. Its
actual request and Wasm obligations remain open. No execution acquired an
unconditional implementation guarantee.

The full registry rehearsal rejected 11 controls. The 33-package rehearsal
added an installed application counterexample and rejected all 12. All 244
selected repository tasks passed in one run, including 29 matching replay
checkpoints. The separate Takt suite passed six native harnesses and all
26 coverage goals. Its two negative controls failed only at the designated
assertions for blind replay and scheduling at expiry.

| Final build | Source closure SHA-256 | Prepared Wasm SHA-256 |
| --- | --- | --- |
| Museum | `d3071d63e95f8e987e956d5327908658565335214bfac84fea6c9d623fde7301` | `a64136774d34259556ba2decc6483cc0753559f87657e04258c4137898f37972` |
| Calibration | `4c728bf72c6d7898366962a6f6f65ccd3712103aeaec41693fbf313719c7fa3c` | `5c0e151f9b5359b1d3163382b8094a12bb072025bbced2cdc7be7a6d2674576d` |
| Repeated cancellation | `0d6531a1d863c1f6d92062b1e6671cc9330f0f420b643951e6a8d0539cbb300b` | `a3901202b11bfbcaa4cf553d4a05218ae7ec22d8fe8bbfe78dfabc96b2f85a21` |
| Wrong event key | `ecc99ee0c3be931b2c60cc9148c7d10442e482633ac969aa3a7101a828fa34a2` | `fcd6f59cb9d6436e58a776fa56dcfc7f3a79484c62194195ef95d909653ac9df` |
| Telescope | `c6bc2307aa0e7015e6646aed4450d2535947abdf99b5e2035a63ddc9a31f2afa` | `ea41db77274364f78c38eef3f1ffeda0247bddd4ddcfa78e5b9466d7752d51c6` |
| Late approval | `2dd95015b03ee660e681d8f14fc78e8e8b3cdadccc8d4fec296a2525debb66df` | `51dd8c3aa08641e263f1143f2884d5123537e81b241f92f29ee19348c1744500` |
| Chat, full registry | `06ccbc343e77ef9b7a75b57415ebf0c823c5fd212a90c23869022361eba82fd2` | `d8e31e01f784821d3d0cc9819b71203f27d900c9721b237f841c743cd3903171` |
| Idempotent, full registry | `16eade5cb7170aeeb4041f0757bc69aa0fce2f0150f4df45b567f762db6843a6` | `f512d35b3fbba7675dfe2cff57f2491eca666152af53f909e6f85454c3557345` |
| Chat with replay | `4a95a33137a07548bb63ae615a97b8fdd69d223101f7c8b774edd4fc9dd80b6c` | `4dbd0e26207a5266f9420ce15414186839d780342f7b5814d324f41cf47b6101` |
| Idempotent with replay | `7beb3276a399db7e341d62ed950396953d18e140afc645f7c27756b4615f2ed2` | `91a6206ee3c41472702893dfd8468f9e81e18910047f74f9dd17d4d068bebcd0` |
| Chat with replay and Kani | `b8459380ccdebde19462d4601bfa3ed579bd005e559441864a62b1af3607b2d2` | `5382b72de3577b1907d43b82810a2bfedf7127986108338fc6c1a5feb2a1226b` |
