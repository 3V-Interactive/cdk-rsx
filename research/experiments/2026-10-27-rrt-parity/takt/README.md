# Takt policy and payload-bound parity

Source base: Newstack `15b4a116`; SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`. The neighboring Motoko Takt
working tree was read only. This lane ran no Cargo, Wasm builder or PocketIC
commands; the root execution owner performs compilation and matched Heavy16
qualification. Source review and authored tests are not passing-test evidence.

Generated Local handlers, Dispatch recipes and ScheduleWorkflow now use
`Safety::Idempotent` in executable and inspection policies. Motoko constructs
each through `Flow.local`; that operation also uses Idempotent. The existing
execution-time replay-horizon predicate therefore guards delayed first attempts,
automatic retries and manual recovery. Saved requests and deadlines are unchanged.
Generated Local/Dispatch regressions enter the actual persistent engine and
assert no handler/plan/submit runs after its deadline, including a retry scheduled
before expiry whose turn arrives after expiry.

`Definition::DATA_BYTES` and `ERROR_BYTES` are optional pure function pointers.
The engine binds them once transiently, so callback capture and authoritative
resolution use the same contract as admission and execution. No scoped definition,
erased closure, registry, saved metadata or per-reply allocation is introduced.
The default None/None definition compiles away the binding branch and retains
its inline PayloadSize checks. Explicit resolution sizes once before changing
accounting; its accepted capture skips a duplicate size pass. Normal callback
capture still sizes after logical accounting and before retaining a value, with
no saved-row guard crossing application code.

The shared driver binds the definition during startup. Raw hosts rebind custom
bounds with `engine.bind_definition::<Definition>()` after reconstruction and
before delivering replies or resolving saved work. An Engine binds one definition
contract for its lifetime; definition changes construct a new binding.
Storage.DataBytes/ErrorBytes now reject `ops.*` during generation and require
pure module functions. No repository workflow used an instance-dependent size
callback. This is an explicit authoring restriction, not a compatibility adapter.

Source-derived engine cases cover custom data/error sizes that admit values the
generic representation rejects and reject values the generic representation
admits, through both callback capture and manual resolution. Rejection retains
the bounded original state, records no oversized payload/error and preserves
uncertainty. Counter assertions ensure capture/resolution performs one configured
size call; a reopen case rebinds the custom functions before reconciliation.

Generation also emits a compiler witness that the JSON Types.Memory marker is
the exact workflow carrier for its Data/Error. A negative compiler fixture names
a valid but different memory marker. This adds no runtime memory/schema check.
The first root-owned workspace compile exposed real declarations previously
ignored by generation: Fourcans fanout/relay named a nonexistent nested marker,
and Chat named its application wrapper instead of its engine child. Fourcans now
reexports its actual marker through the already selected Mem facade, preserving
all workload JSON bytes. Chat JSON selects its actual workflow marker. Chat's WorkflowMemory alias
is shared with construction of that existing child; persisted records and child
composition do not change. Initial test compile also caught incorrect names in
the new deadline fixtures; those now use the existing RetryWait/resume API.

The generator follow-up uses the evolution lane's cold migration API. Each
definition exposes `nodes::<State><Ops>()` references carrying the exact input
port, numeric ID and function-free shape. Parallel branch membership, including
nested work, is computed during generation from the validated graph. Normal
execution performs no new traversal. Arbitrary source names receive distinct
Rust names; numeric fallback names are reserved to prevent collisions.
Parallel references also carry their actual ordered result-port predicates,
so the cold planner checks completed branch conversions against both graphs'
merge carriers before installation.
Generated inspection profiles carry the same definition signature as executable
wiring, so the inspector can refuse a graph projection for mismatched saved
state. These follow-up outputs require the evolution module before compiling.

The root-owned full-suite run also exposed an obsolete heap-generation test.
RRT/RRts RustBindings has only module and operation-port bindings; HRRT uses its
own generator crate. The current `tests/fourcans.rs` checks deterministic code
and source maps for all seven unchanged benchmark graphs, exact compiled node
IDs/shapes and the selected memory witness. It retains guards against generated
StoreWrite, MemoryHandle and manual Persistent owners. Cold migration references
are valid output; no heap backend switch or compatibility mode was added.

## Root-owned validation

Build generator binaries first, then regenerate complete fixtures through their
owner CLI with `regenerate.py`. The regeneration helper does not compile or patch
generated code. Its receipt records generator and output hashes.

```sh
source tools/env.sh
cargo build --manifest-path rrt/Cargo.toml -p cdk-rsx-takt-generator --bin takt-gen --offline --locked
# Preserve that binary before building RRts into a separately owned target.
cargo build --manifest-path rrts/Cargo.toml -p cdk-rsx-rrts-takt-generator --bin takt-gen --offline --locked
python3 research/experiments/2026-10-27-rrt-parity/takt/regenerate.py \
  --rrt-generator /absolute/rrt/takt-gen --rrts-generator /absolute/rrts/takt-gen \
  --receipt /fresh/output/takt-generation.json
TRYBUILD=overwrite cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt-generator --test compiler --offline --locked
TRYBUILD=overwrite cargo test --manifest-path rrts/Cargo.toml -p cdk-rsx-rrts-takt-generator --test compiler --offline --locked
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt -p cdk-rsx-takt-generator --offline --locked
cargo test --manifest-path rrts/Cargo.toml -p cdk-rsx-rrts-takt -p cdk-rsx-rrts-takt-generator --offline --locked
```

Review the new memory_contract stderr and changed generated source locations,
then rerun compiler fixtures without overwrite. Qualify actual runtime changes
with matched Nyxus and Hylix Heavy16 instructions, latency, completed work and
memory before making performance claims. This source change alone establishes
no new performance result.
