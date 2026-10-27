#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/handler-domain.rs");
struct Operations<'a>(&'a u64);
impl generated::Bindings for Operations<'_> {
    fn send(
        &self,
        _context: cdk_rsx_takt::Context,
        value: u64,
    ) -> impl std::future::Future<Output = cdk_rsx_takt::Reply<u64, memory::Error>> + 'static {
        async move { cdk_rsx_takt::Reply::Resolved(cdk_rsx_takt::Known::Ok(value + *self.0)) }
    }
}
fn main() {}
