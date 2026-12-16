// Check the actual dispatch, typed children, selectors and recorded actions.
// This native root omits the network scheduler. The installed test covers traps.
use super::*;
use crate::history;
use cdk_rsx_rechain::{DispatchError, ReadContext, Runtime, TransactionRange};
use cdk_rsx_store::{Actor, Store};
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
    app.actor
        .read(|cx, root| {
            let kids = root.children(cx, &KEY)?;
            let snap = Notices::open(cx, kids.notices.reference(cx)?.unwrap())
                .unwrap()
                .view(cx)
                .snapshot()
                .unwrap();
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
    app.actor
        .with(|cx, _| {
            let service = app.notices.view(cx);
            if id == 0 {
                service.set_compact(z == 1).unwrap();
                return Ok((graph::Outcome::Commit, vec![-1]));
            }
            let action = ClosureNotice {
                number: id as u64,
                road: if k == 1 { "A" } else { "B" }.into(),
                zone: z as u64,
                reason: "Work".into(),
            };
            Ok(
                match service
                    .publish(app.history.view(cx), &action, false)
                    .unwrap()
                {
                    Ok(index) => (graph::Outcome::Commit, vec![index.try_into().unwrap()]),
                    Err(DispatchError::App(why)) => (
                        graph::Outcome::Refusal,
                        vec![match why {
                            Refusal::NumberAlreadyUsed => 1,
                            Refusal::UnknownZone => 2,
                            Refusal::RoadInUse => 3,
                            _ => panic!("wrong refusal"),
                        }],
                    ),
                    _ => panic!("unexpected history refusal"),
                },
            )
        })
        .unwrap()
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
