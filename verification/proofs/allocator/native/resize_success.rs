//! Full actual ordinary Heap resize over real aligned, disjoint native runs.
#[path="../../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/allocation.rs"]
mod allocation;
#[path="../../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs"]
mod transient;
use core::ptr::{self,NonNull};
use std::alloc::{alloc,dealloc,Layout};
use transient::{PageSource,Heap,PAGE};

mod fixture {
    use super::*;
    include!("../../../../verification/proofs/allocator/shared/resize_source.rs");
    pub fn run() {
        let old_run = Layout::from_size_align(PAGE,PAGE).unwrap();
        let new_run = Layout::from_size_align(PAGE*2,PAGE).unwrap();
        let old_base = unsafe { alloc(old_run) };
        let new_base = unsafe { alloc(new_run) };
        assert!(!old_base.is_null() && !new_base.is_null() && old_base != new_base);
        assert!(old_base.addr().is_multiple_of(PAGE) && new_base.addr().is_multiple_of(PAGE));
        unsafe { ptr::write_bytes(old_base,0xa5,PAGE); ptr::write_bytes(new_base,0x3c,PAGE*2); }
        let expected:[u8;37]=core::array::from_fn(|i| i as u8 ^ 0xa5);
        for (i,value) in expected.iter().enumerate() { unsafe { old_base.add(i).write(*value); } }
        let mut source = ResizeSource {old_base,new_base,old_count:1,new_count:2,
            old_live:false,new_live:false,allocations:0,releases:0,
            released_base:ptr::null_mut(),released_count:0};
        let mut heap=Heap::empty();
        let old=Layout::from_size_align(37,PAGE).unwrap();
        let new=Layout::from_size_align(PAGE+1,PAGE).unwrap();
        let pointer=unsafe { heap.allocate(&mut source,old,allocation::WritePriority::MIXED) };
        assert_eq!(pointer,old_base);
        let result=unsafe { heap.resize_layout(&mut source,pointer,old,new) };
        assert_eq!(result,new_base);
        assert_eq!((source.allocations,source.releases),(2,1));
        assert!(!source.old_live && source.new_live);
        assert_eq!((source.released_base,source.released_count),(old_base,1));
        // Release poisons the old run. Prefix success therefore observes copy-before-retirement.
        assert_eq!(unsafe { core::slice::from_raw_parts(result,37) },&expected);
        assert!(unsafe { core::slice::from_raw_parts(result.add(37),new.size()-37) }.iter().all(|&b|b==0x3c));
        // Provider-owned returned storage may change; it is no longer an old client loan.
        assert!(unsafe { core::slice::from_raw_parts(source.old_base,PAGE) }.iter().all(|&b|b==0xd9));
        // All tested client uses end before native provider-domain teardown.
        unsafe { dealloc(old_base,old_run); dealloc(new_base,new_run); }
    }
}
fn main() { fixture::run(); println!("RESIZE_SUCCESS_NATIVE_OK"); }
