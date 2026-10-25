pub mod memory;
use cdk_rsx_collections::{blob::Blob, cell::Cell};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{
    Bindings, Codec, Error, Result, StoreRead,
    binding::{Access, Memory, MutAccess},
};
use memory::current as Mem;
pub fn mixed_prefix() -> usize {
    <Mem::Mixed as Codec>::OBJECT_PREFIX_SIZE
}
pub fn bounds() -> Vec<u64> {
    vec![
        mixed_prefix() as u64,
        <Mem::Mixed as Codec>::OBJECT_MAX_SIZE as u64,
        8192,
        1036,
        4096,
    ]
}
#[derive(Bindings)]
pub struct Sample {
    memory: Memory<Mem::State>,
}
impl<A: Access> SampleView<'_, A> {
    pub fn scalar(&self) -> Result<u64> {
        self.memory.scalar()
    }
    pub fn snapshot(&self) -> Result<crate::Snapshot> {
        fn id<T: Codec>(v: Option<T>) -> Result<Vec<u8>> {
            let mut b = Vec::new();
            if let Some(v) = v {
                v.encode(&mut b)?;
            }
            Ok(b)
        }
        let own = self.memory.get()?;
        let plain = self.memory.plain()?.get()?;
        let mixed = self.memory.mixed()?.get()?;
        let tight = self.memory.tight()?.get()?;
        let wide = self.memory.wide()?.get()?;
        let mut anchor_bytes = vec![0u8; 8];
        if let Some(blob) = own.anchor {
            self.memory.bind(blob).read_range(0, &mut anchor_bytes)?;
        }
        let mut a_bytes = vec![0u8; 8];
        if let Some(blob) = own.a {
            self.memory.bind(blob).read_range(0, &mut a_bytes)?;
        }
        let mut b_bytes = vec![0u8; 8];
        if let Some(blob) = own.b {
            self.memory.bind(blob).read_range(0, &mut b_bytes)?;
        }
        let mut child_bytes = vec![0u8; 8];
        if let Some(blob) = mixed.child {
            self.memory.bind(blob).read_range(0, &mut child_bytes)?;
        }
        Ok(crate::Snapshot {
            scalar: own.scalar,
            plain: plain.into_vec(),
            mixed: mixed.bytes.into_vec(),
            tight: tight.into_vec(),
            wide: wide.into_vec(),
            mixed_stamp: mixed.stamp,
            plain_id: id(Some(own.plain))?,
            mixed_id: id(Some(own.mixed))?,
            tight_id: id(Some(own.tight))?,
            wide_id: id(Some(own.wide))?,
            anchor_id: id(own.anchor)?,
            mixed_child_id: id(mixed.child)?,
            a_id: id(own.a)?,
            b_id: id(own.b)?,
            garbage_id: id(own.garbage)?,
            anchor_bytes,
            child_bytes,
            a_bytes,
            b_bytes,
        })
    }
}
impl<A: MutAccess> SampleView<'_, A> {
    pub fn write_control(&self, kind: u8) -> Result<u64> {
        match kind {
            1 => {
                self.memory.set_scalar(7)?;
                Ok(7)
            }
            // Trusted fixed-size Object constructor control. The unattached Cell
            // retires at scope finalization; this is explicitly a kernel probe.
            2 => self.memory.create(|tx| {
                let cell = Cell::new(tx, 7u64)?;
                cell.get(tx)
            }),
            _ => Ok(0),
        }
    }
    pub fn seed(&self) -> Result<()> {
        self.memory.set_scalar(7)?;
        let blob = self.memory.create(|tx| Blob::new(tx, b"anchor!!"))?;
        self.memory.set_anchor(Some(blob))
    }
    pub fn assign(&self, kind: u8, value: BoundedBytes<8192>) -> Result<()> {
        match kind {
            0 => self.memory.plain()?.set(value),
            1 => self.memory.mixed()?.set(Mem::Mixed {
                bytes: value,
                child: self.memory.anchor()?,
                stamp: 7,
            }),
            2 => self
                .memory
                .tight()?
                .set(BoundedBytes::<1036>::try_from(value.into_vec())?),
            3 => self
                .memory
                .wide()?
                .set(BoundedBytes::<4096>::try_from(value.into_vec())?),
            _ => Err(Error::InvalidInput("unknown probe kind")),
        }
    }
    pub fn reject_edit(&self) -> Result<()> {
        self.memory
            .plain()?
            .edit(|_value| Err::<(), _>(Error::InvalidInput("business rejection")))
    }
    pub fn create_garbage(&self, nested: bool) -> Result<()> {
        if nested {
            let cell = self.memory.create(|tx| {
                let blob = Blob::new(tx, b"garbage!")?;
                Cell::new(
                    tx,
                    Mem::Mixed {
                        bytes: BoundedBytes::new(b"nested")?,
                        child: Some(blob),
                        stamp: 9,
                    },
                )
            })?;
            self.memory.set_garbage(Some(cell))
        } else {
            let blob = self.memory.create(|tx| Blob::new(tx, b"garbage!"))?;
            self.memory.set_a(Some(blob))
        }
    }
    pub fn detach_garbage(&self, nested: bool) -> Result<usize> {
        if nested {
            self.memory.set_garbage(None)?;
        } else {
            self.memory.set_a(None)?;
        }
        self.memory.reclaim_step(0)
    }
    pub fn move_alias(&self) -> Result<()> {
        let old = self.memory.a()?.ok_or(Error::NotFound)?;
        self.memory.set_a(None)?;
        self.memory.set_b(Some(old))
    }
    pub fn share_alias(&self) -> Result<()> {
        self.memory.set_b(self.memory.a()?)
    }
    // Trusted kernel diagnostics only. This raw constructor capability is never
    // exported as an application service API, and is outside measured intervals.
    // It inspects only this owner's own Cell identities and initialized bytes.
    pub fn allocation_diagnostics(&self) -> Result<Vec<u64>> {
        let own = self.memory.get()?;
        self.memory.create(|tx| {
            let mut out = Vec::new();
            for resource in [
                own.plain.resource(),
                own.mixed.resource(),
                own.tight.resource(),
                own.wide.resource(),
            ] {
                let meta = tx.meta(resource)?;
                let (len, offset, inc, tail_nonzero) = if let Some(block) = meta.root {
                    let len = tx.block_len(resource, block)?;
                    let mut tail = vec![0u8; (len - meta.len) as usize];
                    tx.read_block(resource, block, meta.len, &mut tail)?;
                    (
                        len,
                        block.offset,
                        block.incarnation,
                        tail.iter().filter(|v| **v != 0).count() as u64,
                    )
                } else {
                    (0, 0, 0, 0)
                };
                out.extend([meta.len, len, offset, inc, meta.revision, tail_nonzero]);
            }
            Ok(out)
        })
    }
}
