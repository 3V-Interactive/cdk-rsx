# Community hall bookings

A local organizer reserves one of 16 rooms until an absolute IC deadline. The
same organizer can extend or confirm the hold while it is live. At equality,
expiry wins. The app returns the update's observed timestamp with a refusal so
the test can establish the tie at nanosecond precision. The prototype uses room
number as its business key and checks the holder's principal. It leaves
cancellation, repeat rentals and per-hold idempotency tokens outside the slice.

## Design and phase transition

The private bookings owner stores a Nyxus map of the occupied rooms and a
Nyxus set ordered by `(deadline_ns, room)`. Renewing replaces its index entry,
confirming removes it, and the timer drains the due prefix. The room bound
also bounds work in each callback. A retained counter increments in the same
update that releases a room. The service calls the time and sentinel rules
in its `memory/v1.rs`, so the rules are part of the frozen owner contract.

The SDK owns the global timer and one-shot self-call machinery. The app holds
one transient registration for the earliest durable deadline and cancels it
when that deadline changes. The root's restore callback opens and saves the
service graph before it reads the earliest retained deadline through a fresh
scope and schedules a wake. No memory view survives into the timer future.
The generated teardown clears SDK timer futures once physical calls drain.

The first phase was a disposable install using the default features. After it
passed, the simulated release froze V1's Wasm, descriptor, TypeScript client,
runtime and codec. The second canonical build enabled `status-renewable`,
adding a tagged optional `renewable` flag to the status reply. The status DTO
was evolving from V1, including its empty extension block. The two builds used
the same owner declarations and physical paths. This kept the catalog current
for ordinary KEEP and required no memory converter.
[Store owner conventions](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Timer lifecycle](../../../../cdk-rsx/crates/cdk-rsx-timers/README.md) ·
[Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

## Installed results

1. The disposable V1 accepted hold, renew and confirm. It refused a duplicate
   claim, another organizer's confirmation and an out-of-range room.
2. The original generated clients read the expected fields before and after
   KEEP. V2 read V1's missing tag as absent. V1 skipped the tag that V2's
   client decoded as a present true value. Three holds and a confirmed room
   survived the upgrade with the original durable deadlines.
3. The former deadlines for the renewed and confirmed rooms passed without
   release. A separate hold expired after KEEP with only queries and a
   PocketIC tick, before any ingress update could rearm the timer.
4. The original client attempted renewal at IC time `1620328710272000000` ns,
   exactly equal to its held deadline, and received the expected refusal. The timer
   released that room once, a different organizer reopened it, and eight
   further scheduler rounds preserved the new hold and expiry counter.
   The check establishes the tie outcome and its observed time. It makes no
   assumption about the ordering of the timer and ingress within the round.

## What helped the agent

- Quickstart provided the declarative root, owner permissions and service
  shape before the creation skill draft was available. Its packaged host
  runner showed how to import the actual generated TypeScript module and
  match its constructor codec with the artifact. The creation skill routed
  directly to both references.
- The first rejected Rust build printed `Unknown field in endpoint options`
  for the inferred `reply_limits` name. The Wire guide supplied
  `response_limits`, which built with the chosen `request_limits`. Linking the
  exact options from the skill would turn this into a copyable starting point.
  The first host assertion also expected a string enum. The generated reply
  correctly used `{tag: 'Unavailable', value: null}`, so checking `.tag`
  recovered without a Rust change.
- The maintenance skill separated installed KEEP from old-client Wire checks
  and directed the preserved-client test with a *present* tag. The timer
  README explained that registrations are transient. The maintained callback
  probe and root macro supplied the executable details. A direct timer
  link and a short rule to bind/save the root before rearming from a durable
  deadline would put the relevant restore sequence in one place.
- Use an integer-millisecond simulated deadline exactly representable in
  nanoseconds by the host JSON number, then assert the canister's observed
  timestamp. This avoids mistaking a timer check one scheduler round later
  for a true deadline tie.

[Quickstart](../../../../tests/canisters/quickstart/README.md) ·
[Generated client host runner](../../../../tests/pocketic/packaged-quickstart.mjs) ·
[Callback and timer probe](../../../../tests/canisters/rrt-callback-probe/README.md) ·
[Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

## Exact inputs and replay

Unified revision `3909f1346a7d993ce1e56310e4844d0ae5dfdb84`, SDK Git tree
`693b4c89854bbdd94b365b7a4d92c468763bab36`, pinned Rust `nightly-2026-10-15`
(`7df81381d027710708209f36b98d11b1c88f8d2e`), wasm64, and IC Wire
`0.34.0`. PocketIC 16.1.0 executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Both prepared builds captured the same 1,599 source paths and ordered compiler
flags. The 1,589-file SDK subset digest is
`672eabf5232fa7f8796fde7569605ddaaf8e5ee9181117c4a6a5147fee66a7cd`.
The ten-file app subset digest is
`c936c5f60a7f7aa77c0619fcd63c92870c704e5583bfdb20d3725fdb2f17fe2a`.
These digests hash records sorted by subset-relative path as
`<sha256> <bytes> <relative path>\n`. The runner verified 1,619 input and output
paths per image and the frozen V1 files also passed checksum verification after V2.

| Output SHA-256 | V1 default features | V2 `status-renewable` |
| --- | --- | --- |
| Prepared Wasm | `defa9d1b183212a42fff2791293c618f5d4dbf0a1e2fb8a8cbf07dc09cc9f220` | `561766e423593768e1f84e0a29c3b363db8c75a4bbae3d251dd36053e6adb0bc` |
| Wire descriptor | `81b6b3cbe2b470981e605d665abc5e8767a53acfa569f961c83f5bc91497bce6` | `f869ece81ca2e0b4c3dd098983cf1b745ae12c9287828e5a5ff362fe57648def` |
| Generated TypeScript | `5b7b0e66da6a9127cef41eb7752660775742196d11bdd105d3403410e7178e16` | `2056d73c6c8e2cb9f86b790fc6f4ffd5efbb65eb96f3a228585df90eea2d4f07` |

Shared runtime SHA-256
`ac06c82ec9ba4dada1d3818c3dc56719018896bc43536f26c41742ce8e37575a`
and codec SHA-256
`a2b46dfb80c97347f131c25634f449ed215224c11b033622ce15baf379bb490a`.
Host runner SHA-256
`5c31b6a15ef91e903514c3c0740c077d7341a543f9c532836e20b89a89a52d25`.

The timed interval from writing the app to its first passing local install was
2 min 37 sec with two V1 build attempts and two host assertion attempts. The
successful V1 build itself took 33.05 sec after the unsuccessful build had
warmed the private target. The simulated release to end-to-end pass took
34 sec including the 24.76 sec V2 build. The registry and Rust toolchain were
seeded already. These timings omit earlier source reading and record one
authoring run.

Use the shared frozen source under `tmp/ai-app-trials-wave-2/source` and the
lane-private registry, target and temp under `tmp/ai-app-trials-wave-2/xx9`.
From the harness root, the build and installed replay used:

```bash
lane="$PWD/tmp/ai-app-trials-wave-2/xx9"
frozen="$PWD/tmp/ai-app-trials-wave-2/source"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target"
export TMPDIR="$lane/temp" CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0
source "$frozen/tools/env.sh"
app="$PWD/playground/xx9/Cargo.toml"
cargo generate-lockfile --manifest-path "$app" --offline
cargo fetch --manifest-path "$app" --locked --offline
cargo fetch --manifest-path "$frozen/cdk-rsx/Cargo.toml" --locked --offline
python3 "$frozen/cdk-rsx/tools/build-app.py" --manifest-path "$app" \
  --name hall --out-dir "$lane/v1-ready" --offline --locked
```

The first host run used the V1 stem alone. Repeat the builder with a distinct
output directory `"$lane/v2"` and `--features status-renewable`, then replay both
with the test copied under the ignored app directory:

```bash
RRT_PIC_STATE_DIR="$lane/pic" env -u RRT_PIC_SERVER_URL -u LD_LIBRARY_PATH -u LD_PRELOAD \
  node playground/xx9/checks/replay.mjs "$PWD" "$PWD/tmp/pr-benchmark-server-download/pocket-ic" \
  "$lane/v1-ready/hall" "$lane/fresh-result.json" "$lane/v2/hall"
```

Use a fresh result filename and keep distinct output directories for new builds.
The host test and its notes were saved under the ignored app directory after
the recorded build.
