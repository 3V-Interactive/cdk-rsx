# Policy composition implementation review

The implementation removes the generated root's blanket Collections/Wire
policies. Root application policies stay explicit. Retained native carriers
supply required own `NyxusData::__NYXUS_POLICY` constants; encoded carriers supply
required own `Codec::__CODEC_POLICY` constants. Neither constant recursively
evaluates its child policies.

`physical_type` retains the existing physical nodes, edges and physical digest.
A separate const-only collector reads native proof metadata only from those
physical TypeIds. A retained Store `Record<T>` implements the unsafe, empty
`CodecCarrier` proof: its sole generic argument describes the complete encoded
payload. Const construction checks that shape and the payload's compiled Codec
proof, then seeds a separate visited Codec context. An incidental Codec API on
native data does not add its codec policy. Opaque Minima recipes continue to
include concrete `Fixed::CONTRACT` key/value dependencies without new native
data bounds.

Only used immutable proof metadata is emitted. The codec scratch graph is
bounded at 2048 types; native metadata has the existing 512-type bound, and the
combined emitted-entry capacity is checked. TypeIds, vtable/code addresses and
source text do not enter saved policy bytes. Sealed metadata bridges return
associated constants through an unread raw receiver. Admission hashes the
separate metadata; ordinary Store physical binding does not walk or hash it.
No persisted type, ownership/frame/lifecycle operation or IC method body was
changed by this policy bridge.

Explicit `source_policy!` recipes hash selected production source tokens plus
their recipe, with tracked paths. Rust comments/docs and test-only items are
excluded. `declaration_policy!` covers the selected type declaration without
hashing its whole application package. Frozen owner sources/dependencies still
must cover custom Ord/Eq/Hash/Drop bodies, serializer/saved-Wire schemas, active
semantic configuration and external helpers. These are implementation-policy
closures, not a proof of arbitrary logical schema equality or macro/config
expansion. Related implementations may deliberately share one family recipe.

The pinned TypeInfo implementation omitted the Hylix bridge when its blanket
bound redundantly repeated `+ 'static`; it also omitted Record's native proof
with the redundant lifetime. Both redundant bounds were removed, preserving
the inherited constraints. Production comments explain this compiler-specific
shape. Direct TypeInfo assertions do not materialize ordinary trait coercions.
Failed diagnostic logs are retained; no compiler patch or runtime fallback was
introduced.

Root-run `logs/context-and-lifecycle-native.log` passes all five interpretation
tests: equal physical layout with changed native policy rejects; equal native
policy with changed unused Codec remains equal; erased Record and Map key/value
codec policies differ; recursive Rc metadata remains finite. It also passes
descriptor metadata2 and explicit root lifecycle1. Root-run
`logs/source-policy-freshness.log` passes compiled source/digest freshness,
equal-size/old-mtime helper/Ord/Drop sensitivity, ignored docs/tests/unlisted
modules, and missing declared helper rejection. I only read these receipts; the
root owns every compile/test operation.

Reviewed graph recipes close the native lib/adjacency/shared-kernel sources and
Minima graph module/own-layout/base-engine/GraphEdge/shared-kernel inputs;
algorithm cursor recipes also include allocator interpretation. No missing
graph helper input was found in that bounded source review. Full Wasm size,
lifecycle and performance qualification remains the root's separate campaign;
these native receipts make no performance or old-image compatibility claim.
