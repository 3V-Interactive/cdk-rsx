# Reactor, Rechain and Takt port

Read the repository [instructions](../AGENTS.md) and
[conventions](https://github.com/Neutrinomic/cdk-rsx/blob/548671901faa292a3125915573fdc99575fa031c/docs/convention.md) first. All neighboring Motoko repositories
are read-only. Research their actual implementation, test cases and
workloads before replacing behavior. Follow Takt's convention.md, guide.md,
storage.md and messaging.md for semantic requirements; use idiomatic Rust and
RSX's scoped module-owned persistence for their implementation.
Read the [Rust authoring guide](../docs/takt-authoring.md) before changing workflow inputs.

RRT uses Nyxus, the persistent heap engine; RRts exercises the Hylix stable
engine. Use `cdk_rsx_collections::nyxus` and `::hylix` for their respective
carriers. Each Memory declaration selects the engine for its complete Data
record, with Nyxus as the default and Hylix selected explicitly by `hylix`.

Keep Reactor, Rechain, Takt and the JSON generator in separate crates. Persistent
library memory belongs to an opaque module with memory/v1.rs and memory/mod.rs;
root wiring stays declarative. No parallel persistence system, ordinary-heap
substitute for durable state, local rollback journal or legacy compatibility.

Use at most five active subagents across the team. Agents own their assigned
paths; coordinate shared interfaces before changing another lane. Record RSX
bugs, missing APIs and workarounds under repository-root
`research/experiments/<dated-name>/`. Report blockers
promptly. Do not silently simplify away durability, fairness, admission bounds,
outcome uncertainty, ownership, authentication, upgrade or replay guarantees.

Keep a source-to-port coverage inventory: implementation and passing native tests
are distinct from actual PocketIC qualification. Keep unsupported features and
unported examples/tests explicit until implemented. Preserve upstream licenses.
JSON remains the workflow source; generated Rust is never hand-edited.

Use the pinned compiler through `tools/env.sh` from the newstack root. Avoid parallel Cargo
invocations that contend for the same target directory; coordinate build windows.
Use canonical RSX Wasm transformation and embedded Wire metadata. Benchmarks
must match semantics, population, topology, batching, time windows and completion
checks. Distinguish simulated IC time throughput, wall throughput, instructions,
cycles and memory. No performance claims from unequal workloads.

Wire is the default for internal communication and public application endpoints.
Explicit Tripwire builds use one shared compiled contract for Reactor envelopes,
coordination, blocks and the selected workload endpoints; see the orchestration
guide. Do not add old-byte fallback readers or mixed-peer protocol negotiation.
Candid is reserved
for external interfaces whose protocol requires it, such as IC management.
This codec decision supersedes the Motoko source's Candid/CandidX byte formats;
preserve its application semantics and workload rather than its old bytes. Keep
retry identities and retained requests exact, block encoding deterministic and
wire contracts shared. Remove superseded codecs and imports instead of adding
runtime format negotiation or compatibility readers.
