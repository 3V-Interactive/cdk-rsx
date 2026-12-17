// Check the actual dispatch, typed children, selectors and recorded actions.
// This native root omits the network scheduler. The installed test covers traps.
use super::*;
use crate::history;
use cdk_rsx_rechain::{DispatchError, ReadContext, Runtime, TransactionRange};
use cdk_rsx_store::{Actor, Store, reducer::dispatch};
use std::rc::Rc;
mod graph {
    include!("../reducer-graph/reducer_graph.rs");
}

cdk_rsx_store::module_memory! {
    owner = crate::notices::nested, data = (), dependencies = [];
    pub struct Memory;
    pub struct Children {
        notices: crate::notices::memory::v1::Memory,
        history: cdk_rsx_rechain::memory::v1::Memory,
    }
}
struct App {
    actor: Actor<Memory>,
    notices: Notices,
    history: Rc<Runtime>,
    // A second installation has no history at all. Only this test can
    // dispatch the private notice tree directly.
    local: Actor<Mem::Memory>,
}
fn fresh() -> App {
    let cfg = history::config(cdk_rsx::Principal::anonymous());
    let actor = Store::default()
        .install(&KEY, |cx| {
            let root = cx.create(&KEY, ())?;
            let kids = root.reference().children(cx, &KEY)?;
            kids.notices.attach(cx, super::create(cx)?)?;
            kids.history
                .attach(cx, cdk_rsx_rechain::memory::new(cx, &cfg).unwrap())?;
            Ok(root)
        })
        .unwrap();
    let (notices, history) = actor
        .read(|cx, root| {
            let kids = root.children(cx, &KEY)?;
            Ok((
                Notices::open(cx, kids.notices.reference(cx)?.unwrap()).unwrap(),
                Runtime::bind(cx, kids.history.reference(cx)?.unwrap(), &cfg).unwrap(),
            ))
        })
        .unwrap();
    App {
        actor,
        notices,
        history,
        local: Store::default().install(&Mem::KEY, super::create).unwrap(),
    }
}
fn key(road: &str) -> i32 {
    match road {
        "A" => 1,
        "B" => 2,
        _ => panic!("unexpected road"),
    }
}
fn observe(app: &App) -> Vec<i32> {
    let local = app
        .local
        .read(|cx, root| {
            Ok(Notices::open(cx, root)
                .unwrap()
                .view(cx)
                .snapshot()
                .unwrap())
        })
        .unwrap();
    app.actor
        .read(|cx, root| {
            let kids = root.children(cx, &KEY)?;
            let snap = Notices::open(cx, kids.notices.reference(cx)?.unwrap())
                .unwrap()
                .view(cx)
                .snapshot()
                .unwrap();
            assert_eq!(local, snap, "local and recorded owners diverged");
            let mut out = vec![
                snap.last.try_into().unwrap(),
                snap.count.try_into().unwrap(),
                i32::from(snap.compact),
            ];
            for (id, road, zone) in snap.index.rows {
                out.extend([
                    i32::try_from(id).unwrap(),
                    key(&road),
                    zone.try_into().unwrap(),
                ]);
            }
            out.push(-2);
            for (road, id) in snap.index.roads {
                out.extend([key(&road), id.try_into().unwrap()]);
            }
            out.push(-2);
            for (zone, id) in snap.index.zones {
                out.extend([i32::try_from(zone).unwrap(), id.try_into().unwrap()]);
            }
            out.push(-2);
            let blocks = app
                .history
                .view(cx)
                .get_blocks(
                    history::CHAIN,
                    &[TransactionRange {
                        start: 0,
                        length: 4,
                    }],
                    &ReadContext {
                        caller: cdk_rsx::Principal::anonymous(),
                        now_ns: 0,
                    },
                )
                .unwrap()
                .unwrap();
            assert_eq!(blocks.log_length, blocks.blocks.len() as u64);
            for (i, b) in blocks.blocks.into_iter().enumerate() {
                assert_eq!(b.id, i as u64);
                let n = history::original(&b.block.into_original().unwrap().payload);
                assert_eq!(n.reason, "Work");
                out.extend([
                    i32::try_from(n.number).unwrap(),
                    key(&n.road),
                    n.zone.try_into().unwrap(),
                ]);
            }
            Ok(out)
        })
        .unwrap()
}
fn step(app: &mut App, &[id, k, z]: &[i32; 3]) -> (graph::Outcome, Vec<i32>) {
    if id == 0 {
        app.local
            .with(|cx, root| {
                Notices::open(cx, root)
                    .unwrap()
                    .view(cx)
                    .set_compact(z == 1)
                    .unwrap();
                Ok(())
            })
            .unwrap();
        app.actor
            .with(|cx, _| {
                app.notices.view(cx).set_compact(z == 1).unwrap();
                Ok(())
            })
            .unwrap();
        return (graph::Outcome::Commit, vec![-1]);
    }
    let action = ClosureNotice {
        number: id as u64,
        road: if k == 1 { "A" } else { "B" }.into(),
        zone: z as u64,
        reason: "Work".into(),
    };
    let local = app
        .local
        .with(|cx, root| {
            let notices = Notices::open(cx, root).unwrap();
            dispatch(&action, &notices.view(cx).reducer())
        })
        .unwrap();
    let recorded = app
        .actor
        .with(|cx, _| {
            Ok(app
                .notices
                .view(cx)
                .publish(app.history.view(cx), &action, false)
                .unwrap())
        })
        .unwrap();
    match recorded {
        Ok(index) => {
            assert_eq!(local, Ok(()));
            (graph::Outcome::Commit, vec![index.try_into().unwrap()])
        }
        Err(DispatchError::App(why)) => {
            assert_eq!(local.unwrap_err(), why);
            let reason = match why {
                Refusal::NumberAlreadyUsed => 1,
                Refusal::UnknownZone => 2,
                Refusal::RoadInUse => 3,
                _ => panic!("wrong refusal"),
            };
            (graph::Outcome::Refusal, vec![reason])
        }
        _ => panic!("unexpected history refusal"),
    }
}

#[test]
fn last_child_refusal_preserves_both_trees_and_releases_plans() {
    use graph::Outcome::{Commit, Refusal};

    let mut app = fresh();
    assert_eq!(step(&mut app, &[1, 1, 1]), (Commit, vec![0]));
    assert_eq!(step(&mut app, &[0, 0, 1]), (Commit, vec![-1]));
    let before = observe(&app);
    // The parent and count are prepared before the directory refuses.
    assert_eq!(step(&mut app, &[2, 1, 1]), (Refusal, vec![3]));
    assert_eq!(observe(&app), before);
    assert_eq!(step(&mut app, &[2, 2, 3]), (Refusal, vec![2]));
    assert_eq!(observe(&app), before);
    assert_eq!(step(&mut app, &[2, 2, 2]), (Commit, vec![1]));
    assert_eq!(&observe(&app)[..3], &[2, 2, 1]);
}

#[test]
#[ignore = "run via cdk-rsx model compare"]
fn nested_graph() {
    let mut actions = vec![[0, 0, 0], [0, 0, 1]];
    for n in 1..=3 {
        for k in 1..=2 {
            for z in 1..=3 {
                actions.push([n, k, z]);
            }
        }
    }
    graph::explore(fresh, &actions, |a| a.to_vec(), observe, step);
}
