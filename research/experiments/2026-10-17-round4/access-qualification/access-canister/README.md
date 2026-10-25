# Bound-field access qualification on the IC

A declarative root attaches one opaque Probe module. Its transient service binds
once without reading any Probe fields. Probe owns three scalars, a Cell handle
and an opaque Child module. Child owns its own three scalars and Cell. The stable
feature places both modules and their Cells in stable storage; the default places
them in retained storage. Root ownership and SDK lifecycle are unchanged.

The same source paths and release profile must be compiled against control and
candidate libraries. This is an isolated qualification fixture; no production
options, raw Store access, custom exports or custom lifecycle hooks are added.
The native `cdk-rsx-access-candid` binary emits the generated interface.

| Endpoint | Mode | Reply and effect |
| --- | --- | --- |
| `measure(nonce: nat64)` | query | `[instructions, a,b,c,cell, a,b,c,cell]` |
| `measure_dynamic(nonce: nat64)` | query | `[instructions, 101,102,103,104, 101,102,103,104]` |
| `measure_scalar(nonce: nat64, dynamic: bool)` | query | `[instructions, a]`, one scalar getter |
| `measure_handle(nonce: nat64, dynamic: bool)` | query | `[instructions, 1]`, one copied Cell-handle projection |
| `warm()` | update | `[a,b,c,cell, a,b,c,cell]`, read through `root::read` |
| `replace_scalars(seed: nat64)` | update | `()`, changes scalars to seed+1/+2/+3 |
| `replace_handle(seed: nat64)` | update | `()`, replaces Cell with a new identity holding seed+4 |
| `replace(seed: nat64)` | update | eight values after both replacements |
| `replace_trap(seed: nat64)` | update | both replacements and readback, then intentional trap |
| `set_cell(value: nat64)` | update | `()`, changes the existing Cell's contents |

Initial Probe values are `[11,22,33,44]`. The four measurement queries accept a
nonce so the host can send a different argument for every call and avoid replica
query-response cache reuse. It is decoded and ignored before the counter.
Each measurement counter interval uses
IC performance counter 0 immediately around exactly one `root::read`, including
normal field reads, value reads and scoped work. Encoding the reply and prepending
the instruction count happen afterward. `measure_dynamic` reads the opaque child
handle and constructs a new Child binding inside the timed scope. It never keeps
that binding between calls. Root startup binds only Probe, not Child. These
multi-field measurements are two passes over four fields: the first pass may be
cold, and the second can reuse same-call entries. They are not isolated single
field miss measurements.

The scalar and handle controls each perform one field getter. Their dynamic flag
selects the path before the counter starts; the dynamic path includes reading
the parent's opaque child attachment, constructing the child binding and one
child getter. The scalar reply is the actual Probe `a` (initially 11), or Child
`a` (101). The handle getter passes its copied generated scoped projection to
`std::hint::black_box`; it never calls `Cell::get` or encodes a handle. Its reply
marker 1 means the projection completed, not a resource identity or payload.
Independent multi-field queries check exact Cell values after handle controls,
outside the timed interval. No schema field or production accessor was added.

Run the first `measure` directly after installation, without a warmup read, then
repeat it. Queries discard cache fills; returned values provide correctness
checks without an update that could seed cache state. Compare those queries with
ones after the explicit `warm` update, which can preserve eligible transient
cache fills. Check separate scalar replacement and Cell-handle replacement;
`set_cell` checks that caching an unchanged handle cannot cache stale Cell data.

`replace_trap` calls the same combined setter/getter operation as `replace`,
filling whatever newer cache entries the candidate permits, then traps after
root-scope finalization. The exact sentinel is
`intentional bound-field-cache rollback`. After rollback, verify old values and
retry `replace` with a different seed; both attempts reach the same restored
revision history with different values. All seed endpoints validate overflow
before accessing root memory. Same-contract KEEP upgrades use SDK hooks and
rebuild transient bindings; compare logical values after upgrade, without making
an exact pending-reclamation statistic claim.

This source fixture alone is not build or execution evidence. The qualification
orchestrator owns identical-source builds, actual PocketIC runs and receipts.
