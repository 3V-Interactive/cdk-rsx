# Cargo CLI app trials

Five agents started fresh app slices from a Cargo-installed CLI and staged
registry packages. Apps and working notes live in ignored `playground/`
directories. The trial instructions kept all canister operations in local
PocketIC and asked agents to simulate the production decision only before an
explicit upgrade exercise.

## Inputs

- Local staged SDK source snapshot `720cd767841218262df89e29aa89a017b67fd79e`.
  The stager verified 40 package archives. Release-input receipt SHA-256
  `c45587f7b2147d03d94050bfba5213e87042f1a21940ac7191dd4394186f4a92`.
  The SDK package version in the rehearsal was `0.1.0` and the package bytes
  came from that local snapshot.
- Cargo-installed `cdk-rsx` SHA-256
  `a07e9935c5ed4705c5abafdb0a9c220882c7d92cc05bab3d9dab9cbcb8d4b9e2`.
  Each trial used its own Cargo home, target, and results; the staged
  Cargo directory source and package archives were shared read-only.
- Pinned nightly `2026-10-15` and public PocketIC 16.1.0, binary SHA-256
  `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
  The profiling trial also used public RSX Profiler `v16.1.0-profiler.1`,
  binary SHA-256 `168867c6b7f406c9ba69b4826daf3cf4e5723582d8968c55fe7a7e38819ff67c`.

[Consumer workflow](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

## Tool controls

The installed CLI scaffolded the Cargo-packaged Ashroot example, selected its
own evolution skill with five core skills, and resolved its guide from the
staged Ashroot package. Two exports of the archived v0.1.0 Quickstart's Wire
manifest matched byte for byte. The SDK maintainer qualifier tests exercised
binding candidate receipts to the exact CLI executable. A production
cross-builder qualification needs its own populated preservation evidence.

The maintained Ashroot fixture passed populated Reindex and Recode through
one local canister. A duplicate uniqueness control with 128 rows per source
table trapped, preserved the old module and stable memory, and accepted a
fresh old-client insert. The Rust symbolizer reproduced an existing captured
trace's 30 blocks, 60 points, and 56 exact source snippets from a relocated
verified bundle and refused a trace from a different installed module.

## Installed app checks

| App | Observed result | Working notes |
| --- | --- | --- |
| Neighborhood repair forum | Populated V1→V2 KEEP retained 26 same-day threads and 17 replies. Both clients decoded the same 9,956-byte V2 page. A required-field control admitted retained state and refused the original request. A clean replay reproduced both outcomes and byte-identical Wire manifests. | `playground/xx1-cli-trial/notes.md` |
| Rental maintenance desk | Reindex preserved 65 orders and added an ordered property-and-deadline queue. SetNull cleared 20 contractor assignments. The uniqueness control preserved all rows, the original index, and a fresh old-client write. The documented replay and a CLI-plus-Node run both passed. | `playground/xx4-cli-trial/notes.md` |
| Support operations dashboard | Generated clients checked 2,048 tickets against an exact host oracle, idempotent retries, and atomic refusals. The released profiler recorded a 128-ticket intake and a 512-row summary. The Rust CLI resolved 104 of 104 requested source points and refused a trace with a changed module hash. | `playground/xx13-cli-trial/notes.md` |
| Event permit portal | Takt scaffold preserved an edited operation, and both check-project and build pointed a generated error back to the JSON. KEEP retained 24 completed permits; V2 applied its new admission cap to fresh requests. A changed saved tag rejected KEEP, preserving all outcomes and fresh V1 writes. | `playground/xx20-cli-trial/notes.md` |
| Public purchasing archive | Populated V1→V2 KEEP preserved the history. Both clients verified 24 payloads and links in three full pages. The V1 award projection skipped the new informational kind and still read later awards, while V2 read the optional funding source. Capacity and access refusals passed. | `playground/xx16-cli-trial/notes.md` |

## Findings and follow-up

- **The shared commands earned their place.** One local runner supported
  original-client compatibility, typed table migration and explicit rollback
  without absorbing app assertions. Skill sync selected the right versions
  and preserved edits. The forum control demonstrated that compiler-policy
  preflight and Wire compatibility provide separate evidence.
- **The lockfile needs an explicit handoff.** Several agents installed skills
  before adding dependencies and then hit Cargo's locked-file refusal. The
  consumer guide now documents the refresh step and the pinned Cargo. The
  staged host has a Cargo wrapper pinned to a different toolchain. Ordinary
  CLI commands selected the correct compiler, and `rustup run` with the
  configured nightly refreshed the lock without relying on that wrapper.
- **Keep the authoring examples close to the packages.** The Ashroot template
  was immediately available and useful. Takt and Rechain example links pointed
  at the local, unpublished staging commit, so agents had to learn startup
  wiring from shipped Rust sources. Publishing the source commit resolves the
  staged links. Small Cargo-materialized starters would also remove the remote
  example dependency. Takt's starter should show root/service error agreement,
  the unit constructor signature, and the Tagged feature gate.
- **Put common instructions in one guide.** The generic rehearsal contract
  was discoverable only under Ashroot and the symbolizer command only in the
  shared profiling guide. The former now lives in the facade consumer guide
  and the latter in the facade profiling guide. Rechain history guidance now
  points to the exact package-key registration in the resolved Wire guide.
  Rehearsal images expose their matching payload codec for record tests.
- **Let custom PocketIC builds specify their loader path.** The bundled
  starter strips the ambient Linux loader path, which hid the released
  profiler's `libunwind` on this trial host. The starter and rehearsal runner
  now accept `POCKET_IC_LIBRARY_PATH` for the child process. The updated
  starter passed with both stock PocketIC and the profiler. The updated
  rehearsal retained a populated value through the profiler and exposed the
  verified payload codec.
- **Live-source verification caught real mistakes.** It named a changed test
  runner or README, and an in-flight source edit stopped artifact publication.
  A saved V1 remained usable through rehearsal after the live source moved on.
  Test authors should finish host scripts before freezing a build or place
  them beside the application source tree.

The five installed slices exposed developer workflow gaps and app authoring
errors. The exercised runtime paths completed their stated checks. The
permit case covered completed executions, the archive case covered one
installed chain, and the dashboard case attributed one controlled trace.
Wire manifest export makes the reviewed contract visible. Directional
schema compatibility still needs the upstream comparison rules and
populated client tests.

## Packaged example follow-up

The CLI now materializes Ashroot, Takt, and Rechain projects with their own
generated-client scenarios. Ashroot reuses the maintained mixed-engine fixture.
The Takt and Rechain crate guides and skills point to the starters. The app
guide now uses `cdk-rsx lock` for dependency edits. A locked build refused a
stale lockfile after adding a direct Wire dependency and preserved the old
lockfile until an explicit refresh.
[Runnable examples](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#runnable-examples)

The Linux x86-64 package rehearsal at
`1728228feb010e1bcdcf08fa50777cab181be0bf` installed the CLI from 36 verified
archives and ran from standalone app directories with Python absent from
the app command path. Quickstart kept the populated counter. Ashroot carried
32 rows per table through Reindex and Recode, preserved a V2 insert, and
checked the resulting `SetNull` relationship. The duplicate unique-index
control retained the original module and stable bytes and accepted a write.
Takt kept 24 completed decisions and accepted a new submission. Rechain
kept nine original notices and filled the 64-record limit through the
generated clients after KEEP. A clean replay at
`625b51e3a033ef8a91ee49981bd5ecf633866850` passed the same checks. Its
`release-inputs.json` SHA-256 was
`2c74fa48012a1731311b0355187b49055fb0702276543e858b84e807b8b6035c`.
[Package rehearsal command](../../../../docs/building.md#rehearse-the-cargo-installed-examples)

The tagged Rechain control used snapshot
`625b51e3a033ef8a91ee49981bd5ecf633866850` and the generated road-closure
starter. The V2 client wrote an optional detour at tag 1. Both clients
verified all 64 record payloads, and the original client kept writing.
The V2 reader decoded both present and absent detours. The CLI package
archive SHA-256 was
`9ffd9601c498e08770803b75c81c883489eea42b6a10d9e8ce568ff504417e21`.
PocketIC 16.1.0 SHA-256 was
`b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.

The Rust Wire exporter matched the four files from the Python implementation
byte for byte. The Rust profiler matched the retired symbolizer across two
execution ledgers, 200 blocks, 24 dynamic sites, and the selection at a tied
cutoff. Historical build and qualification paths retain their existing inputs.

The focused Rust formatting, tests, and host runtime checks passed. The
workspace formatter and strict Clippy reported existing differences and
warnings in other source sections. Installed host validation ran on Linux
x86-64.
