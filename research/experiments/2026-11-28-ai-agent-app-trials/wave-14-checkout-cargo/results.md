# Wave 14 results

Cargo onboarding reached a passing installed prototype earlier in all three
pairs, by 24 seconds to 2 minutes 8 seconds. All six apps passed all six
business cases in an independent rerun on fresh PocketIC canisters. Each app
used the version 0.1.2 CLI's fresh-install runner with the generated Wire
client. Cargo was also faster through handoff and used fewer recorded total
tokens in every pair. Most time savings came from setup.

The public prompt, CLI, packaged skills, and dependency sources were enough
to build all three Cargo apps from cold homes. A GitHub checkout still
offers direct access to integration fixtures and harness tooling for SDK
investigations. The checkout agents used source-built copies of the CLI
and the tagged Quickstart for this comparison.

## Elapsed time

Times in minutes and seconds are cumulative from each agent's turn start.
Setup means the pinned compiler, app skeleton, and SDK dependency resolution
were ready. Build means the first prepared **application** Wasm. Installed
means the first local install that passed all six cases. Handoff includes
the agent's replay and notes.

| App | SDK route | Setup | Built | Installed | Handoff | Cases |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tool Library | Checkout | 2:30 | 7:49 | 7:53 | 10:44 | 6/6 |
| Tool Library | Cargo | 1:41 | 7:28 | 7:29 | 9:26 | 6/6 |
| Event Permits | Checkout | 3:27 | 9:51 | 9:52 | 12:10 | 6/6 |
| Event Permits | Cargo | 1:48 | 8:06 | 8:11 | 10:25 | 6/6 |
| Scan Archive | Checkout | 3:33 | 8:09 | 8:33 | 11:00 | 6/6 |
| Scan Archive | Cargo | 1:42 | 6:18 | 6:24 | 8:34 | 6/6 |

Median paired time saved by Cargo was 99 seconds at setup, 105 seconds at
first build, 101 seconds at first passing install, and 105 seconds at handoff.
These are respectively 48%, 18%, 17%, and 14% median paired reductions against
checkout. After setup, the time to the first passing install differed by at
most 26 seconds in any pair.

Each agent worked on the same host with GPT-6.2 Sol at ultra effort and the
default service tier. Each pair started within six seconds. The archive pair
started after the first two handoffs and overlapped the tail of the first batch.
All agents started with separate empty caches and the same supplied PocketIC
executable. The setup measurements exclude procuring Node, Rustup, and PocketIC.
Replay used each trial's warmed dependency caches and fresh artifacts and
canisters. These are three independent paired prototypes with different app
implementations. The results describe these trials and do not estimate the
population-wide effect on all apps or agents.

## Inference usage

Provider telemetry counts each agent turn, including issue recovery, the
agent's replay, and notes. Reasoning tokens are already part of output.
There were no recorded compactions.

| App | SDK route | Uncached input | Cached input | Output | Reasoning within output | Total |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tool Library | Checkout | 119,120 | 3,649,920 | 23,087 | 4,421 | 3,792,127 |
| Tool Library | Cargo | 86,993 | 2,983,168 | 21,236 | 5,918 | 3,091,397 |
| Event Permits | Checkout | 120,154 | 4,921,088 | 27,396 | 6,303 | 5,068,638 |
| Event Permits | Cargo | 114,181 | 2,777,728 | 25,175 | 6,395 | 2,917,084 |
| Scan Archive | Checkout | 102,510 | 3,644,672 | 24,907 | 6,750 | 3,772,089 |
| Scan Archive | Cargo | 122,976 | 2,667,264 | 19,698 | 5,567 | 2,809,938 |

Cargo used 18%, 42%, and 26% fewer total tokens in the three pairs, rounded
to whole percentages. Cached input accounted for most of the difference.
Cargo used fewer output tokens in all three pairs and fewer uncached input
tokens in two. The Cargo archive used 20,466 more uncached input tokens than
its checkout counterpart. Dollar cost depends on the model's rates for each
token category and available billing data.

## App quality

| Business brief | Independently replayed behavior | Differences in the delivered apps |
| --- | --- | --- |
| [Neighborhood Tool Library](tool-library.md) | Each seeded 36 tools. Both passed exact branch paging, staff-only writes, real queued contention, private receipts, and a delayed return after another checkout. | The Cargo app records a return timestamp and gives staff paged borrower history. The checkout app accepts readable item codes and tests maximum-width codes and request references. |
| [Community Event Permits](event-permits.md) | Both passed each reviewer order, exact review retries, denial, private document checks, late-in-window approval, and query-only expiry at the deadline. | The Cargo app preloads eight fictional permits, admits 64, and tests maximum legal UTF-8 field sizes. The checkout app creates all ten fixtures through ordinary intake and admits 128. Both derive undecided expiry from the clock. |
| [Town Scan Archive](scan-archive.md) | Both resumed an exact 2 MiB scan at 1 MiB, rejected conflicting repeats, hid complete unpublished drafts, replayed the old bytes during replacement, and required older readers to restart after publication. | The Cargo app allows a zero-length declaration and pages two titles. The checkout app requires a positive declared length and supports a caller-selected page size up to 16. Both enforce the 256 KiB part limit. |

Each replay checked the installed Wasm digest and executed the app's six
case assertions with its own generated IC Wire client. The locked app
graphs each contained 23 SDK packages. Cargo digests matched the released
archives. In the checkout apps those packages resolved to paths in the
pinned clone. The apps are local prototypes, and these checks cover fresh installs.

## Friction observed in this run

- Checkout required repointing the starter manifest to the clone. Two agents
  initially tried installing the CLI from source with the workspace's
  default wasm64 target and recovered by specifying the host target.
  The archive checkout also restored its private SDK clone after app
  formatting traversed the path dependencies. A checkout onboarding recipe
  can give a native CLI command and package-scoped formatting.
- A cold cache with an app-level Cargo fetch lacked the pinned compiler's
  `build-std` dependencies. Both routes encountered `rustc-demangle` fetch
  failures or misses. A locked online canonical build, or a target-specific
  locked fetch before an offline build, resolved them. Documenting that
  distinction near the locked build instructions would avoid an extra attempt.
- Both permits apps used the exact nanosecond clock API exposed by the local
  PocketIC server to check the deadline boundary. The bundled PocketIC JS
  setter uses numeric milliseconds. The exact-time test recipe remains worth
  sharing in the packaged test guide.
- All six agents ran `cdk-rsx test` through the prepared client. Their app
  scenarios supply business data and assertions. The CLI handles the
  fresh install, constructor, manifest checks, transport setup, and installed
  module hash.

## Notes and raw local evidence

The app code, run output, and per-agent notes are in the ignored trial
directories. Each has a runnable README and a case-by-case assertion map.

| App | Checkout notes | Cargo notes |
| --- | --- | --- |
| Tool Library | `playground/wave14-tool-checkout/notes.md` | `playground/wave14-tool-cargo/notes.md` |
| Event Permits | `playground/wave14-permits-checkout/notes.md` | `playground/wave14-permits-cargo/notes.md` |
| Scan Archive | `playground/wave14-archive-checkout/notes.md` | `playground/wave14-archive-cargo/notes.md` |

The independent replays matched these prepared and installed Wasm digests.

| Trial | Wasm SHA-256 | Replay output within the trial |
| --- | --- | --- |
| Tool Library checkout | `883d20d7c5b70af35a513f3d9d0dfe0ec56c4271b3fbf434833a5c7734c56e66` | `runs/replay.G2Jt8v/` |
| Tool Library Cargo | `bb3d384223c75388d141119bf140fa58ab2681600f7644cdad3ef89640545dc1` | `runs/replay.OVNiv2Ib/` |
| Event Permits checkout | `35e7b36c3785301bd64ae9511ed0ecfe51cf1abe803b7e5b7483e7e38a893544` | `runs/replay.crUDmYG2/` |
| Event Permits Cargo | `80165f6cb1a56e647e8abec11126772ba97dadfd1684ca879612f2f8e1c17d24` | `runs/replay.vvlSKz/` |
| Scan Archive checkout | `befcce1b7a395bc603a45c91b75d59ce800a0708b5c6ffa7786ec2b17a511ec8` | `runs/replay.LJlFP1/` |
| Scan Archive Cargo | `8555ae25ef776cca8cf8f692e640ceb1b8af22c5a61c8c3c4c8f5c9203c23b6a` | `runs/replay.sMTQG6h2/` |

## Release and earlier findings

All six assignments use source `aca898b801c8a748472906a6287e2e3f7e28da7b`,
tagged [CDK RSX 0.1.2](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.2).
The CLI package is [cdk-rsx-cli 0.1.2](https://crates.io/crates/cdk-rsx-cli/0.1.2).
The package rehearsal checked 62 archives. The 39 updated archives matched
their public sparse-index checksums. The remaining 23 versions matched the
previous release's registry checksums. The staged CLI built with stable
Rust 1.100.1. A separate public Quickstart installed the CLI with the
documented nightly, verified the checksums of all 21 SDK crates it
resolved, and passed fresh and KEEP tests using PocketIC 16.1.0.
The local release checks passed the CLI and Wasm native suites and the
five static suites. The packaged Ashroot migrations and rollback, Takt
starter, and Rechain starter all passed locally.

The [Wave 12 onboarding report](../wave-12-agent-prompt/overview.md#follow-up-from-the-trials)
found that new app agents reconstructed fresh-install harnesses from the
KEEP runner. Version 0.1.2 exposes its install and scenario check as
`cdk-rsx test --artifact … --scenario … --output …`. The two commands
share artifact verification, constructor handling, generated client loading,
and the PocketIC setup using short scratch paths. The fresh runner records
the installed Wasm hash and assertion outcome. Quickstart exercises both
commands. The native and installed regressions also covered a non-unit
constructor, a failing assertion, an existing report path, and a long
temporary-directory path. [Consumer testing guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally)

Version 0.1.2 also ships the Ashroot database-level reopen and relationship
reindex guidance, the Wasm validator's corrected release label, the generated
TypeScript module list, and safe CLI help for the Wasm utilities.
[Wave 12 evolution findings](../wave-12-agent-prompt/evolution.md#follow-up-from-the-evolution-trials) ·
[Wave 13 browser and CLI coverage](../wave-13-browser-cli/overview.md)

The following gaps still have narrower workarounds.

- The browser trials verified signed JavaScript calls in a real local IC HTTP
  gateway. The packaged example uses PocketIC JS 0.16.1. The browser trials
  either used the JS 0.25.0 gateway helper or set up the gateway separately.
  A browser starter should ship a tested gateway setup and the complete generated
  Wire file set. Deadline tests using a gateway need aligned replica and host
  clocks. [Browser findings](../wave-13-browser-cli/overview.md#browser-integration-findings)
- Constructor tuple guidance and concrete Rust signatures live in separate
  examples. The Wire guide gives the encoding rules. Quickstart and the
  checkout fixture provide examples to consult when changing the type.
  [Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
  [Checkout Quickstart](../../../../tests/canisters/quickstart/README.md)
- Complete Store owner conversion, a Takt timed wait through KEEP, and
  independent Rechain history verification still require assembling examples.
  The checkout has Store arena and Hylix tests, Takt pending-work tests, and a
  Rechain verifier for the source and archive endpoints. The packaged Rechain
  starter uses `history_page`, while the checkout verifier expects
  `get_blocks`. Exposing reusable scenarios from the owning crates would make
  these flows easier to reproduce from Cargo.
  [Evolution findings](../wave-12-agent-prompt/evolution.md#follow-up-from-the-evolution-trials)
- Profiling replay in Wave 13 used the profiler's optional Python exporter for
  trace extraction. The CLI verified and symbolized the result. The profiling
  app's installed run and instruction count were reproduced.
  [Profiler replay](../wave-13-browser-cli/overview.md#ripple-catalog-profiling-replay)
