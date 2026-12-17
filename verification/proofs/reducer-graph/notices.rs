// Native test in the app root. Each replay uses a fresh Store and the same
// service bindings as installation, without starting IC timers or ingress.
use super::*;
use crate::{history::ClosureNotice, notices::Refusal};
use cdk_rsx_rechain::DispatchError;
use graph::Owners;
mod graph {
    include!("reducer_graph.rs");
}

fn fresh() -> App {
    let source = Principal::from_slice(&[42, 1]);
    let actor = create_actor(&Store::default(), source).unwrap();
    bind_app(actor, source).unwrap()
}

fn project(app: &App) -> Vec<i32> {
    app.read(|view| {
        let last = graph::scalar(view.notices().last_number()?);
        let next = graph::scalar(view.history().stats(history::CHAIN)?.unwrap().next_index);
        // Notice numbers may skip. Only the empty register has no records.
        Ok((last, next)
            .check(|&(serial, count)| assert_eq!(serial == 0, count == 0))
            .project())
    })
    .unwrap()
}

#[test]
#[ignore = "run via cdk-rsx model compare"]
fn notice_correspondence() {
    use graph::Outcome::{Commit, Refusal as Denied};
    let actions: Vec<_> = (0..=3)
        .flat_map(|n| (0..=5).map(move |text| (n, text)))
        .collect();
    graph::explore(
        fresh,
        &actions,
        |&(n, text)| vec![n, text],
        project,
        |app, &(n, text)| {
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
            let result = app
                .with(|view| view.notices().publish(view.history(), &action))
                .unwrap();
            match result {
                Ok(index) => (Commit, vec![index.try_into().unwrap()]),
                Err(DispatchError::App(Refusal::InvalidNotice)) => (Denied, vec![1]),
                Err(DispatchError::App(Refusal::NumberAlreadyUsed)) => (Denied, vec![2]),
                Err(_) => panic!("unexpected library refusal in the finite domain"),
            }
        },
    );
}
