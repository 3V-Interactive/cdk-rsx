// Finite complement compiled with the complete unchanged SDK transient module.
use super::*;
use core::mem::MaybeUninit;
include!("source.rs");

struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        panic!("existing slab allocated a page")
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("nonfinal release returned a page")
    }
}
fn header(slab: *mut Slab, bump: u16, live: u16, free: u16) {
    let h = unsafe { &*slab };
    assert_eq!((h.bump,h.live,h.free),(bump,live,free));
    assert!(h.previous.is_null() && h.next.is_null());
    assert_eq!(h.domain,0);assert_eq!(h.reserved,[0xa7;SLAB_RESERVED]);
}
fn word(pointer: *mut u8) -> u16 { unsafe { pointer.cast::<u16>().read() } }
fn same(bytes: &[MaybeUninit<u8>], expected:u8) {
    assert!(bytes.iter().all(|b| unsafe { b.assume_init() } == expected));
}
fn lifecycle(fill:u8) {
    let layout=Layout::from_size_align(1,1).unwrap();
    assert_eq!((small_class(layout),stride(0),slots(0),span_bytes(0)),(Some(0),8,28,256));
    let mut image=TicketImage{header:Slab{previous:ptr::null_mut(),next:ptr::null_mut(),free:2,bump:4,live:1,domain:0,reserved:[0xa7;SLAB_RESERVED]},payload:[MaybeUninit::new(fill);224]};
    // Three valid free nodes, one live neighbor, and one not-yet-bumped cell.
    image.payload[0].write(3);image.payload[1].write(0);
    image.payload[16].write(0);image.payload[17].write(0);
    image.payload[24].write(255);image.payload[25].write(255);
    image.payload[8].write(0xa5);
    let (slab,payload)=ticket_image_parts(&mut image);
    assert_eq!(slab.addr()%256,0);assert_eq!(payload.addr(),slab.addr()+32);
    let neighbor=unsafe{core::slice::from_raw_parts_mut(payload.add(8),1)};
    let neighbor_padding=unsafe{core::slice::from_raw_parts_mut(payload.add(9),7)};
    let rest=unsafe{core::slice::from_raw_parts_mut(payload.add(40),184)};
    let mut heap=Heap::empty();
    unsafe{heap.link_slab(slab,0);heap.unlink_slab(slab,0);heap.link_slab(slab,0);}
    let p2=unsafe{heap.allocate(&mut NoPages,layout,WritePriority::MIXED)};
    assert_eq!(p2,unsafe{payload.add(16).cast::<u8>()});header(slab,4,2,0);
    let user2=unsafe{core::slice::from_raw_parts_mut(p2.cast::<MaybeUninit<u8>>(),1)};
    let padding2=unsafe{core::slice::from_raw_parts_mut(p2.add(1).cast::<MaybeUninit<u8>>(),7)};
    user2[0].write(0x5a);
    let p0=unsafe{heap.allocate(&mut NoPages,layout,WritePriority::MIXED)};
    assert_eq!(p0,payload.cast::<u8>());assert_ne!(p0,p2);header(slab,4,3,3);
    let user0=unsafe{core::slice::from_raw_parts_mut(p0.cast::<MaybeUninit<u8>>(),1)};
    let padding0=unsafe{core::slice::from_raw_parts_mut(p0.add(1).cast::<MaybeUninit<u8>>(),7)};
    user0[0].write(0xc0);
    assert_eq!(unsafe{user2[0].assume_init()},0x5a);same(&padding2[1..],fill);
    // Last user2/padding2 use precedes the two-byte free-link write.
    unsafe{heap.release(&mut NoPages,p2,layout)};header(slab,4,2,2);
    assert_eq!(word(p2),3);assert_eq!(word(unsafe{payload.add(24).cast()}),NO_SLOT);
    assert_eq!(unsafe{user0[0].assume_init()},0xc0);assert_eq!(unsafe{neighbor[0].assume_init()},0xa5);
    let reused=unsafe{heap.allocate(&mut NoPages,layout,WritePriority::MIXED)};
    assert_eq!(reused,p2);header(slab,4,3,3);
    let p3=unsafe{heap.allocate(&mut NoPages,layout,WritePriority::MIXED)};
    assert_eq!(p3,unsafe{payload.add(24).cast::<u8>()});header(slab,4,4,NO_SLOT);
    let p4=unsafe{heap.allocate(&mut NoPages,layout,WritePriority::MIXED)};
    assert_eq!(p4,unsafe{payload.add(32).cast::<u8>()});header(slab,5,5,NO_SLOT);
    unsafe{heap.release(&mut NoPages,p4,layout);heap.release(&mut NoPages,p3,layout);}
    header(slab,5,3,3);
    assert_eq!(unsafe{user0[0].assume_init()},0xc0);same(&padding0[1..],fill);
    // Last user0/padding0 use precedes returning that exact cell.
    unsafe{heap.release(&mut NoPages,p0,layout);heap.release(&mut NoPages,reused,layout);}
    header(slab,5,1,2);
    assert_eq!(word(reused),0);assert_eq!(word(p0),3);assert_eq!(word(p3),4);assert_eq!(word(p4),NO_SLOT);
    assert_eq!(unsafe{neighbor[0].assume_init()},0xa5);same(neighbor_padding,fill);same(rest,fill);
    for d in 0..2 {for c in 0..CLASSES {assert_eq!(heap.partial[d][c],if d==0&&c==0{slab}else{ptr::null_mut()});}}
    for order in 0..ORDERS{assert!(heap.pages[0][order].is_null());}
    // No final release or span-return claim; the original typed owner rejoins.
    assert_eq!(unsafe{image.payload[8].assume_init()},0xa5);
    assert_eq!((image.header.bump,image.header.live,image.header.free),(5,1,2));
    same(&image.payload[40..224],fill);
}
pub fn native_all(){for fill in [0u8,0x93,0xff]{lifecycle(fill);}println!("SLAB_TICKETS_NATIVE_OK");}
