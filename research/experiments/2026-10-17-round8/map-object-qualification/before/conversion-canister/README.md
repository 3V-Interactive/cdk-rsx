# Typed collection conversion probe

This standalone qualification canister uses the ordinary SDK root, opaque child
memory and scoped collection views. Build V1 and V2 with identical `stable`
placement selection. Install V1 with empty Candid arguments, call `populate`,
verify its digest, upgrade to V2 with kept Wasm memory, verify converted values,
call `mutate`, and verify new writes. Root only attaches and upgrades Catalog.

V1 values contain `value: u64`; V2 adds `tagged: u64 = value + 1000` through the
public `UpgradeCollections::rebuild_hash_map` and `rebuild_radix_map` adapters.
The radix map contains an empty key and four 4096-byte keys sharing 4095 bytes.
Their saved logical conversion cursors exceed the former 512-byte cursor limit;
compression of tree nodes does not shorten the encoded logical cursor.

Wire methods (all arguments are empty tuples):

| Method | Mode | Reply |
| --- | --- | --- |
| `populate` | update | `()` |
| `verify` | query | `vec nat64` |
| `mutate` | update | `()` |
| `build_revision` | query | `nat32` |
| `placement_is_stable` | query | `bool` |

`placement_is_stable` reads the actual storage of both collections and rejects
mixed placement; it does not return the compile-time feature flag.

`verify` checks every expected value and tag, exact lengths, and missing-key
lookups. Its vector is `[revision, hash_len, radix_len, hash_value_sum,
radix_value_sum, hash_tag_sum, radix_tag_sum]`.

| State | Expected `verify` vector |
| --- | --- |
| Populated V1 | `[1, 65, 5, 6695, 906, 0, 0]` |
| Converted V2 | `[2, 65, 5, 6695, 906, 71695, 5906]` |
| Mutated V2 | `[2, 66, 6, 8496, 2468, 74496, 8468]` |

The native `cdk-rsx-collections-conversion-candid` binary prints the generated,
feature-matched interface. The standalone release profile matches the benchmark
workspace (`lto = "thin"`, one codegen unit). Builds and actual IC execution belong
to the qualification orchestrator; this directory alone is not execution evidence.
