# When the same Store reducer tree runs with and without history

The road register has one parent, a counter and a private Ashroot
directory. The parent prepares a new serial, the counter prepares an
increment and the directory can still refuse the road or zone. All
three have to accept before Store applies the first change.

The [service](../../../../tests/canisters/nested-owner/src/notices/mod.rs)
constructs the tree once per action. Its public operation authorizes the
whole tree through Rechain. Only the native test can also reach the raw
tree and run it on a second installation with no history. The directory
and counter know nothing about recording. The thunk remains responsible
for authentication, selectors, action choice and responses.

## What the checks distinguish

- The [TLA+ comparison](../../../../verification/proofs/nested-owner/Nested.tla)
  explored 74 states and 20 actions per state. Both native paths agreed
  with the modeled result for 220 commits and 1,260 refusals. The checks
  read the child slots again and compared the serial, count, local
  preference, rows and both indexes. No extra block survived a refusal.
  This finite graph stays below the history capacity.
- A mutation made the count depend on an unlogged display preference.
  The first publication after enabling the preference counted twice.
  The model expected one. The two native paths alone would have agreed
  on the same error. Separate compiler controls rejected a parent
  importing the directory key and an endpoint accessing the raw tree.
- The [Kani harnesses](../../../../verification/docs/workstreams/rechain-pure.md)
  checked the actual Store tuple and Rechain wrapper with modeled loans.
  All three positive harnesses passed and reached all 17 covers. Routing
  the change to the receiving wrapper's owner failed the designated
  assertion. These harnesses use a native, single-action model with
  three-byte records. The backing engines and IC rollback require
  separate checks.
- The [mixed-engine test](../../../../cdk-rsx/crates/cdk-rsx-store/tests/reducers.rs)
  kept an extra read loan on the last Hylix child. The trace showed
  three decisions, two Nyxus writes and a panic when the last write
  could not acquire its loan. The test discards the native instance.
  It also checks that a business refusal takes precedence over a later
  busy owner and that a corrected action can proceed.
- The [collection checks](../../../../verification/docs/workstreams/owner-collections.md)
  discharged 19 Z3 laws with 11 witnesses and 17 counterexamples.
  Each engine matched 55,296 native point cases. Both routes on each
  engine agreed on 4,608 transfer inputs, including 528 successful
  inverse transfers. General collection correctness remains open.

## Installed boundaries

The nested register passed 121 submissions on local PocketIC. The
listener trap rolled back history and both children along with the
serial. Nine original actions replayed on a fresh canister. The local
preference survived KEEP on the original and stayed at its default on
the replay. A full history refused the next publication and still
allowed a local preference change. The generated road example also
retained nine notices and checked 64 records through both clients.
Both runs used the same image on each side of KEEP.

### A late write failure with no history

We generated a disposable quickstart app with three independent Nyxus
counter services in separate root slots. Each reducer used checked
subtraction. The action was a debit amount. The thunk formed
`(a, (b, c))` and asked the third service to hold an extra read loan
around dispatch when fault injection was enabled. A test decorator on
that last child observed `Borrowed` after the two earlier commits. Its
diagnostic hook read the three counters, printed the values and returned
the original error. The controller fetched the IC log and a fresh
anonymous query read back the persisted values.

Two fresh installations produced the same observations. Starting at
`(9, 6, 3)`, a debit of one gave `(8, 5, 2)`. Debits of the maximum
`u32`, six and three were refused by successive owners without a write.
The next debit of one with the loan held logged `(7, 4, 2)`, then trapped
with `Store invariant: Borrowed`. The query still saw `(8, 5, 2)`.
A retry without the loan reached `(7, 4, 1)`.

In the control the decorator returned `Ok(())` after printing the same
failure. The ordinary scenario detected the missing trap. A separate
run confirmed a success reply and persistent `(7, 4, 2)`. Custom
committers must propagate storage failures. The dispatcher cannot
detect an error the child hides. These observations cover one
synchronous message on PocketIC 16.1.0. They establish no rollback
across a suspension or on another canister.

Both builds used the checkout CLI and a lockfile resolving 21 SDK
packages locally. Each source inventory covered 254 files. The app
and its scenario were the only changed inputs.

| Build | Source inventory SHA-256 | Installed Wasm SHA-256 |
| --- | --- | --- |
| Propagate the error | `f539495ad6242f4095d6d2c8e9a702cb58ebbc9060ac86b03a538e50a18fd016` | `b10533431944eb994a055a122e6994312ac540efe6ca2847582dd333005db9ae` |
| Suppress the error | `1575a2e5163cab96d3e0001ded0aff15566030e2e55e56e83d2755507cc78f29` | `a499633dd4ca06fc47c91c30c50c0f52b12ad10a30f80306c94f188fd31d0933` |

## Reproduction and identities

Use the [prepared test harness](../../../../docs/testing.md) with the
pinned compiler, Kani, TLC, Z3 and PocketIC. Give each run fresh output
and an isolated dependency seed.

```sh
python3 -B tools/test.py run --task proof:rechain-pure --task proof:store-finalization --jobs 1
python3 -B tools/test.py run --task tla:nested-owner --task downstream:nested-owner \
  --task downstream:sdk-contracts --task downstream:owner-collections \
  --task tla:model-starter --task downstream:owner-installed
```

The first implementation and Kani run used unified commit
`f580d861397bc9c46dbc91d8056098244b21ef27`, SDK tree
`b74a59fb3f00a244333e63c57541f3dc612a9bdd`. The first source audit
detected the old Chat fixture digest. Only its preparation and commit
signatures had changed. The delivery replay manifest was updated at
`08f77eba6fc68a00d5f74b4f1f8443b411a6a114`.
The Store scenarios joined the downstream inventory at
`bc6836e6df43d2e7ee896681affd03b739704583` with that same SDK tree.
The contract inventory includes test fixtures and has SHA-256
`8c81cf5de8a9b3c162537924acc0cbb17b113cbf8bbc0d9eded33b21616b8384`.
All 30 native scenarios passed. The two Store targets have independent
logs. The report keeps these results separate from general application
invariants and Wasm claims.

The corrected replay run checked 29 PocketIC checkpoints. A new execution
without transaction expiry could still repeat a peer effect after receipt
eviction. In the separate expiry test the peer refused the expired
transaction and the sender reconciled to sequence one. The fuzz smoke run
passed 174 seeds and 2,176 generated cases across 34 targets. These runs
used the replay manifest revision above.

The 99-task clean run on the expanded inventory included all source
audits, the app kit, the model starter and the installed owner and
nested-owner checks. The same revision passed all 1,567 verification
tool tests. A fresh five-task run repeated the Rechain and Store
finalization proofs, their negative controls and three source audits.
A separate installed run on the implementation revision passed the
Chat lifecycle and Rechain archive evolution checks.

The original nested installation used Wasm SHA-256
`416f3ebff6954b7fea95032ca232157d2c6d084a77d4103a4e1ca2e2d0a4521e`.
The fresh checkout of the expanded inventory used
`2f9925a36a38456c568d3b40bed0c534f08f8ac70745a558e5b158026c3d1fef`.
Each image was exercised independently.
The road example used local SDK dependencies. Its 532-entry source
inventory had SHA-256
`3652f64dde51e9b331ccf8767a20e1797925c716bca1773f1fe753e127620e7f`
and its Wasm had SHA-256
`e2e9bf8f30a792c75ee2db2018034c3c5839e807fe4c5418fe1f8806863e72f8`.
The PocketIC binary had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
