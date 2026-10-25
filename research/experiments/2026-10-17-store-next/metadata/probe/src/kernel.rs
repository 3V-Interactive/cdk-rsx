use cdk_rsx_collections::Map;
use cdk_rsx_store::{Codec, Memory, ResourceId, Result, Storage, Store, StoreRead, StoreWrite, module::Module};
use cdk_rsx_store::codec::BoundedString;
use std::ops::Bound;
use crate::root::memory::current as Mem;

fn ticks() -> u64 {
    #[cfg(target_arch = "wasm64")]
    { cdk_rsx::api::instruction_counter() }
    #[cfg(not(target_arch = "wasm64"))]
    { 0 }
}
pub fn metadata_setup<M: Memory>(s: &mut Store<M>, boundary: bool) -> Result<Vec<Vec<u8>>> {
    let count = s.stats()?.live_resources;
    let target = ((count / 64) + 1) * 64 - u64::from(!boundary);
    Module::<Mem::Memory>::open(s)?.update(s, |w,memory| {
        let ids = (count..target).map(|i| w.create(1000 + i as u32, 1)).collect::<Result<Vec<_>>>()?;
        for id in &ids { memory.resources.push(*id)?; }
        assert!(ids.len() >= 10);
        ids[..10].iter().map(|id| { let mut bytes=Vec::new(); id.encode(&mut bytes)?; Ok(bytes) }).collect()
    })
}
pub fn metadata_scope<M: Memory>(s: &mut Store<M>, ids: &[ResourceId], create: bool) -> Result<(Vec<u64>, u64)> {
    Module::<Mem::Memory>::open(s)?.update(s, |w,memory| {
        let start = ticks();
        let mut sum = 0;
        for id in ids { sum += u64::from(w.meta(*id)?.kind); }
        let warm = ticks();
        if create { memory.resources.push(w.create(9000, 1)?)?; }
        let created = ticks();
        for id in ids { sum += u64::from(w.meta(*id)?.kind); }
        let end = ticks();
        Ok((vec![warm - start, created - warm, end - created], sum))
    })
}

trait Key: Codec + Ord { fn rank(n: u64) -> Self; }
impl<const N: usize> Key for [u8; N] {
    fn rank(n: u64) -> Self { let mut b = [0; N]; b[..8].copy_from_slice(&n.to_be_bytes()); b }
}
impl<const N: usize> Key for BoundedString<N> {
    fn rank(n: u64) -> Self {
        let mut value = format!("{n:016x}");
        if N == 108 { value.extend(std::iter::repeat_n('x', N - value.len())); }
        Self::new(value).unwrap()
    }
}
trait Value: Codec { fn rank(n: u64) -> Self; fn value(&self) -> u64; }
impl Value for u64 { fn rank(n: u64) -> Self { n + 100 } fn value(&self) -> u64 { *self } }
impl Value for [u8; 1024] {
    fn rank(n: u64) -> Self { let mut b = [77; 1024]; b[..8].copy_from_slice(&(n + 100).to_le_bytes()); b }
    fn value(&self) -> u64 { u64::from_le_bytes(self[..8].try_into().unwrap()) }
}
macro_rules! dispatch {
    ($tag:expr, $wide:expr, $fun:ident, $($args:expr),*) => {{
        macro_rules! value { ($key:ty) => { if $wide { $fun::<$key, [u8;1024], _>($($args),*) } else { $fun::<$key, u64, _>($($args),*) } }; }
        match $tag {
            8 => value!([u8;8]), 16 => value!([u8;16]), 17 => value!([u8;17]),
            30 => value!([u8;30]), 32 => value!([u8;32]), 33 => value!([u8;33]),
            64 => value!([u8;64]), 110 => value!([u8;110]),
            111 => value!([u8;111]), 112 => value!([u8;112]), 128 => value!([u8;128]),
            200 => value!([u8;200]), 512 => value!([u8;512]),
            1112 => value!(BoundedString<108>), 1512 => value!(BoundedString<508>),
            _ => panic!("unknown key profile"),
        }
    }};
}
fn new<K: Key, V: Value, M: Memory>(s: &mut Store<M>, stable: bool) -> Result<Vec<u8>> {
    Module::<Mem::Memory>::open(s)?.update(s, |w,memory| w.with_storage(if stable { Storage::Stable } else { Storage::Retained }, |w| {
        let id=Map::<K,V>::new(w)?.id(); memory.resources.push(id)?;let mut bytes=Vec::new();id.encode(&mut bytes)?;Ok(bytes)
    }))
}
pub fn map_new<M: Memory>(s: &mut Store<M>, tag: u32, wide: bool, stable: bool) -> Result<Vec<u8>> { dispatch!(tag, wide, new, s, stable) }
fn fill<K: Key, V: Value, M: Memory>(s: &mut Store<M>, id: &[u8], start: u64, count: u64) -> Result<u64> {
    let map = Map::<K,V>::from_id(ResourceId::decode(id)?);
    let owner=Module::<Mem::Memory>::open(s)?.owner();
    s.write(owner, |w| { for rank in start..start+count { map.put(w, K::rank(rank), V::rank(rank))?; } map.len(w) })
}
pub fn map_fill<M: Memory>(s: &mut Store<M>, id: &[u8], tag: u32, wide: bool, start: u64, count: u64) -> Result<u64> { dispatch!(tag, wide, fill, s, id, start, count) }
fn read<K: Key, V: Value, S: StoreRead>(r: &S, map: Map<K,V>, op: u32, rank: u64) -> Result<u64> {
    match op {
        0 | 1 => Ok(map.get(r, &K::rank(rank))?.map_or(0, |v| v.value())),
        2 => Ok(map.range(r, Bound::Included(&K::rank(rank)), Bound::Unbounded, 32)?.iter().map(|(_,v)| v.value()).sum()),
        3 => Ok(map.keys(r, Bound::Included(&K::rank(rank)), Bound::Unbounded, 64)?.len() as u64),
        _ => panic!("unknown read operation"),
    }
}
fn query<K: Key, V: Value, M: Memory>(s: &Store<M>, id: &[u8], op: u32, rank: u64) -> Result<u64> {
    let map = Map::<K,V>::from_id(ResourceId::decode(id)?);
    s.read(Module::<Mem::Memory>::open(s)?.owner(), |r| read(r, map, op, rank))
}
pub fn map_query<M: Memory>(s: &Store<M>, id: &[u8], tag: u32, wide: bool, op: u32, rank: u64) -> Result<u64> { dispatch!(tag, wide, query, s, id, op, rank) }
fn operation<K: Key, V: Value, M: Memory>(s: &mut Store<M>, id: &[u8], op: u32, rank: u64) -> Result<u64> {
    let map = Map::<K,V>::from_id(ResourceId::decode(id)?);
    let owner=Module::<Mem::Memory>::open(s)?.owner();
    s.write(owner, |w| match op {
        0..=3 => read(w, map, op, rank),
        4 | 5 => { map.put(w, K::rank(rank), V::rank(rank))?; map.len(w) },
        6 => Ok(map.clear(w, 32)? as u64),
        7 => Ok(u64::from(map.remove(w, &K::rank(rank))?)),
        _ => panic!("unknown mutation"),
    })
}
pub fn map_operation<M: Memory>(s: &mut Store<M>, id: &[u8], tag: u32, wide: bool, op: u32, rank: u64) -> Result<u64> { dispatch!(tag, wide, operation, s, id, op, rank) }
