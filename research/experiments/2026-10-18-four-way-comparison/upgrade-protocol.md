# Upgrade and first-access comparison

The four-way fixture compares a native RSX retained Map, an encoded RSX stable
Map, an ordinary Rust heap BTreeMap, and the upstream IC stable-structures
BTreeMap. Each population belongs to a separate canister. The RSX durable
variants use one actor root, one opaque child memory and one map; unrelated
collections from the earlier mixed qualification fixture are absent.

The RSX source is `bench/four-way/rsx-canister`. It is a standalone crate with
exactly one `retained`, `stable`, or `heap` feature. `business-two` produces a
different V2 Wasm without changing any memory contract. Both revisions use
`root/memory/v1.rs`: changing executable behavior does not require a new memory
version. There is no conversion in this particular compatible upgrade.

The heap variant keeps its BTreeMap in ordinary transient TLS. Its actor root
still has an empty marker module, but no reference to the BTreeMap is persisted.
Heap operations bypass Store, as ordinary heap code would. The map disappears
on upgrade. We do not implement snapshot/restore or charge an imagined durable
upgrade to this control.

## Executable protocol

1. Install V1 and populate using the common shuffled `population(N)` sequence
   and identical `value(key)` function. Commit each bounded population call.
2. Verify every populated entry in bounded queries. Change one existing key
   through `qualification_put(kind, key, non_default_value)` and verify that
   latest replacement before upgrade. This distinguishes preserving the latest
   state from accidentally restoring the initial population.
3. Record the old module hash and cycle balance. Upgrade with actual different
   V2 bytes and the backend's appropriate upgrade mode. Record host elapsed time
   and observed balance debit around the management operation. Neither metric
   is labelled storage-conversion instructions: compilation, hooks and management
   execution can contribute differently across artifacts.
4. Perform exactly one `benchmark_warmup` update, which does not access root,
   collections or lifecycle metrics. Measure this call separately. Then perform
   the first measured ordinary lookup of the sentinel. No state, verification,
   snapshot or collection diagnostic runs between upgrade and that lookup.
5. The retained/stable/upstream maps must return the latest sentinel value. The
   plain heap map must miss. Verify the installed V2 hash and business revision,
   then every original key (all missing for plain heap), length and memory stats.
6. Verify fresh put/delete operations after upgrade. A deliberately trapped
   insertion must leave the previously committed contents unchanged, using the
   IC's rollback rather than a fixture transaction layer.

The no-op makes this a **first collection access after upgrade with execution
setup warmed**, not an untouched first ingress. Its timing and cycle debit must
not disappear from reported lifecycle costs. The runner owns actual artifact
hashes, sample sequences and verification receipts.

## Metric boundaries

Normal `measure` uses the shared typed Request/Sample protocol. `body` begins
after argument decoding and validation and includes ordinary root scope access;
it excludes reply encoding. Native batch hot loops reuse one admitted reader or
writer, while ordinary single calls include collection admission. Whole-call
cycle debit is reported alongside these intervals.

`diagnostic_get(key) -> (value, start, end)` is a separate diagnostic using the
same canonical 15-byte Nat64 request and 33-byte triple-Nat64 reply for each
backend. It decodes on the stack before timing and does not allocate a Candid
Request Vec. Retained/stable lookups still enter the normal root read scope.
Missing maps to zero, which is distinct from the fixture's generated values.
These results must remain labelled diagnostics rather than replace public API
measurements. Raw exports and target cfgs are confined to this fixture.

The RSX root's bind recorder exposes `hook_statistics` after the first lookup:

- `startup_prefix_through_bind`: instruction counter at the end of binding.
- `binding_interval`: the difference between bind entry and exit counters.

Following an upgrade, the first number covers the executed `post_upgrade`
prefix, including preceding wrapper/reset/reopen/admission work in that Wasm
invocation. It excludes the old pre-upgrade hook, compilation, management
overhead and work after the sample. The second number covers only constructing
the transient service binding. Neither is a complete hook or migration cost.
The IC's counter starts separately for each Wasm invocation and accumulates its
DTS slices; the IC research reviewer checked these boundaries against the
pinned replica. Upstream reports its explicitly timed reopen interval under a
different descriptive label; these unequal partial intervals are not ranked
as equivalent whole-upgrade costs.

No SDK source, runtime profile, memory layout or allocator is modified by this
fixture. SDK source identity remains the selected qualified implementation.
