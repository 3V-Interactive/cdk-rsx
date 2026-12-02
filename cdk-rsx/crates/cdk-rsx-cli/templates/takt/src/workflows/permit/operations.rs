use super::{
    generated::Bindings,
    memory::current::{Application, Decision, Error},
};
use cdk_rsx_takt::{Context, Known};

pub struct Operations;

impl Bindings for Operations {
    fn review(&self, _: &Context, input: &Application) -> Known<Decision, Error> {
        Known::Ok(Decision {
            requires_staffing: input.expected_guests > 100 || input.hours > 8,
            requires_plan: input.expected_guests > 40 && !input.plan_submitted,
        })
    }
}
