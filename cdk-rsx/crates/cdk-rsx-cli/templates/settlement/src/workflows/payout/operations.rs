use super::{
    generated::Bindings,
    memory::current::{Error, Payment},
};
use cdk_rsx_store::Scope;
use cdk_rsx_takt::{Context, Known};

pub struct Operations<'a, 's>(pub(crate) crate::book::View<'a, Scope<'s>>);

impl Bindings for Operations<'_, '_> {
    fn settle(&self, _: &Context, input: &Payment) -> Known<Payment, Error> {
        self.0.settle(input).expect("exact held payment");
        Known::Ok(*input)
    }
}
