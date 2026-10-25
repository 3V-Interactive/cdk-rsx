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

#[test]
fn cursor_frames_use_exact_compiled_bounds_in_both_slots() -> Result<()> {
    use crate::codec::BoundedBytes;
    fn check<const N: usize>() -> Result<()> {
        let previous = vec![0x35; N];
        let active = vec![0x71; N];
        let operations = BlockId {
            offset: 256,
            incarnation: 17,
        };
        let value = BlockId {
            offset: 512,
            incarnation: 19,
        };
        let frame = Frame {
            cursor: Some(previous.clone()),
            active: Some(Active {
                cursor: active.clone(),
                operations: Some(operations),
                value: Some(value),
                task: 23,
            }),
        };
        let bytes = frame.encode::<BoundedBytes<N>>()?;
        assert_eq!(bytes.len(), 56 + 2 * N);
        assert_eq!(&bytes[56..56 + N], previous);
        assert_eq!(&bytes[56 + N..], active);
        let decoded = Frame::decode::<BoundedBytes<N>>(&bytes)?;
        assert_eq!(decoded.cursor, Some(previous));
        let decoded = decoded.active.unwrap();
        assert_eq!(decoded.cursor, active);
        assert_eq!(decoded.operations, Some(operations));
        assert_eq!(decoded.value, Some(value));
        assert_eq!(decoded.task, 23);
        let empty =
            Frame::decode::<BoundedBytes<N>>(&Frame::default().encode::<BoundedBytes<N>>()?)?;
        assert!(empty.cursor.is_none());
        assert!(empty.active.is_none());
        Ok(())
    }
    check::<0>()?;
    check::<3>()?;
    check::<1024>()?;
    check::<4096>()?;
    assert_eq!(Frame::size::<u64>(), 72);
    Ok(())
}

#[test]
fn cursor_frame_rejects_encoded_lengths_outside_its_compiled_bound() -> Result<()> {
    use crate::codec::BoundedBytes;
    let mut frame = Frame {
        cursor: Some(vec![0; 4]),
        active: None,
    };
    assert!(matches!(
        frame.encode::<BoundedBytes<3>>(),
        Err(Error::InvalidInput(_))
    ));
    frame.cursor = None;
    frame.active = Some(Active {
        cursor: vec![0; 4],
        operations: None,
        value: None,
        task: 0,
    });
    assert!(matches!(
        frame.encode::<BoundedBytes<3>>(),
        Err(Error::InvalidInput(_))
    ));
    for (offset, expected) in [
        (0, "upgrade cursor bound"),
        (8, "upgrade active cursor bound"),
    ] {
        let mut bytes = Frame::default().encode::<BoundedBytes<3>>()?;
        bytes[offset..offset + 8].copy_from_slice(&4u64.to_le_bytes());
        assert!(
            matches!(Frame::decode::<BoundedBytes<3>>(&bytes), Err(Error::Corrupt(message)) if message == expected)
        );
    }
    Ok(())
}

#[test]
fn compiled_frame_extents_reopen_in_both_backings_and_reject_mismatches() -> Result<()> {
    use crate::codec::BoundedBytes;
    use crate::{HybridMemory, Storage};
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let frames = store.write(OWNER, |write| {
        [Storage::Retained, Storage::Stable]
            .map(|storage| {
                write.with_storage(storage, |write| {
                    let engine = Engine::allocate(write)?;
                    let short = engine.new_frame::<u64>(write)?;
                    let long = engine.new_frame::<BoundedBytes<4096>>(write)?;
                    assert_eq!(write.block_len(engine.id, short)?, 72);
                    assert_eq!(write.block_len(engine.id, long)?, 8248);
                    engine.save_frame::<BoundedBytes<4096>>(
                        write,
                        long,
                        &Frame {
                            cursor: Some(vec![3; 4096]),
                            active: Some(Active {
                                cursor: vec![7; 4096],
                                operations: None,
                                value: None,
                                task: 0,
                            }),
                        },
                    )?;
                    Ok((engine, short, long))
                })
            })
            .into_iter()
            .collect::<Result<Vec<_>>>()
    })?;
    let store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        for (engine, short, long) in frames {
            assert!(engine.frame::<u64>(read, short)?.cursor.is_none());
            let frame = engine.frame::<BoundedBytes<4096>>(read, long)?;
            assert_eq!(frame.cursor, Some(vec![3; 4096]));
            assert_eq!(frame.active.unwrap().cursor, vec![7; 4096]);
            assert!(matches!(
                engine.frame::<BoundedBytes<3>>(read, short),
                Err(Error::Corrupt("upgrade frame extent"))
            ));
            assert!(matches!(
                engine.frame::<u64>(read, long),
                Err(Error::Corrupt("upgrade frame extent"))
            ));
        }
        Ok(())
    })
}
