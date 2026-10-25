# Promoted SDK and lifecycle qualification

The actual SDK and promoted runtime passed eight canonical builds and 32 named
IC scenarios. This packet preserves the source and evidence, with no Wasm,
executable or target directory. It makes no Heavy16 or SDK performance claim.

| Gate | Exact source | Result counted once |
| --- | --- | --- |
| SDK, root macro and three example native tests | `11a37848` own SDK/example sources, byte-identical to the later SDK archive | 21 unit tests and 10 documentation tests |
| Quickstart, nested Shop and Async canonical builds | `3d8ca030fac013f5dfcb218716ed2f107a6ed45b` | 3 artifacts; 242 source pins each |
| SDK actual IC | Same three artifacts | 3 complete scenarios |
| Arena V1, business change, V2 and incompatible layout; callback fixture builds | `4318e9da` | 5 artifacts; 508 source pins each |
| Nested root/allocator actual IC | The four arena artifacts | 13 checks |
| Callback recovery actual IC | Callback artifact | 11 checks |
| Timer cancellation actual IC | The same callback artifact | 5 checks |

The native count includes seven SDK tests, seven macro tests and seven application
tests. The application tests include three catalog-digest tests. The 10 docs
include one expected compile rejection. Earlier exploratory runs are not added.
The four callback trap branches and the timer trap/log checks are evidence within
the 11 and 5 scenarios, not extra tests or artifacts.

The native receipt records its focused isolated workspace and 56 own-source pins
after the run; all 56 match the canonical SDK archive. It is not a paired native
source guard or a full-workspace test claim. Canonical builds used full offline,
locked metadata, content-based Cargo freshness and before/after source guards.
The later runtime snapshot includes the promoted RRT builder/runners; the two
snapshots are identified separately instead of assuming that a current checkout
reproduces an older build.

## What the IC checks establish

Quickstart exercises a populated retained map and KEEP. Shop exercises nested
opaque owners, stock/tax persistence and child removal. Async exercises an actual
native call, an ingress trap that rolls back a retained write, KEEP and a fresh
post-upgrade call. These use the public root attribute and the SDK-owned default
transient allocator.

The arena accepts a different business binary with the same compiled catalog,
preserves native buffer addresses and payloads, performs explicit root/child
V1-to-V2 conversion, and opens an already-converted root without converting again.
It rejects incompatible physical layout and skipped pre-upgrade handoffs. A late
nested conversion trap restores old code, state, allocator and usable services.
It also checks detached-child moves, cycle rejection, forgotten-ticket retirement,
stale service references and repeated teardown of a transient cycle/retained alias.

The callback fixture uses real native/handler/exchange callbacks. It preserves
saved identities and bytes, releases physical permits once, keeps uncertainty
blocked, rejects premature KEEP atomically and accepts drained KEEP followed by a
fresh operation. IC logs show one Reactor finalization trap, one native mapper
trap and two handler traps. The timer checks cancellation of earliest/last and
reentrant registrations, and once/repeated/serial cancellation with a live call.
A bounded trace contains no empty global-timer execution after final cancellation.
The final timer scenario has exactly one real `timer_executor`/`poll_all` trap and
one terminal SDK rejection, then a successful drained KEEP.

All runs used the pinned shared PocketIC server SHA-256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Each runner awaited teardown of only its own instance. The SDK3 and promoted
fixture gates also received an independent source/artifact/evidence review.

## Boundaries

Admission covers the closed compiled physical and semantic catalog, qualified
compiler/stdlib/container recipes and allocator/module policy. It is not a general
Rust ABI guarantee. Persistent code/vtables, arbitrary interior mutability,
undeclared owning statics and automatic collection of forgotten strong cycles
remain outside the admitted contract. Module ownership is a move-only tree;
service references are nonowning and generation/epoch checked.

KEEP still requires whole-application and physical callback draining, declared
old-code transient teardown and a clean handoff. Pending-work restoration, arbitrary
binary/schema upgrades and stable/archive/fleet storage are not qualified here.
The Async example is not a durable retry protocol. Successful endpoint checks
are separate from the complete workload and all other examples.

## Packet layout and replay

[index.json](index.json) maps all eight artifacts to original manifest bytes,
metadata and two deduplicated source archives. Those archives are exact copies:
one shared by SDK3, one shared by all five runtime variants. Base64 source records
match every manifest pin. The original external artifact locations and all binary
hashes remain in the manifests; the binaries themselves are intentionally absent.
`SHA256SUMS` covers the packet. `results/` preserves unmodified results, trap logs
and the bounded timer trace. Native/build/run logs are gzip-compressed. `harness/`
keeps the exact runners and small imported clients used for these checks.

Run `python3 verify.py` from this directory to verify the packet records, source
archive contents, manifest/catalog guards, own native source pins and recorded
scenario/log counts. This validates recorded evidence; it does not rerun IC or
reconstruct omitted compiler/server binaries.

To repeat execution, reconstruct the appropriate archived snapshot, provide the
pinned compiler/server and existing JavaScript dependencies, then use its current
canonical tools:

```sh
CARGO_BUILD_JOBS=16 CARGO_TARGET_DIR=/absolute/exclusive-target \
  bash ver1/tools/wasm-retain/build-apps.sh /absolute/sdk-artifacts

python3 rrt/tools/build.py --app arena-probe \
  --features revision-two --output /absolute/fresh-artifacts \
  --target-dir /absolute/exclusive-target --pocket-ic /absolute/pinned-pocket-ic
```

The SDK wrapper builds all three with `--offline --locked`. Arena features are
empty, `business-two`, `revision-two`, and `incompatible-layout`; callback uses
`--app callback-probe` without features. Exact recorded commands are in the build
receipts/logs. Run `sdk-lifecycle.mjs`, `arena-lifecycle.mjs`,
`callback-safety-logs.mjs` and `timer-trap-logs.mjs` from that snapshot with fresh
output directories. Their `source-root`/tools-root must contain `rrt/tmp` for the
output guard; the recorded runs used the main repository for clients and outputs,
and frozen sparse worktrees for compiled sources.
