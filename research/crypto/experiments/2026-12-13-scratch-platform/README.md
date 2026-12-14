# Page-aligned scratch across suspension and KEEP

13 December 2026. We tested the same allocator fixture first with bulk zero
fill, then with the SIMD128 restoration path. Each run started from a fresh
local installation built against its own platform revision.

A [platform workspace](../../../../cdk-rsx/crates/cdk-rsx-platform/README.md#reusable-scratch)
owns a contiguous run of runtime pages. The ordinary allocator,
executor, Nyxus allocator and crypto products were unchanged. A batch can use
one synchronous loan for all its records. The first nonempty loan reserves
the page-rounded cap. Every loan clears its entire slice at exit, even
when the caller writes only a few bytes.

## Implementation and native checks

The [implementation](../../../../cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs)
reserves aligned vector capacity with no initialized page objects. It keeps
the initialized prefix length in the workspace header. For a loan of `n`
bytes after a previous prefix of `m` initialized bytes, the implementation
initializes `max(0, n − m)` new bytes before creating the slice. A private
guard clears `n` bytes before releasing the exclusive borrow, including
on ordinary error returns and native unwind. A Wasm trap relies on IC
rollback. The first initialization of nonzero recycled bytes may itself
change committed pages. There is no public cleanup switch.
The optimization barrier discourages dead-store elimination on final drop.
Cryptographic erasure still requires dedicated wipes.

In the second revision, Wasm targets with SIMD128 clear aligned lanes
with volatile vector stores for loans of at least 128 bytes. Short loans
and unaligned edges use ordinary fills. The new `with_range` also permits
a disjoint loan. It initializes any bytes outside the known prefix on
each entry and leaves gaps alone. The extra native test compares the
entire seeded allocation after every loan. The installed fixture tests
`with_bytes`, including odd tails, through the same range implementation.

The platform tests cover empty, exact-cap, excessive and overflowing layouts,
odd tails and holes, changing loan lengths, disjoint nesting, refusal of
same-owner nesting, ordinary errors and native unwind. A seeded allocation
keeps nonzero canaries beyond the high-water mark. Tests inspect the
initialized prefix before another loan could repair it. Two compile-fail
examples reject a returned subslice and a future capturing a loan.

The [native ownership test](../../../../cdk-rsx/crates/cdk-rsx-platform/tests/scratch_reuse.rs)
routes whole-page allocations through the actual shared provider in a
test-only five-page image. It forces allocation failure, retries after Store
release, and reclaims the same run for Store after dropping the workspace.
Both live neighbors survive. The [suspension test](../../../../cdk-rsx/crates/cdk-rsx-platform/tests/scratch_suspend.rs)
keeps owned reply and retry bytes through a pending poll, reuse and drop.

## Installed checks

The [allocator-affinity rehearsal](../../../../benches/allocator-affinity/README.md#scratch-lifecycle-rehearsal)
runs on two disposable application subnets. It freezes the original prepared
image, sources, receipts, generated client, constructor, runtime and codec,
installs V1 and populates it before building the two successors. All three
images use the same platform export. Only the transient capacity changes
in successful V2. The retained declarations and Wire schemas stay fixed.
The source and build cache paths stay fixed within each run.

* Seed both Nyxus maps and the registered Global cache at 2,048 rows of 256
  words, check the layout reply length, then seed 512 rows of 24 words for the
  original pressure workload. Verify every modeled sum and revision.
* Check zero, exact cap, cap plus one, maximum u32, a raw Wire
  request one byte over its limit and a business refusal. Trap inside a
  loan after mixed retained and cache writes. Compare snapshots, addresses
  and page counts across rollback.
* Keep the main workspace and both maps live. Pass a second run from a dirty
  Nyxus vector to a short-lived workspace and back to a new Nyxus vector.
  Check runtime ownership and zero initialization inside the loan.
* Hold the exact owned request and peer reply while awaiting another
  cross-subnet echo. Interleave a separate ingress with allocation pressure,
  another full loan and a real timer. Reacquire scratch in the callback and
  compare both byte strings with the original generated Wire codec.
* Pause dispatch with zero pending call and timer callbacks. Reject a KEEP
  after the new root binds, changes Nyxus state and uses scratch. Check the
  installed module, retained and transient state, dispatch pause, layout and
  page counts. Resume manually, make another write and retry a successful
  populated KEEP. Confirm automatic resume, retained row addresses, both
  map sums, empty cache and a fresh workspace. Repeat the checks with both
  the original and successor clients.

## Local results

The four independent runs passed. Each row describes a new V1 installation,
one deliberate post-upgrade trap and one successful V2 upgrade.

| Restoration | Target | Cold pages added V1 / V2 | Extra pages on warm reuse | Echo retries V1 / V2 | Rejected KEEP | Populated KEEP |
| --- | --- | --- | --- | --- | --- | --- |
| Bulk fill | wasm32 | 3 / 4 | 0 | 5 / 5 | V1 restored | V2 reopened |
| Bulk fill | wasm64 | 3 / 4 | 0 | 5 / 5 | V1 restored | V2 reopened |
| SIMD128 | wasm32 | 3 / 4 | 0 | 5 / 5 | V1 restored | V2 reopened |
| SIMD128 | wasm64 | 3 / 4 | 0 | 5 / 5 | V1 restored | V2 reopened |

In each case V1 lent 131,079 bytes at address 17,301,504 and V2 lent
196,615 at 17,563,648. A second allocation changed owners twice at 17,498,112 in
V1 and 17,825,792 in V2. These addresses are observations of those builds.
Runtime, Store, control and total committed 64 KiB page counts were
40 / 6 / 258 / 652 after the V1 loan and 9 / 6 / 258 / 652 after V2.
The cache had been drained and refilled before exercising V2.

The 11-byte saved request and 10-byte reply survived each suspension,
including the unrelated pressure update, one timer and the resuming callback.
The rejected KEEP restored revision 1 with hot sum 118,136,864 and cold sum
118,136,832, including the matching cache. After another V1 write, V2 reopened
revision 2 with all 1,024 retained row addresses unchanged, hot sum 118,136,896,
the same cold sum and empty caches. A write with the original client during
V2 suspension advanced revision to 3 and the hot sum to 118,136,928.

### Optimized code and artifact identities

We used `wasm-objdump` 1.0.36 to find `scratch_run` in the matching raw
symbol table, checked function indices against the origin map and disassembled
the prepared Wasm. Offsets below are hexadecimal file offsets. The rejected
image was attempted and rolled back. Only V1 and V2 became installed modules.

**Bulk-fill control.** The three `memory.fill` instructions initialize the
newly exposed suffix, write the requested pattern and clear the whole loan.
The first and last take zero as the byte value.

| Target | Image | Fills in order | Prepared Wasm SHA-256 |
| --- | --- | --- | --- |
| wasm32 | V1 | 01088b, 010991, 010aa7 | `31ad3c9f8a68fc65a82a0bd1e7e5a205de8166cfd4d967aa02e8b6aa8e2cb784` |
| wasm32 | Rejected | 010eae, 010fb4, 0110ca | `87f7eea6c20dd4579fbea106bffd279faac990987599722687a9626f002953ce` |
| wasm32 | V2 | 0108cb, 0109d1, 010ae7 | `61b1b463a2dd8744aed3e6a71fdf0d95fef07ad2f7d0434b80be7a0b88e469e1` |
| wasm64 | V1 | 011d3f, 011e7b, 011fae | `696d21d82b650f8d5fd1f644473149a4c048ed28a59b67a7058b950ea70b4060` |
| wasm64 | Rejected | 0123f1, 01252d, 012660 | `5d1ed687c8a543f67bafb8b386a88089068bddbc6852ffe5e331f932ce9f985e` |
| wasm64 | V2 | 011d7f, 011ebb, 011fee | `d28f4152e63ceaae49c38489b27ee8e370559be7f532a3a145ccc55be2d27065` |

**SIMD128 replay.** Two fills in `scratch_run` initialize and write the
payload. The call to `Restore::drop` follows them. Its disassembly contains
a zero vector, a loop with eight aligned `v128.store` instructions per group,
a single-lane loop and fills for short or unaligned spans.

| Target | Image | Call to drop | First vector store in drop | Prepared Wasm SHA-256 |
| --- | --- | --- | --- | --- |
| wasm32 | V1 | 010b89 | 03ccfa | `691c60829caaec1ec39618fc24fa793612fc8297d4edfdf6fb4a4ac80b23055c` |
| wasm32 | Rejected | 0111ac | 03d34c | `53a056a4f19c3338be6b9d200dc01c639416f7d3018d09262d147b78ff3dd312` |
| wasm32 | V2 | 010bc9 | 03cd3a | `b939c827686abc3d7fd2d189f75e14c2b3c99ff6211dd46b17d7745be51acd7e` |
| wasm64 | V1 | 01209e | 04163f | `87d05a77fb81837c0c615eceb4f07d0b4a9f9497149a2ef2b40165a542476dd2` |
| wasm64 | Rejected | 012750 | 041d3e | `d4d3e97f074ac3626bf0cbb9141edcc75b589752c8d11a55156f1bad801bf19f` |
| wasm64 | V2 | 0120de | 04167f | `c0612ed8d79388e19f7f23527a54f3299ac2b274da0627f05d18424e320552d0` |

## Reproduction and limits

The unified base was `c065dfbfa508bdecedf2345ef0b2d395d426e13a`.
The SDK code landed on the experiment branch at
`10ce967458319e4561022f91fa36a6151c0dbbd5`, followed by the two native
test binaries at `713d41f9ceb783286bfedd00891521cf284d31bc`.
The bulk-fill controls used unified commit
`7961de81f2694ddc9db6fcb88da97d01b1b47084`, SDK tree
`384a981a2f6da262349657e2aacef78f8700a9dd` and allocator-affinity tree
`cc0bc9a786b1b355a14d608f244cb897718c3de3`. Replaying
`8fc423dd7d7085afc531d51be9707dd05ec1f7a9` and
`10d6f26edb7a7b2a184e27139264a3176d7f1426` on the control yielded the SIMD
build at unified commit `c6907d5b1e663877bcd6c0a2c23d6f2c9d9504a2`, SDK
tree `0be88de9cf5b7c3097264a0176c25ea09bd3bdfd` and the same fixture tree.
Each rehearsal used the same SDK for its V1 and both successors. No run
crossed an SDK revision or compiler class.

Each manifest listed 22,164 sources. Comparing the V1 entries for the same
target across both revisions showed exactly one change in
`cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs`. The 1,738 entries
under `cdk-rsx/` matched between wasm32 and wasm64. Sorting these by
SDK-relative path and hashing the UTF-8 lines `<sha256>  <path>\n`
gave the following SHA-256 values.

* Bulk fill used `84bfbe12ab6ef0612bdb735881429870e400a30db21a12501dea789dfa08a6de`.
* SIMD128 used `c0b9a4e268dd63b43e934516b4b5a7e9602fec781d586007b72254aae35ed54d`.

All prepared images shared Wire descriptor SHA-256
`ba3e4b995028f73808146dcb82571b19edb27ac16db9dc6dee92516736a2793c`.
The original V1 source archives had these SHA-256 values. They include
local paths, so a new checkout needs fresh receipts.

| Restoration | Target | V1 source archive SHA-256 |
| --- | --- | --- |
| Bulk fill | wasm32 | `4118c03ca3e10d399c027a02b50b27e5cc01035d1072c633c3894d4dc85c9b4f` |
| Bulk fill | wasm64 | `b781a0ce8fc4e0f2f862884efa69cbee1371b7e6e6eb10f4cae2cf080bc39181` |
| SIMD128 | wasm32 | `5edabf0b5e33f9c7fe65baf1c1ece6521d7432388aaed69cafdb89166555442e` |
| SIMD128 | wasm64 | `fe0f8983a124d38966c5c2d64e7cde296314343a66e8014221c27807490e86c0` |

The canonical builder used nightly-2026-10-15, rustc
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, the SDK target
profiles with SIMD128 and panic abort, optimization level 3, ThinLTO,
one codegen unit and `--debug-artifacts`. The builder strips DWARF from
the prepared Wasm.
The host used Node 24.22.3, `@dfinity/pic` 0.16.1 and `cdk-rsx` CLI 0.1.2.
PocketIC 16.1.0 matched the CI SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Use [the fixture instructions](../../../../benches/allocator-affinity/README.md#scratch-lifecycle-rehearsal)
once per revision and target. The runner checks the V1 and current inputs, runs
compiler preflight against each original receipt and verifies the installed
module hash. Its private outputs contain exact paths, generated clients and
source archives. Keep them out of source control.

The [root harness](../../../../docs/testing.md) passed
`native:cdk-rsx-platform` and `benchmark-native:allocator-affinity-canister`.
The platform release suite without default features passed 48 unit tests in
the control and 49 in the SIMD revision. Each also passed two integration
tests and nine doctests. The allocator fixture passed
its native test with all features. For standalone target checks, run Cargo
from the SDK directory so it loads the target flags. An initial direct
wasm32 check from the repository root missed `used_with_arg`. With the
SDK profile, both target checks and canonical builds succeeded.

This exercise checks ownership and lifecycle behavior. It makes no claim
about committed heap delta, latency, throughput or Heavy16 performance.
The page counts are allocations from the shared 64 KiB provider. A cold
allocation and the writes that first establish a zero baseline are separate
from the cost of restoring a warm loan.
