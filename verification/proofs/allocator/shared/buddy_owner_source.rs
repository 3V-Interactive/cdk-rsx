// Proof/native fixture only: one real object owns header, padding and payload.
use core::mem::MaybeUninit;

const PAYLOAD_BYTES: usize = PAGE - 512;
const HEADER_PADDING: usize = 512 - core::mem::size_of::<PageHeader>();

#[repr(C, align(65536))]
struct PageImage {
    header: PageHeader,
    padding: [MaybeUninit<u8>; HEADER_PADDING],
    payload: [MaybeUninit<u8>; PAYLOAD_BYTES],
}
const _: () = {
    assert!(core::mem::size_of::<PageHeader>() == 88);
    assert!(core::mem::offset_of!(PageImage, header) == 0);
    assert!(core::mem::offset_of!(PageImage, payload) == 512);
    assert!(core::mem::size_of::<PageImage>() == PAGE);
    assert!(core::mem::align_of::<PageImage>() == PAGE);
};

fn page_parts(image: &mut PageImage) -> (*mut PageHeader, *mut MaybeUninit<u8>) {
    let parent = image as *mut PageImage;
    let header = parent.cast::<PageHeader>();
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };
    // Runtime erasures of the two permission-field loans in page_parts_proof.
    // They originate from parent raw, never by reborrowing image afterward.
    let _header_loan = unsafe { &mut *header } as *mut PageHeader;
    let _payload_loan = unsafe { &mut (&mut (*parent).payload)[..] } as *mut [MaybeUninit<u8>];
    (header, payload)
}
