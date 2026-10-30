# Retained run evidence

Each lane directory keeps compressed canonical manifests, the complete source
archive and complete run/audit/launch receipts. The manifests own the exact
installed image, raw image, SDK, compiler and server identities. Source files
inside each archive are byte-addressed and include their original build root.

[The compressed capture index](local-capture-index.json.gz) maps full artifacts
and indexed raw trace shards to byte-verified durable copies beneath the ignored
`playground/tripwire-r4-20261030/preserved-raw/` directory. Those complete local
captures are not shipped in Git. Original temporary paths in frozen receipts
remain unchanged; the index identifies their durable copies if restoration is
needed. Do not silently treat a relocated receipt as a new build or execution.

[Independent audits](../review/README.md) verify every indexed shard, source
archive and artifact output. Complete instruction totals already include page
charges. Captured traces distinguish replicated work from discarded query work;
the latter is not added to replicated totals. They do not contain per-SystemAPI
invocation counters, so instruction deltas do not establish exact API call counts.
