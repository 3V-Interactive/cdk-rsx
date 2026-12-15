# SDK checks before the next Cargo release

See [fixes and qualification](fixes.md) for the follow-up changes,
client migration notes and matched Heavy16 results. The findings below
describe the original checkout.

On 15 December 2026 I tested [the merged SDK](../../../cdk-rsx/README.md)
at `717b3f9886274b7b84df34e9be0c4e7540d1e83b`. I would hold publication
until the client encoding, Reader progress, build receipt and ownership
issues below have regression tests and fixes. Check the wasm32 graph target
before shipping that package. No product changes or compatibility approvals
were made during this review.

All 438 selected repository tasks passed with a clean, unchanged
checkout. The additional probes below exposed failures outside those
cases. Four findings affect release planning.

- The encoding failures also reproduce with the previous IC Wire pin.
- Hylix retained allocations across reopens. Borrowing bounds avoided it.
- The Reader can stall on a local prefix followed by an archive redirect.
  The stock archive-first control passed.
- A build receipt can omit an inherited Cargo input that changes Wasm.

## Wire clients

I added the following queries to an isolated Quickstart built from local
SDK paths with IC Wire 0.34.10. I ran `cdk-rsx build --offline --locked`
and `cdk-rsx test`, sent each request with the generated client, retained
the raw reply inside the test and passed it to `decodeResponse`. All
query calls below used a local wasm64 PocketIC canister. The starter
also reached count 143 and handled its refusal cases.

### One Rust type can have two wire representations

```rust
#[derive(serde::Serialize, serde::Deserialize, cdk_rsx_wire::WireType, ic_wire::Wire)]
struct Shared { count: u8 }

#[cdk_rsx::query(evolve_reply)]
fn same(item: Shared) -> Shared { item }
```

For `{count: 7}` the fixed request was `[7,0]`. Rust returned `[7,0,0]`.
The generated client encoded the expected reply as `[7,0]` and rejected
the real reply with one trailing byte. Reversing the roles on another type
with `#[evolve]` on the argument produced a malformed reply error. Using a
distinct Rust reply type with the same field passed.

The [registry](../../../cdk-rsx/crates/cdk-rsx-wire/src/schema.rs#L32)
keys entries solely by Rust type name. The
[evolving importer](../../../cdk-rsx/crates/cdk-rsx-wire/src/evolve/metadata.rs#L92)
shares that key. Keep fixed and evolving identities distinct through schema
construction, then deduplicate only equal definitions. Test both encounter
orders, including across methods.

### Byte adapters

- **Silent value change with an undocumented helper.** Return a struct with
  `#[wire(bytes)] id: [u8; 2]` using ordinary Serde derives. Rust returned
  `[1,8,0]` for `id = [1,8]`. The client took the first byte as the length
  and silently returned `[8]`. Removing that attribute preserved both
  bytes. The [derive](../../../cdk-rsx/crates/cdk-rsx-macros/src/wire_type.rs#L125)
  changes only the metadata. Reject unsupported mismatches during the build.
- **Enum byte adapter.** Return `Item([1,8])` from an enum with
  `#[serde(with = "serde_bytes")] Item([u8; 2])`. Rust returned
  `[0,2,1,8,0]`. The client expected `[0,1,8,0]` and failed to decode.
  A plain enum variant passed. The
  [newtype variant projection](../../../cdk-rsx/crates/cdk-rsx-macros/src/wire_type.rs#L173)
  misses the variant adapter. A separate host check reproduced this
  with the SDK byte adapter too.
- **Fixed lengths.** For a struct field `#[serde(with = "serde_bytes")] id: [u8; 2]`,
  a two-byte request passed. The client also accepted a one-byte field and
  sent `[1,8,0]`. Rust rejected it before entering the handler. The
  [schema](../../../cdk-rsx/crates/cdk-rsx-wire/src/schema.rs#L246)
  records only a maximum. Check exact length for fixed buffers.

### Other client and descriptor cases

- Adding `#[cdk_rsx::query(name = "JSON")]` to a query returning `7u8`
  built successfully. Importing the generated client then failed before
  the first application call. The [module initializer](../../../cdk-rsx/crates/cdk-rsx-wire/src/typescript.rs#L337)
  uses `JSON.parse` in the scope of the
  [generated method binding](../../../cdk-rsx/crates/cdk-rsx-wire/src/typescript.rs#L418).
  Qualify the global reference or reserve conflicting names.
- A Rust query returned `1.25f64`, infinity and NaN. Only the finite
  value decoded in the client. Treat this as a cross-language limitation
  until the supported floating-point domain is explicit.
- A host descriptor probe with `Tree { children: Vec<Tree> }` inside
  `Page { tree: Fixed<Tree> }` round-tripped a leaf in Rust. Exporting
  the evolving descriptor panicked with `valid evolving Wire schema:
  Complexity`. The [fixed projection](../../../cdk-rsx/crates/cdk-rsx-wire/src/evolve/metadata.rs#L11)
  expands recursive references. Keep the complexity guard and either
  represent the recursion or report a targeted unsupported-type error.
- A generic `#[cdk_rsx::dto]` ID with a `u64` and a Serde-skipped
  `PhantomData<T>` compiled as a query for both Wasm targets. Host export
  failed with E0277 unless the marker implemented `WireType`. The
  [derive](../../../cdk-rsx/crates/cdk-rsx-macros/src/wire_type.rs#L198)
  requires the unused parameter too.

I replayed the fixed/evolving, adapter, number, `JSON` and recursive cases
with native Rust and generated clients on `681509cfe05a2225d54faf76f2b869cf74f29173`
using IC Wire 0.34.0. All reproduced. The fixed/evolving reply error text
changed on 0.34.10. These cases give no reason to revert the frame-limit
change. None depends on sending a large message.

## Rechain Reader progress

The [Reader tests](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/tests.rs#L401)
already use a source serving blocks 0 and 1 locally and redirecting
blocks 2 and 3. Combine that arrangement with partial acceptance.

1. Begin at 0. Supply the four existing `blocks(4)` records via those
   two calls, using `response` and `redirect(archive(), 2, 2)`.
2. On the first application callback return `ReadResult::Ok(k)`. On all
   later callbacks accept the full offered slice. Honor every requested
   range, including the saved offset.
3. After five polls the cursors for `k = 2, 1, 0` were `4, 1, 0`.
   In the partial case the archive repeatedly supplied blocks 2 and 3.
   The reader offered zero rows and never asked for block 1 again.

A second reproduction limited each provider to one row per reply and
accepted every offered row. After eight polls the local-first layout
remained at 1 for both 1 and 16 requests per poll. The archive-first
control reached 4 with the correct final hash under both budgets.
The stock [Coordinator](../../../cdk-rsx/crates/cdk-rsx-rechain/src/archive/coordinator/mod.rs#L342)
archives a contiguous prefix. The observed stall concerns other compatible
Rechain Wire sources that redirect a later interval. No loss of acknowledged
data was observed.

[Apply](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/mod.rs#L606)
keeps future routes beyond the cursor.
[Begin](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/mod.rs#L495)
omits the source whenever any saved route is queued. Schedule the
uncovered prefix when no saved route covers the cursor, including
with a budget of one request. Preserve the parent hash and redirect limits.

## Storage and portability

**Hylix range bounds.** In a successful Hylix frame insert one entry
with key `"m"`, pass owned Hylix strings `"a".."z"` to
[Map::range or range_keys](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs#L934),
consume the iterator with `count()`, and retire the map.
[Set::range](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs#L1289)
behaved the same. In each test the
[counting provider](../../../cdk-rsx/crates/cdk-rsx-collections/tests/support_hylix/counting.rs)
recorded four allocations, two retired and two still live. The two
one-byte bounds became unreachable. Ordinary Drop is
[documented as inert](../../../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md#L119).
The API accepts owners and provides no recovery path once the iterator
consumes them. Prefer borrowed bounds such as `m.range(&*a..&*z)` inside
`ownership::scope`. Both scoped borrowing and explicit retirement of
borrowed bounds' owners passed. A fix should preserve read-only frames.

I repeated the map case using an actual `Arena<VecMemory>` with two
256-byte string bounds. Each of 1,024 separate write frames created and
retired the same one-entry map. I reopened the arena every 64 frames.
With borrowed bounds and explicit retirement the allocator end remained
at 8,192 bytes. With owned bounds it rose from 20,480 after one frame
to 1,081,344 after the last reopen. Both variants read one row per
operation. These are native allocator measurements, distinct from IC
page charges and committed delta.

**Recursive derives.** Deriving `Codec` and `HylixValue` on
`Tree { children: Map<u64, Tree> }` failed with E0275. The
[field predicates](../../../cdk-rsx/crates/cdk-rsx-engine-hylix-derive/src/lib.rs#L87)
create a cycle. The same layout with hand-written implementations
encoded and decoded a populated parent, read a child at key 10 and
retired the tree. Treat this as a derive limitation. No persisted data
change was tested.

**Nyxus graph.** In `cdk-rsx/`, with the environment from `tools/env.sh`,
run the following for each target.

```bash
cargo check --lib --release --locked --offline -p cdk-rsx-graph-nyxus \
  --target wasm32-unknown-unknown -Zbuild-std=std,panic_abort
```

The [unconditional assertions](../../../cdk-rsx/crates/cdk-rsx-graph-nyxus/src/adjacency.rs#L55)
expect 32-byte `Adjacency` and 48-byte `Leaf`. The first fails with E0080
on wasm32. A matching layout probe measured 16 and 32. The wasm64 check
passed. Verify the retained layout on each intended target before
adjusting the assertions. If wasm64 is the only supported target for this
crate, state that explicitly.

## Build and packaging

**An inherited manifest can change Wasm without invalidating verification.**
Give a Quickstart app a path dependency on a member of another local
workspace. In the member set `description.workspace = true` and expose
`pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION")` through an
app query. Build once. In the dependency's workspace manifest change
only `workspace.package.description` from `"initial description"` to
`"new description"`. Run `cdk-rsx verify` on the old manifest, then
rebuild into a fresh output directory.

Verification passed. Both builds recorded identical source lists.
The old and new literals occurred in their respective Wasms. Their
SHA-256 digests were
`6d7d4f059124fab42bcf6b84fe33f38e15b7ccb70a21f6cf2a83e3cc6165dde8`
and `d06b3930b3f38552b43c8dea21d5c9688dc654b4d91135926aace8d78ee481b0`.
The [snapshot collector](../../../cdk-rsx/crates/cdk-rsx-cli/src/receipt.rs#L197)
includes the application workspace root and each local package subtree.
It misses owning manifests outside those subtrees. The three Wire
builds also omitted the SDK workspace manifest from their source lists.
Include effective dependency workspace manifests and test that the first
receipt becomes stale before rebuilding.

**Target-specific dependencies.** With the actual `cdk-rsx-sys` archive,
stage a consumer requiring `tracing = "=0.1.44"` only under
`[target.'cfg(not(target_family = "wasm"))'.dependencies]`. The
[packaging helper](../../../tests/tools/rehearse-packaged-sdk.py#L362)
preserved the dependency but supplied an empty extra vendor list.
Offline `cargo generate-lockfile` failed to find `tracing`. Moving the
same dependency to the top level succeeded. This affects staged consumers
requiring an additional crate absent from the SDK vendor set.

## CLI and example behavior

- **Second KEEP in Quickstart.** Give `upgrade rehearse` the same built
  artifact for `--baseline` and twice for `--candidate`. The starter
  seeds 143, verifies it on the first KEEP and writes 145. The second
  upgrade succeeds. The [example verifier](../../../cdk-rsx/crates/cdk-rsx-cli/templates/quickstart/test/rehearse.mjs#L32)
  compares 145 against the original 143 and fails. Carry the current
  expected count across steps. This reproduces a test failure with the
  correct retained value.
- **Optional packages.** Add optional `cdk-rsx-takt` and enable it with
  `workflow = ["dep:cdk-rsx-takt"]`. After locking,
  `skills sync --features workflow --agent codex --offline` installed the
  Takt skill. `docs --offline cdk-rsx-takt docs/authoring.md` claimed the
  package was missing from the locked graph. Making `workflow` a default
  feature succeeded. The [docs metadata path](../../../cdk-rsx/crates/cdk-rsx-cli/src/cargo.rs#L252)
  has no matching feature selection.
- **Generated filenames.** Build a starter with `--name 'build#123'`.
  Build and verification passed. Node treated the suffix of the
  [generated import](../../../cdk-rsx/crates/cdk-rsx-wasm/src/command.rs#L145)
  as a fragment and looked for `build`. The standalone
  `tool wire-bindings` command reproduced the same error.
  Encode URL path segments or reject unsupported names before generation.
- **Warm test cache.** Run `tools/test.py run --task native:cdk-rsx-sys`
  twice using a prepared Cargo home, one shared `--cache-root`,
  `--jobs 1` and fresh report directories. On this Linux host the seed
  included a read-only Git commit graph for leanVM (mode 0400). The first
  task passed. [Reseeding](../../../tools/test.py#L512) on the second run
  failed to overwrite `commit-graph-chain` and the graph file. The
  same setup blocked a separate Rechain run. A fresh worker cache
  succeeded. This depends on the state and permissions of the seed.

## BLAKE3 advanced API

The following two cases concern the vendored, publicly reexported
[hasher](../../../cdk-rsx/crates/crypto/vendor/blake3/src/lib.rs#L1195).
Ordinary whole-message hashing does not use a nonzero subtree offset.

1. In a native `cdk-rsx-crypto-hash` integration test import
   `blake3::{Hasher, hazmat::HasherExt}` from that crate.
   Call `set_input_offset(1024)` on a new hasher, update with `b"abc"`,
   call `finalize_non_root()`, then `reset()`. The documented fresh
   state should report zero. [Count](../../../cdk-rsx/crates/crypto/vendor/blake3/src/lib.rs#L1506)
   panicked in debug and returned `18446744073709550592` in release.
   Updating with 4,096 bytes directly after reset panicked in both modes.
   An ordinary reset followed by the same update matched a fresh digest.
   Reset leaves `initial_chunk_counter` set to the old subtree.
2. [left_subtree_len](../../../cdk-rsx/crates/crypto/vendor/blake3/src/hazmat.rs#L648)
   returned `1 << 63` for `u64::MAX - 1`. At `u64::MAX` it should
   return the same split. Adding one overflowed in debug and produced
   a split of 1 in release. This is a low-priority boundary on a pure
   length helper. No huge input allocation was needed.

## Reproduction scope

The SDK Git tree was `946325a40662aebe65c2321bdd7582cc46bd49f4`.
The 1,772 tracked SDK files had content-list SHA-256
`61f90a7e43460fb115d7cf7ff8e7ce1dbdcf4a3a610fa800629818b0c8400871`.
The 219 local SDK source records present in each Wire build receipt
matched the checkout, with content-list SHA-256
`4d0c5e111a54a5ba1562346290dc3700d0c34e17cd6a0577b6b87137ee624a1d`.
These lists use compact UTF-8 JSON arrays of triples sorted by
repository-relative path, each containing the path, byte count and file
SHA-256. The receipt subset omits the workspace manifest as explained above.

The host ran Linux x86-64, nightly-2026-10-15 (`7df81381d`) and
Node 24.22.3. The coordinator used PocketIC 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The first query probe, separate-type and reverse-direction control,
and additional `JSON` method produced these prepared Wasm SHA-256 digests
in order.

```text
09add1f110f123cd9e6a7113799746325ee5288dee31a0209df70cd79740e32f
234b3658be48798991f9bbcca39909227d11a0e48ef034c7e5f81c119258705e
390f43063606d701940ddf2b1424eadd451b139e99938b20b9a8c10127ae13ea
```

Twelve auxiliary storage tests passed. They compared Hylix maps,
Hylix arena operations, three Minima graph backends and Ashroot ordered
indexes against reference models over 104,000 operations and 440 reopens.
These tests, the new failing probes and the standard suites used separate
work directories.

Release-mode library checks covered 26 SDK runtime and library packages
on both Wasm widths. All passed on wasm64. All except the Nyxus graph
passed on wasm32. Separate crypto and compression checks passed for 22
packages on wasm64 and 20 on wasm32. RSA and FourQ explicitly omit
wasm32. These checks used the SDK wrappers' feature selections for the
vendored curves and ML-KEM libraries. Selecting every vendor package's
own defaults together also selects `getrandom` on bare Wasm, which
does not compile. The wasm64 C build steps used Clang 19 with its
resource directory and LLVM ar.

### Repository suites

Run from the root of a clean checkout after preparing the local compiler,
Node and PocketIC described in the [test guide](../../../docs/testing.md).
Select a new ignored directory and keep it exclusive to this run.

```bash
work=$(mktemp -d "$PWD/tmp/rsx-bugscan.XXXXXXXX")
export CARGO_HOME="$work/home" CARGO_TARGET_DIR="$work/target"
export TMPDIR="$work/tmp" RRT_PIC_STATE_DIR="$work/p"
export POCKET_IC_BIN="$PWD/tmp/pocket-ic"
mkdir -p "$RRT_PIC_STATE_DIR"
source tools/env.sh
python3 tools/test.py prepare --cargo-home "$CARGO_HOME"
python3 tools/test.py plan --cargo-home "$CARGO_HOME" --json \
  --suite static --suite tooling --suite host --suite native \
  --suite benchmark-native --suite authoring --suite verification \
  --suite proof-audit --suite integration --suite fuzz > "$work/plan.json"
python3 tools/test.py run --plan "$work/plan.json" --jobs 7 \
  --test-threads 2 --build-jobs 3 --cargo-home "$CARGO_HOME" \
  --output "$work/checked"
```

The harness returned `qualifiesSource=true`. The 438 tasks were
5 static, 24 tooling, 67 host, 89 native, 27 benchmark-native,
8 authoring, 135 verification, 72 proof-audit, 10 integration and
1 fuzz smoke. Counts include prerequisites. All 14 RRT workload
cases passed. The sixteen-cell case asserted 1,200 submissions,
39,600 completed steps, 12,000 processed endpoint messages, zero
rejections and fully drained queues. The frozen plan SHA-256 was
`bbce06f6c2c7a6b6d929fe897b7700f16d38c1540d2f35b598ea36289e06b345`.
The result SHA-256 was
`37601dc2d0c77f35b611481b67033ee0a51f841c2278d78bb1354ae1dd57de9a`.

The verification and proof-audit suites exercise the tooling and its
recorded inputs. The benchmark-native tasks run native checks. This
review did not run every theorem prover, repeat Heavy16 performance
comparisons, test other operating systems, or qualify release archives
through the supported populated KEEP chain.

The [RRT correctness workload](../../../benches/rrt/host/workload.test.mjs)
used prepared wasm64 SHA-256
`155ec6f54cfbbed3dede43272bcfde84fe81f68aefdf4fd5b1aff008ba99c098`.
I rechecked all 1,854 recorded paths, sizes and content hashes. The
content-list SHA-256 was
`15774c75f9899e701526b7d5fa6b2bf57e7c970f6a6258b4f2ba22a942a80514`.
The 1,768 SDK records hashed to
`c1baa57996749c989ddd637d775e5fb36d0bdda20582f977aadbc60a9762ff18`.
The [package walk](../../../cdk-rsx/tools/build-app.py#L324) included
17 pre-existing, Git-ignored `*.rs.source.json` files in the Takt
generator's test fixtures. The remaining 1,751 tracked SDK records
hashed to `6e5fdf239eb49dc5f303dd75b3f80abcaa31ed35db7ce8e8453351a94cca2cb1`.
A new clone will lack the 17 extra files.
