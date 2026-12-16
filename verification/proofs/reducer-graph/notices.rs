// Loaded inside the notices owner in a native test. The decision is the
// production function. The model separately defines the expected result.
use super::*;
mod graph {
    include!("reducer_graph.rs");
}

#[test]
#[ignore = "run via cdk-rsx model compare"]
fn notice_correspondence() {
    use graph::Outcome::{Commit, Refusal as Denied};
    let actions: Vec<_> = (0..=3)
        .flat_map(|n| (0..=5).map(move |text| (n, text)))
        .collect();
    graph::explore(
        initial,
        &actions,
        |&(n, text)| vec![n, text],
        |state| vec![i32::try_from(state.last_number).expect("notice outside finite projection")],
        |state, &(n, text)| {
            let (road, reason) = match text {
                1 => ("  ".into(), "Works".into()),
                2 => ("Bridge".into(), "\t".into()),
                3 => ("x".repeat(97), "Works".into()),
                4 => ("Bridge".into(), "x".repeat(513)),
                5 => ("x".repeat(96), "x".repeat(512)),
                _ => ("Bridge".into(), "Works".into()),
            };
            let action = ClosureNotice {
                number: u64::try_from(n).unwrap(),
                road,
                reason,
            };
            match reduce(*state, &action) {
                Ok(next) => {
                    *state = next;
                    (Commit, vec![0])
                }
                Err(Refusal::InvalidNotice) => (Denied, vec![1]),
                Err(Refusal::NumberAlreadyUsed) => (Denied, vec![2]),
            }
        },
    );
}
