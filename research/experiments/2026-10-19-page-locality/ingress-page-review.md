# Ingress pages before PageLog

This reads the completed 1.5B-budget trace of ordinary Wasm `e7ce6534…`; it adds
no runtime experiment. [Exact counts and all sixteen raw hashes](ingress-pages-e7ce-1500m.json)
cover all 18,000 successful `start` entries. Addresses below are offsets from
the Wasm memory base. Pages are aligned 65,536-byte tracking regions.

The entries average **10.0224 accessed / 7.3963 dirty** pages and **1,393,493.33
heap-page instructions**. Their sum is 25,082,880,000 page instructions. Page
fees are already included in whole-entry instructions.

| Page | Byte start | Access events | Dirty events | Classification and confidence |
| ---: | ---: | ---: | ---: | --- |
| 15 | 983,040 | 18,000 | 18,000 | Stack: compiled stack pointer is 1,048,576. |
| 16 | 1,048,576 | 18,000 | 0 | Read-only data starts here. |
| 18 | 1,179,648 | 18,000 | 18,000 | Mixed read-only data, writable statics/TLS and runtime state; not allocator-only. |
| 32 | 2,097,152 | 18,000 | 138 | Exact common Store/provider control page. |
| 33 | 2,162,688 | 18,000 | 18,000 | First shared runtime page by startup allocation order; buffers and allocator metadata share it. |
| 35 | 2,293,760 | 18,000 | 18,000 | Store metadata/small allocations. The vector count/directory may contribute; its sole writer is not identified. |

The universal six-page set contributes **14,411,040,000** page instructions:
800,000 per entry before its occasional page-32 dirty event. The compiled
`.rodata` segment begins at 1,048,576 and spans 174,088 bytes; `__heap_base` is
1,233,232. These facts support the static-region classification without naming
every field inside the pages.

Pages 39/40/41/43 contribute another **18,016 access and dirty events** each,
or **2,882,560,000** instructions. Their frequencies match the current native
vector's 1,024-slot segments, 176-byte entries and sixteen record straddles.
This is source/geometry-supported classification, not an object-address trace.
The remaining pages contribute **7,789,280,000** instructions. Frequent examples
include pages 193, 136, 190 and 172; their addresses alone do not distinguish
retired Store objects from runtime allocations or free-list neighbours.

Relevant source paths are the [current admission append](../../../rrt/bench/fourcans/src/admissions/mod.rs),
[native vector directory and writer](../../../ver1/crates/cdk-rsx-collections/src/retained/vec.rs),
[segment geometry](../../../ver1/crates/cdk-rsx-collections/src/retained/arena.rs),
[runtime spans](../../../ver1/crates/cdk-rsx-platform/src/transient.rs) and
[argument copying](../../../ver1/crates/cdk-rsx/src/api.rs). This artifact also
still executes `reclaim_step(8)` before ordinary actor updates; that is a
concrete path to scattered retired data, not proof that it owns all high pages.

PageLog targets the count/data split and record straddles. Removing page 35's
dirty transition would save 80,000 instructions per entry **only if nothing else
dirties it**; its access may remain necessary. Removing one request/reply buffer
does not remove page 33's fee when another buffer or allocator operation still
touches it. The same caution applies to mixed static page 18.

A warmed, current-tail PageLog append should touch one payload tracking page.
That claim excludes Store/root/provider/runtime pages, startup rebuilding and a
stale secondary appender catching up across full pages. Native changed-byte
tests establish geometry, not actual IC fault charges. The new artifact must
provide its own source addresses, whole-entry unions and payload-page evidence:
changed preallocation and code/BSS layout can move every nonfixed address above.
