# Four-way Map comparison protocol

Compare one populated `Map<u64,u64>` in four primary applications: RSX native
retained, RSX encoded stable, ordinary Rust BTreeMap under RSX, and upstream
ic-cdk/ic-stable-structures StableBTreeMap. An auxiliary upstream std BTreeMap
controls for runtime/compiler target differences. RSX uses the selected wasm64
SDK; unmodified upstream uses wasm32. Neither target difference nor the runtime
is silently treated as identical collection code.

Use the existing neutral `retained-native-protocol` wire types, deterministic
shuffled even-key population and `value(key)=key*17+23`. The upstream copy must
have the same source digest. Each RSX artifact has one root, one owned module and
one collection (heap uses an empty marker root plus a transient table). Upstream
uses its normal stable BTreeMap and allocator, without an RSX runtime or manager.

Population occurs in earlier committed updates. Run existing typed PocketIC16
cohorts at 100, 10,000 and 100,000 entries, three trials. Each isolated operation
starts from a restored populated snapshot. A single explicit noop UPDATE occurs
before each measured point or 32-call sequence and before its cycle-balance
baseline. No canister diagnostics, warmups, stop/start or snapshot operations
intervene between the 32 calls. Host balance reads do not execute canister code.

Operations retain the established protocol: scalar first/middle/last/miss,
single insert, existing-key replacement with its deterministic value, insert128,
ordinary same/near/far32 getters inside one call, admitted batch getters, full
scan, warm first/second passes, and 32 separate same/near/far/spread updates.
The far trace alternates low/high evenly spaced ordered ranks including both
extremes. Logical key distance is not physical address distance.

Body/hot counters and observed whole-call cycle debit remain separate. The body
starts after Candid decoding and excludes final reply work. Native batch loops
can admit once; ordinary point loops use the point API each iteration. A secondary
fixed-stack Nat64 diagnostic takes one key and returns value/start/end counters,
without general Candid decoding or an executor before lookup. It preserves normal
RSX root access. Its different endpoint boundary is reported separately.

Upgrades use fresh actors, outside snapshot-heavy performance actors. Populate
and verify exact contents, commit a latest sentinel, then measure V1-to-identical-V1,
V1-to-business-V2 and V2-to-identical-V2 separately. Each upgrade begins with
N+2 entries; heap controls are repopulated before later rounds. RSX uses KEEP; upstream uses its normal upgrade mode. Record
observed upgrade cycle debit and wall time separately. Run one noop after success,
then the first measured lookup before any state/verification query. Verify all
persisted entries and the latest sentinel afterwards, followed by fresh writes
and deletion. Plain heap is expected to reset and its first lookup is a miss;
its row is not a durable-upgrade competitor. Repeat KEEP/upgrade with latest
writes to prove post-upgrade state remains usable. Optional hook counters cover
only their named startup interval, never total install instructions.

Record exact Wasm sizes/hashes, source manifests before/build/run, pinned tools,
IC allocated main/stable memory, backend allocation counters and configured
address ceilings. Memory totals are whole-canister totals. Large Wasm/code/cache
charges outside the body timer must remain visible in observed cycle debits.
The pinned application subnet prices wasm64 variable instruction work at twice
the wasm32 rate; complete cycle debits are not divided or normalized. The actual
configured Wasm memory limit is recorded separately from the 4/6 GiB main-memory
and 500 GiB stable-memory platform caps.

Ordinary measurements use the shared Request record with a vector of keys. The
fixed-stack diagnostic is a different endpoint, not a formal bound or substitute
for a generated scalar Candid get(u64) endpoint. No SDK changes are part of this
comparison.
