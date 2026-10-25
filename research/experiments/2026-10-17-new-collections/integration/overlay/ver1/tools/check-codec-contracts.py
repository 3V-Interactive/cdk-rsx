#!/usr/bin/env python3
"""Compile concrete invalid contracts, proving validation happens before runtime.

Run after sourcing tools/env.sh. Fixtures and all Cargo products stay in ver1.
This uses cargo build (not check) to force generic method monomorphization.
"""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CASES = {
    "zero_magnitude": (
        'fn main() { let _ = cdk_rsx_store::codec::BoundedNat::<0>::zero(); }',
        "integer magnitude bound must be positive",
    ),
    "vector_wire_bound": (
        'fn main() { let _ = cdk_rsx_store::codec::BoundedVec::<cdk_rsx_store::codec::BoundedBytes<4294967295>, 1>::default(); }',
        "codec maximum exceeds u32 framing",
    ),
    "tuple_decode_bound": (
        'use cdk_rsx_store::{Codec, codec::BoundedBytes};\n'
        'fn main() { let _ = <(BoundedBytes<2147483647>, BoundedBytes<2147483647>)>::decode(&[0; 8]); }',
        "codec maximum exceeds u32 framing",
    ),
    "derived_record_bound": (
        '#[derive(cdk_rsx_store::Persistent)] struct Bad { bytes: cdk_rsx_store::codec::BoundedBytes<4294967295> }\n'
        'fn main() { let _ = cdk_rsx_store::codec::to_bytes(&Bad { bytes: Default::default() }); }',
        "codec maximum exceeds u32 framing",
    ),
    "declared_root_bound": (
        'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] '
        'struct Bad { bytes: cdk_rsx_store::codec::BoundedBytes<4294967295> } } fn main() {}',
        "codec maximum exceeds u32 framing",
    ),
    "map_key_bound": (
        'use cdk_rsx_store::{Store, VecMemory, OwnerId}; use cdk_rsx_collections::map::Map;\n'
        'fn main() { let mut k = Store::format(VecMemory::new()).unwrap(); '
        'let _ = k.write(OwnerId(1), |tx| Map::<cdk_rsx_store::codec::BoundedString<513>, u64>::new(tx)); }',
        "Map key codec exceeds",
    ),
    "map_value_bound": (
        'use cdk_rsx_store::{Store, VecMemory, OwnerId}; use cdk_rsx_collections::map::Map;\n'
        'fn main() { let mut k = Store::format(VecMemory::new()).unwrap(); '
        'let _ = k.write(OwnerId(1), |tx| Map::<u64, cdk_rsx_store::codec::BoundedString<4097>>::new(tx)); }',
        "Map value codec exceeds",
    ),
}
CASES["radix_key_bound_fixed_encode"] = (
    'use cdk_rsx_store::{Codec, ResourceId}; use cdk_rsx_collections::RadixMap; '
    'fn main() { let map = RadixMap::<u64, 4097>::from_id(ResourceId::default()); '
    'map.encode_fixed(&mut [0; ResourceId::ENCODED_SIZE]).unwrap(); }',
    "RadixMap key bound exceeds 4096 bytes",
)
CASES["radix_value_bound_object_encode"] = (
    'use cdk_rsx_store::{Codec, ResourceId, codec::BoundedBytes}; '
    'use cdk_rsx_collections::RadixMap; '
    'fn main() { let map = RadixMap::<BoundedBytes<16385>>::from_id(ResourceId::default()); '
    'map.encode_object(&mut [0; ResourceId::ENCODED_SIZE]).unwrap(); }',
    "RadixMap value bound exceeds 16384 bytes",
)
CASES.update({
    "no_old_cdk_storage": ('fn main() { cdk_rsx::storage::stable_save(()).unwrap(); }', "could not find `storage`"),
    "no_legacy_executor": ('fn main() { cdk_rsx::futures::spawn_017_compat(async {}); }', "cannot find function `spawn_017_compat`"),
    "root_owns_lifecycle": ('#[cdk_rsx::post_upgrade] fn old_hook() {} fn main() {}', "could not find `post_upgrade`"),
    "no_crate_compatibility_option": ('#[cdk_rsx::update(crate = "old_cdk")] fn endpoint() {} fn main() {}', "Unknown field"),
})

# Merely declaring an unused boundary must force its complete build contract.
BOUNDARY = '#[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] struct Memory { count:u64 }'
for name, module, expected in [
    ('memory_missing_version', 'memory', 'MemoryContract must be derived directly in a vN module'),
    ('memory_zero_version', 'v0', 'memory module version must be positive with no leading zeroes'),
    ('memory_leading_zero_version', 'v01', 'memory module version must be positive with no leading zeroes'),
    ('memory_overflow_version', 'v4294967296', 'memory module version exceeds u32'),
]:
    CASES[name] = ('mod '+module+' { '+BOUNDARY+' } fn main() {}', expected)
CASES['memory_nested_nonversion'] = (
    'mod v1 { mod nested { '+BOUNDARY+' } } fn main() {}',
    'MemoryContract must be derived directly in a vN module',
)
CASES['memory_generic_boundary'] = (
    'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] '
    'struct Memory<T> { value:T } } fn main() {}',
    'MemoryContract requires a concrete memory boundary',
)
CASES['memory_requires_record'] = (
    'mod v1 { #[derive(cdk_rsx_store::MemoryContract)] struct Memory { count:u64 } } fn main() {}',
    'Record',
)
DEFERRED_CONTRACT = (
    'use cdk_rsx_store::{Codec, Result}; struct Leaf<const VALID:bool>; '
    'impl<const VALID:bool> Codec for Leaf<VALID> { const SCHEMA:u64=1; const MAX_SIZE:usize=0; '
    'const CONTRACT:cdk_rsx_store::codec::ContractId={assert!(VALID,"nested contract evaluated");[0;32]}; '
    'fn encode(&self,_:&mut Vec<u8>)->Result<()> {Ok(())} '
    'fn decode(_:&[u8])->Result<Self> {Ok(Self)} } '
)
CASES['memory_forces_recursive_contract'] = (
    DEFERRED_CONTRACT +
    'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] '
    'struct Memory { leaf:super::Leaf<false> } } fn main() {}',
    'nested contract evaluated',
)
OBJECT_LEAF = (
    'use cdk_rsx_store::{Codec, Result}; struct Leaf; '
    'impl Codec for Leaf { const SCHEMA:u64=1; const MAX_SIZE:usize=0; '
    '{object_constants} '
    'fn encode(&self,_:&mut Vec<u8>)->Result<()> {Ok(())} '
    'fn decode(_:&[u8])->Result<Self> {Ok(Self)} } '
    'impl cdk_rsx_store::binding::MemoryField for Leaf { '
    'type Projection<A:cdk_rsx_store::binding::Access>=Self; '
    'fn into_projection<A:cdk_rsx_store::binding::Access>(self,_:A)->Self {self} } '
    'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] '
    'struct Memory { leaf:super::Leaf } } fn main() {}'
)
for name, constants, expected in [
    ('object_invalid_alignment', 'const OBJECT_SIZE:Option<usize>=Some(0); const OBJECT_ALIGN:usize=3;',
     'object alignment must be 1, 2, 4 or 8'),
    ('object_unsupported_alignment', 'const OBJECT_SIZE:Option<usize>=Some(0); const OBJECT_ALIGN:usize=16;',
     'object alignment must be 1, 2, 4 or 8'),
    ('object_size_overflow', 'const OBJECT_SIZE:Option<usize>=Some(4294967296);',
     'object maximum exceeds u32 addressable length'),
    ('object_prefix_exceeds_maximum',
     'const OBJECT_PREFIX_SIZE:usize=9; const OBJECT_MAX_SIZE:usize=8;',
     'object prefix exceeds its maximum size'),
    ('object_dynamic_maximum_overflow',
     'const OBJECT_PREFIX_SIZE:usize=8; const OBJECT_MAX_SIZE:usize=4294967296;',
     'object maximum exceeds u32 addressable length'),
    ('object_fixed_prefix_mismatch',
     'const OBJECT_SIZE:Option<usize>=Some(8); const OBJECT_PREFIX_SIZE:usize=4;',
     'fixed object bounds must equal its exact size'),
    ('object_forces_recursive_contract',
     'const OBJECT_CONTRACT:cdk_rsx_store::codec::ContractId={panic!("nested object contract evaluated")};',
     'nested object contract evaluated'),
]:
    CASES[name] = (OBJECT_LEAF.replace('{object_constants}', constants), expected)
CASES['cell_dynamic_prefix_exceeds_allocation'] = (
    OBJECT_LEAF.replace('{object_constants}',
        'const OBJECT_PREFIX_SIZE:usize=cdk_rsx_store::storage::MAX_ALLOCATION as usize+1; '
        'const OBJECT_MAX_SIZE:usize=Self::OBJECT_PREFIX_SIZE;')
    .replace('fn main() {}',
        'fn main(){let mut store=cdk_rsx_store::Store::format(cdk_rsx_store::VecMemory::new()).unwrap(); '
        'let _=store.write(cdk_rsx_store::OwnerId(1), '
        '|tx|cdk_rsx_collections::cell::Cell::new(tx,Leaf));}'),
    'Object object prefix exceeds allocation capacity',
)

# Third-party conversion adapters receive the same build-time codec checks as
# built-in collections. Taking this concrete function through black_box forces
# monomorphization without pretending that the dummy handles are real resources.
COLLECTION_CONVERSION_PROGRAM = '''
use cdk_rsx_store::{Codec, ResourceId, Result, StoreRead, StoreWrite};
use cdk_rsx_store::module::{CollectionConversion, UpgradeContext};
#[derive(Clone, Copy, Default)]
struct Value<const VALID: bool>;
impl<const VALID: bool> Codec for Value<VALID> {
    const SCHEMA: u64 = 1;
    const MAX_SIZE: usize = 8;
    const VALIDATE: () = assert!(VALID, "collection codec validation enforced");
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&[0; 8]); Ok(())
    }
    fn decode(_: &[u8]) -> Result<Self> { Ok(Self) }
}
struct Adapter;
impl CollectionConversion for Adapter {
    type Source = [SOURCE];
    type Target = [TARGET];
    type Cursor = [CURSOR];
    type Old = [OLD];
    type New = [NEW];
    fn source_id(_: Self::Source) -> ResourceId { ResourceId::default() }
    fn target_id(_: Self::Target) -> ResourceId { ResourceId::default() }
    fn target_from_id(_: ResourceId) -> Self::Target { Default::default() }
    fn create(_: Self::Source, _: &mut dyn StoreWrite) -> Result<Self::Target> {
        Ok(Default::default())
    }
    fn next(_: Self::Source, _: &dyn StoreRead, _: Option<&Self::Cursor>)
        -> Result<Option<Self::Cursor>> { Ok(None) }
    fn read(_: Self::Source, _: &dyn StoreRead, _: &Self::Cursor)
        -> Result<Self::Old> { Ok(Default::default()) }
    fn insert(_: Self::Target, _: &mut dyn StoreWrite, _: Self::Cursor, _: Self::New)
        -> Result<()> { Ok(()) }
    fn validate(_: Self::Source, _: Self::Target, _: &dyn StoreRead)
        -> Result<()> { Ok(()) }
}
fn probe(cx: &mut UpgradeContext<'_>) -> Result<()> {
    let _ = cx.rebuild_collection::<Adapter>(Default::default(), |_, _| Ok(Default::default()))?;
    Ok(())
}
fn main() {
    let _ = std::hint::black_box(probe as fn(&mut UpgradeContext<'_>) -> Result<()>);
}
'''

def collection_conversion_program(**types):
    source = COLLECTION_CONVERSION_PROGRAM
    for role in ('source', 'target', 'cursor', 'old', 'new'):
        source = source.replace('[' + role.upper() + ']', types.get(role, 'Value<true>'))
    return source

CASES['collection_conversion_frame_allocation_bound'] = (
    collection_conversion_program(cursor='cdk_rsx_store::codec::BoundedBytes<'
        '{(cdk_rsx_store::storage::MAX_ALLOCATION as usize - 56) / 2 + 1}>'),
    'upgrade collection frame exceeds allocation capacity',
)
for suffix, bound in [('multiply', 'usize::MAX'), ('add', 'usize::MAX / 2')]:
    CASES['collection_conversion_frame_' + suffix + '_overflow'] = (
        collection_conversion_program(cursor='cdk_rsx_store::codec::BoundedBytes<{' + bound + '}>'),
        'upgrade collection frame size overflows',
    )
for role in ('source', 'target', 'cursor', 'old', 'new'):
    CASES['collection_conversion_' + role + '_validation'] = (
        collection_conversion_program(**{role: 'Value<false>'}),
        'collection codec validation enforced',
    )
CASES['object_generated_setter_collision'] = (
    'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] '
    'struct Memory { count:u64, set_count:u64 } } fn main() {}',
    'generated memory setter `set_count` collides',
)
REVISION_PROGRAM = (
    'use cdk_rsx_store::{Store, VecMemory, Persistent};\n'
    'use cdk_rsx_store::module::{Module, UpgradePlan, UpgradeContext, WorkBudget};\n'
    '#[derive(Persistent)] struct Old { count: u64 }\n'
    '#[derive(Persistent)] struct New { count: u64 }\n'
    'impl cdk_rsx_store::MemoryContract for Old { const VERSION:u32=2; }\n'
    'impl cdk_rsx_store::MemoryContract for New { const VERSION:u32={target}; }\n'
    'fn convert(_: &mut UpgradeContext, old: &Old) -> cdk_rsx_store::Result<New> { Ok(New { count: old.count }) }\n'
    'fn main() { let mut k=Store::format(VecMemory::new()).unwrap(); '
    'let root=Module::create(&mut k, |_| Ok(Old {count: 0})).unwrap(); '
    'let plan=UpgradePlan::new([1;32],convert); {call} }'
)
for name, target, call in [
    ("same_revision_begin", 2, "let _=plan.begin(&root, &mut k);"),
    ("backwards_revision_apply", 1, "let _=plan.apply(&root, &mut k, WorkBudget::new(1,8192));"),
]:
    CASES[name] = (
        REVISION_PROGRAM.replace("{target}", str(target)).replace("{call}", call),
        "migration target version must advance",
    )
CASES["invalid_fixed_codec_array"] = (
    'use cdk_rsx_store::{Codec, FixedCodec}; struct Bad;\n'
    'impl Codec for Bad { const SCHEMA:u64=1; const MAX_SIZE:usize=1; '
    'fn encode(&self,_:&mut Vec<u8>)->cdk_rsx_store::Result<()> { Ok(()) } '
    'fn decode(_:&[u8])->cdk_rsx_store::Result<Self> { Ok(Self) } }\n'
    'impl FixedCodec for Bad { const SIZE:usize=2; }\n'
    'fn main(){ let _ = <[Bad; 1]>::decode(&[0;2]); }',
    "fixed codec size exceeds declared maximum",
)

CASES["actor_revision_must_advance"] = (
    'mod v2 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] pub struct Memory { count: u64 } '
    'cdk_rsx_store::actor_memory!(Memory); } '
    'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] pub struct Memory { count: u64 } '
    'fn upgrade(_: &mut cdk_rsx_store::module::UpgradeContext, _: &super::v2::Memory) '
    '-> cdk_rsx_store::Result<Memory> { Ok(Memory {count:0}) } '
    'cdk_rsx_store::actor_memory!(Memory, from super::v2::Memory => upgrade); } fn main() {}',
    "actor memory revision must advance",
)
CASES["actor_converter_has_exact_source_type"] = (
    'mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] pub struct Memory { count: u64 } '
    'cdk_rsx_store::actor_memory!(Memory); } '
    'mod v2 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] pub struct Memory { count: u64 } '
    'fn upgrade(_: &mut cdk_rsx_store::module::UpgradeContext, _: &u64) '
    '-> cdk_rsx_store::Result<Memory> { Ok(Memory {count:0}) } '
    'cdk_rsx_store::actor_memory!(Memory, from super::v1::Memory => upgrade); } fn main() {}',
    "mismatched types",
)



ROOT_MEMORY = (
    'pub mod memory { pub mod v1 { '
    '#[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] pub struct Memory { pub count: u64 } '
    'pub fn new(_: &mut impl cdk_rsx_store::StoreWrite) -> cdk_rsx_store::Result<Memory> { Ok(Memory {count:1}) } '
    'cdk_rsx_store::actor_memory!(Memory); } pub use v1 as current; } '
)
CASES["root_bindings_need_binding"] = (
    '#[cdk_rsx::root(bindings=Startup,bind=|_,_|Ok(Startup))] '+ROOT_MEMORY+'struct Startup; fn main() {}',
    'Binding',
)
CASES["root_bind_wrong_result"] = (
    '#[cdk_rsx::root(bindings=cdk_rsx_store::module::Module<memory::current::Memory>,bind=|_,_|Ok(1u64))] '+ROOT_MEMORY+'fn main() {}',
    'mismatched types',
)
ACTOR_SETUP = (
    'use cdk_rsx_store::{Store,VecMemory}; use cdk_rsx_store::module::Module; use cdk_rsx_store::binding::Actor; '
    'mod v1 { #[derive(cdk_rsx_store::Persistent,cdk_rsx_store::MemoryContract)] pub struct Memory { pub count:u64 } } '
    'fn main(){ let mut store=Store::format(VecMemory::new()).unwrap(); '
    'let root=Module::create(&mut store, |_|Ok(v1::Memory{count:0})).unwrap(); '
    'let actor=Actor::bind(&store,root,|r,_|Ok(r)).unwrap(); '
)
for name,expr,diagnostic in [
    ('query_cannot_edit','actor.read(&store, |v|v.edit(|m|{m.count+=1;Ok(())})).unwrap();','MutAccess'),
    ('read_view_cannot_escape','let view=actor.read(&store, |v|Ok(v)).unwrap(); let _=view.get();','lifetime may not live long enough'),
    ('write_view_cannot_escape','let view=actor.update(&mut store, |v|Ok(v)).unwrap(); let _=view.get();','lifetime may not live long enough'),
    ('scope_cannot_escape_in_future','let _future=actor.update(&mut store, |v|Ok(async move {v.get()})).unwrap();','lifetime may not live long enough'),
]:
    CASES[name]=(ACTOR_SETUP+expr+'}',diagnostic)
MAP_ACTOR_SETUP = (
    'use cdk_rsx_store::{Store,VecMemory}; use cdk_rsx_store::module::Module; '
    'use cdk_rsx_store::binding::Actor; use cdk_rsx_collections::map::Map; use std::ops::Bound; '
    'mod v1 { #[derive(cdk_rsx_store::Persistent,cdk_rsx_store::MemoryContract)] '
    'pub struct Memory { pub entries:super::Map<u64,u64> } } '
    'fn main(){ let mut store=Store::format(VecMemory::new()).unwrap(); '
    'let root=Module::create(&mut store, |tx|Ok(v1::Memory{entries:Map::new(tx)?})).unwrap(); '
    'let actor=Actor::bind(&store,root,|_,memory|Ok(memory.entries)).unwrap(); '
)
for name,expr in [
    ('map_read_cursor_cannot_escape',
     'let mut cursor=actor.read(&store, |v|v.iter()).unwrap(); let _=cursor.try_next();'),
    ('map_write_cursor_cannot_escape',
     'let mut cursor=actor.update(&mut store, |v|v.iter()).unwrap(); let _=cursor.try_next();'),
    ('map_cursor_cannot_escape_in_future',
     'let _future=actor.update(&mut store, |v|{let mut cursor=v.iter()?; '
     'Ok(async move {cursor.try_next()})}).unwrap();'),
]:
    CASES[name]=(MAP_ACTOR_SETUP+expr+'}', 'lifetime may not live long enough')
# Collection-specific wrappers must preserve the access scope carried by their
# iterator. These exercise SequenceIter and NodeIds rather than MapCursor again.
for prefix, path, iterator in [
    ("sequence", "sequence::Deque", "iter"),
    ("node_ids", "nodes::NodeStore", "ids"),
]:
    collection = path.rsplit("::", 1)[1]
    setup = (
        'use cdk_rsx_store::{Store,VecMemory}; use cdk_rsx_store::module::Module; '
        'use cdk_rsx_store::binding::Actor; '
        f'use cdk_rsx_collections::{path}; '
        'mod v1 { #[derive(cdk_rsx_store::Persistent,cdk_rsx_store::MemoryContract)] '
        f'pub struct Memory {{ pub entries:super::{collection}<u64> }} }} '
        'fn main(){ let mut store=Store::format(VecMemory::new()).unwrap(); '
        f'let root=Module::create(&mut store, |tx|Ok(v1::Memory{{entries:{collection}::new(tx)?}})).unwrap(); '
        'let actor=Actor::bind(&store,root,|_,memory|Ok(memory.entries)).unwrap(); '
    )
    CASES[f"{prefix}_read_iterator_cannot_escape"] = (
        setup + f'let mut iter=actor.read(&store, |v|v.{iterator}()).unwrap(); '
        'let _=iter.next();}',
        'lifetime may not live long enough',
    )
    CASES[f"{prefix}_iterator_cannot_escape_in_future"] = (
        setup + 'let _future=actor.update(&mut store, |v|{'
        f'let mut iter=v.{iterator}()?; Ok(async move {{iter.next()}})'
        '}).unwrap();}',
        'lifetime may not live long enough',
    )

# Matching Rust collection/backend types do not authorize mixing distinct Stores.
# The nested updates have different invariant access capabilities, so a binary
# collection operation cannot reinterpret the second Store's resource IDs.
CASES["set_binary_operation_cannot_mix_store_scopes"] = (
    'use cdk_rsx_store::{Store,VecMemory}; use cdk_rsx_store::module::Module; '
    'use cdk_rsx_store::binding::Actor; use cdk_rsx_collections::map::Set; '
    'mod v1 { #[derive(cdk_rsx_store::Persistent,cdk_rsx_store::MemoryContract)] '
    'pub struct Memory { pub entries:super::Set<u64> } } '
    'fn main(){ '
    'let mut store_a=Store::format(VecMemory::new()).unwrap(); '
    'let mut store_b=Store::format(VecMemory::new()).unwrap(); '
    'let root_a=Module::create(&mut store_a, |tx|Ok(v1::Memory{entries:Set::new(tx)?})).unwrap(); '
    'let root_b=Module::create(&mut store_b, |tx|Ok(v1::Memory{entries:Set::new(tx)?})).unwrap(); '
    'let actor_a=Actor::bind(&store_a,root_a,|_,memory|Ok(memory.entries)).unwrap(); '
    'let actor_b=Actor::bind(&store_b,root_b,|_,memory|Ok(memory.entries)).unwrap(); '
    'actor_a.update(&mut store_a, |a| actor_b.update(&mut store_b, |b|{ '
    'let _combined=a.union(&b)?; Ok(()) })).unwrap();}',
    'escapes outside of closure',
)
CASES['access_key_private']=('fn main(){let _=cdk_rsx_store::binding::AccessKey(());}','private')
CASES['opaque_handle_private']=(
    'mod child { #[derive(cdk_rsx_store::Persistent)] #[persistent(transparent)] pub struct Handle { inner:u64 } } '
    'fn bad(handle:child::Handle){let _=handle.inner;} fn main(){}','private')
CASES['duplicate_transparent']=(
    '#[derive(cdk_rsx_store::Persistent)] #[persistent(transparent)] #[persistent(transparent)] struct Bad { inner:u64 } fn main(){}',
    'duplicate persistent container attribute')
CASES['transparent_field_attribute']=(
    '#[derive(cdk_rsx_store::Persistent)] #[persistent(transparent)] struct Bad { #[persistent(tag=1)] inner:u64 } fn main(){}',
    'transparent fields cannot have persistent attributes')
CASES['bindings_concrete']=(
    '#[derive(cdk_rsx_store::Bindings)] struct Bad<T>{value:T} fn main(){}','Bindings describes a concrete startup object')
SERVICE = '''
mod child {
    pub mod v1 {
        #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
        pub(super) struct Memory { pub(super) count: u64 }
        #[derive(Clone, Copy, cdk_rsx_store::Persistent)]
        #[persistent(transparent)]
        pub struct MemoryHandle { pub(super) inner: cdk_rsx_store::module::ModuleRef<Memory> }
        pub fn new(tx: &mut impl cdk_rsx_store::StoreWrite) -> cdk_rsx_store::Result<MemoryHandle> {
            Ok(MemoryHandle { inner: cdk_rsx_store::module::ModuleRef::new(tx, |_| Ok(Memory {count: 0}))? })
        }
    }
    #[derive(cdk_rsx_store::Bindings)]
    pub struct Service {
        memory: cdk_rsx_store::binding::Memory<v1::Memory>,
    }
    impl<A: cdk_rsx_store::binding::Access> ServiceView<'_, A> {
        pub fn count(&self) -> cdk_rsx_store::Result<u64> { self.memory.count() }
    }
    impl<A: cdk_rsx_store::binding::MutAccess> ServiceView<'_, A> {
        pub fn increment(&self) -> cdk_rsx_store::Result<()> {
            self.memory.edit(|m| { m.count += 1; Ok(()) })
        }
    }
}
'''
SERVICE_SETUP = SERVICE + '''
use cdk_rsx_store::{Store, VecMemory};
use cdk_rsx_store::module::Module;
use cdk_rsx_store::binding::Actor;
mod v1 {
    #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory { pub child: super::child::v1::MemoryHandle }
}
fn main() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let root = Module::create(&mut store, |tx| Ok(v1::Memory { child: child::v1::new(tx)? })).unwrap();
    let actor = Actor::bind(&store, root, |_, m| Ok(child::Service::bind(m.child))).unwrap();
'''
CASES['service_memory_private'] = (
    SERVICE + "fn bad<A:cdk_rsx_store::binding::Access>(v:child::ServiceView<'_,A>){let _=v.memory;} fn main(){}",
    'private',
)
CASES['projected_field_keeps_owner_visibility'] = (
    SERVICE.replace('pub(super) struct Memory', 'pub struct Memory') + '''
    fn bad<A:cdk_rsx_store::binding::Access>(memory:child::v1::MemoryView<A>) {
        let _ = memory.count();
    }
    fn main(){}
    ''',
    'private',
)
CASES['projected_setter_keeps_owner_visibility'] = (
    SERVICE.replace('pub(super) struct Memory', 'pub struct Memory') + '''
    fn bad<A:cdk_rsx_store::binding::MutAccess>(memory:child::v1::MemoryView<A>) {
        let _ = memory.set_count(1);
    }
    fn main(){}
    ''',
    'private',
)
CASES['projected_setter_query_cannot_write'] = (
    SERVICE.replace('self.memory.count()', 'self.memory.set_count(1)?; Ok(0)') + 'fn main(){}',
    'MutAccess',
)
CASES['projected_collection_query_cannot_write'] = (
    SERVICE.replace('pub(super) count: u64',
        'pub(super) count: u64, pub(super) entries: cdk_rsx_collections::map::Map<u64,u64>')
    .replace('Ok(Memory {count: 0})',
        'Ok(Memory {count: 0, entries: cdk_rsx_collections::map::Map::new(tx)?})')
    .replace('ModuleRef::new(tx, |_|', 'ModuleRef::new(tx, |tx|')
    .replace('self.memory.count()', 'self.memory.entries()?.put(1, 2)?; Ok(0)')
    + 'fn main(){}',
    'MutAccess',
)
CASES['service_cannot_bind_another_owner'] = (
    SERVICE.replace('pub(super) struct Memory', 'pub struct Memory') + '''
    mod sibling {
        #[derive(cdk_rsx_store::Bindings)]
        pub struct Intruder { memory: cdk_rsx_store::binding::Memory<super::child::v1::Memory> }
    }
    fn main(){}
    ''',
    'private',
)
CASES['service_memory_type_mismatch'] = (
    SERVICE.replace(
        'pub mod v1 {',
        'pub mod v1 { #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] '
        'pub(super) struct OtherMemory { pub(super) count: u64 }',
    ).replace('binding::Memory<v1::Memory>', 'binding::Memory<v1::OtherMemory>') + 'fn main(){}',
    'mismatched types',
)
CASES['service_wrapper_not_persistent'] = (
    SERVICE + 'fn must_encode<T:cdk_rsx_store::Codec>(){} '
    'fn main(){must_encode::<cdk_rsx_store::binding::Memory<v1::Memory>>();} '
    'mod v1 { #[derive(cdk_rsx_store::Persistent,cdk_rsx_store::MemoryContract)] '
    'pub struct Memory{pub count:u64} }',
    'Codec',
)
for name,expr,diagnostic in [
    ('service_query_cannot_edit', 'actor.read(&store, |v|v.increment()).unwrap();', 'MutAccess'),
    ('service_read_cannot_escape', 'let view=actor.read(&store, |v|Ok(v)).unwrap(); let _=view.count();', 'lifetime may not live long enough'),
    ('service_write_cannot_escape', 'let view=actor.update(&mut store, |v|Ok(v)).unwrap(); let _=view.count();', 'lifetime may not live long enough'),
    ('service_future_cannot_escape', 'let _future=actor.update(&mut store, |v|Ok(async move {v.count()})).unwrap();', 'lifetime may not live long enough'),
]:
    CASES[name] = (SERVICE_SETUP + expr + '}', diagnostic)
for name,fields,diagnostic in [
    ('service_two_memories', 'a:Memory<v1::State>, b:Memory<v1::State>', 'a service has one memory binding'),
    ('service_value_memory', '#[binding(value)] memory:Memory<v1::State>', 'Memory fields provide scoped access'),
    ('service_public_memory', 'pub memory:Memory<v1::State>', 'a memory binding must be private'),
    ('service_crate_visible_memory', 'pub(crate) memory:Memory<v1::State>', 'a memory binding must be private'),
    ('service_unqualified_state', 'memory:Memory<State>', 'service memory must be Memory<Mem::State>'),
    ('service_generic_state', 'memory:Memory<v1::State<u64>>', 'service memory must be Memory<Mem::State>'),
    ('service_nonpath_state', 'memory:Memory<(u64,u64)>', 'service memory must be Memory<Mem::State>'),
    ('service_extra_argument', 'memory:Memory<v1::State,u64>', 'service memory must be Memory<Mem::State>'),
    ('service_missing_argument', 'memory:Memory', 'service memory must be Memory<Mem::State>'),
    ('service_removed_memory_attribute', '#[binding(memory=v1::State)] memory:u64', 'declare service memory as Memory<Mem::State>'),
    ('service_duplicate_value_mode', '#[binding(value,value)] config:u64', 'expected #[binding(value)]'),
]:
    CASES[name] = ('use cdk_rsx_store::binding::Memory; #[derive(cdk_rsx_store::Bindings)] struct Bad {'+fields+'} fn main(){}', diagnostic)
for label, options in [
    ('async_initializer', 'init=async |tx,():()| memory::current::new(tx)'),
    ('move_initializer', 'init=move |tx,():()| memory::current::new(tx)'),
    ('ignored_return_annotation', 'init=|tx,():()| -> () {memory::current::new(tx)}'),
]:
    CASES[label] = ('#[cdk_rsx::root('+options+')] '+ROOT_MEMORY+'fn main() {}', 'root init must be an unmodified synchronous closure')
CASES['duplicate_root_option'] = ('#[cdk_rsx::root(bindings=u64,bindings=u64)] '+ROOT_MEMORY+'fn main(){}', 'unknown or duplicate root option')
CASES['quoted_guard_removed'] = ('#[cdk_rsx::update(guard="old")] fn endpoint(){} fn main(){}', 'expected a Rust path, without quotes')


def main():
    temporary = ROOT / "tmp"
    temporary.mkdir(exist_ok=True)
    env = dict(os.environ)
    env["CARGO_HOME"] = str(ROOT / ".cargo-home")
    env["CARGO_TARGET_DIR"] = str(ROOT / "target" / "codec-contracts")
    env["TMPDIR"] = str(temporary)
    with tempfile.TemporaryDirectory(prefix="codec-contracts-", dir=temporary) as directory:
        fixture = Path(directory)
        (fixture / "src").mkdir()
        (fixture / "Cargo.toml").write_text(
            '[package]\nname="codec-contract-fixture"\nversion="0.0.0"\nedition="2024"\n'
            '[workspace]\n[dependencies]\ncdk-rsx-store={path="' + str(ROOT / "crates/cdk-rsx-store") + '"}\n'
            'cdk-rsx-collections={path="' + str(ROOT / "crates/cdk-rsx-collections") + '"}\n'
            'cdk-rsx={path="' + str(ROOT / "crates/cdk-rsx") + '"}\n'
        )
        source = fixture / "src/main.rs"
        source.write_text(
            DEFERRED_CONTRACT + 'fn main() { let _ = Leaf::<false>; }'
        )
        subprocess.run(
            ["cargo", "build", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
            env=env, check=True,
        )
        print("PASS: deferred generic child contract compiles before a concrete boundary uses it")
        source.write_text(collection_conversion_program())
        subprocess.run(
            ["cargo", "build", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
            env=env, check=True,
        )
        print("PASS: generic external collection conversion contract compiles")
        source.write_text(collection_conversion_program(cursor='cdk_rsx_store::codec::BoundedBytes<4096>'))
        subprocess.run(
            ["cargo", "build", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
            env=env, check=True,
        )
        print("PASS: external collection cursor uses its compiled 4096-byte capacity")
        source.write_text(SERVICE_SETUP + 'actor.update(&mut store, |v|v.increment()).unwrap(); assert_eq!(actor.read(&store, |v|v.count()).unwrap(),1);}')
        subprocess.run(
            ["cargo", "run", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
            env=env, check=True,
        )
        print("PASS: generated service constructor and private scoped memory run with a private child schema")
        source.write_text(
            MAP_ACTOR_SETUP +
            'actor.update(&mut store, |map|map.put(7,11)).unwrap(); '
            'let entry=actor.read(&store, |map|map.iter_from(Bound::Included(&7))?.try_next()).unwrap(); '
            'assert_eq!(entry,Some((7,11)));}'
        )
        subprocess.run(
            ["cargo", "run", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
            env=env, check=True,
        )
        print("PASS: scoped map cursor reads owned entries through a query capability")
        for name, (program, expected) in CASES.items():
            source.write_text(program)
            result = subprocess.run(
                ["cargo", "build", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
                env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            )
            assert result.returncode != 0, f"{name}: unexpectedly compiled"
            assert expected in result.stderr, f"{name}: wrong build failure\n{result.stderr}"
            print(f"PASS: {name} rejected during build")
        source.write_text(
            'mod app { #[cdk_rsx::root(bindings=super::Startup,bind=|root,_|Ok(super::Startup{memory:root}))] '+ROOT_MEMORY+' } '
            '#[derive(cdk_rsx_store::Bindings)] pub struct Startup {pub memory:cdk_rsx_store::module::Module<app::memory::v1::Memory>} '
            '#[cdk_rsx::query] fn count()->u64 {app::read(|app|Ok(app.memory().get()?.count))} '
            'fn main() {assert!(app::candid().unwrap().contains("count"));}' 
        )
        subprocess.run(
            ["cargo", "run", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
            env=env, check=True,
        )
        print("PASS: valid bounded contract, relative root/bindings paths and native endpoint packaging build")


if __name__ == "__main__":
    main()
