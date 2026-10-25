# Bounded survivor verification

The first 100,000-key HashMap/HashSet smoke reached the untimed bounded-clear
verification and was rejected because its full survivor reply exceeded the SDK's
128 KiB envelope. Earlier collection operations, including full clearing, passed.
This was a benchmark verification error, not a collection or Store defect. The
failed `021407` campaign is preserved by the measurement owner.

The IC permits larger replies, but our actual transport path calls
`cdk-rsx/src/memory.rs` with `MAX_ARGUMENT_BYTES` and `MAX_REPLY_BYTES` both equal
to `128 * 1024`. Checking only the replica's limit was insufficient.

The replacement uses the existing `api_check` endpoint and `get` operation. It
queries the complete original key range in ordered chunks of at most 512 keys.
Every reply must have the requested length; each present value must equal the
corresponding original key. A host-only verifier aggregates absent answers and
requires exactly 32. The separately measured final collection length must be
`size - 32`. No SDK limit, collection API or timed workload changes.

Focused tests cover complete chunk coverage, wrong values, wrong missing counts,
short/long responses, skipped replies and extra replies. A native Candid test
requires each actual request and all-present response to encode below 8 KiB,
comfortably below the unchanged SDK limit. Exact PocketIC smoke will qualify all
four 100,000-key HashMap/HashSet placement cohorts before the full campaign.
