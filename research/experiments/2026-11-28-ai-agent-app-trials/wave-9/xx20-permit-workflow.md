# Event permit portal with a reordered live review join

The prototype has one permit desk, applicants, and two independent reviewer
principals. Applicants file a title and up to four evidence files. A generated
Takt parallel workflow evaluates each review at its own cutoff. The shared
Reactor scheduler wakes the review and the app records one verdict after the
join. Nyxus owns the private permit map and evidence bytes. IC Wire 0.34.0
serves applicant and reviewer calls.

## Packaged inputs and phase

The app uses SDK 0.1.0 and 28 verified registry archives selected from the
Wave 9 stage. They were packaged at `fada422b6aa81a64c22602a999b6f83daf6fafa0`.
The matching extracted tools use commit
`54d3ff9285922b84f299f76e7eb477c5110c7598` and bundle SHA-256
`1ee9c7a4f06579d5496c0250e638ba1323582a8439079836ec78a8c857d8fd2f`.
The pinned public PocketIC 16.1.0 executable SHA-256 is
`b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
Builds target wasm64 through `nightly-2026-10-15`. The app lockfile SHA-256
is `832c7351dc42dcbf10829c8b441dfdbbf70b8434e99c62f79ffbf1e5b1da98e9`.

The app was disposable through the first prepared builds and fixes. To
simulate production, it then installed and populated V1, verified a same-image
KEEP, and froze that exact application and generated client before adding V2.
The source and target builds use the same app, SDK, Cargo home and target paths
with separate artifact directories. Every install ran on local PocketIC.

## Installed baseline

- V1 processed accessibility before safety, refused other callers' votes, and
  distinguished identical and conflicting retries. The 65,536-byte evidence
  fixture returned byte for byte in a 65,541-byte reply. The request used
  65,542 bytes. One extra evidence byte received the typed `Invalid` result.
- Twelve additional permits reached a real `Joining` phase. Each had one
  completed safety branch and one live accessibility deadline. Including the
  first permit, the baseline held 13 retained records and executions. An
  attempted first safety vote after its cutoff was refused.
- Same-image KEEP preserved all 13 projections and resumed dispatch. The
  baseline loader verified 2,275 source files. The prepared Wasm SHA-256 is
  `0d10c3b727da986d64e19614132f89a2964dec682672a43cbd2477dba2c1a564`.
  The manifest SHA-256 is
  `8eac82aa6f4ab863a65d4b9e3a06eca1dce3a2912167f99f77a336cdb3235663`.
  The generated TypeScript SHA-256 is
  `bf528952e5803c735d2c6e1df51d77909c8f93f05994ec2f68089c1d21f7ec09`.

## Cold conversion on the installed canister

The compiler preflight reported `compiler-policy-match`. The preview in
the negative candidate refused with `live node has no mapping` for the entered
accessibility wait. PocketIC retained the original module hash, stable image,
all 13 records and the controller pause. The original client then attached
another file under V1 before the corrected KEEP.

The corrected image explicitly admitted the frozen V1 root and converted
the Takt owner through `memory::evolve`. Its planner swapped the positions
of the two branches. All 12 active executions kept their IDs, start times,
absolute accessibility deadlines, and V1 permit policy under the V2 graph
signature. The earlier terminal execution retained its V1 signature and
timestamps. The original client read the pre-upgrade evidence bytes exactly.

Reactor automatically resumed after KEEP. Its restored timers finished the
12 active joins with nine issuances, one denial, and two expirations, matching
the expected votes and evidence. Twelve further ticks left the recorded
decisions unchanged. Three new permits used 30/60-second cutoffs and the
two-file rule, yielding one expiration, one issuance, and one denial.
Both client editions could start new permits and read their decisions.

| Candidate | Prepared Wasm SHA-256 | Build manifest SHA-256 |
| --- | --- | --- |
| Corrected V2 | `f15b7239be70349c9800c9e8b6edab8b1dbcbf7f709ed188c1c2bb6a7cbf8157` | `6f92f6035b801325451ec2e50f4fcc5ede7ce9f948dfc327461cc0805e0ad9a0` |
| Omitted mapping control | `043bcaaef5e11d68bcc37bc5eefaf4b7919e617a0b72a80f0308b09603f2cdbb` | `25fcaffcc590ff64d82c131e19b3a2cb5fa69b86062ddab2f48a2ad3e924566a` |

The V2 loaders each checked 2,280 files. The corrected plan source SHA-256 is
`7fb693e42006a1b4548b353c709a39a415234cd2f365194a003173b7c4f5a49b`.
The canonical builds reported 59.9 seconds for frozen V1, 62.5 for V2,
and 59.4 for the refusal control.
The six-group installed report SHA-256 is
`072fd3ab70a730fd4868f4231c5921eaa5c16adc25bccd93eb3dbaf89afcaeaf`.
The trial covers active joins, a timed child, retained terminal success,
and a missing mapping in app-only KEEP. Entered event arms, physical calls,
trace records, and full capacity were outside this slice.

## Authoring observations

I started at the packaged consumer guide and copied the `takt-pending`
registration and scheduler patterns. The old program must include
`check_local_upgrade` and `suspend_local_work` before its first production
install. Its Reactor controller shutdown opens its own Store scope. Calling
it inside `root::with` reproduced `Memory(ActiveScope)` at KEEP. Moving that
call outside the view fixed same-image KEEP, with the Takt suspension and
scheduler shutdown in the scoped teardown. The shared actor design uses one
application service graph, with separate owners for the book and orchestration.

The compiler pointed at `/States/IssueDecision/Capabilities/1` when I used
`Write`. The shipped generator schema names the capability `State`. The
`Tagged` payload needs `arbitrary_self_types_pointers`, which the packaged
pending-work fixture already declares. Finally the `opaque-bytes` build
warning anticipated the generated client rejecting a `Uint8Array` for a Rust
`Vec<u8>` list. `cdk_rsx::wire::bytes::ByteBuf` aligned the prototype with the
byte-string schema before freezing it.

The evolution guide's cold-conversion section links to a two-definition
fixture in the private repository. The extracted bundle ships a runnable
unchanged-definition example. The archive still supplies a usable path
through `takt/tests/migration.rs`, `takt/src/migration.rs`, and the generator's
`nodes` module. The app uses these generated typed ports for `parallel_step`
and `memory::evolve`. A package-local link to the native migration test and a
runnable generated-plan example would shorten that discovery path. Keep the
skill as a pointer to the supported checkpoints and the owning guide.
[Takt evolution](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md#convert-selected-executions) ·
[Takt migration test](../../../../cdk-rsx/crates/cdk-rsx-takt/tests/migration.rs)

The V1 build also emitted 17 warnings for optional generated types, graph
nodes and ports the single-definition image did not consume. The V2 graph
uses those node references directly. Emitting the unused-code allowance only
around generated declarations would keep the app's lint signal visible.

## Replay

From `playground/xx20-wave9/`, run `./replay.sh existing` with the original
stage available. The runner uses the packaged frozen-app loader on V1 and
live-source verification on V2 and the negative image. Use `./replay.sh rebuild`
to build all three images at one new common app path with a private target.
The original cohort is under `build/{frozen-v1,v2,broken}/`, and the installed
report is `run.XMGywL/result.json`.

The clean rebuild in `run.3AgdbN/` passed all six installed groups with the
same decision vectors and byte counts. Its V1 and V2 generated clients match
the original client hashes. Its relocated build reported a compiler policy
match within the new pair. The installed report SHA-256 is
`12a1506f3d0b5edf3926b40919e9db6172c6de8b31ac02a9b6b281149a16b718`.
