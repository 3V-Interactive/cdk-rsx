# Cargo CLI workflow inventory

Reviewed the release and checkout workflows at the v0.1.0 source commit
`7b3bfc28bee6e5ced52ba797cce7c189a5517f8a` with the local portability edits
used during this review. The previous release replay verified an external app
from staged Cargo archives with the tools bundle providing the host builder.
[Public release](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.0) ·
[Prior rehearsal](consumer-release-review.md)

| Existing input | App-facing use |
| --- | --- |
| `build-app.py` | Select the pinned compiler and host target, resolve the locked app, build its native Wire descriptor and raw Wasm, snapshot sources, and publish the verified artifact set. It loads a separate local SDK workspace to build the host Wasm tool and identify SDK package scopes. |
| `compatibility.py` | Check resolved SDK archives and their extracted sources, hash policy inputs, and validate compiler-emitted inventories. These checks belong in the Rust build path. |
| `wire_runtime.py` | Transform the emitted TypeScript runtime and codec into JavaScript with Node's TypeScript support. The Rust builder can keep invoking Node for this step. |
| `qualify-compat.py` | App developers use `preflight` on completed receipts. SDK release qualification also plans exact aliases, runs native and installed suites, and publishes explicitly reviewed evidence. |
| `wasm-symbolize.py` | Optional offline attribution for captured profiles. This reads the exact debug artifact and origin map produced by the builder. |
| `source-manifest.py`, `check-docs.py`, and the repository test harness | Repository maintenance and evidence tooling. A published app can build, install skills, and run its generated-client test using the CLI and its local dependencies. |

[Build driver](../../../../cdk-rsx/tools/build-app.py) ·
[Compatibility inputs](../../../../cdk-rsx/tools/compatibility.py) ·
[Qualification tool](../../../../cdk-rsx/tools/qualify-compat.py) ·
[Rust Wasm tool](../../../../cdk-rsx/crates/cdk-rsx-wasm/src/main.rs)

The facade already packages all eight skills. Create, build, and test need a
standalone generated app and its prepared artifact, generated client, and local
PocketIC test. Deploy needs that same verified artifact and ICP CLI. App
maintenance needs exact baseline receipts before inspecting or changing Wire,
Store, or Ashroot contracts. Takt and Rechain need their resolved package guides
and populated lifecycle examples. Profile needs the matching debug build and
profiler. The consumer guide owns discovery from the application's locked
packages and installation into its skill directories.
[Package guides and skills](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

Release verification should install the Rust CLI from a Cargo package in a
fresh app location and exercise its project, build, guide, and skill commands
with Python absent. Run the generated client against a caller-selected
PocketIC executable to verify populated KEEP and a fresh write. The target
host matrix covers Linux x86-64, Linux ARM64, and both macOS architectures.
Compare the original v0.1.0 artifact with a CLI build during preflight.
A changed effective compiler identity requires qualification of the exact
old and new artifacts before any production KEEP.
[Upgrade preflight scope](../../../../docs/compatibility.md#check-compiler-policy-before-keep)

## Installed checks

The Linux x86-64 trial created a counter with the Rust CLI and built it from
checksum-verified staged crates with Python absent from `PATH`. Its generated
client checked controller and overflow refusals on PocketIC 16.1.0. Same-image
KEEP retained a populated value of 143, and a fresh update stored 145. Guide
discovery and Codex and Claude skill installation both resolved local files
from the app's locked package graph.

The package-install rehearsal staged source snapshot `560b75020007e68d9e775c207348ed3f27abc158`
and installed its CLI with locked Cargo dependencies. From a separate app
directory, the CLI created the lockfile, built the counter, installed the
creation skill, resolved the Store authoring guide, and passed the generated
client test on PocketIC 16.0.0. The final checkout build also passed the
offline path with retained Wasm names and a private source archive.

A separate Rust CLI build used the published v0.1.0 Quickstart source and lock.
Its Wire descriptor and TypeScript bindings matched the original bytes. Rust
preflight reported a compiler policy mismatch. KEEP was refused in both
directions on populated canisters. The original Wasm and all 34 scores remained
usable in each case, including fresh writes after the refusal. No compatibility
alias was approved by this trial. The maintainer qualification runner still
needs to recognize the Rust CLI as a pinned candidate builder.

[Native host checks](../../../../.github/workflows/tools-quickstart.yml)
