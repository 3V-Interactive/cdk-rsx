# Courier dispatch network

## Prototype

The courier operator creates pickups for Harbor and North, looks up their
transport and fulfillment states, and reads each depot's actual receipt ledger.
One wasm64 binary installs one dispatcher and two depot actors on a disposable,
private PocketIC session. The terminal application has a seeded demonstration,
an interactive operator shell, and a separate installed acceptance command.
[Portfolio and trial method](../app-trials.md)

The generated IC Wire client carries controller requests, typed refusals, and
owned results. The dispatcher applies the book's complete batch checks before
opening a Reactor response address. A reused pickup ID with matching title and
depot returns its current status. The book keeps each retained Nyxus row
private. Each depot authorizes the dispatcher principal it received at
installation and adds only that peer to Reactor. Each handler validates the
operation ID and returns the original receipt ordinal on an exact business
duplicate. The dispatcher consumes the authenticated Reactor response address
to mark fulfillment. Accepted prefixes update transport status separately.
[Reactor integration](../../../../cdk-rsx/crates/cdk-rsx-reactor/README.md) ·
[Bounded Wire](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md)

The scheduler admits one shared physical permit per actor. Reactor owns wakes,
per-peer order, admission, exact retries, physical completion, and the
response mailbox. The local demo caps new inbound frames through
`Host::receive`'s instruction callback. The test-only raw gateway can replace
one real ACK after the receive call stored it. A receiving depot compares the
next request packet byte for byte with the original and records the result.
These controls require both a local demo deployment and controller authority.
[Callback safety fixture](../../../../tests/pocketic/callback-safety.mjs)

## Installed results

| Boundary | Observed result |
| --- | --- |
| Proper prefix and progress across peers | Harbor accepted a proper partial prefix. North delivered pickup 21 while five Harbor pickups still awaited ACKs. Harbor recorded pickup IDs and ordinals 1 through 8 in FIFO order. |
| Durable receipt and unusable ACK | North recorded pickup 22 and returned one deliberately unusable ACK. Its own generated-client readback found pickup 22 before the retry. The dispatcher's pickup was `Recovering` with one outgoing item and zero active calls, callback units, and permits held. |
| Exact retry and deduplication | North counted one byte-identical retry, zero changed retries, one duplicate Reactor frame, and one new processed request. Its ledger contained only 21 and 22. Pickup 22 settled at North ordinal 2. An exact client replay was a read of the existing job, and a conflicting title was refused. |
| Installed input and authority | After a mixed valid and invalid batch was refused, the preceding valid pickup remained absent. A separate dispatcher enrolled North locally and sent it a Reactor message. North refused the unenrolled sender before committing any depot effect. The installed client and boundary calls also exercised controller checks, invalid page bounds, ordered pagination, a truncated in-cap frame, a 2,049-byte frame against a 2,048-byte cap, and the largest permitted 12-row batch with 80 UTF-8 bytes in every title. |
| Retained state | In a deliberate local rehearsal, the dispatcher drained and completed a same-artifact KEEP. It read the identical pickup 22 and then dispatched pickup 150, which Harbor recorded at ordinal 21. |
| Operator shell | A fresh session submitted pickup 17, advanced time by 500 ms, ran another eight rounds without a clock write, and showed `Accepted` and `Delivered #1` before reading the matching row directly from Harbor. |

The tests used 128 retained pickups per actor, eight depot enrollment slots,
12 items per transport batch, a 16,384-byte peer endpoint cap, 24 rows per read
page, and a three-second retry interval for the two local routes. The recorded
byte comparison is for one outstanding faulted exchange on North. The
acceptance exercises a known physical completion with unusable reply bytes.

## Development experience

- The app creation skill got the first typed root and generated client through
  both the native type check and the wasm64 build. `#[cdk_rsx::dto]`, the
  generated session client, and matching runtime worked with locked IC Wire
  0.34.0. Nyxus memory stayed independent of the DTOs.
- Standalone Reactor needed a small `Host` adapter and raw entrypoints even
  for one route. The existing callback fixture shows the lifecycle but
  assembling a minimal app required following the typed endpoint, transport,
  runtime, and scheduler APIs. A skill example can show one typed `request`,
  `watch`, `take_result`, and the root's start, drain and shutdown hooks in
  the order an agent needs to wire them. The app reused SDK scheduling and
  delivery throughout.
- During the trial the app split ACK acceptance, physical callback completion,
  and committed pickup receipt into separately visible facts. Seeing a usable
  `AcceptedPrefix`, observing a `ReplyReceived` without an ACK, and reading a
  depot receipt each answer a different question. Model that distinction in
  operator status and test each state independently. This took app changes
  only.
- The interactive smoke hit `SettingTimeIntoPast` when the host sent
  `advanceTime(0)` after a tick. The host wrapper rounds the clock to
  milliseconds, while a tick can advance the clock by a nanosecond. The app
  shell now calls `tick()` alone for extra rounds. Reuse the qualified host
  session and use positive virtual advances when timers need time to pass.
  [Host session](../../../../tests/pocketic/session.mjs)
- The canonical manifest tracks the crate's package files, including local
  instructions and client sources. Editing the CLI or app notes requires a
  fresh canonical manifest before the verified host will use the artifacts.
  Keep authored research outside the package and build into a fresh output
  directory when changing package files.

## Source and replay

Unified revision `e8ded839b67ce285dc837eb28a861ed06224258a` and SDK tree
`4e57e20a9d4fb39c1e093f8a89cae4acbc97a184`. The lane built against the
wave's frozen SDK source, used an exclusive registry and target, and left
the product SDK unchanged. The canonical `wasm64-unknown-unknown` typed-root
build used `nightly-2026-10-15` at Rust commit
`7df81381d027710708209f36b98d11b1c88f8d2e`, Node `24.22.3`, and PocketIC JS
`0.16.1`. The verifier checked 1,626 files on each run. The canonical
manifest recorded 1,606 unchanged source files. Source digests below hash
the sorted ledger of `<sha256> <bytes> <relative path>\n` entries for each
named source root.

| Input or output | Size or count | SHA-256 |
| --- | ---: | --- |
| Manifest SDK source closure | 1,589 files | `181e23cdc9bd4be0abb1aff532e57f29864485cf81ec5ab8491bf8a1fe97d303` |
| Manifest app source closure | 17 files | `54d26ec51709d7a953680cc8e47da1f43243f318711da156b37696c154dbf6c6` |
| Installed Wasm | 707,405 bytes | `ae040cb83ca20a05c23ac15d6ea64efe69f77d6808136c64dfd279524c975173` |
| Generated Wire descriptor | 12,736 bytes | `c516afe4ad277e52353d2af390d2fc6de6c547bd4cd357088e67bcb090264830` |
| Generated TypeScript client | 12,991 bytes | `de6199d4ac15fc5cced43989fb1fcaf03069c2c2df05a7cbae8470f38e583fd0` |
| Matching Wire runtime | 18,554 bytes | `f655001c04c6bdfc3060851994fd24f45c78cf072340798c78fb4b3eaa5d30e3` |
| PocketIC 16.1.0 executable | | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

From the repository root, prepare the pinned compiler, host runtime, and both
Cargo locks. Build and run the disposable local app after preparation.

```sh
X15_CARGO_SEED="$PWD/tmp/round3-handling/wire/cargo-home/registry" \
  playground/xx15/run.sh prepare
stem=$(playground/xx15/run.sh build)
playground/xx15/run.sh demo "$stem"
playground/xx15/run.sh test "$stem"
playground/xx15/run.sh shell "$stem"
```

An already built artifact stem can be supplied after `demo`, `test` or
`shell`. The client verifies each canonical source and output hash before
loading the artifact and its generated client. The app source and all generated
evidence stay in ignored directories. Prototype evolution can use fresh local
installs.
[Local build guide](../../../../docs/building.md) ·
[App creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[App evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)
