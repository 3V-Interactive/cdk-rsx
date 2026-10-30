use std::{borrow::Cow, mem};
fn main() {
    println!("{{\"Cow<[u8]>\":{},\"Cow_alignment\":{},\"Vec<u8>\":{},\"&[u8]\":{}}}",
        mem::size_of::<Cow<'static, [u8]>>(), mem::align_of::<Cow<'static, [u8]>>(),
        mem::size_of::<Vec<u8>>(), mem::size_of::<&'static [u8]>());
}
