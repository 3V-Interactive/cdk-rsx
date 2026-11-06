// One actual supplied initialized class-0 span, exactly256 bytes.
#[repr(C, align(256))]
struct TicketImage {
    header: Slab,
    payload: [core::mem::MaybeUninit<u8>; 224],
}

const _: () = {
    assert!(core::mem::size_of::<Slab>() == 32);
    assert!(core::mem::offset_of!(Slab, reserved) == 23);
    assert!(core::mem::offset_of!(TicketImage, header) == 0);
    assert!(core::mem::offset_of!(TicketImage, payload) == 32);
    assert!(core::mem::size_of::<TicketImage>() == 256);
    assert!(core::mem::align_of::<TicketImage>() == 256);
    assert!(core::mem::size_of::<core::mem::MaybeUninit<u8>>() == 1);
};

fn ticket_image_parts(image: &mut TicketImage) -> (*mut Slab, *mut core::mem::MaybeUninit<u8>) {
    let parent = image as *mut TicketImage;
    let header = parent.cast::<Slab>();
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast() };
    let _header_loan = unsafe { &mut *header } as *mut Slab;
    let _payload_loan = unsafe { &mut (&mut (*parent).payload)[..] }
        as *mut [core::mem::MaybeUninit<u8>];
    (header, payload)
}
