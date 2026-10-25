# Typed collection conversion probe

This standalone qualification canister uses the ordinary SDK root, opaque child
memory and scoped collection views. Build V1 and V2 with identical `stable`
placement selection. Install V1 with empty Candid arguments, call `populate`,
verify its digest, upgrade to V2 with kept Wasm memory, verify converted values,
call `mutate`, and verify new writes. Root only attaches and upgrades Catalog.

V1 values contain `value: u64`; V2 adds `tagged: u64 = value + 1000` through the
public `UpgradeCollections::rebuild_hash_map`, `rebuild_radix_map` and
`rebuild_map` adapters.
The radix map contains an empty key and four 4096-byte keys sharing 4095 bytes.
Their saved logical conversion cursors exceed the former 512-byte cursor limit;
compression of tree nodes does not shorten the encoded logical cursor.

Existing Hash/Radix methods (all arguments are empty tuples):

| Method | Mode | Reply |
| --- | --- | --- |
| `populate` | update | `()` |
| `verify` | query | `vec nat64` |
| `mutate` | update | `()` |
| `build_revision` | query | `nat32` |
| `placement_is_stable` | query | `bool` |

`placement_is_stable` reads the actual storage of all three collections (HashMap, RadixMap and Map) and rejects
mixed placement; it does not return the compile-time feature flag.

`verify` checks every expected value and tag, exact lengths, and missing-key
lookups. Its vector is `[revision, hash_len, radix_len, hash_value_sum,
radix_value_sum, hash_tag_sum, radix_tag_sum]`.

| State | Expected `verify` vector |
| --- | --- |
| Populated V1 | `[1, 65, 5, 6695, 906, 0, 0]` |
| Converted V2 | `[2, 65, 5, 6695, 906, 71695, 5906]` |
| Mutated V2 | `[2, 66, 6, 8496, 2468, 74496, 8468]` |


The ordered-map companion uses the same derived `Value` in `Map<u64, Value>`.
Compile-time assertions require a reference-free object width of 8 bytes in V1
and 16 bytes in V2, while the canonical codec remains variable/framed
(`FIXED_SIZE = None`). Its actual canonical encodings are 28 and 44 bytes.
`ordered_profile` reports these codec capabilities separately. It does not prove
which encoding Map uses. The selected Map source determines whether values use
the object-packed representation or the canonical wire representation; this
probe remains useful with either choice.

| Method | Mode | Arguments | Reply |
| --- | --- | --- | --- |
| `ordered_prepare` | update | none | `()` |
| `ordered_values` | query | none | ordered `(key, value, tag)` rows |
| `ordered_profile` | query | none | `[object_width, wire_bytes, len, actual_stable]` |
| `ordered_mutate` | update | `seed: nat64` | `()` |
| `ordered_mutate_trap` | update | `seed: nat64` | traps after scope finalization |

Preparation inserts 31 even keys `0..=60`, each with value `key * 3 + 7`, then
removes key 20, committing a 30-entry leaf with a hole in the key sequence.
Mutation first edits key 22 to `7000 + seed`, then replaces it with
`9000 + seed` while checking the returned old value and tag. It then puts key 1
with `8000 + seed`. This exercises edit, replace and put using the encoding and
writers selected by Map, within one root scope. The first insertion uses sorted
index 1 and the resulting 31 entries fit in the existing leaf. The owning query compares
all point lookups in `0..=60` with the complete iterator; the host separately
constructs every expected row.

The intended sequence traps seed 1 in V1, verifies rollback, retries that same
mutation successfully, checks a same-contract KEEP upgrade, then converts to V2
through `rebuild_map`. V2 checks seed 2 with a late trap,
exact old-state verification, successful retry and another KEEP upgrade. Converted
V2 values preserve V1 payloads and add `tag = value + 1000`; successful seed 2
changes keys 22 and 1 to 9002 and 8002. Ordered methods leave the Hash/Radix digest
vectors above unchanged. Both retained and stable builds check actual placement
for all three attached collections. These are source-defined probes, not a claim
that the pending release has passed actual IC execution.

The native `cdk-rsx-collections-conversion-candid` binary prints the generated,
feature-matched interface. The standalone release profile matches the benchmark
workspace (`lto = "thin"`, one codegen unit). Builds and actual IC execution belong
to the qualification orchestrator; this directory alone is not execution evidence.
