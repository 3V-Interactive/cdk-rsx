//! A private ledger on each engine. Both owners use the same decision and
//! apply functions with their actual map and set, in separate Store frames.
use super::{ACTORS, Arena, N, Projection, VALUES, VecMemory, cell, hylix, key, nyxus};
use cdk_rsx_rechain::{
    Chain, ChainConfig, DispatchError, Limits, ReadContext, Runtime, TransactionRange, block,
    memory, reducer::recorded,
};
use cdk_rsx_store::{Store, binding, hylix as stable, reducer};
use std::io::Write;

#[cdk_rsx_store::memory(
    owner = crate::ledger,
    data = (nyxus::Map<u64, u64>, nyxus::Set<u64>),
    key = HEAP
)]
struct Heap;
#[cdk_rsx_store::memory(
    owner = crate::ledger,
    hylix,
    data = (hylix::Map<u64, u64>, hylix::Set<u64>),
    key = STABLE
)]
struct Stable;
cdk_rsx_store::module_memory! {
    owner = crate::ledger,
    data = (),
    dependencies = [];
    struct Root;
    struct Children {
        history: memory::Memory,
        heap: Heap,
        stable: Stable,
    }
}

struct Transfers;
type Transfer = (u64, u64, u64);
impl Chain for Transfers {
    type Action = Transfer;
    const ID: u8 = 0;
}

fn funded(slot: Option<u64>) -> bool {
    slot.unwrap_or_default() > 0
}

// A move-only application plan. No collection or Store binding escapes decide.
struct Plan {
    from: u64,
    to: u64,
    remaining: u64,
    credited: u64,
    newly_funded: bool,
}

macro_rules! ledger {
    ($name:ident, $engine:ident) => {
        mod $name {
            use super::*;

            type Data = ($engine::Map<u64, u64>, $engine::Set<u64>);

            pub(super) fn decide(
                (rows, members): &Data,
                &(from, to, amount): &Transfer,
            ) -> Result<Plan, &'static str> {
                if from == to {
                    return Err("SameAccount");
                }
                if amount == 0 {
                    return Err("Zero");
                }
                let balance = |id| {
                    let slot = rows.get(&id).as_deref().copied();
                    assert_eq!(
                        members.contains(&id),
                        funded(slot),
                        "inconsistent funded index"
                    );
                    slot.unwrap_or_default()
                };
                let remaining = balance(from).checked_sub(amount).ok_or("Insufficient")?;
                let prior = balance(to);
                let credited = prior.checked_add(amount).ok_or("Overflow")?;
                Ok(Plan {
                    from,
                    to,
                    remaining,
                    credited,
                    newly_funded: prior == 0,
                })
            }

            fn write_rows((rows, _): &mut Data, plan: &Plan) {
                if plan.remaining == 0 {
                    rows.remove(&plan.from);
                } else {
                    *rows.get_mut(&plan.from).expect("admitted debit") = plan.remaining;
                }
                rows.insert(plan.to, plan.credited);
            }

            pub(super) fn apply(data: &mut Data, plan: Plan) {
                write_rows(data, &plan);
                if plan.remaining == 0 {
                    data.1.remove(&plan.from);
                }
                if plan.newly_funded {
                    data.1.insert(plan.to);
                }
            }

            // Controls alter one side of the actual decision/apply boundary.
            pub(super) fn reversed(
                data: &Data,
                &(from, to, amount): &Transfer,
            ) -> Result<Plan, &'static str> {
                decide(data, &(to, from, amount))
            }
            pub(super) fn stale(data: &mut Data, plan: Plan) {
                write_rows(data, &plan);
            }
        }
    };
}

ledger!(heap_book, nyxus);
ledger!(stable_book, hylix);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fault {
    None,
    Reversed,
    StaleIndex,
    RefusalWrite,
}

enum Route {
    Store,
    Rechain,
}

type Observation = (&'static str, Projection);

fn execute(before: Projection, action: Transfer, fault: Fault, route: Route) -> [Observation; 2] {
    let configs = [ChainConfig::of::<Transfers>(
        "tx",
        "transfers",
        Limits::default(),
    )];
    let arena = Arena::format(VecMemory::new(), cdk_rsx_engine_hylix::HYLIX_POLICY).unwrap();
    let actor = Store::default()
        .with_hylix(arena)
        .unwrap()
        .install(&KEY, |scope| {
            let root = scope.create(&KEY, ())?;
            let children = root.reference().children(scope, &KEY)?;
            children
                .history
                .attach(scope, memory::new(scope, &configs).unwrap())?;
            let (mut rows, mut members) = (nyxus::Map::new(), nyxus::Set::new());
            seed!(rows, members, before);
            children
                .heap
                .attach(scope, scope.create(&HEAP, (rows, members))?)?;
            let (mut rows, mut members) = (hylix::Map::new(), hylix::Set::new());
            seed!(rows, members, before);
            children
                .stable
                .attach(scope, stable::create(scope, &STABLE, (rows, members))?)?;
            Ok(root)
        })
        .unwrap();
    let (heap, disk, service) = actor
        .read(|scope, root| {
            let children = root.children(scope, &KEY)?;
            let history = children.history.reference(scope)?.unwrap();
            Ok((
                binding::Memory::bind(children.heap.reference(scope)?.unwrap(), &HEAP),
                stable::binding::Memory::bind(children.stable.reference(scope)?.unwrap(), &STABLE),
                Runtime::bind(scope, history, &configs).unwrap(),
            ))
        })
        .unwrap();

    let back = (action.1, action.0, action.2);
    let read = |expected: u64| {
        actor
            .read(|scope, _| {
                let stats = service.view(scope).stats(0).unwrap().unwrap();
                assert_eq!(
                    (stats.next_index, stats.local_records),
                    (expected, expected)
                );
                let history = service
                    .view(scope)
                    .get_blocks(
                        0,
                        &[TransactionRange {
                            start: 0,
                            length: 4,
                        }],
                        &ReadContext {
                            caller: configs[0].source,
                            now_ns: 0,
                        },
                    )
                    .unwrap()
                    .unwrap();
                assert_eq!(history.log_length, expected);
                assert_eq!(history.blocks.len() as u64, expected);
                for (id, saved) in history.blocks.into_iter().enumerate() {
                    let request = if id < 2 { action } else { back };
                    assert_eq!(saved.id, id as u64);
                    assert_eq!(
                        saved.block.into_original().unwrap().payload,
                        block::encode(&request).unwrap()
                    );
                }
                let h = heap.view(scope).read()?;
                let s = disk.view(scope).read()?;
                Ok((project!(h.0, h.1), project!(s.0, s.1)))
            })
            .unwrap()
    };
    let mut height = 0;
    macro_rules! send {
        ($owner:expr, $book:ident, $tx:expr) => {{
            actor
                .with(|scope, _| {
                    let view = $owner.view(scope);
                    if fault == Fault::RefusalWrite {
                        // A bypassing writer on a different row, invisible to a
                        // checker that observes only the two selected accounts.
                        view.write()?.0.insert(key(ACTORS[2]), 1);
                    }
                    let decide: fn(&_, &Transfer) -> Result<Plan, &'static str> =
                        if fault == Fault::Reversed {
                            $book::reversed
                        } else {
                            $book::decide
                        };
                    let apply: fn(&mut _, Plan) = if fault == Fault::StaleIndex {
                        $book::stale
                    } else {
                        $book::apply
                    };
                    let tree = reducer::pure(view, decide, apply);
                    if let Route::Store = route {
                        // The same domain logic runs on an independent unlogged
                        // installation. Its colocated history must stay empty.
                        return Ok(match reducer::dispatch(&$tx, &tree)? {
                            Ok(()) => "Sent",
                            Err(reason) => reason,
                        });
                    }
                    let reducer = recorded::<Transfers, _>(tree);
                    let result = service
                        .view(scope)
                        .dispatch::<Transfers, _>(&$tx, &reducer, 0, |_, _| Ok(()))
                        .unwrap();
                    Ok(match result {
                        Ok(block) => {
                            assert_eq!(block, height);
                            height += 1;
                            "Sent"
                        }
                        Err(DispatchError::App(reason)) => reason,
                        Err(other) => panic!("unexpected admission failure: {other:?}"),
                    })
                })
                .unwrap()
        }};
    }
    assert_eq!(read(height), (before, before));
    let heap_status = send!(heap, heap_book, action);
    let (heap_after, untouched) = read(height);
    assert_eq!(untouched, before);
    let stable_status = send!(disk, stable_book, action);
    let (unchanged, stable_after) = read(height);
    assert_eq!(unchanged, heap_after);
    assert_eq!(heap_status, stable_status);
    if fault == Fault::None && heap_status == "Sent" {
        // A second transition reads the modified trees in a new frame.
        // The inverse restores balances, but canonicalizes a stored zero.
        let mut restored = before;
        let dst = ACTORS.into_iter().find(|&i| key(i) == action.1).unwrap();
        if restored.rows[dst] == Some(0) {
            restored.rows[dst] = None;
        }
        assert_eq!(send!(heap, heap_book, back), "Sent");
        assert_eq!(read(height), (restored, stable_after));
        assert_eq!(send!(disk, stable_book, back), "Sent");
        assert_eq!(read(height), (restored, restored));
    }
    [(heap_status, heap_after), (stable_status, stable_after)]
}

fn seed_state(mut state: usize, busy: bool) -> Projection {
    let mut before = Projection::seed(0, busy);
    for i in ACTORS {
        before.rows[i] = VALUES[state % 4];
        before.members[i] = funded(before.rows[i]);
        state /= 4;
    }
    before
}

#[test]
fn transfer() {
    let out = std::path::PathBuf::from(std::env::var_os("OWNER_OBSERVATIONS").unwrap());
    let mut files = ["nyxus", "hylix"].map(|name| {
        std::io::BufWriter::new(
            std::fs::File::create(out.join(format!("{name}-ledger.txt"))).unwrap(),
        )
    });
    let mut run = |before: Projection, busy: bool, action: Transfer, fault: Fault| {
        let (src, dst, amount) = action;
        let recorded = execute(before, action, fault, Route::Rechain);
        let plain = execute(before, action, fault, Route::Store);
        assert_eq!(
            recorded, plain,
            "different outcomes for {action:?} {fault:?}"
        );
        for (file, (status, after)) in files.iter_mut().zip(recorded) {
            for i in 0..N {
                if !ACTORS.contains(&i) {
                    assert_eq!(
                        (after.rows[i], after.members[i]),
                        (before.rows[i], before.members[i])
                    );
                }
            }
            let rows = |p: Projection| ACTORS.map(|i| cell(p.rows[i])).join(" ");
            let members = ACTORS.map(|i| after.members[i].to_string()).join(" ");
            writeln!(
                file,
                "{fault:?} {busy} {} {src} {dst} {amount} {status} {} {members}",
                rows(before),
                rows(after)
            )
            .unwrap();
        }
    };
    for busy in [false, true] {
        for state in 0..4usize.pow(3) {
            for src in ACTORS.map(key) {
                for dst in ACTORS.map(key) {
                    for amount in [0, 1, u64::MAX - 1, u64::MAX] {
                        run(
                            seed_state(state, busy),
                            busy,
                            (src, dst, amount),
                            Fault::None,
                        );
                    }
                }
            }
        }
    }
    let [a, b, _] = ACTORS.map(key);
    // Equal balances let a reversed transfer conserve supply and still succeed.
    run(seed_state(10, true), true, (a, b, 1), Fault::Reversed);
    run(seed_state(2, true), true, (a, b, 1), Fault::StaleIndex);
    run(seed_state(2, true), true, (a, b, 0), Fault::RefusalWrite);
    for file in &mut files {
        file.flush().unwrap();
    }
}
