# Takt heap experiment

> Historical Candid-phase port/profiling notes. Current Wire contracts, selected
> features and qualified heavy results are in [notes-icwire.md](notes-icwire.md).

HRRT intentionally loses all workflow, request, result and coordination state on
upgrade/reinstall. Within one running binary it keeps exact request bytes,
operation/attempt identities, absolute deadlines, uncertainty, retained results
and pending notification addresses. There are no Store calls, persistence codecs,
resource IDs, ownership ledgers, retained collections, memory folders or migrations
in hrrt-takt or its generator.

The engine uses ordinary BTreeMap/VecDeque records and immutable Rc payloads.
Short RefCell borrows end before definitions, handlers, Reactor watchers or
application callbacks run. Call tickets share the complete prepared request and
argument allocation. Physical handler identities remain tracked independently of
logical attempts and terminal-result retention. Empty nonparallel child lists do
not allocate. One canister-wide Runtime uses the existing shared Reactor scheduler
for admission, fair turns, instruction budgets, callback permits and continuation.
Hosts supply distinct workflow namespaces (Fourcans uses 1 through 7); there is no
Store resource serial from which to derive one.

Generated workflow code comes from the unchanged seven source JSON documents.
Rust target bindings resolve M to each workflow's data.rs. The source JSON's
Types.Memory entry remains part of the language input, but heap output emits a
typed Engine alias instead of a persisted-memory alias or migration node helpers.
The ScheduleWorkflow-to-AwaitEvent address link and typed Receive endpoint remain
generated. No graph is hand-authored in the heap app. Workflow rules, participant
operations, caller authority, finite retries and effect ordering retain the source
contracts. The optional instruction-profile feature restores the original macro's
WorkflowReadiness/WorkflowStep/WorkflowCommand/WorkflowCompletion/WorkflowNativeReply
markers around the direct heap driver.

Admission uses arithmetic PayloadSize, never encoding solely to count bytes.
Concrete Fourcans records preserve the original Rust Codec's complete framing:
record header 12 plus 8 per field; enum schema 8 plus ordinal 4 plus length 4;
padded Principal 30; bounded-byte contents; bounded-vector count 4 plus 4-byte
length per element. Saved Takt requests have base 173 plus route/argument contents
and 8 for a present expiry. An initial implementation missed the 8-byte enum
schema prefix. This was corrected before the measured candidate, and exact-limit
regressions reject one byte below and accept at the complete source bound. This
matches the existing Rust source's admission representation, not a claim that its
boundary is identical to Motoko's CandidX conservative schema estimate.

## Native coverage

Use the pinned compiler with both checksum/content freshness controls. The leased
target is /srv/shared/code/icrustmem/rrt/tmp/hrrt/takt-native-target. Native tests
are not IC scheduling/throughput or upgrade qualification.

- hrrt-takt: 32 source-derived engine tests cover synchronous local results,
  absolute waits, branch IDs/ordered joins, shared admission, prepared-call lane
  fairness under sustained local work, physical and logical ceilings, timeout and
  late evidence, exact saved retries, finite horizons, atomic retry preflight,
  event producer/visit/version checks, metrics, tracing, history/page/expiry bounds
  and terminal cleanup independent of physical handlers.
- One driver test preserves completion FIFO/dedup while due deadlines consume
  earlier visits. One saved-request test covers the exact preparation byte limit.
- Three Reactor-coordination tests cover subscribe-before-child-admission, busy
  unsubscribe, authentic target addresses, retained exact rejected event bytes,
  pending backoff and explicit resume. They exchange real heap Reactor batches.
- hrrt-takt-generator: seven tests retain the source schema/validation corpus,
  strict JSON/duplicate-key rules, file naming, target bindings, semantic graph
  fingerprints, deterministic generation and source maps for all seven graphs.
- Fourcans workflow tests now run all seven generated definitions through the
  actual Engine with controlled participants. Expected business effects remain
  Local 2, Parallel 3, Sequence 4, Scheduled 1, Child 2, Fanout 1 and Relay 8;
  Fanout performs 12 observations, Relay has 8 hops, and even Scheduled inputs add
  their remote maintenance audit. The original nat/int child wire round trip is
  retained. The fourth workflow test covers exact admission boundaries for every
  concrete Request/Progress/Error plus branch/reply framing. Three separate app
  ledger tests are owned by the Rechain lane.

Commands run successfully before candidate 2 freeze:

    cargo test --manifest-path hrrt/Cargo.toml -p hrrt-takt -p hrrt-takt-generator -p hrrt-fourcans-canister --offline
    cargo test --manifest-path hrrt/Cargo.toml -p hrrt-takt -p hrrt-fourcans-canister --features hrrt-takt/instruction-profile --offline

## Intentional omissions and inherited limits

Upgrade/reopen persistence, typed migrations, Store ownership/reclamation and
source-memory version conversions are intentionally absent. Original recovery
tests were retained only for their same-process execution assertions, with names
and fixtures updated so they make no upgrade claim. No historical chain is rebuilt.
The original Rust port's compact trace/inspector already omits the richer Motoko
per-attempt instruction/timing/entry-stamp and archived revision projections; this
experiment keeps that compact inspection contract and does not claim to add those
features. Original generator negative rustc UI fixtures have not been ported; the
full generated Fourcans host compiles and source semantic negative validation runs.
Actual IC wire/timers/batching and matched workload metrics are handled by the
integration lane and must be reported separately from the native checks above.
