pub mod memory;
use cdk_rsx_store::{
    Bindings, Result,
    binding::{Access, Memory, MutAccess},
};
use memory::current as Mem;
#[derive(Bindings)]
pub struct Catalog {
    memory: Memory<Mem::State>,
}
fn key(index: u64) -> [u8; 512] {
    let mut k = [index as u8; 512];
    k[..8].copy_from_slice(&index.to_le_bytes());
    k
}
fn value(index: u64) -> [u8; 4096] {
    let mut v = [index as u8; 4096];
    v[..8].copy_from_slice(&(index * 3).to_le_bytes());
    v
}
impl<A: MutAccess> CatalogView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn fill_set(&self) -> Result<u64> {
        let rows = core::array::from_fn::<_, 64, _>(|i| key(i as u64));
        #[cfg(feature = "grouped")]
        {
            self.memory.keys()?.extend_batch(rows)
        }
        #[cfg(not(feature = "grouped"))]
        {
            self.memory.keys()?.extend(rows)
        }
    }
    pub fn fill(&self) -> Result<u64> {
        let rows = core::array::from_fn::<_, 64, _>(|i| (key(i as u64), value(i as u64)));
        #[cfg(feature = "grouped")]
        {
            self.memory.data()?.extend_batch(rows)
        }
        #[cfg(not(feature = "grouped"))]
        {
            self.memory.data()?.extend(rows)
        }
    }
}
impl<A: Access> CatalogView<'_, A>
where
    A::Reader: Sized,
{
    pub fn verify_set(&self) -> Result<u64> {
        let data = self.memory.keys()?;
        for n in 0..64 {
            assert_eq!(data.get(&key(n))?, Some(key(n)));
        }
        data.len()
    }
    pub fn len(&self) -> Result<u64> {
        self.memory.data()?.len()
    }
    pub fn verify(&self) -> Result<Vec<u64>> {
        let data = self.memory.data()?;
        for n in 0..64 {
            assert_eq!(data.get(&key(n))?, Some(value(n)));
        }
        Ok(vec![data.len()?, 64 * 512, 64 * 4096])
    }
}
