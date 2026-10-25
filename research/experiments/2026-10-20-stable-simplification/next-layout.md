# Stable Map point-read layout

Read-only review of main `f4c31df1`, with IC-agent consultation; no implementation
or build. All sizes below are source-derived encoded bytes, not native Rust
sizes or measured performance shares.

[`Map::locate_from`](../../../ver1/crates/cdk-rsx-collections/src/stable/map.rs#L229),
used by `get`/`get_mut`, requests `read_with(block,0,NODE_SIZE)` at every
visited node. Binary search decodes comparison keys; only a matching value is
decoded, but every fixed value slot is read into provider scratch.
`read_encoded` separately allocates/copies a complete node for structural paths.

[`CAPACITY`/offsets](../../../ver1/crates/cdk-rsx-collections/src/stable/map.rs#L69)
give capacity `C=odd_floor(clamp(floor(4056/(K+V+16)),3,31))`, entries offset
`E=8+16(C+1)`, and node bytes `N=E+C(K+V)`. The node has an 8-byte header,
`C+1` child Blocks, then interleaved key/value slots. Slot `i` has key
`[E+i(K+V), E+i(K+V)+K)` and value immediately afterward.

| RRts table | K | V | C / minimum degree | E | N | Raw fused read including arena header |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Executions | 8 | 208 | 17 / 9 | 296 | 3,968 | 3,984 |
| Peers | 30 | 312 | 11 / 6 | 200 | 3,962 | 3,978 |

[`Codec` derive](../../../ver1/crates/cdk-rsx-stable-derive/src/lib.rs#L300)
sums struct fields and uses **4-byte enum tags**, irrespective of `repr(u8)`.
Execution fields total
`8+4+36+24+8+16+32+12+20+4+20+8+8+8=208`
([schema](../../../rrts/crates/cdk-rsx-rrts-takt/src/memory/v1.rs#L328)).
Payload/byte descriptors are 24 bytes; [Rc](../../../rrts/crates/cdk-rsx-rrts-common/src/stable.rs#L193) is 16. Peer is
`3*(4*8+4+40+24)+8+4=312`: [Queue](../../../ver1/crates/cdk-rsx-collections/src/stable/sequence.rs#L405) is 40, Map 24, [Principal](../../../ver1/crates/cdk-rsx-stable/src/codec.rs#L266)/PeerKey 30
([schema](../../../rrts/crates/cdk-rsx-rrts-reactor/src/transport/memory/v1.rs#L284)).
The selected NodeTable representation is behind Rc and does not change 208.

A **new layout**, retaining this fanout but separating keys from values, could
make header+children+keys contiguous in 432/530 bytes. A successful lookup would
need that prefix plus one 208/312-byte value: **656/858 raw bytes including one
16-byte allocation header**. Current interleaving cannot provide those spans.
These are useful-byte totals, not an instruction-saving prediction.

[`Arena::visit_combined`](../../../ver1/crates/cdk-rsx-stable/src/arena.rs#L284)
currently reads `16+at+len`, including every preceding byte. Therefore even a
narrow nonzero-offset `read_with` rereads the prefix. Exact later spans require
an Arena-private validated reader scoped to one uninterrupted
[`with_storage_read`](../../../ver1/crates/cdk-rsx-stable/src/context.rs#L180)
callback: validate allocation generation/extent once, then bounds-check each
subspan while the actual shared provider loan excludes free/resize/reuse.
`ContextLoan` or a copied Block supplies no allocation pin. Mutable spans would
also require actual owner exclusion and restricted allocator access.

Fuse authority with the first requested prefix. Every nonempty raw read keeps
`20+n`; splitting an overlapping first read can lose the untouched-4KiB bypass
and add an 80,000-instruction charge per newly mapped 64KiB source region
([IC review](ic.md#L165), [pinned replica dispatch](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L742)).
That source pin is distinct from measured PocketIC binary `1fc9e6f5…`.
Collection-owned bounded workspace must remain operation-local, preserving
current observations and ending before mutation/callback boundaries. This is
an access/layout hypothesis requiring matched complete-workload measurement,
not a general cache proposal or a gain extrapolated from older profiles.
