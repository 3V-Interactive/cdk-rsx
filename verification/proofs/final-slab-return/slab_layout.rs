// One native object owns every byte of the supplied post-acquisition page.
// Its only typed issued span is class zero; the remaining cells/free suffix
// carry storage, not independently issued allocation capabilities.
#[repr(C, align(65536))]
struct SlabPageImage {
    header: PageHeader,
    padding: [core::mem::MaybeUninit<u8>; 424],
    slab: Slab,
    cells: [core::mem::MaybeUninit<u8>; 224],
    free_suffix: [core::mem::MaybeUninit<u8>; 64768],
}
const _: () = {
    assert!(core::mem::size_of::<PageHeader>() == 88);
    assert!(core::mem::size_of::<Slab>() == 32);
    assert!(core::mem::offset_of!(SlabPageImage, padding) == 88);
    assert!(core::mem::offset_of!(SlabPageImage, slab) == 512);
    assert!(core::mem::offset_of!(SlabPageImage, cells) == 544);
    assert!(core::mem::offset_of!(SlabPageImage, free_suffix) == 768);
    assert!(core::mem::size_of::<SlabPageImage>() == 65536);
    assert!(core::mem::align_of::<SlabPageImage>() == 65536);
};
