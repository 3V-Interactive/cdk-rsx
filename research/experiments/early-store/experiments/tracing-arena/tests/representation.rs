use core::mem::offset_of;
use tracing_arena_experiment::{
    arena::{Arena, ArenaValue, Error, ObjectId, Result},
    gc::Collector,
    trace::TypeDescriptor,
};

#[repr(transparent)]
#[derive(Clone, Copy)]
struct Scalar(u64);
// SAFETY: one fully initialized scalar, no padding, pointers or owning links.
unsafe impl ArenaValue for Scalar {
    const TYPE_ID: u32 = 0;
    unsafe fn write(self, target: *mut u8) {
        unsafe { target.cast::<Self>().write(self) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Wide {
    counter: u64,
    next: ObjectId,
    body: ObjectId,
    words: [u64; 128],
}
// SAFETY: all fields have eight-byte size/alignment and fully initialized bits;
// the descriptor below lists exactly the two object links.
unsafe impl ArenaValue for Wide {
    const TYPE_ID: u32 = 1;
    unsafe fn write(self, target: *mut u8) {
        unsafe { target.cast::<Self>().write(self) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Plain([u64; 16]);
// SAFETY: initialized scalar array with no padding or pointers.
unsafe impl ArenaValue for Plain {
    const TYPE_ID: u32 = 3;
    unsafe fn write(self, target: *mut u8) {
        unsafe { target.cast::<Self>().write(self) }
    }
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Aligned([u64; 16]);
// SAFETY: full size is 128 bytes, a multiple of its 64-byte alignment; no padding.
unsafe impl ArenaValue for Aligned {
    const TYPE_ID: u32 = 4;
    unsafe fn write(self, target: *mut u8) {
        unsafe { target.cast::<Self>().write(self) }
    }
}

static TYPES: &[TypeDescriptor] = &[
    TypeDescriptor::leaf("scalar", Some(size_of::<Scalar>() as u64), 8),
    TypeDescriptor::record(
        "wide",
        size_of::<Wide>() as u64,
        8,
        &[offset_of!(Wide, next) as u32, offset_of!(Wide, body) as u32],
    ),
    TypeDescriptor::leaf("bytes", None, 8),
    TypeDescriptor::leaf("plain", Some(size_of::<Plain>() as u64), 8),
    TypeDescriptor::leaf("aligned", Some(size_of::<Aligned>() as u64), 64),
];

#[test]
fn direct_wide_edit_preserves_addresses_and_owning_bytes_after_growth() -> Result<()> {
    let mut arena = Arena::new(TYPES)?;
    let module = arena.new_module()?;
    let (head, root, first_address) = arena.command(module, |frame| {
        let body = frame.allocate_blob(2, &[91; 198])?;
        let body_link = frame.link(body)?;
        // SAFETY: body is a checked same-frame local link, next is null.
        let head = unsafe {
            frame.allocate(Wide {
                counter: 3,
                next: ObjectId::NULL,
                body: body_link,
                words: [17; 128],
            })?
        };
        let root = frame.add_root(head)?;
        let address = frame.with(head, |v| v as *const Wide as usize)?;
        Ok((head, root, address))
    })?;
    arena.command(module, |frame| {
        for len in [32, 48, 304, 65_537, 2_000_000] {
            let _unattached = frame.allocate_blob(2, &vec![7; len])?;
        }
        // SAFETY: only the scalar counter changes; the exact original links stay.
        unsafe { frame.edit(head, |v| v.counter += 1)? };
        assert_eq!(
            frame.with(head, |v| v as *const Wide as usize)?,
            first_address
        );
        assert_eq!(frame.with(head, |v| (v.counter, v.words[127]))?, (4, 17));
        let bytes = frame.with(head, |v| v.body)?;
        let bytes = frame.resolve_blob(bytes)?;
        assert_eq!(frame.with_blob(bytes, |v| v.to_vec())?, vec![91; 198]);
        assert!(frame.root(root)?.is_some());
        Ok(())
    })?;
    let mut gc = Collector::new();
    gc.complete(&mut arena, 8)?;
    assert_eq!(arena.stats().live_objects, 2);
    arena.command(module, |frame| frame.set_root(root, None))?;
    gc.complete(&mut arena, 8)?;
    assert_eq!(arena.stats().live_objects, 0);
    assert_eq!(
        arena.command(module, |frame| frame.with(head, |_| ())),
        Err(Error::Stale)
    );
    Ok(())
}

#[test]
fn recycled_payload_class_preserves_stronger_alignment_and_stale_rejection() -> Result<()> {
    let mut arena = Arena::new(TYPES)?;
    let module = arena.new_module()?;
    let (old, old_id, old_address) = arena.command(module, |frame| {
        let prefix = frame.allocate_leaf(Scalar(3))?;
        frame.add_root(prefix)?;
        let old = frame.allocate_leaf(Plain([7; 16]))?;
        Ok((
            old,
            frame.link(old)?,
            frame.with(old, |v| v as *const Plain as usize)?,
        ))
    })?;
    let mut gc = Collector::new();
    gc.complete(&mut arena, 1)?;
    assert_eq!(arena.stats().live_objects, 1);
    arena.command(module, |frame| {
        let aligned = frame.allocate_leaf(Aligned([19; 16]))?;
        let address = frame.with(aligned, |v| v as *const Aligned as usize)?;
        assert_eq!(address % 64, 0);
        assert_eq!(address, old_address);
        assert_ne!(frame.link(aligned)?, old_id);
        assert_eq!(frame.with(old, |_| ()), Err(Error::Stale));
        assert_eq!(frame.resolve::<Plain>(old_id).err(), Some(Error::Stale));
        assert_eq!(frame.with(aligned, |v| v.0[15])?, 19);
        Ok(())
    })
}

#[test]
fn qualified_and_local_handles_reject_foreign_arena_or_module() -> Result<()> {
    let mut a = Arena::new(TYPES)?;
    let ma = a.new_module()?;
    let (value, word) = a.command(ma, |f| {
        let value = f.allocate_leaf(Scalar(5))?;
        f.add_root(value)?;
        Ok((value, f.link(value)?))
    })?;
    let mut b = Arena::new(TYPES)?;
    let mb = b.new_module()?;
    b.command(mb, |f| {
        let own = f.allocate_leaf(Scalar(9))?;
        f.add_root(own)?;
        assert_eq!(f.with(value, |_| ()), Err(Error::ForeignArena));
        assert_eq!(f.link(value), Err(Error::ForeignArena));
        assert_eq!(f.resolve::<Scalar>(word).err(), Some(Error::Stale));
        Ok(())
    })?;
    let other = a.new_module()?;
    a.command(other, |f| {
        assert_eq!(f.with(value, |_| ()), Err(Error::ForeignModule));
        assert_eq!(f.resolve::<Scalar>(word).err(), Some(Error::ForeignModule));
        Ok(())
    })?;
    assert_eq!(b.command(ma, |_| Ok(())), Err(Error::ForeignArena));
    Ok(())
}

#[test]
fn module_attachments_preserve_aliases_and_finalize_detach_at_scope_boundary() -> Result<()> {
    let mut arena = Arena::new(TYPES)?;
    let module = arena.new_module()?;
    let (value, alias) = arena.command(module, |f| {
        let value = f.allocate_leaf(Scalar(8))?;
        f.add_root(value)?;
        let alias = f.attach_module_alias()?;
        f.detach_module();
        assert_eq!(f.with(value, |v| v.0)?, 8);
        Ok((value, alias))
    })?;
    arena.command(module, |f| {
        assert_eq!(f.with(value, |v| v.0)?, 8);
        f.detach_alias(alias)?;
        f.reattach_alias(alias)?;
        Ok(())
    })?;
    let mut gc = Collector::new();
    gc.complete(&mut arena, 1)?;
    assert_eq!(arena.stats().live_objects, 1);
    arena.command(module, |f| {
        f.detach_alias(alias)?;
        // The current admitted command may still reattach and access the value.
        f.reattach_module()?;
        f.detach_module();
        assert_eq!(f.with(value, |v| v.0)?, 8);
        Ok(())
    })?;
    assert_eq!(
        arena.command(module, |_| Ok(())),
        Err(Error::DetachedModule)
    );
    gc.complete(&mut arena, 1)?;
    assert_eq!(arena.stats().live_objects, 0);
    Ok(())
}

#[test]
fn wrong_type_and_safe_leaf_publication_are_checked() -> Result<()> {
    let mut arena = Arena::new(TYPES)?;
    let module = arena.new_module()?;
    arena.command(module, |f| {
        let scalar = f.allocate_leaf(Scalar(11))?;
        let word = f.link(scalar)?;
        assert_eq!(f.resolve::<Wide>(word).err(), Some(Error::WrongType));
        assert_eq!(
            f.resolve::<Scalar>(ObjectId::NULL).err(),
            Some(Error::Stale)
        );
        assert_eq!(
            f.allocate_leaf(Wide {
                counter: 0,
                next: ObjectId::NULL,
                body: ObjectId::NULL,
                words: [0; 128],
            })
            .err(),
            Some(Error::InvalidLayout)
        );
        f.edit_leaf(scalar, |v| v.0 += 1)?;
        assert_eq!(f.with(scalar, |v| v.0)?, 12);
        Ok(())
    })
}
