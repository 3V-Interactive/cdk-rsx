//! Typed owner operations; raw collection IDs are exposed only as fixture diagnostics.
use cdk_rsx_store::{binding::{Access, Binding, MutAccess}, module::Module, codec::to_bytes, Error, Result};
use std::ops::Bound;
use crate::{Info, Verified};
use crate::root::memory::current as Mem;
// Research flat-root service: the direct root is the authority boundary under test.
pub struct Catalog { module: Module<Mem::Memory> }
pub struct CatalogView<A: Access> {memory: Mem::MemoryView<A>}
impl Catalog { pub fn bind(module:Module<Mem::Memory>)->Self {Self {module}} }
impl Binding for Catalog {
    type View<'a,A:Access> = CatalogView<A>;
    fn view<A:Access>(&self,access:A)->CatalogView<A> {CatalogView {memory:Mem::MemoryView::__from_bound(self.module.view(access))}}
}

pub(crate) fn bytes(key: u64) -> [u8; 2048] {
    let mut b = [0u8; 2048];
    for (i, byte) in b.iter_mut().enumerate() { *byte = (key.wrapping_mul(31).wrapping_add(i as u64 * 13) & 255) as u8; }
    b[..8].copy_from_slice(&key.to_le_bytes());
    b
}
fn payload_variant(key: u64, altered: bool) -> Mem::Payload {
    let mut value=Mem::payload(key);
    if altered {
        #[cfg(not(feature="revision-two"))]
        for byte in &mut value { *byte ^= 0x5a; }
        #[cfg(feature="revision-two")]
        { value.0 += 1; for byte in &mut value.1 { *byte ^= 0x5a; } }
    }
    value
}
impl<A: Access> CatalogView<A> {
    pub fn info(&self) -> Result<Info> {
        let saved = self.memory.get()?;
        Ok(Info { revision: crate::REVISION, startup_instructions: crate::root::startup_instructions(),
            scalar_len: self.memory.items()?.len()?, changed_len: self.memory.changed()?.len()?,
            kept_len: self.memory.kept()?.len()?, changed_id: to_bytes(&saved.changed)?, kept_id: to_bytes(&saved.kept)? })
    }
    pub fn verify(&self, kind: u8, start: u64, count: u64) -> Result<Verified> {
        let mut sum = 0u64;
        let mut byte_sum = 0u64;
        let mut seen = 0u64;
        let end = start.checked_add(count).ok_or(Error::InvalidInput("range overflow"))?;
        if kind == 0 {
            let view = self.memory.items()?;
            let mut cursor = view.range(Bound::Included(&(start * 2)), Bound::Excluded(&(end * 2)))?;
            while let Some((key, value)) = cursor.try_next()? {
                if key != (start + seen) * 2 || value != ((key * 3 + 7) as Mem::Scalar) {
                    return Err(Error::InvalidInput("scalar conversion mismatch"));
                }
                sum = sum.wrapping_add(value as u64);
                seen += 1;
            }
        } else if kind == 1 {
            let view = self.memory.changed()?;
            let mut cursor = view.range(Bound::Included(&start), Bound::Excluded(&end))?;
            while let Some((key, value)) = cursor.try_next()? {
                if key != start + seen || !Mem::check_payload(key, &value) {
                    return Err(Error::InvalidInput("payload conversion mismatch"));
                }
                #[cfg(not(feature = "revision-two"))]
                let bytes = &value;
                #[cfg(feature = "revision-two")]
                let bytes = &value.1;
                byte_sum += bytes.iter().map(|v| u64::from(*v)).sum::<u64>();
                sum += key;
                seen += 1;
            }
        } else {
            let view = self.memory.kept()?;
            let mut cursor = view.range(Bound::Included(&start), Bound::Excluded(&end))?;
            while let Some((key, value)) = cursor.try_next()? {
                if key != start + seen || value != bytes(key) { return Err(Error::InvalidInput("adopted payload mismatch")); }
                byte_sum += value.iter().map(|v| u64::from(*v)).sum::<u64>();
                sum += key;
                seen += 1;
            }
        }
        if seen != count { return Err(Error::InvalidInput("missing entry")); }
        Ok(Verified { entries: seen, payload_bytes: if kind == 0 { 0 } else { seen * 2048 }, value_sum: sum, byte_sum })
    }
    pub fn scalar(&self, key: u64) -> Result<Option<u64>> {
        Ok(self.memory.items()?.get(&key)?.map(|v| v as u64))
    }
    pub fn scalar_scan(&self, start: u64, count: u64) -> Result<(u64, u64)> {
        let map = self.memory.items()?;
        let mut cursor = map.range(Bound::Included(&start), Bound::Unbounded)?;
        let (mut seen, mut sum) = (0, 0);
        while seen < count {
            let Some((_, value)) = cursor.try_next()? else { break; };
            sum += value as u64;
            seen += 1;
        }
        Ok((seen, sum))
    }
    pub fn payload_read(&self, key: u64, altered: bool) -> Result<(bool,bool)> {
        let value=self.memory.changed()?.get(&key)?;
        Ok((value.is_some(),value.is_some_and(|v|v==payload_variant(key,altered))))
    }
    pub fn payload_verify(&self, start: u64, count: u64) -> Result<Verified> {
        let map=self.memory.changed()?;
        let mut cursor=map.range(Bound::Included(&(start*4)),Bound::Excluded(&((start+count)*4)))?;
        let (mut seen,mut sum,mut byte_sum)=(0,0,0);
        while let Some((key,value))=cursor.try_next()? {
            if key!=(start+seen)*4 || !Mem::check_payload(key,&value) {return Err(Error::InvalidInput("payload probe mismatch"));}
            #[cfg(not(feature="revision-two"))]
            let bytes=&value;
            #[cfg(feature="revision-two")]
            let bytes=&value.1;
            byte_sum+=bytes.iter().map(|v|u64::from(*v)).sum::<u64>();sum+=key;seen+=1;
        }
        if seen!=count {return Err(Error::InvalidInput("missing payload probe entry"));}
        Ok(Verified {entries:seen,payload_bytes:seen*2048,value_sum:sum,byte_sum})
    }
    pub fn payload_scan(&self, count: u64) -> Result<(u64,u64)> {
        let map=self.memory.changed()?;
        let mut cursor=map.range(Bound::Unbounded,Bound::Unbounded)?;
        let (mut seen,mut sum)=(0,0);
        while seen<count {
            let Some((key,value))=cursor.try_next()? else {break;};
            if key!=seen*4 || !Mem::check_payload(key,&value) {return Err(Error::InvalidInput("payload scan mismatch"));}
            seen+=1;sum+=key;
        }
        Ok((seen,sum))
    }
}
impl<A: MutAccess> CatalogView<A> {
    pub fn alias_source(&self) -> Result<()> {let m=self.memory.get()?;self.memory.set_changed_alias(Some(m.changed))}
    pub fn seed(&self, kind: u8, start: u64, count: u64) -> Result<()> {
        if kind == 0 { let map = self.memory.items()?; for index in start..start+count { let key = index * 2; map.put(key, (key * 3 + 7) as Mem::Scalar)?; } }
        else if kind == 1 { let map = self.memory.changed()?; for key in start..start+count { map.put(key, Mem::payload(key))?; } }
        else { let map = self.memory.kept()?; for key in start..start+count { map.put(key, bytes(key))?; } }
        Ok(())
    }
    pub fn scalar_write(&self, remove: bool, key: u64, value: u64) -> Result<()> {
        let map = self.memory.items()?;
        if remove { if !map.remove(&key)? { return Err(Error::NotFound); } }
        else { map.put(key, value as Mem::Scalar)?; }
        Ok(())
    }
    pub fn payload_seed(&self,start:u64,count:u64) -> Result<()> {
        let map=self.memory.changed()?;
        for index in start..start+count {let key=index*4;map.put(key,Mem::payload(key))?;}
        Ok(())
    }
    pub fn payload_write(&self,remove:bool,key:u64,altered:bool) -> Result<()> {
        let map=self.memory.changed()?;
        if remove {if !map.remove(&key)? {return Err(Error::NotFound);}}
        else {map.put(key,payload_variant(key,altered))?;}
        Ok(())
    }
    pub fn payload_fill(&self,count:u64) -> Result<()> {
        let map=self.memory.changed()?;
        for index in 0..count {let key=index*2+1;map.put(key,Mem::payload(key))?;}
        Ok(())
    }
}
