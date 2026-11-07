// One initialized exclusive physical image, supplied as a real slice resource.
// Root's installed metadata/header relation is explicit fixture construction;
// Nyxus allocation origin is excluded, represented by the Global parameter.
struct Image<'a> {
    bytes: &'static mut [u8],
    drops: &'a Cell<u8>,
}
impl Drop for Image<'_> {
    fn drop(&mut self) { self.drops.set(self.drops.get() + 1); }
}
unsafe impl Memory for Image<'_> {
    fn len(&self) -> u64 { self.bytes.len() as u64 }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        if len <= self.len() { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);
        Ok(())
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(Error::Bounds)?.copy_from_slice(input);
        Ok(())
    }
}

fn supplied<'a>(drops: &'a Cell<u8>) -> (Arena<Image<'a>>, &'static Root) {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == 2 * BLOCK_BYTES as usize);
    bytes[..16].copy_from_slice(&[77,73,78,73,77,65,48,49,7,0,0,0,0,0,0,0]);
    let mut slots = RetainedVec::new_in(Nyxus);
    slots.push(Slot { generation: 11, next_free: LIVE });
    let mut linear = RetainedVec::new_in(Nyxus);
    linear.push(Page { physical: 1, generation: 11 });
    // The retained root outlives this provider phase. Its final destruction is excluded.
    let root = Box::leak(Box::new(Root { inner: Rc::new_in(RootInner { domain: 7,
        provider_live: Cell::new(true), authority: RefCell::new(Authority {
            slots, free: 0, owners: RetainedVec::new_in(Nyxus), free_owners: 0, linear,
        }) }, Nyxus) }));
    let shared = Rc::new(Shared { memory: RefCell::new(Image {bytes,drops}),
        root: root.clone(), linear_leased: Cell::new(false), _lease: ProviderLease(root.clone()) });
    (Arena {shared}, root)
}
