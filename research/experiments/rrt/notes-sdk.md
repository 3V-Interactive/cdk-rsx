# RSX friction found during the port

## Generic module memory and services

Takt needs a reusable `Engine<Progress, Error>` whose typed durable memory is
private to the engine. `Persistent` already supported generics, but the
`MemoryContract` and `Bindings` derives rejected them. Handwritten implementations
would repeat field projection and capability plumbing in every generic library.

The derives now carry type/const parameters and their bounds through opaque
handle constructors and scoped views. Existing concrete authoring is unchanged.
The generic module revision is checked at definition time; concrete recursive
contracts validate instantiated representations during compilation. There is no
runtime generic-type registry. Native tests cover read/write projections, an
opaque child, const bounds and different instantiated signatures; the existing
negative build suite also covers generic contracts. The final compiler-contract
suite passed 101 checks; exact commands and evidence are recorded in
[`qualification/sdk-foundation.json`](qualification/sdk-foundation.json).

## Transport limits match the IC and upstream CDK

Reactor's source batches allow 1.9 MB, but RSX imposed 128 KiB before even a
custom decoder. Raising bytes alone was insufficient: its one-million-unit
Candid decoding quota also charged blob bytes. Both restrictions, and the
128-type cap, were RSX additions rather than upstream CDK defaults.

The SDK now leaves message-size enforcement to the IC, as upstream CDK does.
The IC knows whether this is ingress, a same- or cross-subnet request, a
replicated reply, or a non-replicated query reply. There is no universal smaller
RSX envelope. Default decoding retains upstream's 10,000-unit skipped-data quota
and the optimized codec allocation arena. Applications can opt into narrower
rules with a custom typed decoder. The unshipped per-endpoint size-override
experiment was removed rather than retained as redundant API.

Native tests round-trip 1.9 MB, 2.9 MB and 9.9 MB payloads without special endpoint
attributes; these are codec tests, not assertions that every IC call context
accepts those sizes. Actual transport qualification checks ordinary large
requests/replies, query replies, and IC rejection at the applicable limit.
The completed PocketIC run is recorded in
[`qualification/reactor-ic.json`](qualification/reactor-ic.json): ordinary
1.9 MB request/reply, 3 MB same-subnet request and 2.9 MB query reply pass;
over-limit cross-subnet requests and replies are rejected by the IC.

## Generic contract compilation

The existing compile-time graph hash cache recognized only nongeneric record
anchors. Takt's nested typed execution/task/result graph repeated enough shared
subgraphs to trigger Rust's long-const-evaluation diagnostic. Generic record
instances now provide type anchors to the same memoizer. Codec values are owned
`'static` types; type IDs only identify subgraphs while compiling and are never
persisted or hashed into signatures. Individual typed engines compile with the normal compiler lint. The complete
chat root (Reactor, Rechain, Takt and application state) still exceeds rustc's
heuristic constant-evaluation budget while computing SHA-256. Generated contract
hash constants therefore allow that lint locally; the graph's explicit
256-edge depth and 16,384-visit limits and all representation validation remain
enforced. Schema IDs reuse the already computed contract rather than hashing
it again. This is a build-time cost only, with no runtime registry or changed
signature inputs. Actual full-root builds qualify this path. The Store and
Collections regression run passed 805 tests across 113 suites, including
compile-fail doctests; standalone invalid-contract compiler cases are checked
separately by the 101-check compiler-contract run linked above.

The native-retained seven-workflow root exposed the same compiler heuristic in
`ModuleRef`'s handwritten contract constants. Compiled child-contract reuse and
acyclic graph caching resolved the first failure. Fourcans also needs a local
`long_running_const_eval` allowance for a downstream generic release path; the
[const-evaluation report](contract-consteval-build-cost.md) records that remaining
authoring limitation. Canonical native and Wasm builds now complete. This does
not move signature validation into runtime or relax the graph bounds.

The adopted `cdk-rsx-const-sha256` specializes fixed SHA-256 rotations to equivalent
shifts and ORs, reducing interpreter work while preserving the contract hashes.
Its [matched prototype](const-sha-four-native-2026-10-19.md) reduced a fresh Store
and Fourcans native build from 273.141 to 139.613 seconds. The separate
[product qualification](const-sha-product-2026-10-19.md) passed 353 native checks,
101 compiler checks and 2,568 populated SDK calls with exactly unchanged
instructions. The compile-time improvement is not a canister runtime speedup.

For ongoing experiments, the reviewed
[parallel canonical build](canonical-build-parallelism-2026-10-19.md) overlaps
native interface and Wasm compilation in independently owned targets. Focused
tests and populated SDK screens precede heavy RRT gates; unchanged controls are
reused by hash. Build time and execution time remain separate measurements.

## Reuse decoded descriptors across calls

Store now keeps a bounded cache of 64 decoded write descriptors across successful
write scopes. Eight lazily allocated groups avoid a large first allocation;
full identity, owner and liveness checks remain on hits. Metadata writes keep
entries current, and startup drops constructor/conversion admissions. Read
proofs and write-scope ownership finalization remain local to the scope.

The IC diagnostic also exposed allocator controls straddling a metered tracking
region: a different free-bin path dirtied an extra region before the endpoint
body timer. The private allocator control object now fits a single aligned
4-KiB page by compile-time assertion. No allocator policy, persisted ABI or
application scheduling behavior changed.

The selected composition passes the [17 actual-IC lifecycle cases](../../ver1/research/experiments/allocator-cache-alignment-ic/README.md),
2,568 populated SDK calls, the 1,024-case collection screen and the
[full RRT workloads](qualification/cache-allocator-full-ic-2026-10-19/README.md).
Against the preceding selected runtime, complete-entry instructions fall 10.60%
in eight-canister Fourcans, 10.93% in sixteen-canister Fourcans and 3.54% in Chat.
Ordinary completion takes 187, 151 and 129 rounds respectively; Chat does not
gain throughput. The SDK packet preserves five slower heap cases and 96 slower
collection cases, including six stable Radix cursor cases at about +2.02% whole
instructions. Aggregate gains are not a claim that every operation improves.

## Custom canonical codecs can use the SDK allocation scope

Rechain's CandidX encoder allocates temporary buffers independently of ordinary
Candid endpoint handling. The existing compact codec allocator scope was private
to the SDK, so reusable serializers could not select it without architecture
branches or a direct platform dependency. It is now public as
`cdk_rsx::codec_allocations`, through the SDK's existing re-export. The scope is
synchronous, preserves returned allocations and falls back to the general heap;
it changes neither the codec nor its byte limits. Three existing SDK codec tests
pass after the visibility change. Rechain's canonical-byte/hash tests and actual
IC runs qualify its use separately.

This integration was added after the initial stable benchmark artifacts. Their
retained-placement counterpart is built from the frozen initial source, without
this change, so placement remains the sole application-code difference. Do not
attribute any speedup to the helper until matched measurements establish it.
