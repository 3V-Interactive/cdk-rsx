# Public-registry CLI app trials

On 2 December 2026, five agents started fresh app slices with the candidate
`cdk-rsx` executable, public crates.io packages and isolated project caches.
They started in prototype mode and simulated the production decision locally
before freezing a supported upgrade baseline. Runnable apps, working notes and
generated evidence live in ignored `playground/` folders.

## Inputs

- The SDK v0.1.0 release is public at `7b3bfc28bee6e5ced52ba797cce7c189a5517f8a`.
  All 61 released package checksums match the staged archives. The public
  Quickstart replay passed with 34 retained scores and a fresh write after
  KEEP once npm received separate user and global configuration files.
  [Release assets](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.0)
- The app trials used a CLI built from the pending SDK changes on the release
  commit and held it fixed across images. Its executable SHA-256 was
  `9b503229bd9c37ee86f70c154e7a526fd981430622bddd4791355e9d1560c81e`.
  The canister dependencies came from the public index. Stock PocketIC
  16.1.0 had executable SHA-256
  `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
- The versioned package rehearsal used isolated commit
  `ae2b71e44ca2f4a019f19f5fcb7a9df463dbbb39` and 36 staged archives. The
  `release-inputs.json` SHA-256 was
  `3b93db297b276f9e4943838baf6dba4e29b7f708b18a1d81782f83f64259298b`.
  The Cargo-installed CLI's executable SHA-256 was
  `e39def6516a23b1795ae7c3dd6c59d788b60b6ad65fcc27370fff7e7516e3c05`.
  The CLI resolves the staged package contents through Cargo, with Python
  absent from its command path. The app trials independently used the public
  registry and the original release's guides and skills.

## Installed app checks

| App | Observed result | Working notes |
| --- | --- | --- |
| Rental maintenance desk | Reindex preserved 96 tickets. V2 paged 71 open rows in groups of 32, 32 and 7, and the original client could still file a ticket. A duplicate-key conversion preserved the pre-upgrade image and fresh writes. | `playground/xx4-registry-cli/notes.md` |
| Local history archive | The original client resumed a half-finished 2 MiB upload after KEEP. Both clients read the exact completed file. The original client skipped a tagged chunk-size hint. A retained-field reorder was rejected and preserved the pending upload. | `playground/xx6-registry-cli/notes.md` |
| Support operations dashboard | The installed app accepted 8,912 observations, passed 19 exact-oracle comparisons and 18 expected refusals. The released profiler produced two matching captures for the CLI's source symbolizer. | `playground/xx13-registry-cli/notes.md` |
| Public purchasing archive | Both clients verified 64 blocks and a signed tip after KEEP. The original award projection crossed an unfamiliar informational action and read the later awards. V2 decoded the new funding tag. | `playground/xx16-registry-cli/notes.md` |
| Event permit portal | KEEP retained 24 decisions and eight active timed reviews. The original client saw their unchanged execution IDs and deadlines. All eight settled on the frozen definition, and V2 applied its new admission policy to fresh requests. | `playground/xx20-registry-cli/notes.md` |

## Findings and changes

- The CLI discovered and installed skills from the published v0.1.0 graph.
  Those skills correctly describe that release's tarball and Python builder.
  An installable CLI release needs the matching facade and library guides and
  skills. Each supported release keeps its own build instructions.
- Cold `docs` and `skills sync` used to print Cargo's failed offline lookup
  before retrying online. Both now resolve through one locked metadata call.
  A fresh public-registry run installed all five core skills without a spurious
  error or a change to `Cargo.lock`. All 13 CLI unit tests passed.
- A separate Cargo install on stable Rust 1.100 failed in the host platform's
  source-policy dependency, which uses nightly tracked proc-macro inputs. The
  package installed with the pinned nightly. The consumer guide now specifies
  the nightly for both CLI installation and application builds.
- Store authoring now links the Hylix service binding and stable provider
  example. The archive trial encountered opaque `Data` field diagnostics
  before selecting the Hylix binding. [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#bind-services-once-borrow-access-per-call)
- The Takt guide now links the driver setup for a timer-only workflow. The
  Rechain guide links the local verifier's PocketIC root key and replica clock
  setup for normal certificate freshness checks.
  [Takt authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#start-with-a-packaged-app) ·
  [Rechain history evolution](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md#define-what-each-projection-can-skip)
- The dashboard installed a profiling skill during a build. The builder
  named the changed file and withheld publication. The consumer guide now
  puts skill sync and scenario edits before the source snapshot.
  [Build Quickstart](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-quickstart)
- The dashboard's flat and nested fixed arrays of records owning Minima
  sketches failed wasm64 code generation with duplicate `drop_glue` symbols.
  A bounded Nyxus `Vec` of the same records compiled. Keep the recorded
  controls for a compiler reduction.
  [Store workarounds](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#work-around-pinned-reflection-compiler-failures)

## Native CLI onboarding follow-up

`cdk-rsx new PATH --agent codex` or `--agent claude` now creates the Rust
starter and installs the skills selected from its Cargo graph. A cold
crates.io counter run built, verified its artifacts, and passed populated KEEP
on local PocketIC. Claude setup selected the Takt skill for the permit
starter. A forced offline cache miss left the new source available for
`skills sync` to retry.

The release matrix stages the same installed CLI executable that ran the
examples on each host. A local Linux release-format check verified the
executable's checksum, created the Rechain starter and its Claude skill, and
opened the 0.1.1 guide from the resolved crate. The matching draft release
receives the native executables and their checksums and notices.
[Agent quickstart](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart) ·
[Native CLI release workflow at the time](https://github.com/3V-Interactive/cdk-rsx/blob/dd8d4fac743f77def9854c7df6dd09a98b60a56d/docs/building.md#attach-the-tested-native-cli-to-a-release)

The Linux x86-64 package replay at `13de4cc33dcb865cc37581c963ec6c44796a6e61`
used `new --agent` for all four starters and passed all installed scenarios.
Its release-input receipt SHA-256 was
`be2fc42105aee3e22b51c8e3df9d1db28803dbc67007e96fdee116697d761e52`.
The tested executable SHA-256 was
`0a44e55ded2873c948fc8c056c3e620bc1066002532a41e82deabf6c01523094`.

## Release checklist

- [x] Publish the first SDK crates and verify the hosted Quickstart.
- [x] Stage a common version for the Cargo CLI and its SDK package cohort.
  The rehearsal uses 0.1.1 for workspace-versioned crates and follows exact
  Candid and management-type dependency pins. Standalone crypto and compression
  packages retain their published versions. The proposed graph has 39 new
  package versions in ten dependency layers. The public index had none of
  those proposed versions at the time of this check.
- [x] Pass the Linux x86-64 staged CLI rehearsal for the four examples.
  Quickstart, Takt and Rechain passed populated KEEP. Ashroot passed Reindex,
  Recode and rejected-migration rollback. Cargo installed the CLI from the
  staged archives and the app commands ran without Python on `PATH`.
  [Package rehearsal](../../../../docs/building.md#rehearse-the-cargo-installed-examples)
- [ ] Confirm the final release commit and run the [packaged-example matrix](../../../../.github/workflows/tools-quickstart.yml)
  on Linux x86-64, Linux ARM64 and both macOS hosts. Check the versioned source
  links and the installed skill and example files in the exact Cargo archives.
- [ ] Publish the new crates in dependency order. From a fresh Cargo home,
  install the CLI with the pinned nightly. Check `new --agent`, `build`, `docs`,
  and a local populated KEEP. Publish the release and switch the SDK site's Quickstart.
  [Release workflow](../../../../docs/building.md#publish-the-cargo-release) ·
  [Agent quickstart](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart)
- [ ] Give six agents the published quickstart prompt and separate business briefs.
  Record the questions they ask, how they find the SDK inputs, and what they build
  and test from a clean Cargo setup.
- [ ] Qualify the exact old and new artifacts before claiming that production
  canisters built with the v0.1.0 tools support KEEP into the new CLI release.
  Same-SDK application trials do not establish that cross-release boundary.
  [Compatibility qualification](../../../../docs/compatibility.md)
