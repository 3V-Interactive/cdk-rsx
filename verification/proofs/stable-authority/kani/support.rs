// Supplied native byte authority: the image has one move-only Box owner.
// This typed metadata fixture is not Arena::format or an IC world constructor.
struct Image {
    bytes: Box<[u8; 16]>,
    drops: Rc<Cell<usize>>,
}
unsafe impl Memory for Image {
    fn len(&self) -> u64 { 16 }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        if bytes <= 16 { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let at = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = at.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(at..end).ok_or(Error::Bounds)?);
        Ok(())
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let at = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = at.checked_add(bytes.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(at..end).ok_or(Error::Bounds)?.copy_from_slice(bytes);
        Ok(())
    }
}
impl Drop for Image {
    fn drop(&mut self) { self.drops.set(self.drops.get() + 1); }
}

fn supplied(bytes: [u8; 16], drops: Rc<Cell<usize>>) -> (Arena<Image>, Root) {
    let root = Root { inner: Rc::new_in(RootInner {
        domain: 7, provider_live: Cell::new(true),
        authority: RefCell::new(Authority {
            slots: RetainedVec::new_in(Nyxus), free: 0,
            owners: RetainedVec::new_in(Nyxus), free_owners: 0,
            linear: RetainedVec::new_in(Nyxus),
        }),
    }, Nyxus) };
    let arena = Arena { shared: Rc::new(Shared {
        memory: RefCell::new(Image { bytes: Box::new(bytes), drops }),
        root: root.clone(), linear_leased: Cell::new(false),
        _lease: ProviderLease(root.clone()),
    }) };
    (arena, root)
}
