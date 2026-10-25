# Native representation certificates

`const ABI: Physical = physical::<Concrete>();` compiles the actual target's
field/pointee graph, including private standard-library allocation nodes.
`physical_type(TypeId)` also admits explicitly exposed private allocator roots.
The cold, allocation-free `ABI.digest()` adds actual target alignments and array
lengths from fresh compiler metadata. The metadata is transient; only the digest
may enter the saved image. TypeId numbers, vtable addresses and code pointers do
not enter the hash.

The const-only builder has explicit work limits. Only visited records are frozen
into immutable compiled slices; unused capacity is not emitted into the bounded
static window. A runtime `Physical` is two slice references, not a padded graph.
The const bounds are 512 types/4096 edges after the real Takt workflow reached
the initial 192-type limit. This is not a per-record storage allocation.

`catalog_digest(&[&Physical], &[[u8; 32]], &[[u8; 32]])` combines independent
physical, semantic and policy inputs. Its build-generated source class qualifies
the compiler executable/driver/LLVM, complete pinned standard-library source,
target facts/flags and this crate's recipes. It never hashes the application
executable or unrelated business code. A different compiler is rejected even if
the currently measured fields happen to match. The source class complements the
measured private layouts; a compiler fingerprint alone cannot describe them.
The qualified build path uses that pinned source with `-Zbuild-std=std,panic_abort`
and checksum-fresh dependencies. Hashing rust-src does not prove an arbitrary
prebuilt standard library was compiled from it; that build path is mandatory.
The hashed generator manifest pins its complete syn/quote/proc-macro2/unicode-ident
dependency set. The qualified build uses their unpatched registry identities and
locked checksums; arbitrary Cargo dependency overrides are outside this class.

Store's `catalog::<Root>()` compiles the owning module type closure from certified
Children, ChildSlot and ChildMap declarations, adding allocator roots, directory
and kernel policies. Generated SDK roots derive the catalog from their actor
service and add Collections and Wire policies. Reflecting an outer record alone
cannot discover child types behind opaque IDs. See
[upgrade admission](../../../docs/upgrades.md#contract-admission).
`semantic_source` frames each frozen memory version and its custom
Ord/Eq/Hash/Drop dependencies. Active configuration that selects different
semantics belongs in those inputs too. Equal field layouts do not authorize a
changed comparator; conversion must reindex it. Raw source text is const-hashed
before catalog composition, keeping it out of Wasm statics.
`semantic_contract(version, inputs, dependencies)` additionally frames selected
generic payload/child contract digests without converting them to source text.
Nyxus's `ALLOCATOR_POLICY`, Collections' `COLLECTIONS_POLICY` and Store's
`MODULE_POLICY` constants are build-host hashes of their complete interpretation
sources; compose those 32-byte values rather than reading private SDK paths.

The package is **not upgrade authorization by itself**. A lifecycle must compare
the saved catalog with its compiled current or exact predecessor catalog before
opening any retained pointer, dispatch the exact source reader, and publish the
target only after successful conversion. The SDK typed-root startup guard owns this ordering. The mechanism fixture
below does not by itself qualify an application lifecycle.

`cdk-rsx-wasm prepare` consumes a nonallocating internal
`__cdk_rsx_memory_abi_admit(i32) -> i32` hook and requires an explicit pre-upgrade hook.
On KEEP it first validates fixed bootstrap words and the old-code clean marker
at base+80, consumes that marker, replays new statics, then requires admission to
return exactly one. Marker consumption makes the next skip-pre-upgrade fail even
when a custom original lifecycle omits the SDK's additional running marker.
Only then does it call the original post-upgrade lifecycle. Init calls admission
with zero after replay; KEEP uses one. There is no ordinary or exact-artifact fallback path. The hook must validate the complete
catalog and selected source version; the transformer cannot infer those policies
or prove its Rust body allocation-free. Actual typed-root KEEP qualification is
still separate from the mechanism-only probe below.

Startup ordering is: fixed raw bootstrap and successful old-code shutdown marker;
replay new transient statics; compute the target digest without allocations;
validate the accepted source class/contract; then open the retained allocator and
interpret native pointers. Fresh vtable metadata must never be read before new
passive segments are initialized. IC rollback makes a digest rejection atomic.

The initial recipe covers sized records, Vec/VecDeque element allocations,
concrete Rc, BTreeMap/BTreeSet private leaf/internal nodes and RefCell/Cell
infrastructure. `MaybeUninit` is a storage recipe, not a claim that unused array
elements, inactive parent indexes or padding are initialized. The pinned std
algorithms determine initialized prefixes and leaf/internal allocation selection.

The private standard-library Rust enum recipe is a two-case None/Some layout whose Some
payload has exactly one NonNull niche and no padding or other invalid bits;
equal size and zero Some offset leave no room for a separate discriminator.
This covers private BTree roots and parent links. Arbitrary enums and ordinary
Option<u64> reject at compile time. Source-controlled application enums use
`#[derive(cdk_rsx_memory_abi::Tagged)]` on `repr(C,u8)` payload or `repr(u8)` nullary
declarations. Every case requires an explicit unsigned-byte literal. The derive
emits immutable tag names/values; reflection measures actual variant fields and
offsets. The cold digest checks both descriptions match and frames tag width,
values, names and payload graph. Other representations reject. Rust selects cfg
input before derives; freeze that selected configuration in the semantic contract.
The generated raw metadata receiver requires the pinned
`arbitrary_self_types_pointers` feature and never forms a data reference.
Unsized Rc allocations and HashMap erased tables remain unsupported.

Two pinned reflection MVP bugs have bounded workarounds: Type::info panics on
tuples, so a sealed tuple marker selects the kind while normal reflection still
measures fields; array_len panics on private constant aliases, so a sealed
`[T; N]` raw-pointer metadata method supplies exact N, including zero-sized values.
RawVec's capacity scalar and NonNull's pattern pointer have explicit narrow
source-qualified recipes. Other pattern types remain rejected.

The `abi-probe` cdylib example is an actual wasm64 mechanism fixture. Its global
allocator traps on every allocation. It compares different business executables
with equal layout digests against a changed Vec element layout. It has no retained
root and establishes no KEEP, migration or reclamation claim.
