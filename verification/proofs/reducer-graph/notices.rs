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

fn label(&(number, text): &(i32, i32)) -> Vec<i32> {
    vec![number, text]
}

fn publish(app: &mut App, &(n, text): &(i32, i32)) -> (graph::Outcome, Vec<i32>) {
    use graph::Outcome::{Commit, Refusal as Denied};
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
}

#[test]
#[ignore = "run via cdk-rsx model compare"]
fn notice_correspondence() {
    let actions: Vec<_> = (0..=3)
        .flat_map(|n| (0..=5).map(move |text| (n, text)))
        .collect();
    graph::explore(fresh, &actions, label, project, publish);
}

#[test]
#[ignore = "run separately with --ignored --nocapture"]
fn challenge_alternate_prefixes() {
    // All prefixes through two requests, including repeats, then one more.
    // Keep this domain small. The full graph uses many more text variants.
    let actions = [(1, 0), (2, 0), (3, 5)];
    let challenge = |projection: fn(&App) -> Vec<i32>| {
        graph::check_prefixes(fresh, &actions, label, projection, publish, 2, 39)
    };
    let coverage = challenge(project).expect("projection lost a state distinction");
    assert_eq!((coverage.probes, coverage.comparisons), (39, 21));
    println!("Last number and record count {coverage:?}");

    // Negative control. Pretend only the serial matters. The installed
    // scenario in test/graph.mjs exercises the longer publication history.
    let conflict = challenge(|app| vec![project(app)[0]])
        .expect_err("the next append index should distinguish the two histories");
    println!("Last number alone {conflict:?}");
    assert_eq!(conflict.before, [2]);
    assert_eq!(conflict.first_prefix, [[2, 0]]);
    assert_eq!(conflict.other_prefix, [[1, 0], [2, 0]]);
    assert_eq!(conflict.action, [3, 5]);
    let committed = |index| graph::Observation {
        kind: graph::Outcome::Commit,
        reply: vec![index],
        after: vec![3],
    };
    assert_eq!(conflict.first, committed(1));
    assert_eq!(conflict.other, committed(2));
}
