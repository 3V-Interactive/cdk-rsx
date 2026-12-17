# Query frames and attachment refunds

Run the [service comparison](../../../verification/tools/ic_services.py)
with the [local PocketIC tools](../README.md), `wat2wasm` and the
[pinned TLC JAR](../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/query-comparison
```

[The runner](run.mjs) installs the [same Wasm](desk.wat) on two
canisters on one subnet and one on a second subnet. It compares twelve
observations with the replica profile of
[QueryDesk](../../../verification/targets/ic/examples/QueryDesk.tla).

- An update sends ten billion cycles to a peer's ordinary query. The query
  tries to accept four billion and save a marker before returning a reply,
  explicitly rejecting or trapping. Read the refund from the caller's
  callback. Read the marker and version from a separate query to the peer.
  Repeat the successful call with a 60-second bounded wait. The receiving
  query observes a nonzero deadline on that route and zero on the others.
- Set the receiving minimum to ten billion and then eleven billion cycles.
  The first call passes, the second fails with code 5 and a full refund.
  A self-call still passes with an eleven billion minimum.
- A composite query sets a temporary marker to 1 and calls itself, a
  local peer or a remote peer. It reports its own marker, the child's
  starting marker and whether certificates were present at entry, in the
  child and in the parent callback. A rejected child contributes zero
  placeholders and sets `rejected`. The probe also checks the reject code.
- A trapping callback writes 9. Its cleanup requires the original 1 and
  writes 3. A sibling reports the value it sees. Another route calls
  an ordinary query that tries to read again. Direct invocation must fail
  at `ic0.call_new`. These two cases check implementation behavior. Use
  a composite query for code that makes further calls.

An additional control grows the heap in a reply callback. The next update
fails while a direct query still reports the two pages. After raising the
limit to match, an update succeeds. See the [resource model](../../../verification/targets/ic/ICResources.tla).

The fixture uses raw System API calls and a fixed one-byte application
state. It tests a pinned local server. It does not authenticate certificates,
exercise cache freshness or measure execution costs.
