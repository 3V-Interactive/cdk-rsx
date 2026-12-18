# Reviewing the product before implementation and explaining a workflow step

On 18 December 2026 two developers tried the app creation skill with
simulated requesters. One had a rough idea and the other had a detailed
specification. Both stopped for design approval. The test was whether
the developers would find unanswered product questions and exercise the
answers in a model before committing to code.

## What the two conversations changed

A lending club wanted a fair way to share tools. The discussion settled
on the first committed request, an organizer confirming pickup and return,
and a separate no-show decision. A missed deadline must never make a
borrowed drill available. Retrying an old request after returning the
drill must never add the member to the line again.

The hall booking specification had named two stewards and asked for
privacy. Even a response that only says “occupied by someone else”
identifies the other steward. The requester accepted that limitation.
A second subtlety was what to show after losing a release reply. If Ben
has already claimed the hall, Alice needs the current state.

| Design | Distinct states per safety run | Reachable examples | Deliberate faults detected |
| --- | ---: | ---: | ---: |
| Lending club | 1,334 | 11 | 3 |
| Hall | 929 | 13 | 5 |

Each design ran under `cdk-rsx proof check --design-only` with TLC 1.7.4.
The hall author had to give all replies a consistent record shape and
inspect a witness that stopped at the initial state. The lending author
had to initialize safety flags explicitly. The checks address the bounded
models. Neither exercise implemented an app or measured performance.

## What the agent can show

For a purchase, read the fields, handlers, permissions and retry paths
before writing the [step guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#show-workflows-and-profiles-in-chat).
The NFT reservation and the shop's listing lock occur at different
points. Payment can succeed before the shop learns the listing has
changed. The buyer needs an explanation of the refund path. A lost
delivery reply calls for checking who owns the NFT before paying out.

The viewer can reuse an explanation when the same graph takes a different
route. It checks the graph and step identities and keeps the recording
separate. It cannot verify the agent's wording. Review it after handler
or peer contract changes. The workflow report shows named observations
on one model path. Only an Inspector recording supplies actual visits.

- The importer was checked against 51 local PocketIC exports. The shop
  recordings came from the Takt examples at revision
  `602609cacead36a375f0d70776548b820876079d`. These are existing recordings
  from the Motoko project. The installed Rust example uses a separate
  workflow report.
- In Chromium the same 18 explanations appeared when selecting each step
  of eight purchase recordings at 728 and 360 pixels. All 288 selections
  kept technical details closed. Another pass exercised 15 views at both
  widths, including the theme switch and navigation. The browser loaded
  local files without external requests.
- A profiler trace, summary and symbolized export agreed on 453,892
  retained instructions for one query. Heap writes were unmeasured.
  Stable writes were measured as zero. The Heavy16 system archive dropped
  events and predates round snapshots. Round handling used the query
  fixture from IC Profiler `8af7d761dbcec25956bd4671db5e410ed6ed7f95`
  and a synthetic bundle. Separate participant costs used a fixture.
  These checks give no speedup or throughput estimate.

## Source and reruns

The design trials used working copies of the revised skills and CLI on
`e032121f6584bf4217b86e276e3b5761f95bd8fc`. The first packaged run used
`3685ec018cf9c77b1bf17984db8081c81f8cd2e1`, SDK tree
`49c6f2a99859a378d8526925a6f0546ddfcee505`. It completed Settlement and
was interrupted while building a Chat variant. The remaining Chat
controls were run separately against the staged installation. The
installed reconciliation replay had one effect. The retry variant
refuted the single-effect assumption after receipt eviction. This was
a split run with no aggregate release result.

The final widget and guide revision was
`801ee08a654eaebe0f38604fb2be782ce8450307`, SDK tree
`905dd7d4d36a9c842612f862c3e591f08cc0df05`. Both design plans passed
again. All seven tasks selected by `--suite static --task native:cdk-rsx-cli
--task downstream:workflow-ops` passed, including 110 CLI tests across
the native and TLC runs.

A focused rerun built and verified 33 registry archives, installed the
debug CLI offline and generated new Takt and Settlement apps with
`--agent codex`. The installed skill set included guide authoring and
whole-system profiling. Fifteen snapshots and the blank purchase guide
were byte-identical between the packaged and workspace CLIs on the
same inputs. The permit and payment guides both loaded. The payment
design explored 11 states, reached all four requested examples and
detected both deliberate faults.

The [packaged Settlement check](../../../../tests/tools/rehearse-packaged-sdk.py)
passed all eight plan entries, including the local PocketIC KEEP rehearsal.
The installed observations `Blocked`, `Denied` and `Paid` matched steps
6, 7 and 12 on one modeled execution. The workflow claim remains conditional
and general implementation correspondence remains unresolved. The focused
rerun exercised Settlement and the guided views. It did not repeat the
separate Chat controls or qualify an SDK release.
