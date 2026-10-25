use candid::de::IDLDeserialize;
use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicIsize, Ordering}};
struct CountAlloc;
static LIVE:AtomicIsize=AtomicIsize::new(0);
unsafe impl GlobalAlloc for CountAlloc {
    unsafe fn alloc(&self, layout:Layout)->*mut u8 { let ptr=unsafe{System.alloc(layout)}; if !ptr.is_null() { LIVE.fetch_add(layout.size() as isize,Ordering::Relaxed); } ptr }
    unsafe fn dealloc(&self,ptr:*mut u8,layout:Layout) { LIVE.fetch_sub(layout.size() as isize,Ordering::Relaxed);unsafe{System.dealloc(ptr,layout)} }
    unsafe fn realloc(&self,ptr:*mut u8,layout:Layout,size:usize)->*mut u8 { let next=unsafe{System.realloc(ptr,layout,size)};if !next.is_null(){LIVE.fetch_add(size as isize-layout.size() as isize,Ordering::Relaxed);}next }
}
#[global_allocator] static ALLOC:CountAlloc=CountAlloc;
fn main(){
 let bytes=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
 let before=LIVE.load(Ordering::Relaxed);drop(IDLDeserialize::new(&bytes).unwrap());let first=LIVE.load(Ordering::Relaxed)-before;
 drop(IDLDeserialize::new(&bytes).unwrap());let second=LIVE.load(Ordering::Relaxed)-before;
 drop(IDLDeserialize::new(b"DIDL\0\0").unwrap());let after_replacement=LIVE.load(Ordering::Relaxed)-before;
 println!("{{\"first_retained_requested_bytes\":{first},\"second_retained_requested_bytes\":{second},\"empty_header_replacement_retained_requested_bytes\":{after_replacement}}}");
}
