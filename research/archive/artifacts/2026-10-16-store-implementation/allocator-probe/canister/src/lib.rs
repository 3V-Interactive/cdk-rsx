#![no_std]
#![feature(simd_wasm64)]
#![allow(unsafe_op_in_unsafe_fn)]
use core::alloc::{GlobalAlloc, Layout};
use core::hint::black_box;
mod old;
mod current;
mod current_wrapper;
pub const STATIC_LIMIT: usize = 2*1024*1024;
pub const ARENA_BASE: usize = 16*1024*1024;
#[link(wasm_import_module="ic0")]
unsafe extern "C" {
 fn performance_counter(kind:i32)->i64;
 fn msg_arg_data_copy(dst:i64,offset:i64,size:i64);
 fn msg_reply_data_append(src:i64,size:i64);
 fn msg_reply();
 #[link_name="trap"] fn ic_trap(src:i64,size:i64)->!;
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo)->! { unsafe{ic_trap(b"probe panic".as_ptr() as i64,11)} }
trait Allocator {
 unsafe fn alloc(&mut self,l:Layout)->*mut u8;
 unsafe fn free(&mut self,p:*mut u8,l:Layout);
 unsafe fn resize(&mut self,p:*mut u8,l:Layout,n:usize)->*mut u8;
}
struct Old;
impl Allocator for Old {
 unsafe fn alloc(&mut self,l:Layout)->*mut u8 { old::RuntimeAllocator.alloc(l) }
 unsafe fn free(&mut self,p:*mut u8,l:Layout){old::RuntimeAllocator.dealloc(p,l)}
 unsafe fn resize(&mut self,p:*mut u8,l:Layout,n:usize)->*mut u8 {old::RuntimeAllocator.realloc(p,l,n)}
}
struct Current;
impl Allocator for Current {
 unsafe fn alloc(&mut self,l:Layout)->*mut u8 { current_wrapper::RuntimeAllocator.alloc(l) }
 unsafe fn free(&mut self,p:*mut u8,l:Layout){current_wrapper::RuntimeAllocator.dealloc(p,l)}
 unsafe fn resize(&mut self,p:*mut u8,l:Layout,n:usize)->*mut u8 {current_wrapper::RuntimeAllocator.realloc(p,l,n)}
}
fn layout(n:usize)->Layout { Layout::from_size_align(n,8).unwrap() }
unsafe fn checked(p:*mut u8)->*mut u8 { assert!(!p.is_null());p }
unsafe fn execute<A:Allocator>(a:&mut A,kind:u64,size:usize,reps:usize)->(u64,u64,u64) {
 let mut checksum=0u64;
 let mut operations=0u64;
 if kind==3 {
  // Deliberately fragmented setup is outside the counter: 512 too-small
  // holes separated by live guards, then larger allocations from the tail.
  let mut guards=[core::ptr::null_mut();1024];
  for i in 0..1024 {let p=checked(a.alloc(layout(16)));p.write_volatile(i as u8);guards[i]=p;}
  for i in (0..1024).step_by(2){a.free(guards[i],layout(16));}
  let start=performance_counter(0);
  for i in 0..reps {
   let p=checked(a.alloc(layout(black_box(size))));
   p.write_volatile(i as u8);p.add(size-1).write_volatile((i as u8)^0x5a);
   checksum+=p.read_volatile() as u64+p.add(size-1).read_volatile() as u64;
   a.free(p,layout(size));
  }
  let instructions=performance_counter(0) as u64-start as u64;
  for i in (1..1024).step_by(2){assert_eq!(guards[i].read_volatile(),i as u8);a.free(guards[i],layout(16));}
  return (instructions,checksum,reps as u64);
 }
 let start=performance_counter(0);
 match kind {
  0 => for i in 0..reps {
   let p=checked(a.alloc(layout(black_box(size))));
   p.write_volatile(i as u8);p.add(size-1).write_volatile((i as u8)^0x5a);
   checksum+=p.read_volatile() as u64+p.add(size-1).read_volatile() as u64;
   a.free(p,layout(size));operations+=1;
  },
  1 => for round in 0..reps {
   let mut pointers=[core::ptr::null_mut();128];
   for i in 0..128 {let n=size+(i%8)*16;let p=checked(a.alloc(layout(n)));p.write_volatile((i+round) as u8);pointers[i]=p;}
   for i in (0..128).step_by(2) {checksum+=pointers[i].read_volatile() as u64;a.free(pointers[i],layout(size+(i%8)*16));}
   for i in (0..128).step_by(2) {let n=size+(i%8)*16;let p=checked(a.alloc(layout(n)));p.write_volatile((i+round) as u8);pointers[i]=p;}
   for i in (0..128).rev() {checksum+=pointers[i].read_volatile() as u64;a.free(pointers[i],layout(size+(i%8)*16));}
   operations+=192;
  },
  2 => for round in 0..reps {
   let mut p=checked(a.alloc(layout(size)));for j in 0..size {p.add(j).write_volatile(round as u8);}
   let mut old=size;
   for n in [size*2,size*4,size*8,size*2] {
    let q=checked(a.resize(p,layout(old),n));
    for j in 0..old.min(n) {let x=q.add(j).read_volatile();assert_eq!(x,round as u8);checksum+=x as u64;}
    for j in old.min(n)..n {q.add(j).write_volatile(round as u8);}
    p=q;old=n;operations+=1;
   }
   a.free(p,layout(old));
  },
  _=>panic!("kind"),
 }
 (performance_counter(0) as u64-start as u64,checksum,operations)
}
unsafe fn request()->(u64,usize,usize){
 let mut bytes=[0u8;24];msg_arg_data_copy(bytes.as_mut_ptr() as i64,0,24);
 let word=|i|u64::from_le_bytes(bytes[i..i+8].try_into().unwrap());
 (word(0),word(8) as usize,word(16) as usize)
}
unsafe fn reply(data:(u64,u64,u64)) {
 let mut out=[0u8;24];out[..8].copy_from_slice(&data.0.to_le_bytes());out[8..16].copy_from_slice(&data.1.to_le_bytes());out[16..].copy_from_slice(&data.2.to_le_bytes());
 msg_reply_data_append(out.as_ptr() as i64,24);msg_reply();
}
#[unsafe(export_name="canister_init")]
pub extern "C" fn init(){let pages=core::arch::wasm64::memory_size::<0>();if pages<256{assert_ne!(core::arch::wasm64::memory_grow::<0>(256-pages),usize::MAX);}}
#[unsafe(export_name="canister_query old")]
pub extern "C" fn old_probe(){unsafe{
 let (kind,size,reps)=request();old::reset();let mut arena=Old;
 let p=checked(arena.alloc(layout(8)));arena.free(p,layout(8));
 reply(execute(&mut arena,kind,size,reps));
}}
#[unsafe(export_name="canister_query current")]
pub extern "C" fn current_probe(){unsafe{
 let (kind,size,reps)=request();current_wrapper::reset();let mut arena=Current;let p=checked(arena.alloc(layout(8)));arena.free(p,layout(8));
 reply(execute(&mut arena,kind,size,reps));
}}
