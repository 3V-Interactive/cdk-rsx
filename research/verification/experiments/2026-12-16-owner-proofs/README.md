# What private memory buys a downstream proof

A useful unit of proof is **one operation on one owner's logical state**.
In the ledger, the transfer calculation needed two account rows, the fee
pot and authorization facts. It needed no B-tree layout or raw memory
handle. To rely on that calculation, the SDK still has to check which
rows were read, what changed and every other way of writing those rows.

Four independent app prototypes used the local SDK, the application skills,
generated Wire clients and fresh PocketIC canisters. The three synchronous
apps used Rechain. The marketplace used a Takt workflow and a paired vault.
These experiments covered no live funds, deployed applications or upgrades.

## What failed when we changed the app

The faults below were deliberate changes in separate test builds.
They identify gaps in the proof coverage of application code.

| Prototype | Checked behavior | Mutation that separated two kinds of evidence |
| --- | --- | --- |
| DAO | Freeze three voters, allow one ballot each and execute one local grant after two yes votes. | A writable prepare increased the grant count from zero to one while returning `App(NotOpen)`. The history stayed empty. |
| Ledger | Authorize a transfer, debit the fee, preserve other accounts and reject a reused nonce. | An unauthorized transfer increased fees from zero to one. The isolated plan proof and native decision grid still passed. |
| DEX | Preserve both token totals and positive reserves, enforce the minimum output and round the fee-adjusted quote down. | Commit credited 142 units instead of 141 on trade one. All 8,522,956,800 pure pricing cases still passed. The installed total was 256 instead of 255. |
| Marketplace | Reserve one buyer per funded listing. Pay the seller or refund the buyer after an authoritative refusal. | A separate endpoint refunded a held listing after the vault paid and the reply was damaged. The 23 workflow check records and two application claims were identical across builds. The installed test caught the refund. |

### Preparation and commit

The [reducer interface](../../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs)
recommends implementing preparation generically over `A: Access`.
A direct write failed to compile in both generic implementations. Specializing
the trait implementation to a writable `Scope` made it compile. In both
installed tests the application returned an ordinary business refusal, so
the change survived. A private memory key excluded outside writers but left
the owner free to use its own write access.

We also tried an adapter that copied the two ledger rows and scalar inputs
into an immutable observation. A separate, dependency-free decision crate
returned numbers or a refusal. Only the adapter selected keys and wrote the
plan. The native ledger grid passed. Real dispatch committed 64 transfers,
then preserved the observed projection and next index on unauthorized,
stale-nonce and storage-full requests. Five compile controls rejected
mutating the observation, reaching the owner's memory, writing through
generic access, overlapping the adapter and forging a commit token.

Replacing the entire adapter with a writable one still compiled. A test
through dispatch caught the changed fees. A reusable guarantee therefore
needs to identify the actual adapter, every dispatch site and all other
writers. A code generator could own that adapter. It would also have to
check that every commit writes exactly the authorized keys and amounts,
and that the recorded action matches. Interior mutability, other handles,
transforms, listeners and trap paths remain separate obligations.

### Collections and other keys

The first marketplace harness checked 928 non-trapping actions with all
seven neighboring rows set to one configuration. It caught removal of an
unrelated listing. It missed a deliberate change that stopped advancing
the refund counter after two refunds. The comparison never started with
two refunded neighbors.

We repeated every action with all 128 subsets of the seven other listings.
Each neighboring listing was absent or settled. Every comparison reopened
a Store read frame, compared the maps at all eight keys and recomputed
both counters. All 118,784 comparisons passed for the correct owner.
In the altered owner, refunding listing two after four and six returned
a count of two when the rows required three.

A separate Z3 model used one arbitrary updated key and one arbitrary observed
key. Initialization and a search for a step violating single settlement or
preservation of the other key were unsatisfiable. Early refunds, repeated
payments and clearing a neighbor each produced a counterexample. This
model uses mathematical arrays, an immutable bid, matching receipts and
a closed set of writers. It omits aggregate counters. A proof of a counter
also needs the change in the sum of all rows when one row changes.

The new source checker matched Store and Collections for all four app
manifests and the read-only adapter. It matched Rechain for the three
synchronous apps and the adapter, and Takt and Reactor for the marketplace.
The three Rechain apps and the adapter resolved the reviewed upstream
`ic-certification` variant. All five reported `importable: false`. Matching
crate sources establishes identity alone. The tests below use the native
checkout independently.

The [SDK scenario checks](../../../../verification/docs/workstreams/sdk-contracts.md)
now include Rechain ordering and rejection plus a private Nyxus Map and Set
consumer. These finite checks cannot supply arbitrary-history array laws
for a native B-tree, mutation through a guard or a Wasm build. Proving
those laws once per supported engine and operation would remove a repeated
application assumption.

### Workflow and peer evidence

The marketplace ran eight one-unit listings on two canisters with four
damaged replies. A fifth simultaneous reservation was refused at capacity.
After matching receipt lookups, the vault had made four payments
and the market had issued four refunds. The CLI reproduced the refusal of an unsafe manual retry and
checked two ordering properties over 511 lifecycle states. It left the
implementation unresolved. The bid occupied 32 saved bytes, outside the
native guard's eight-byte fixture. No implementation guarantee was imported.

The workflow model had no per-listing payment or refund variable. A direct
business claim failed to load. The summary reported missing TLC state
counts while the underlying log identified the unknown operators. Report
such diagnostics at the property source. More importantly, include ordinary
endpoints that can mutate a workflow's owner in the model.

In a separate 44-state withdrawal model, releasing funds solely on expiry
allowed two payouts. The first call committed without a usable reply.
An expired transaction prevents further application only when the receiver
enforces it. The [Chat expiry test](../../../../verification/docs/workstreams/transaction-expiry.md)
protects live receipts under pressure, then reuses the space. Settlement
still needs evidence about earlier effects.

The finite expiry model checked 190 reachable states and closure of
1,000 candidate invariant states. Dropping either receiver guard admitted
a second effect. Another witness had the same late rejection whether or
not the initial attempt took effect. On the installed pilot, 300 live
receipts blocked a new delivery while an exact duplicate could reuse
its receipt. After expiry the next message took sequence 301. The queued
retry produced no further message. Late reconciliation reported the
original sequence and a refused local copy. The controller had saved
the receipt before eviction.

## Bounds and reproduction

The DAO check visited 30,769 accepted prefixes with at most six recorded
actions and 4,953,809 candidate transitions. The ledger ran 472,392 native
cases and seven symbolic checks over a narrow translation of the Rust owner
methods. The DEX enumerated both directions, reserves 1 through 255 and all
byte-sized inputs and minimum outputs with fixed totals of 255 per token.
Its separate exact-arithmetic lemma does not qualify machine arithmetic at
production widths. The marketplace explored 120 states and 1,536 transitions
summed across eight separate listing searches, with two buyers and two
execution IDs. None of these counts measures overall proof coverage.

The first three apps returned unresolved for their requested installed
profiles. The CLI offered `append-once` and `deadline`. Each prototype also
used a standalone installed test. All four positive installs passed. The
local sources and commands are in the ignored `playground/safety-rehearsals`
directory. The six subdirectories contain the four applications, the
read-only adapter and the neighboring-listing experiment. Rebuild at the
actual source paths. Do not reuse the original receipts after relocation.

The initial runs used unified commit
`6b6af4ec8ef48de7e1de2222b312f2ab1ec0efce` and SDK tree
`5dd3357d2de7b23e073ec4ee4b0948783bbd8888`. The two follow-ups used
`5cb97836b0f74ffb0f771d2be3b27993ca9345f8` with that same SDK tree.
The compiler was nightly 2026-10-15 and the local host used PocketIC 16.1.0.
An early formatting pass in a scaffold traversed path dependencies. We
verified the formatter output and restored all 27 SDK files. One prewarm
rejected a changing source snapshot. Only runs on the restored SDK are
reported. The ledger and pool were also rebuilt with different tool
identities. Both reruns reproduced the results with their own manifests.
No compatibility claim follows from those fresh installations.
These are the initial installed builds. The source column uses the CLI
closure except for the DAO, which records the canonical source inventory.

| App | Source SHA-256 | Prepared Wasm SHA-256 |
| --- | --- | --- |
| DAO | `66e52f6171e9674e132edfd898a82aeb0cacc626edd8096ba55cd1fb71db6661` | `f613926dfa654df415b3927da1d3305baa4490944d50dccb0e52aecb92a54830` |
| Ledger | `97c1764f2586592f5edd5ffeea1d091f392a2c12cfe566b1576840ef385daca5` | `8aa1c0e42d15f863110346cc49776263667837deffbe9fcf1a6ad5235c13bee6` |
| DEX | `ecd92bc80a4e81ac2af7e4e540f4fb1be2923f1514df6e63bbf58f850aa457db` | `ed1c33a68add8e423d6612d2661ba4685894f379a3fd61d08fb177469b6ce4b0` |
| Marketplace | `362dbe504cf462ae7a5b9310f857917fda42625147529aa00195b532f556ae38` | `40b040a5dde0f3b58dd33b60e0b82b4515f9f1cf60f5bb2bfbd0e34efa917627` |

At the follow-up revision all 167 selected root tasks passed with unchanged
source. The selection covered the verification tooling, static checks, all
TLA+ and downstream tasks, three source audits, native CLI and Chat, and
the release documentation test. The original delivery replay still matched
29 installed checkpoints and retained the short-receipt counterexample.
The new expiry pilot ran as a separate task.

The follow-up marketplace CLI build embedded all nine contract families.
The exported source checker reproduced the repository report exactly.
The replay again observed refusal of a blind retry with the original 32
bytes retained. All 23 checks matched expectations. The implementation
remained unresolved and no family was imported. The source closure matched
the initial marketplace run. The updated tool produced a separate installed
Wasm with SHA-256 `c0bc6b8ba8590f4fff0fc13695cbd2df917ad62d74c88c574c47c7e2c8648d20`.

The opt-in Chat pilot at the follow-up revision had source inventory
SHA-256 `bf9d94ff3f2a7f45273bc92dcb11897908dddb80c50ea71b4c5849ed6305703c`
and Wasm SHA-256 `b097d28370eee50a14eb65328084835c32fa00c5121e002928ef7bc145007ec9`.
The SDK scenario manifest bound producer inputs to SHA-256
`3a0129aa764ea7c78937308183648cb35586f4daea66a2c56e5d89616d665629`.

See the [downstream implementation checklist](../../../../verification/docs/downstream-app-proofs.md#9-verify-a-reducer-through-its-private-memory)
for the proposed SDK work and acceptance checks.
