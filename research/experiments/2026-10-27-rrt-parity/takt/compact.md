# Optional transient definition state candidate

Isolated source candidate based on integrated Newstack `1fd67d8d`, with SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`. No Cargo, builder or PocketIC
commands ran in this lane. The integration worktree and its source API remain
unchanged. This note records source reasoning, not a performance result.

RRT previously embedded an optional 64-byte identity/bound pair and the optional
payload function pointers in every Engine. The candidate embeds one
`OnceCell<Box<DefinitionState<D,E>>>`. Definitions with no custom sizing and no
local KEEP source return their compiled signature before touching this cell.
The box is created only for a definition that opts into either facility. It
contains the same function pointers and local identity cell. Callback capture
and resolution still look up the optional function and otherwise use the same
inline PayloadSize fallback. There is no additional graph traversal, validation
pass, registry or saved record.

The source layout calculation for the usual native 64-bit target is 65 bytes
for the old `Cell<Option<([u8;32],[u8;32])>>` and 24 bytes for the old sizing
OnceCell, compared with one pointer for the candidate cell. On a 32-bit target,
the sizing cell calculation is 12 bytes and the new pointer is four bytes.
Engine field packing and allocator classes determine the actual total service
size and pages; subtracting these component sizes alone is not an IC memory
measurement. The new unit test asserts a pointer-sized optional field and
prints actual Engine, cell and boxed-record sizes for the root's selected
compiler/target.

RRT's local KEEP identity still uses the same compiled identity, domain,
namespace bytes and saved-pair comparison. A mismatched compiled source returns
the same error and leaves the original namespace-bound signature intact. The
unit test calls real bound engines to verify default binding leaves the box
absent, custom sizing initializes once and keeps its address, and local-only
KEEP initializes once while rejecting another source. Existing custom-bound
capture/resolution/reopen and pending-local KEEP tests remain unchanged.

RRts only boxes its existing optional PayloadSizing record. Its default path
still skips initialization, and an opt-in definition pays one new transient
allocation. The corresponding unit test covers pointer size, absent default
state, exact callback pointers and repeated-binding address reuse. This cold
allocation tradeoff requires measurement; it is not a claim that custom sizing
became cheaper.

The only product edits are the private transient fields and their existing
binding/lookup code in the two engine files. There are no changes to persisted
memory, workflow JSON, operation identities, replay deadlines, public methods,
admission, scheduling or call accounting.

Root-owned focused checks:

```sh
source tools/env.sh
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt --lib optional_definition --offline --locked -- --nocapture
cargo test --manifest-path rrts/Cargo.toml -p cdk-rsx-rrts-takt --lib optional_definition --offline --locked -- --nocapture
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt -p rrt-pending-local-probe-canister --offline --locked
cargo test --manifest-path rrts/Cargo.toml -p cdk-rsx-rrts-takt --offline --locked
```

Compare fresh canonical artifacts and matched Nyxus/Hylix Heavy16 instructions,
latency, exact completed work and memory before deciding whether to merge the
candidate. No runtime or IC improvement is established by this source change.
