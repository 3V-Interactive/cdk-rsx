#[test]
fn immutable_admission_preserves_bounds_and_control_kind() -> Result<()> {
    let owner = OwnerId(17_205);
    let layout = ObjectType {
        kind: 17,
        schema: 205,
        size: 8,
    };
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (ordinary, short, control) = store.write(owner, |write| {
            write.with_storage(storage, |write| {
                let mut object = |len| -> Result<_> {
                    let resource = write.create(layout.kind, layout.schema)?;
                    let block = write.alloc_initialized(resource, 8, b"original")?;
                    let mut meta = write.meta(resource)?;
                    meta.root = Some(block);
                    meta.len = len;
                    write.set_meta(resource, meta)?;
                    Ok((resource, block))
                };
                let ordinary = object(8)?;
                let short = object(9)?;
                let resource = write.create(layout.kind, layout.schema)?;
                let group = write.new_group(resource, AllocationRole::Index)?;
                // A malformed persisted object points at a real group control
                // block. Normal publication rejects this root already.
                let mut descriptor = write.descriptor(resource, false)?;
                descriptor.meta.root = Some(group.block);
                descriptor.meta.len = 8;
                write.save_descriptor(resource, &descriptor)?;
                Ok((ordinary, short, (resource, group.block)))
            })
        })?;
        for bounded in [false, true] {
            store.read(owner, |read| {
                // Cover ordinary header admission and stable fused admission,
                // then use their cached facts through different read APIs.
                for (resource, block) in [ordinary, short, control] {
                    if bounded {
                        read_bounded_block_with(read, resource, block, 0, 256, |_| Ok(()))?;
                    } else {
                        read.block_len(resource, block)?;
                    }
                }
                read.with_object_bytes(ordinary.0, layout, 0, 8, &mut |bytes| {
                    assert_eq!(bytes, b"original");
                    Ok(())
                })?;
                assert_eq!(read.block_len(ordinary.0, ordinary.1)?, 8);
                assert_eq!(
                    read.read_block(ordinary.0, ordinary.1, 1, &mut [0; 8]),
                    Err(Error::Bounds)
                );
                assert_eq!(
                    read.with_object_bytes(
                        short.0,
                        ObjectType { size: 9, ..layout },
                        0,
                        9,
                        &mut |_| panic!("short allocation must not reach object decoder")
                    ),
                    Err(Error::Bounds)
                );
                assert_eq!(
                    read.with_object_bytes(control.0, layout, 0, 8, &mut |_| panic!(
                        "control block must not reach object decoder"
                    )),
                    Err(Error::WrongKind)
                );
                Ok(())
            })?;
        }
    }
    Ok(())
}
