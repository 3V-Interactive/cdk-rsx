# What an independent rule caught in four installed apps

A successful pure decision check can miss a write in the surrounding
endpoint. Even an installed test can miss a fault when the same mistake
appears in its expected result. The most useful check in these rehearsals
took the caller, method, arguments, reply and observed state directly
from the installation and checked them against a separately written rule.

The [first round](../2026-12-16-owner-proofs/README.md) asked what a private
memory boundary buys a proof. This round built three fresh prototypes and
reused the earlier constant-product exchange with a named Wire payload.
All installations were local and disposable. The assets were test units.
No upgrade or external deployment was attempted.

## What the prototypes changed in the SDK

| Rehearsal | Failure deliberately introduced | Evidence that detected it |
| --- | --- | --- |
| Payroll | An endpoint credited a bystander before dispatching an unauthorized request. | The business decision grid still passed. The first guest call increased the observed sum from seven to eight without appending a block. |
| Council | Finalizing one motion cleared votes on the other. The expected patches were also changed to match. | The ordinary plan comparisons passed. The independent TLA+ rule rejected the transition at checkpoint nine. A rule that always returned true failed the lost-write check at the first commit. |
| Exchange | A commit credited the trader one extra unit. | The first trade at checkpoint eight credited 142 instead of 141. All 64 payloads were identical to the good run. An independent sum check still failed after changing the expected patch to match the bug. |
| Ticket marketplace | A public method removed a cancellation record while the original order could still arrive. | The installed refusal check failed at checkpoint seven. The native search found an execution with both a grant and a refund. |

### Decide from an owned snapshot

The payroll used experimental Rechain replacement reducers
for a small record and for two selected Nyxus rows with a summary. Both
decisions ran over 594,542,592 cases each. Those cases covered 36 ways to
split seven credits between three accounts, seven heights, four caller
equality classes, nine ordered pairs and every u8 amount and sequence.
The result applies to this finite domain and these equality-only caller
checks. Of 3,528 valid decisions, 504 required a separate full-history
refusal. A listener trap after mutation left the projection at three,
four and zero, with one recorded action. A smaller transfer could then
use the same sequence.

A private key pair initially forced the native proof to reconstruct the
selected keys. A reversed selector escaped that proof. The prototype exposed
the actual selection order through `KeyPair::into_keys()` while keeping the
constructor checked. The selector mutation then failed in the native test.
The decision receives no writable view, and direct dispatch uses the saved
plan. The wrapper mutation shows why writers around dispatch remain in scope.

### Observe every projected neighbor

The council tracked three members and two motions. The native exploration
checked 29 actions at each of 469 reachable states. Its 13,601 transitions
contained 1,584 commits and 12,017 refusals. Collapsing refusals into one
self-loop per state gave 2,053 labeled transitions, matching the independently
generated TLC graph. Exchanging two labels preserved counts and broke the
comparison. On the installed fault, the finalization reply and intended
motion were correct. Only the neighboring approval query exposed the
earlier loss of state.

The [installed owner checker](../../../../verification/docs/workstreams/installed-apps.md#check-a-private-owner)
now inventories prepared Wasm updates. Omitting revocation, calling it only
through a rejected guard or leaving a raw peer method out of the list
prevented a passing result. The actual exports also exposed the SDK timer
executor, which a list built from generated business methods had missed.
Applications must justify any exclusions. A controller rejection is
observationally different from a post-write IC trap.

The [TLA+ trace checker](../../../../verification/contracts/owner/OwnerTrace.tla)
uses the actual calls and query outputs. It also checks each scheduled
commit after replacing its poststate with the prestate while preserving
the reply. This detects a rule that ignores lost writes. It cannot
establish completeness of the application specification. A law can reject
lost writes and still encode the wrong policy.

### Check the effect separately from the record

The exchange chose a quote independently by searching for the smallest
remaining reserve satisfying the fee-adjusted product inequality. An
event-only mutation changed the expected minimum from 14 to 13. Only
the history comparison failed. In the converse test the faulty wallet
write left every event unchanged. The application used the SDK's exported
[logical collection operations](../../../../verification/docs/workstreams/owner-collections.md)
to check conservation, the untouched frame and product monotonicity.
The independent settlement relation accepted 64 good transitions and
rejected all 64 faulty transitions.

Both payroll and exchange checked balances against the initial sum,
independently of expected patches. A map key holding zero can be distinct
from an absent key even if a balance query maps both to zero. The payroll
also checked the number of funded rows. The council instantiated the same
SDK Set operations for membership, seals and approvals.

### Keep the original deadline through uncertainty

The ticket desk and venue used two installations. The venue could issue,
close or collect an expired cancellation. Issuing and losing a reply
must leave the grant in force. An authoritative close without a grant
blocks delayed deliveries until the immutable deadline. Once late copies
are rejected at the point of effect, that temporary cancellation can be
collected. A deadline alone cannot justify a refund after a lost reply.

The native search visited 480 states and 4,176 transitions, including
3,488 concrete memory comparisons. A second model explored 90 states
with separate monotone clocks. Early collection, refund based only on the
desk clock and accepting the equality boundary all failed their properties.
The installed pair observed three grants and three refunds, refusal when
four Takt slots were occupied, a post-write trap, a damaged reply and
an unchanged saved request on a denied blind retry. The saved 41 bytes
exceeded the eight-byte native Takt fixture. The app could not import
that producer guarantee. A venue-only rehearsal also checked an exact
duplicate returning the original receipt without a second effect.

## Evidence and bounds

The disposable sources, scripts and notes were created in the ignored
`playground/owner-round/` subdirectories `council`, `credits`, `swaps` and
`tickets`. The payroll variants were retired with the replacement APIs.
The current [ledger checks](../../../../verification/docs/workstreams/owner-collections.md)
exercise one decision and write pair through Store and Rechain.
The maintained installed regression
is the [private scores fixture](../../../../tests/pocketic/owner-scores.json)
with its [independent rule](../../../../tests/pocketic/verification/OwnerLaw.tla).
Run `downstream:owner-installed`, `downstream:owner-collections` and
`downstream:sdk-contracts` through the [root harness](../../../../docs/testing.md).

The logical Map and Set checks proved nine propositions in Z3 4.15.4,
with seven reachable cases and seven designated counterexamples.
Nyxus and Hylix each passed 55,296 one-step native cases and 432 direct
point comparisons against the symbolic model. The checked cases constrain
the correspondence for those executions. They do not prove the allocator,
the concrete B-tree implementations, arbitrary keys and histories or
compilation to Wasm.

The [remaining obligations](../../../../verification/docs/downstream-app-proofs.md#9-verify-a-reducer-through-its-private-memory)
include completeness of writer and query coverage, callbacks, upgrades,
trusted peer evidence and source-to-Wasm refinement. A useful next test
would check both parties' observed states and the exact operation key in
one installed owner trace across a delayed callback. The current two-party
evidence comes from a separate generated workflow check and a paired
PocketIC scenario.

### Source identities

The exploratory runs started from unified revision
`de61dfe031b12bfc0952a26f2a77e85f2211e02c` with working changes. They used
CLI SHA-256 `324def47bc87aac6e401f9646d192a4bf84a12764b8d73eaad90ac8b2eac11eb`
for the initial checks and
`a26a0f18c45c878cc72e044bdc99cfed3b3f2fa8cfc80fafc20f8237ba0932a1`
for the first installed TLA+ and duplicate checks. The final reruns used
`468760cde22fe52e10140fac75678cad54dc7f28`, SDK tree
`e1ea02a47b4c940e7dd885d3b4bfaa5d64743d2a`, CLI
`eacc5128cfb7fe219b6ceeb96cdda1b8545022c6c6af4b11987f5e3ca74084e5`
and SDK producer closure
`b1a49e538897a9621baddd618780a1527b0c97a56f7cd6b857689f8c4c7c7563`.
The compiler was nightly 2026-10-15, the target wasm64, PocketIC 16.1.0
and TLC 1.7.4. No earlier receipt qualified a changed input.

These are the final installed rehearsals on the committed CLI. Source
closures include the app's local paths. The two council builds share
source files and use different features.

| Build | Source closure SHA-256 | Prepared Wasm SHA-256 |
| --- | --- | --- |
| Payroll pair | `7432a9f5084aba82fd16c42d2cf852d1c6c42fb85e5edd5c6bc3acb3a6914fcd` | `84a475a550bf1533ace4118bfc9e8a73e11ba80c622d2f64bc2173a762ab35da` |
| Extra credit | `03e8956f250fcaf3f7ec43c873007f776e6b0de42204052bb973fdc27b19dbdd` | `c9d177283bb7ab81bab0a3ba656f91d6c1ece96a3c64f2bd086ec3bf48506b66` |
| Council | `5e490bd7e096d9c1948e6a8ce8d5b650bd8fd0d17a3bb4ebaf3c07d2f89e453c` | `3cbe3295882a9224475cbe82724fd7f4d11b1bd8cc332894f2a7ce445891cc26` |
| Clear neighbor | `5e490bd7e096d9c1948e6a8ce8d5b650bd8fd0d17a3bb4ebaf3c07d2f89e453c` | `3e47dfc6d1ff3a39c229c1007ac5b3e595ea27611794af26152e941a844fd7be` |
| Exchange | `698de5d6e81e5c15a3f04777f13dfbf70263ca3c0aeba81164c79ab903e596c2` | `4cd7448508b6a7ef7818e0152e073313a8f961c7b51102007f11ce27a50df961` |
| Extra wallet unit | `416e1a4606ca84ec7a4a5e59478d6ba84a2ddb764f19bc547a9a2d041a1c9623` | `cdaa19550a6082bd06bc97fba0cb937a9a817b1ae0402c458d35a1621bf8a033` |
| Ticket desk and venue | `5d0c3b3ef7f31eadf809d2d6ee78c58a2e5293876cfa4671999d6473aac378b2` | `47d9a1da201df3850a30e763e9abe874a2f460d9aaef4a9294a50b47be684b15` |
| Generated quickstart counter | `fd4a90c67338c1ffb99712c5567602793e34f83ceb6de9a4c2ec5bf950638bca` | `d6aff5aff4dd7cc103f95df7c89866307f2ba1ef5d050fa9d6a1a7c9b28cc7fa` |

Fresh `--check` runs reproduced all four positive results. Payroll had 107
installed comparisons and 17 independent TLA+ checkpoints. Council had
21 TLA+ checkpoints. The exchange had 64 successful trades, nine typed
refusals and one controller rejection. The ticket replay had 13 calls and
53 comparisons. The two-canister workflow checked 23 cases including
counterexamples, with 511 distinct lifecycle states and 15 explicitly
reported assumptions. None of these reports asserted unconditional
implementation correctness.

The generated counter used the JSON and law copied from the consumer
and CLI guides, respectively, and local dependencies for the unpublished
version. The rule passed all four checkpoints. Strict mode returned
nonzero with the same conditional report. Changing a generated TLA+ module
in a copy of the prior evidence caused the fresh check to reject it.

The other three installed fault probes described above came from the
exploratory CLI. The payroll's pre-dispatch write used source closure
`918df6c679c891146b2a946d6eb338615affdc837eddd114ac7762c97a527ef0`
and Wasm `386879cd572c52c847eded40636c0d4aa0bb55dd8fd7a78de0735f0100806e6d`.
The listener trap used
`0fc7384cdbea75e5d0e808ee9634d3af35c68c419dd6ccf51c043c4c36adc861`
and `2b57117440bb5432160ae1824b619f6231a10cf6a1878c1670d290bd5a8b95a8`.
The early cancellation collection used
`d537efbf1057a526ce023129faef9154b0b17807647ae5c25c9b6f55d5d77924`
and `5c7f99b6406d731a6683ea2d4b65808163e972adb1dea3ba19d74c02dad289cd`.

### Repository checks

Both root runs reported unchanged source at the committed revision above.
The first passed 170 tasks, including six downstream tasks, five TLC
tasks, 147 verification tooling tests and the native Rechain and CLI
suites. The [delivery replay](../../../../verification/docs/workstreams/delivery-replay.md)
matched 29 installed checkpoints and reproduced the original short-receipt
counterexample. The [expiry check](../../../../verification/docs/workstreams/transaction-expiry.md)
ran separately. The second run passed the fuzz runner and all 34 smoke
targets, with 172 saved seeds and 2,176 generated cases at seed 42.
The smoke run used the existing targets. It did not add a coverage-guided
campaign or turn a passing sample into a proof.

The root scores task built its own CLI with SHA-256
`e6376e942c6b3b9c49b2247afaa81d40ce461ad6af5a8003254e4a63c496f9b5`,
source closure `0f137ebab1ef17e7eaa2131dcc5a773d377ce7327ce694bce07d68590f8631b3`
and Wasm `b6b1b723b3c41455d6416c906c56d8aceb51aa56e2ce7567b4dc6b7f69532f32`.
It checked all seven states, repeated the installation and rechecked
the exported collection laws. Early staging builds rejected source
changes during concurrent edits. Those builds supplied no passing evidence.
