//! One previous-definition transition; all callbacks are pure.
use crate::flows::{v1::Flow as Source, v2::Flow as Target};
use cdk_rsx_takt::{
    Port,
    migration::{Node, Planner, Shape},
};
fn old_port() -> Port<u64, u64> {
    Port {
        put: |value| value,
        get: |value| Some(value),
    }
}
fn next_port() -> Port<u128, u128> {
    Port {
        put: |value| value,
        get: |value| Some(value),
    }
}
pub fn plan() -> Planner<Source, Target> {
    let mut plan = Planner::new(
        crate::root::NAMESPACE,
        crate::root::workflow_settings(),
        old_port(),
        next_port(),
        |value| Ok(u128::from(*value) + 7),
    )
    .unwrap();
    // SAFETY: exact frozen source/target files beside this plan; neither graph
    // has an effect, branch, event address or implicit stage projection.
    let (old_wait, next_wait, old_end, next_end) = unsafe {
        (
            Node::<Source, _>::from_compiled(0, old_port(), Shape::Wait { next: Some(1) }),
            Node::<Target, _>::from_compiled(10, next_port(), Shape::Wait { next: Some(11) }),
            Node::<Source, _>::from_compiled(1, old_port(), Shape::Plain),
            Node::<Target, _>::from_compiled(11, next_port(), Shape::Plain),
        )
    };
    plan.move_step(old_wait, next_wait, |value| Ok(u128::from(*value) + 7))
        .unwrap();
    plan.move_step(old_end, next_end, |value| Ok(u128::from(*value) + 7))
        .unwrap();
    plan.result(old_port(), next_port(), |value| Ok(u128::from(*value) + 7));
    plan
}
