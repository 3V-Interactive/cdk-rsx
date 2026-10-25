# Stable allocator and codec foundation

Source branch: `stable-round1/allocator`, base `fc8ea8ef`. This is a new low-level
crate, not a restoration of the removed encoded object engine. The implementation
is `ver1/crates/cdk-rsx-stable`. Store remains the one persistence/runtime owner
and must own its arena/provider capability; Collections does not become a Store
dependency.

## Implemented layout and API

- `Arena<M: platform::memory::Memory>` exclusively owns one stable64 address space.
  `format` requires an empty provider; `open` accepts the exact compiled 32-byte
  contract and validates only its fixed anchor and optional root.
- The 4 KiB anchor reserves a 496-byte control record: magic, contract, high-water,
  next generation, optional root and 53 free-list heads. Payload allocation starts
  immediately after the anchor, without a separate 64 KiB region per object.
- Allocation header: 16 bytes, consisting of generation and packed logical length,
  power-of-two class and live bit. The 16-byte `Block` carrier holds stable64
  payload offset and generation. Reuse changes generation and stale access fails.
- Requests round header plus payload to power-of-two classes from 32 bytes.
  Class-local LIFO free lists persist. Resize inside capacity preserves identity;
  larger resize allocates and copies in 4 KiB chunks, then releases the old block.
  No coalescing, stable shrink, local journal or startup allocation scan exists.
- Mutations are synchronous. Backing mutation failure aborts through `Memory` so
  IC rollback, rather than a returned business error, handles partial mutation.
  Native tests own their snapshot/abort boundary.
- Object-safe `Storage` is lent through `using`/`using_read`; TLS exists only on
  the opted-in stable path. Higher-ranked short borrows and a RefCell guard exclude
  overlapping write capabilities and reentrant mutation. Scope teardown removes
  the pointer on success, error and unwinding.
- `Codec` fixes `SIZE`, infallible encoding into an exact-sized initialized buffer,
  and checked decode. Primitive, array, tuple, Option, word and bounded Principal
  codecs use positional bytes. Arrays use the pinned nightly's allocation-free
  `array::try_from_fn`. `Buffer` is reusable transient I/O workspace.
- `STABLE_POLICY` hashes exact allocator, codec, derive and provider source on the
  build host; root admission composes this pin before interpreting records.
  `STABLE_FORMAT` identifies the independent allocator anchor layout.

## Ownership agreement

Root, integration, Collections and the RRT port agreed on explicit transfer:

1. A freshly created Map or shared Rc has one actual owner. Insertion transfers
   ownership; it does not automatically call retain.
2. Unchanged module writeback changes no ownership. Moving a Map between fields
   preserves its single owning edge.
3. Decode, query reads, temporary snapshot clone and ordinary Drop are inert.
   Creating a second persisted shared edge requires explicit share/retain.
4. Removal returns/transfers the owner. The caller moves it elsewhere or retires
   it after its last use; collection removal must not invalidate its result.
5. True module retirement runs the compiled `StableValue::retire` recipe.

There is no automatic whole-record old/new comparison, generic attachment scan,
per-entry reference graph, or hidden freeing behavior in decoded snapshot Drop.
The optional structural retain hook is for explicit shared-edge duplication only;
it cannot make copying a unique collection into a second owner safe.

## IC cost response

The IC reviewer measured the pinned PocketIC/replica 16.1 stable byte operations:
separate header8/body256 reads cost 80,742 instructions versus 503 for one combined
264-byte read in its controlled probe. Each nonempty stable read/write costs
20 plus copied bytes; first mapping and dirty tracking can dominate those copies.

The implementation therefore combines the 16-byte allocation header and requested
range when they fit within 4 KiB. It uses initialized 256-byte/1 KiB/4 KiB stack
tiers and reads exactly through the requested end, never full bin slack. Large or
distant ranges retain separate header/range reads. This adds a transient copy;
only matched full Heavy16 qualification can establish the net workload result.
No uninitialized slice is passed through the safe `Memory::read` contract.

The isolated 80k penalty is not a saving on every node read. Distinct records
packed in one 4 KiB page share the access tracker, and allocation metadata reads
may already map the containing 64 KiB region before payload access. Full-workload
interpretation must include that first-mapping history.

Stable capacity rounds to 64 KiB and grows on demand. Unused capacities and freed
payloads are not eagerly filled: owners initialize admitted records explicitly.

## Focused evidence

First complete test command, pinned compiler and isolated target:

```sh
source ver1/tools/env.sh
CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/allocator \
  cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-stable --locked --offline
```

At commits `bc5df291` plus root's workspace/derive commit `66d081fb` (cherry-picked
as `8d1e2f7f`), 13 tests passed: eight allocator/codec tests, two context tests and
three derive tests. Initial build took 2.91 seconds; randomized allocator model
execution took 0.02 seconds. The tests cover persisted free-list reuse,
generation rejection, exact-contract reopen, allocation/resize across pages,
growth without payload fill, one-provider-read small records, malformed headers,
zero-sized values, a 3,000-step mixed allocation model and scoped capability cleanup.

Follow-up `0af9317e`, with root's derive fix `526db134`, Store integration
`ea61eee5` and lock `410e67e8`, passed all 16 tests with the same locked offline
command: ten allocator/codec tests, two context tests and four derive tests.
Build time was 3.47 seconds and the mixed model again took 0.02 seconds. This
adds bounded Principal and fixed64 word round trips and malformed-source checks,
plus an injected failure after allocation high-water publication. That failure
unwinds with the provider error; the native host restores its complete snapshot
before reuse. No local rollback code was added to the arena.

Actual wasm64 install/upgrade/rollback and full
RRT workload qualification belong to the integration/root lanes and remain
required; native tests alone do not establish those properties.

## Collection guard finalization

The independent review found that standalone stable Cell guards also need a
frame lifetime check; Store's module loan alone cannot observe a forgotten raw
collection guard. The foundation now exposes `context_id` and `ContextLoan`.
Epoch and guard count use separate fixed TLS cells so a Cell retirement can
acquire its guard while already holding `with_storage`'s exclusive byte borrow.
There is no entry registry or native allocation in this foundation path.

Finalization with a live guard panics before delivering the closure's result.
Unwinding invalidates the epoch without causing a second panic, and native
execution stays quarantined. Only the unsafe native test-host rollback reset,
after restoring its complete image, permits another frame. Epochs remain
monotonic, so abandoning an old guard cannot grant access to a later frame or
another arena. The IC has no reset bypass: its trap restores the entire message.
Collection edit guards check this token before publishing; Collections owns its
own bounded live Cell borrow bookkeeping and releases empty registry capacity.

The same pinned, locked offline foundation test command passed 20 tests (ten
allocator/codec, six context, four derive), rebuilding in 0.46 seconds. New cases
exercise distinct provider/frame epochs, a guard acquired inside an explicit
storage loan, result escape rejection, forgotten guards, quarantine, no secondary
panic during an existing unwind, and stale publication rejection after explicit
host rollback. The actual Cell fixture and fresh wasm64 rollback/KEEP artifact
qualification remain integration gates because this changes `STABLE_POLICY`.
