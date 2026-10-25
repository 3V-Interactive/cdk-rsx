use super::*;
use crate::{StoreId, VecMemory};

const OWNER: OwnerId = OwnerId(381);

fn alias(number: u64) -> Alias {
    Alias {
        kind: number.wrapping_mul(7),
        source_schema: number.wrapping_mul(11),
        target_schema: number.wrapping_mul(13),
        target: ResourceId::new(StoreId::from_bytes([3; 16]), number, number + 1),
    }
}
fn identity(number: u64) -> ResourceId {
    let mut namespace = [0; 16];
    namespace[..8].copy_from_slice(&number.wrapping_mul(0x9e3779b97f4a7c15).to_le_bytes());
    namespace[8..].copy_from_slice(&(number ^ u64::MAX).to_le_bytes());
    ResourceId::new(
        StoreId::from_bytes(namespace),
        number.rotate_left(19),
        number ^ 47,
    )
}
fn same_alias(actual: Option<Alias>, expected: Alias) {
    assert_eq!(
        to_bytes(&actual.unwrap()).unwrap(),
        to_bytes(&expected).unwrap()
    );
}

#[test]
fn aliases_reopen_and_replace_without_allocating_or_changing_other_entries() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let engine = store.write(OWNER, |write| {
        let engine = Engine::allocate(write)?;
        // A permutation makes insertion order unrelated to prefix order.
        for index in 0..1_024 {
            let number = (index * 613) % 1_024;
            engine.set_alias(write, identity(number), alias(number))?;
        }
        Ok(engine)
    })?;
    assert_eq!(store.stats()?.live_resources, 1);
    let mut store = Store::open(store.into_memory())?;
    let engine = store.read(OWNER, |read| Engine::open(read, engine.id))?;
    let blocks = store.stats()?.allocated_blocks;
    store.write(OWNER, |write| {
        engine.set_alias(write, identity(17), alias(8_888))
    })?;
    assert_eq!(store.stats()?.allocated_blocks, blocks);
    store.read(OWNER, |read| {
        for number in 0..1_024 {
            same_alias(
                engine.alias(read, identity(number))?,
                alias(if number == 17 { 8_888 } else { number }),
            );
        }
        assert!(engine.alias(read, identity(1_025))?.is_none());
        assert!(engine.root(read)?.is_empty());
        Ok(())
    })
}

#[test]
fn full_identity_distinguishes_store_slot_and_serial() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    store.write(OWNER, |write| {
        let engine = Engine::allocate(write)?;
        let sources = [
            ResourceId::new(StoreId::from_bytes([1; 16]), 7, 11),
            ResourceId::new(StoreId::from_bytes([2; 16]), 7, 11),
            ResourceId::new(StoreId::from_bytes([1; 16]), 8, 11),
            ResourceId::new(StoreId::from_bytes([1; 16]), 7, 12),
        ];
        for (index, source) in sources.into_iter().enumerate() {
            engine.set_alias(write, source, alias(index as u64))?;
        }
        for (index, source) in sources.into_iter().enumerate() {
            same_alias(engine.alias(write, source)?, alias(index as u64));
        }
        Ok(())
    })
}

#[test]
fn every_key_bit_can_form_a_bounded_branch() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    store.write(OWNER, |write| {
        let engine = Engine::allocate(write)?;
        let original = [255; ResourceId::ENCODED_SIZE];
        let source = ResourceId::decode(&original)?;
        engine.set_alias(write, source, alias(256))?;
        // This builds the maximum possible path: one branch for each key bit.
        for bit in (0..256).rev() {
            let mut bytes = original;
            bytes[bit / 8] ^= 1 << (7 - bit % 8);
            engine.set_alias(write, ResourceId::decode(&bytes)?, alias(bit as u64))?;
        }
        same_alias(engine.alias(write, source)?, alias(256));
        for bit in 0..256 {
            let mut bytes = original;
            bytes[bit / 8] ^= 1 << (7 - bit % 8);
            same_alias(
                engine.alias(write, ResourceId::decode(&bytes)?)?,
                alias(bit as u64),
            );
        }
        Ok(())
    })
}

#[test]
fn corrupt_alias_cycle_and_node_tag_are_rejected() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (engine, root, source, original) = store.write(OWNER, |write| {
        let engine = Engine::allocate(write)?;
        let source = identity(1);
        engine.set_alias(write, source, alias(1))?;
        engine.set_alias(write, identity(2), alias(2))?;
        let root = engine.alias_root(write)?.unwrap();
        let mut original = [0; ALIAS_NODE_SIZE];
        write.read_block(engine.id, root, 0, &mut original)?;
        let AliasNode::Branch { bit, .. } = AliasNode::decode(&original)? else {
            panic!("expected branch")
        };
        let mut key = [0; ResourceId::ENCODED_SIZE];
        source.encode_fixed(&mut key)?;
        let mut pointer = Vec::new();
        encode_block(Some(root), &mut pointer)?;
        write.write_block(
            engine.id,
            root,
            8 + key_bit(&key, bit) as u64 * 16,
            &pointer,
        )?;
        Ok((engine, root, source, original))
    })?;
    assert!(matches!(
        store.read(OWNER, |read| engine.alias(read, source)),
        Err(Error::Corrupt("upgrade alias branch order"))
    ));
    store.write(OWNER, |write| {
        write.write_block(engine.id, root, 0, &original)?;
        write.write_block(engine.id, root, 0, &0_u64.to_le_bytes())
    })?;
    assert!(matches!(
        store.read(OWNER, |read| engine.alias(read, source)),
        Err(Error::Corrupt("upgrade alias node kind"))
    ));
    Ok(())
}

#[test]
fn alias_metadata_has_no_retaining_edges_and_retires_with_engine() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (source, target) = store.write(OWNER, |write| {
        Ok((write.create(99, 1)?, write.create(99, 2)?))
    })?;
    // Establish reusable Store owner/kind metadata before taking the baseline.
    store.write(OWNER, |write| {
        let warmup = Engine::allocate(write)?;
        write.retire(warmup.id)?;
        while write.reclaim_step(7)? != 0 {}
        Ok(())
    })?;
    let baseline = store.stats()?;
    let engine = store.write(OWNER, |write| Engine::allocate(write))?;
    store.write(OWNER, |write| {
        for number in 0..128 {
            let mut value = alias(number);
            value.target = target;
            engine.set_alias(
                write,
                if number == 0 {
                    source
                } else {
                    identity(number)
                },
                value,
            )?;
        }
        assert_eq!(write.inbound_refs(source)?, 0);
        assert_eq!(write.inbound_refs(target)?, 0);
        assert_eq!(write.inbound_refs(engine.id)?, 0);
        Ok(())
    })?;
    assert!(store.stats()?.allocated_blocks > baseline.allocated_blocks + 128);
    store.write(OWNER, |write| {
        write.retire(engine.id)?;
        assert!(matches!(write.meta(engine.id), Err(Error::Retired)));
        while write.reclaim_step(7)? != 0 {}
        assert_eq!(write.meta(source)?.schema, 1);
        assert_eq!(write.meta(target)?.schema, 2);
        Ok(())
    })?;
    let reclaimed = store.stats()?;
    assert_eq!(reclaimed.allocated_blocks, baseline.allocated_blocks);
    assert_eq!(reclaimed.allocated_bytes, baseline.allocated_bytes);
    assert_eq!(reclaimed.live_resources, baseline.live_resources);
    assert_eq!(reclaimed.retired_resources, baseline.retired_resources);
    assert_eq!(reclaimed.private_slots, baseline.private_slots);
    assert_eq!(reclaimed.private_slot_bytes, baseline.private_slot_bytes);
    assert_eq!(reclaimed.pool_reserved_bytes, baseline.pool_reserved_bytes);
    store.read(OWNER, |read| {
        assert!(matches!(
            read.meta(engine.id),
            Err(Error::StaleHandle | Error::Retired)
        ));
        assert_eq!(read.meta(source)?.schema, 1);
        assert_eq!(read.meta(target)?.schema, 2);
        Ok(())
    })?;
    Ok(())
}
