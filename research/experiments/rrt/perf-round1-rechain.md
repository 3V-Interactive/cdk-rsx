# Rechain and Chat performance candidates

These changes are candidates for matched IC measurement. Operation-count
reductions below are from code inspection; native tests do not establish IC
instruction savings or throughput. The worktree starts at `59e3bfa1`. Neighboring
Motoko sources are read-only.

## Recorded-chain scheduling

`a3e8cca4` follows source `rechain/src/internal/TipCertification.mo`: its
`recorded` method saves the previous publication deadline and refreshes the
scheduler only when that deadline changes. Rust previously marked the shared
Control-capable certificate/archive driver dirty after every recorded dispatch,
including all writes sharing an unchanged future deadline. That dirtiness can
defer Interactive inline work until a fresh scheduler reconciliation.

Rust now refreshes only changed certificate deadlines when archive maintenance
is disabled. Archive-enabled hosts retain their every-block refresh because the
same driver must observe durable retention readiness. Publication digests and
deadlines are unchanged. All 33 native Rechain tests plus the commit-authority
compile-fail doc-test pass. IC measurement remains necessary.

This candidate cannot explain Chat's heavy baseline: Chat sets `record: false`
in its root, as its Motoko source does, and skips `ic::recorded` entirely.
Fourcans records its business chain and exercises the changed path.

## Reusing scoped state

`9eb15e68` keeps the chain Cell binding obtained by dispatch's initial lookup
through the final save. It removes a second read of the immutable chain
directory without changing chain state, history, reducer or listener ordering.
All 33 native behavior tests and the authority doc-test pass. This affects
recorded and unrecorded chains.

`e96541fa` combines Chat append's retained/evicted counter changes with the
enclosing delivery/copy counter change. Each accepted message uses one Counts
projection and one Cell get/set pair, previously four projections and two
get/set pairs. The snapshot exists only inside its dispatch-authorized reducer
commit. The four native Chat tests pass, including both retention limits,
duplicate/conflicting nonces, rejection without partial population, and
query-time workflow expiry. Its original fifteen IC API scenarios and matched
workload require fresh artifacts.

The following Chat candidate captures the validated user/channel snapshot in
its private transient reducer plan. This matches the Motoko reducer's captured
commit callback. It removes the repeated target DCID decode and target Map
lookup in delivery commit, and the repeated user lookup in sender-copy commit.
All five native Chat tests pass. The new sender-copy regression verifies its
300-record eviction boundary, duplicate count and unchanged destination
latency. No persistent contract or graph changes.

The receipt selector also takes the exact target/sender/nonce key rather than
a whole Command. Local and Reactor delivery handlers can therefore move their
fresh Command into the action, eliminating one body clone per dispatch. The
read-only selector and returned receipt semantics are unchanged. Native tests
include an explicit accepted receipt-key lookup.

`2e9ae2cd` adapts Rechain's drivers to Reactor's launch result. Synchronous
cleanup/certificate work reports `Step::done`; queued archive/Reader exchanges
report `Step::launched`, allowing other equal-priority drivers to compete for
the next physical permit. It depends on Reactor `01c73a49`; all 33 native
Rechain tests plus the authority doc-test pass on the combined source.

## Chat high-load baseline

The final receipt in `native-retained-results-2026-10-18/chat-100k-3000-receipt.json`
records the unchanged native baseline capped at 420 rounds: 959,040 admitted,
809,898 destination commits, 804,895 completed workflows, 154,145 pending
workflows, 112,786 queued transport entries, and 579 physical calls. It has no
traps, call failures, rejected admissions or failed workflows. The 102.057T
observed cycles cover an incomplete interval; they are not a completed
full-drain throughput result or an instruction count.

The matched Motoko control drained in 191 rounds. Independent Takt review found
that the native baseline selected local ready work before eligible prepared
calls, unlike the source. Sustained admissions can therefore starve launches.
That ordering correction and Reactor's batching/capacity behavior are separate
candidates owned by their lanes. Rechain's certificate notifications are absent
from this Chat path. The measured differences must be attributed with separate
candidate runs, never by relaxing the workload or accepting a partial drain.

## Attribution and deferred changes

`5451398d` adds the standalone `instruction-profile/rechain-spans.py` script.
It applies only to an already instrumented isolated source snapshot and adds
five labels, taking the exclusive profiler from 58 to 63 labels. Dispatch is
the outer span; encoding, hashing/append, reducer commit and tip/publication
work are its inner spans. Existing nested Store spans remain children. The
script records before/after hashes. A dry application passes Rust parsing and
all five standalone profiler regressions. Ordinary source has no new probes.

Canonical CandidX currently clears Candid's source memo environment before
deriving each source type. This is intentional in upstream Candid:
`IDLBuilder::new` warns that equivalent Rust types can acquire order-dependent
representations. Removing `env_clear`, or retaining only a `Type` with unresolved
recursive Knot bindings, is not a valid optimization. No canonical cache change
was made. If measured encoding costs justify one, it needs a closed type graph,
bounded lifetime and exact-byte conformance evidence.

The SDK lane independently optimizes native Cell replacement when old/new
owning references are identical. Rechain's chain state keeps its info/history
identities across ordinary dispatches and should benefit from that shared
proof. Rechain does not bypass reference accounting or use raw memory writes.

## Fresh Chat API qualification

The app candidates `e96541fa`, `3a520224` and `87720019` now pass all fifteen
original Chat API scenarios on actual PocketIC 16. The canonical artifact was
built from unchanged 287-file SDK/RRT/application inputs at `299bd720`
(`87720019` application content plus a documentation-only review). Its checked
Wasm is 3,955,466 bytes with SHA-256
`49eacb8c9251e0170302335769277856e6fef900eabf69c06bef1d471f16ecee`.

[The archived receipt](qualification/perf-round1-chat-app/receipt.json) pins the
source snapshot, unchanged-source guard, canonical publication marker, generated
IDL, exact server, full result and active harness. The suite includes normal
local/XNet paths, authorization and deliberate rejection cases, duplicate and
conflicting nonces, and exact channel/direct history windows. It ends with 3,308
destination commits, 304 sender copies, zero pending workflows, zero transport
backlog, zero active calls and zero call failures. Its four failed workflows and
one rejected ingress are the expected negative scenarios.

The first host setup attempt created no PocketIC instance: its 98-byte temporary
directory left insufficient room for Unix socket names. Its provenance is kept
separately. The successful run copies the original harness with exactly two
recorded host temporary-directory substitutions to a short repository-local
path. Topology, API scenarios, payloads, budgets, time advancement, retention and
completion checks are unchanged. This establishes app API behavior on the lane's
base SDK and shared Step source; it is not a matched throughput result or a
qualification of later integrated source.
