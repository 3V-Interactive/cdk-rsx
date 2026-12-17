# Where app authors lose time or coverage when proving a custom protocol

**The largest risk was leaving a necessary state distinction out of two
places at once.** A deliberately incomplete model and Rust observation
agreed on all 96 transitions of their graph. Two short histories on the
actual Store returned different results for what the graph treated as
the same input. A four-step installed comparison exposed the discrepancy.

The [DeFi rehearsals](../2026-12-17-icrc-defi/README.md) left open whether
an app author could close these gaps without new SDK features. We tried
an app-defined provider, alternate histories, a direct installed comparison
with an external ledger and an independent TLC reader. All four worked
without changing the SDK. Their evidence has different scopes.

## One state needs more than one test history

The [Rechain starter](../../../../verification/proofs/reducer-graph/NoticeRules.tla)
accepts increasing notice numbers with gaps and returns the zero-based
append index. We left the production app unchanged.

| Model and observations | Result |
| --- | --- |
| Keep the full model, report only the last number | The checker rejected two modeled states with the same coordinates. |
| Remove the count in both the design and native observation | Four states × 24 actions matched. The reduced design assumed every nonempty register was reached in one append. |
| Follow the actual installed path through an invalid request and notices 1, 2 and 3 | Both sides predicted a commit and last number 3. The reduced model expected reply 1. Wasm returned 2. |
| Restore the count on both sides | Seven states × 24 inputs matched natively. All four installed steps matched on the same Wasm image. |

The [native helper](../../../../verification/proofs/reducer-graph/reducer_graph.rs)
reconstructs **one shortest prefix** per observed state. For last number 2,
it used the history `[2]`. The prefix `[1, 2]` reaches the same shortened
observation with one more record. The model also forgot that history, so
the checker had no remaining modeled distinction to reject. This result is
within the [documented scope](../../../../verification/docs/workstreams/reducer-graph.md#interpret-the-result)
of the command. The graph digest identifies exactly the graph that was
checked.

A small app-side native test tried every one- and two-notice prefix over
numbers 1 through 3, then each possible next number. It compared outcome,
reply and successor for identical observation and action pairs. It caught
the disagreement on the next notice 3 before a Wasm build. The full
projection had no conflict in that test. This bounded challenge cannot
establish that every hidden field is irrelevant.

For a new application, try histories that agree on a business total while
differing in the operation ID, caller, pending attempts, index membership
or sequence number. Exercise the same next action from both. Preserve
the differing history when a test finds a conflict. An editable helper for
this test would have been more useful than another built-in business rule.

## A custom provider can live entirely in an app

We put a provider module outside the design directory. It charges one
extra credit on first use of a pass. Four starting credits and two possible
request sizes give four reachable states. We imported the provider with
`--module` and reused the same rule operators in the design and graph.
A Python command supplied its own independent implementation and emitted
the [graph record format](../../../../verification/tools/reducer_graph.py).
Both `portable` and `ic` produced the same eight transitions, five commits
and three refusals. Reporting a receipt one credit too small failed on
the first action even though the balance was correct. No new proof target,
Rust integration or registered token standard was necessary.

This exercises custom code in a trusted process. It covers no installed
provider. The optional standard catalog describes available reviewed
libraries. The general [model commands](../../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/model.rs)
accept app modules. The separate [workflow property checker](../../../../cdk-rsx/crates/cdk-rsx-cli/src/prove.rs)
expects a prescribed base and safety configuration. A custom result
remains separate evidence and cannot be automatically imported as a
workflow guarantee.

## Joining an async app to its installed test

We reused the previous repayment desk, including its unchanged Store
owner, public endpoints and external ledger decoder. Its original 72-edge
native graph began after opening a loan. The [installed observer](../../../../cdk-rsx/crates/cdk-rsx-cli/assets/graph.mjs)
starts at fresh installation. We added the empty state and the controller's
open action to the model and native driver. The adapter changes added
14 lines to TLA+ and 18 to the Rust test, with six and eight deletions
respectively. The new generated-client scenario took 65 lines.

One `model compare --target ic --standard icrc` matched all 100 native
transitions and five distinct installed steps. We opened a loan, refused
a deposit with the wrong memo, accepted payment at block 2, refused the
repeated claim and refused a second open. The app scenario independently
checked the external ledger's recorded transfers, exact duplicates, fees
and balances. The native graph checks the desk's response to projected
deposit inputs. It does not enumerate the second canister's execution.

A second run reproduced the same Wasm, native graph digest and installed
observations. In a temporary clone we changed only the async lookup to fetch block
`min(id, 1)`. The unchanged native owner comparison still matched. The
installed path failed at step three. The model expected a receipt for
block 2 and zero outstanding. The app returned WrongBlock with 1,000
still due.

**For automation, check the process exit status and the top-level
`report.json`.** The intermediate `installed-test.json` said `PASS` in
both fault experiments because the scenario successfully collected the
observations. The final reports said `refuted` and contained the mismatching
edge. A passing combined check needs `status = bounded` and
`installed.status = matched`. The current refutation retains the installation
identities and counterexample but omits the native counts, graph digest,
standards and full input map present on success.

Each installed edge requires one completed generated update on the primary
canister. Generated queries read the initial and subsequent states. The app
can interact with a second canister in its scenario. Several outstanding
primary requests and intermediate checkpoints within one public update
need a separate scenario. For example, the original vault graph splits
reservation from settlement. A successful public deposit can complete
both in one call. In a separate synthetic comparison the reservation edge
disagreed with that final outcome. An app-owned rule that composed the two
edges matched four synthetic public calls under a successful-peer assumption.
That exercise did not check an installed vault or cover a lost reply.

## Reading complete schedules without console parsing

The normal check of [LedgerDesk](../../../../verification/proofs/icrc-ledger/LedgerDesk.tla)
reported an empty safety action list and three `Submit` names for the
duplicate witness. We needed the actual calls and expected observations.
Using the [exported sources](../../../../verification/docs/workstreams/app-kit.md#bring-your-own-model-or-checker),
an app-owned Java reader walked the finite Init/Next relation through
TLC 1.7.4's `FastTool` API after the regular CLI check. The app defined a
TLA+ projection over each pair of states. The reader retained edges before
deduplicating destination states. It read no console logs.

We checked the module, configuration and JAR hashes, exploration counts,
parent prefixes and terminal loops. All 251 observations matched the
previous text-based adapter after JSON normalization. The 212 complete
schedules again matched all 539 calls to the installed ledger. Changing
one retry memo still exposed a second payment. The reader rejected a
missing row, a submission turned into a self-loop and a changed input.

The reader is a second trusted piece of app tooling tied to the pinned
TLC version. The ordinary safety check remains authoritative. This model
retains request history in its states, which makes the leaves enumerable.
A state graph with merged histories or cycles does not by itself enumerate
each possible execution. The adapter supports the values used in this
experiment. A general reader needs explicit handling of value types,
bounds, action parameters and unsupported model features.

## Which changes would help

| Priority | Observed friction | Smallest useful improvement |
| --- | --- | --- |
| 1 | A shared omission in the model and Rust adapter passed a full projected comparison. | Add an editable example that tries alternate prefixes and carries a distinguishing sequence into the installed scenario. |
| 2 | A successful observation file can accompany a failed comparison. | Put the final verdict and phase in one place. Preserve input and graph identities on an installed mismatch. Teach the skills to read the combined report. |
| 3 | Complete typed replay needed an app-owned Java reader using a version-specific API. | Consider opt-in structured edge export with a caller-defined projection. Let apps supply codecs, clock and principal mappings and scheduling policy. |
| 4 | Model checks and comparisons resolve application modules differently. | Show the dependencies a command will stage, and accept the same resolved sibling once in an explicit list. Keep conflicting definitions an error. |

The following workarounds already work in the packaged CLI.

- [Check](../../../../verification/tools/app_kit.py) automatically stages
  sibling modules. Passing the same sibling again failed with a shadowing
  error. [Compare](../../../../verification/tools/reducer_graph.py) needed it
  explicitly. Put shared providers in another directory and pass each with
  `--module`. Selecting a standard makes its modules available. A comparison's
  list of files alone cannot establish that the model used those modules.
- For native-only checks put Cargo's `--offline` after the `--` separator.
  The CLI's own flag applies to verification of an installed build and
  requires the build and scenario options.
- Iterate on app-owned models and native checks first. Freeze all proof and
  imported scenario sources using `build --source-file` for the installed
  check. A byte-identical copy of a rule at a new path passed native
  comparison but failed the [build input check](../../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/inputs.rs).
  Retain this provenance check. A preflight listing missing files would
  reduce rebuilds.

The evidence supports keeping payment policies, ledger bindings and
business invariants in the app. No runtime, CLI or skill changes were
made in this investigation.

## Rehearsal identity

The unified checkout was `93b6bb9aa931c46e2a5cc38b2a72f36494c14440`
and the SDK tree was `b11b7b22f88b92023ae65fd41db99d425a109af1`.
We staged 67 registry packages and used the packaged CLI 0.1.5.
The prior desk's lockfile pinned different checksums for packages at
the same version. The disposable copy was locked against the new private
registry. This is a local package rehearsal, with no published replacement.
We used the same compiler, TLC, PocketIC and DFINITY ledger pins as the
[DeFi trials](../2026-12-17-icrc-defi/README.md#rehearsal-identity) and a
JDK 21 for the reader.

| Input | SHA-256 |
| --- | --- |
| SDK export | `e6a2c8357737e9e52f85d7f4e5ed65ef461db84f5f394ce3c1cefe40e5960446` |
| SDK-SOURCE.json covering 2,219 files | `66cf33f1b3e96070bae542003f8241dfefdc76569a660a3dac984ef96fc69341` |
| Compact sorted JSON map of package name-version to archive digest | `9cc5f6ff57b0ec9e32abd850047c0df8c7290fa2fb5d109f3215e47463ed720d` |
| CLI crate | `bd66b0ec78c53a347f3c2394a2a76f00ac91c19e3453928f854344bf597ce659` |
| Notice app with both observation paths | `e5e15f70940d8f74cdf57c1b025c93da95fcf56cc592f306b18e25509eec434b` |
| Repayment desk | `c0a4e93991b50b044bb0efbaf54bc18dbce5b75744787543c65eccb2eea48f91` |
| Desk with changed lookup | `bce16ed6d7ca186aa572fe3570dfb5b1f7c61577bceeab640662e259802f95bf` |

The local, ignored `playground/proof-friction` directory retains the
application sources, readers and reproduction scripts. Generated trials
and dependency caches are disposable. Neither the finite models nor the
installed paths prove universal application safety.
