#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables, non_upper_case_globals)]
include!("../fixtures/module-plan-domain.rs");
module_plan_memory!(u64);
mod generated {
    include!("../fixtures/module-remote-plan.rs");
}
fn main() {
    use cdk_rsx_takt::{self as flow, Definition};
    let workflow = generated::Workflow::new(());
    let input = memory::Progress::Request(7);
    let flow::Step::Remote { request, .. } = workflow.step(generated::START, &input, &context())
    else {
        panic!("the native recipe must prepare a request");
    };
    assert_eq!(request.route.as_str(), "read");
    assert_eq!(
        flow::decode_message::<u64>(request.args.as_ref()).unwrap(),
        7
    );
    let bytes = flow::encode_message(&11u64).unwrap();
    assert!(matches!(
        workflow.reply(generated::START, &input, &bytes, &context()),
        flow::Reply::Ok(memory::Progress::Result(18))
    ));
}
