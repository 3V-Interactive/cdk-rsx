//! Finite actual construction/query/direct-callback/reopen complement.
#![allow(dead_code,unexpected_cfgs)]
mod memory;
use memory::{Memory,MemoryError,VecMemory};
const PAGE: usize = memory::page_pool::PAGE_BYTES;
fn main() {
    let supplied = memory::page_pool::sparse_payload_supplied_image();
    let constructed = memory::native_fixture::actual_fixture();
    assert_eq!(supplied, constructed.as_bytes(), "complete formal fixed source equals actual construction");
    let mut image = VecMemory::reopen_retained(supplied).unwrap();
    image.validate_retained_storage().unwrap();
    image.with_retained_bytes_mut(0,1,|root| { root[0]=0x5a; Ok(()) }).unwrap();
    image.with_retained_bytes_mut((3*PAGE+7) as u64,1,|neighbor| { neighbor[0]=0x77; Ok(()) }).unwrap();
    let before=image.as_bytes().to_vec();
    for (offset,len,expected) in [
        (0,512,true),(512,0,true),(512,1,false),(513,0,false),
        (PAGE,PAGE,true),(2*PAGE,0,true),(2*PAGE,1,false),(2*PAGE+1,0,false),
        (3*PAGE,PAGE,true),(4*PAGE,0,true),(4*PAGE,1,false),(4*PAGE+1,0,false),
        (5*PAGE,0,true),(5*PAGE,1,false),(usize::MAX,1,false),
    ] {
        let mut calls=0usize;
        let result=image.with_retained_bytes(offset as u64,len,|window| {
            calls+=1; assert_eq!(window,&before[offset..offset+len]); Ok(17usize)
        });
        assert_eq!(result.is_ok(),expected);assert_eq!(calls,usize::from(expected));
    }
    for fail in [false,true] {
        let base=image.as_bytes().as_ptr();
        let before=image.as_bytes().to_vec();
        let mut expected=before.clone();expected[PAGE+7]=if fail {0x31} else {0x32};
        {
            let current=&mut image;
            let mut calls=0usize;
            let result=current.with_retained_bytes_mut((PAGE+7) as u64,1,|window| {
                calls+=1;assert_eq!(window.as_ptr(),base.wrapping_add(PAGE+7));
                assert_eq!(window[0],before[PAGE+7]);window[0]=expected[PAGE+7];
                if fail {Err(MemoryError::Capacity)} else {Ok(23usize)}
            });
            assert_eq!(calls,1);assert_eq!(result,if fail {Err(MemoryError::Capacity)} else {Ok(23)});
            assert_eq!(current.as_bytes(),expected);
        }
        assert_eq!(image.as_bytes().as_ptr(),base);
        assert_eq!(image.as_bytes(),expected);
        image=VecMemory::reopen_retained(image.into_bytes()).unwrap();
        assert_eq!(image.as_bytes(),expected);
    }
    println!("sparse_payload_same_image_native_ok");
}
