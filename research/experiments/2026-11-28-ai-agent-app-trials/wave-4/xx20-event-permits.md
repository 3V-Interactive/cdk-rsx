# Event permit portal

An applicant submits an event and a time window. Two distinct principals run
the safety and accessibility reviews. Each reviewer can request evidence and
record one decision. The applicant can provide a bounded reference and read
the result. The local CLI has a scripted demo and an interactive shell with
role switching and explicit simulator time.

A typed Store root owns the portal's Nyxus records and the retained
orchestration modules. An application ID is separate from the workflow
execution ID and definition namespace. Two generated Takt branches read
each reviewer's retained decision and use the shared Reactor scheduler to
wake at a local polling deadline. Each poll waits at most 15 seconds and
caps its next wake at the original review deadline. The join publishes one
outcome through the portal owner. Human inputs arrive as bounded IC Wire
updates. This rehearsal covers local waits and joins. Reactor-addressed event
recovery is a separate upgrade boundary.
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Takt authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)

## Installed journey and day-two change

The generated V1 client passed the approval journey with accessibility
arriving before safety. Safety requested an evidence reference. An approval
without that requested evidence was refused. Once the applicant supplied the
reference, the workflow issued one approval. Exact repeated approvals and
evidence returns were repeats, conflicting replacements were refused, and an
outsider could neither write nor read the application. A second event with
one missing decision expired and refused a late approval. The maximum
96-byte title and 192-byte evidence values returned exactly through the
generated client. The shell separately completed the Riverside Lantern Walk
journey by reading piped operator commands.

The explicit production rehearsal froze V1 with a partially joined review
waiting under namespace 41. V2 replaces the final close node with an
evidence decision for all new permits. KEEP ran while the canister reported Running. V1's deadline, saved
wake, execution identity and partial review were equal on readback through the
original client. That same client submitted an event that ran under V2 in
namespace 42. A second KEEP preserved both waiting workflows. An undeclared
V2-to-V1 downgrade was refused, and both retained views and the installed V2
module hash matched after the refusal.

After restore, the V1 event approved without a reference because its
reviewers had requested none. V2 refused the corresponding case, then
approved a fresh permit with evidence. Both batches used the real generated
graphs and local Reactor timer. All three installed acceptance groups passed
in the same final run.
[Takt evolution](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md) ·
[Two-definition lifecycle fixture](../../../../tests/canisters/rrt-cold-migration-probe/README.md#run-v1-and-v2-side-by-side)

## Authoring findings

- The creation skill led to the facade consumer guide and the typed root
  pattern. The canonical metadata's `manifest_path` identified the actual Takt
  guide owner. The app retained the resolved path dependencies and IC Wire
  0.34.0. The local build used the frozen checkout as a package source.
  [App creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md)
- The first offline `cargo check` refused `"Write"` in
  `/States/Close/Capabilities/0`. Using the declared `Dispatch` capability
  resolved it. The diagnostic located the exact field. A compact list of
  allowed capabilities in the authoring guide would prevent this trial and
  save searching the schema.
  [Workflow authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)
- The generated definition supplies the graph signature. The installed local
  boundary also requires a source contract. The app used a small scoped
  `DefinitionFactory` and a delegating `Definition` wrapper to attach
  `LOCAL_UPGRADE_SOURCE`. It pins the V1 graph, payloads, rules, operations,
  domain interpretation and runtime configuration. An authoring example
  combining this wrapper with a generated `Parallel` and `Wait` graph would
  connect the generator guide and the pending-work fixture.
  [Takt evolution skill](../../../../.agents/skills/cdk-rsx-takt-evolution/SKILL.md)
- The first V1→V2 KEEP using separate physical application directories
  trapped with `root catalog rejected`. The app inputs were byte-identical
  except for the three V2 additions. The compiler policy was
  `2cd62097876049d5570ace7f40a6d5fc3fa712b7d4826b38eed0443600a6bdf0` for V1
  and `d84458857caaed1dee1979c0259cc856eb07b0ebfd8157709451e19ec42bac3c` for
  the relocated V2. Keeping the app, SDK, cache, target and compiler at
  stable paths while writing new artifacts elsewhere produced a V2 with the
  original compiler policy. The same frozen V1 artifact then accepted that
  V2. The runner now preserves one physical source path, and the V1 receipt
  verified all 1,633 input and output hashes even after the three new V2
  files appeared. No SDK runtime or catalog policy change was needed.
  [KEEP and build paths](../../../../docs/building.md#prepare-a-keep-upgrade)

## Reproduction and identities

Application source, fixture commands and working notes are in ignored
`playground/xx20/`. From the repository root after preparing the pinned
environment and the project's private registry, use its `run.sh prepare`,
`build 1`, `build 2`, then `demo V1`, `shell V1`, or `test V1 V2` with the
artifact stems printed by each build. Each replay owns its local server.
The first prepared demo finished its installed journey approximately 23
seconds after the initial artifact manifest was written, including launch
and client work. The first cold build took 107.15 seconds with a seeded
registry. The final V1 and V2 builds took 74.23 and 76.83 seconds in the
warmed private target. The final complete replay took 25.22 seconds. These
are authoring and test timings.

- Unified commit `8b85e4805fd95f3c2dc3541056ad33a5cd27ae6b`.
- SDK Git tree `d405961cde695504e25d8d1e0618ddd37f13d886`.
- Pinned Rust `nightly-2026-10-15`, compiler commit
  `7df81381d027710708209f36b98d11b1c88f8d2e`, canonical wasm64.
- PocketIC 16.1.0, executable SHA-256
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- Closure digests hash one `sha256 bytes relative_path` line per listed file
  sorted by relative path, with a newline after each row. Both share the
  1,596-file SDK source closure
  `c6575d3242b2e76552415079dc506c64b1dcbb72c0d70ff4490ec946b7d6c593`.

| Input | V1 | V2 |
| --- | --- | --- |
| Prepared Wasm SHA-256 | `18ff260836a9f9cd3658d03537dfbd41945fc7fd4cfd1b1a8411e01487bd5f24` | `e9414b5dfea2515c5a1820050caee88242fcff87f8981ae34f9f70f415c54419` |
| App source closure SHA-256 | `0f5670d3086c9f4ba7fb79745fb7199ae2b97b81abe120aa24566169de485ac2` | `d2837b4aff201245488cb134b3dc7b06ade730fb2cd36c70852bc06b11e75343` |
| App source files | 17 | 20 |
| Verified build input and output hashes | 1,633 | 1,636 |

The V2 source records add its graph, its scoped operations, and the successor
root declaration. The descriptor and generated client stayed byte-identical.
Their SHA-256 values are respectively
`528aa8d9468c46e8a2a9df9000e1756a13eeb9ae8e1a7635ba9da838763bfa6a` and
`6d90bb59844f60984b480e08f6f8731ffc6839bcf31b91fdab5e6cf5d4c274a8`.
