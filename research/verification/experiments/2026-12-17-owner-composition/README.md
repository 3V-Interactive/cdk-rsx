# When the wallet balances and the book is short

A downstream builder used the exported SDK to model a wallet and two
bids. The builder wrote the prices, decisions, wallet and book predicates,
and the relationship between held money and open bids. The kit provided
ordered dispatch, checks on the untouched fee owner, rollback, replay,
and the mathematical map operations.

The [reproducible bid example](../../../../verification/docs/workstreams/dex-bids.md)
keeps the cancellation experiment separate from price selection. With a
deliberately weak local rule, every child and the replay check passed for
all 199 reachable states of a faulty design. After two bids exhausted the
wallet, cancelling the smaller one released the larger amount. The joint
predicate caught the missing unit of backing. The same three actions in
the good design left three units held against the remaining bid. A loose
witness on final balances alone could also pass after placing, cancelling
and placing again. The retained witness requires the exact action prefix.

A separate Z3 check used two symbolic prices and three distinct arrival
numbers. It established a winner for each relevant limit before asking
whether the choice, removal and next choice could disagree. We checked
that ignoring price and reversing tie order both admit a counterexample.
There was no Rust exchange in this trial. Fill quantities, authorization,
sequence allocation, actual storage and settlement need their own checks.

## Compare the same rules across more than one implementation

The [generated Rechain starter](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#compare-an-installed-path)
matched all 168 native transitions across seven projected states. A
fresh installation matched two publishes and three refusals, checking
the returned index or reason, last serial and history length. Changing
the adapter before comparison stopped the run before installation. Adding
a source during native execution left only a pending comparison. Neither
run published a successful combined report.

The [nested owner fixture](../../../../tests/canisters/nested-owner/README.md)
matched 1,480 native transitions and eight installed steps. Two roads in the
same zone distinguish the two indexes. A second image inverted the setting
in the endpoint. Its native reducer still agreed with the model, and the
first installed update still replied successfully. The setting read back
unchanged. This illustrates both the value and the limits of sampling an
installed path. The endpoint adapter and choice of observable state remain
trusted.

In a separate fresh-install check, the fixture's injected listener trap
produced `CanisterCalledTrap`. The graph observer recorded a trap and no
change to the serial, count or number of rows. This exercised the observer
against the actual client. It did not add a trap edge to the native graph.

The [recovery design](../../../../verification/docs/workstreams/peer-recovery.md)
kept safety separate from progress. The two-order model needs a durable
peer decision before refunding an uncertain operation. It can lose a reply
after the peer writes. Without eventual successful callbacks the model
admits a run that never settles. This experiment supplies a design for
checking such schedules, with no evidence about a live peer.

## Trial identity

This local trial used 67 staged, unpublished 0.1.5 Cargo archives and the
pinned compiler. We installed the CLI from those archives, generated the
starter, and checked all 26 matching SDK package checksums in its lockfile
against the archives. The bid example consumed the installed CLI and its
export. It lives outside the SDK as application code. Node was 24.22.3,
Z3 was 4.15.4, and PocketIC ran locally. No public release or production
upgrade was attempted.

| Input | Identity |
| --- | --- |
| Repository for the SDK and package trial | `c7916d684f888bf0e872dec45a3ccab691ad007c` |
| SDK Git tree | `90872b46bcab37d0d5551c76081bf71413d4d98a` |
| SDK-SOURCE.json SHA-256, 2,122 entries | `fdc885cffa932e6b761e46149927db10bcfe642e9d4a8bc9a7a76348680859a7` |
| Tools archive SHA-256 | `c69502d1f843194b793f7f5b8d86d29f3ca53f4f86d00cf261bef0f03ad2ef27` |
| CLI crate SHA-256 | `87ad5f4ec966a2097041cf440a81edef04bd9d950a1ab5d9fcfafc80c6d2994d` |
| PocketIC SHA-256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| TLC JAR SHA-256 | `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88` |
| Starter Wasm SHA-256 | `93712d22cd6da58fc0720a87edc47fe05927b22d1b60f9154e6f8d52417c0d2b` |
| Starter source inventory SHA-256 | `7cf7b6da80e5c68f0d0f31237dd2c0a7da9722950419e82f6960d2e221a1f552` |
| Nested fixture Wasm SHA-256 | `1afdc4fc2bf8a678c21efee217b0eb8a729e83b0fc6a58debde970196adf4927` |
| Faulty endpoint Wasm SHA-256 | `4f1fa14b7ac1ee801c0e364c8226d9ca73ef26a7cc2a4a4042667d55d6cdadf5` |

The starter inventory hashes the 555-entry manifest `sources` array
as compact JSON with sorted object keys. It includes local paths.
We rehashed the file records in the manifest and combined report after
restoring the trial sources. Different isolated builds can have different
Wasm hashes. Each comparison checks its own build and installed module.
