// One actual supplied native span; class zero uses its first 256 bytes.
#[repr(C, align(512))]
struct SlabImage {
    header: Slab,
    payload: [core::mem::MaybeUninit<u8>; 480],
}

const _: () = {
    assert!(core::mem::size_of::<Slab>() == 32);
    assert!(core::mem::offset_of!(Slab, reserved) == 23);
    assert!(core::mem::offset_of!(SlabImage, header) == 0);
    assert!(core::mem::offset_of!(SlabImage, payload) == 32);
    assert!(core::mem::size_of::<SlabImage>() == 512);
    assert!(core::mem::align_of::<SlabImage>() == 512);
    assert!(core::mem::size_of::<core::mem::MaybeUninit<u8>>() == 1);
};

fn slab_image_parts(image: &mut SlabImage) -> (*mut Slab, *mut core::mem::MaybeUninit<u8>) {
    let parent = image as *mut SlabImage;
    let header = parent.cast::<Slab>();
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast() };
    let _header_loan = unsafe { &mut *header } as *mut Slab;
    let _payload_loan = unsafe { &mut (&mut (*parent).payload)[..] }
        as *mut [core::mem::MaybeUninit<u8>];
    (header, payload)
}
