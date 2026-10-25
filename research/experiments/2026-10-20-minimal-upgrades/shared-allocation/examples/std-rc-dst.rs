#![feature(arbitrary_self_types_pointers)]

// An intentional compile-failure probe of the real private std allocation type.
const BYTES: srrt_abi::Physical = srrt_abi::physical::<srrt_arena::Rc<[u8]>>();
const TEXT: srrt_abi::Physical = srrt_abi::physical::<srrt_arena::Rc<str>>();

fn main() {
    let _ = (BYTES.digest(), TEXT.digest());
}
