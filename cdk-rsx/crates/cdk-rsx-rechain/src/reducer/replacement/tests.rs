use super::*;
use crate::{
    ChainConfig, DispatchError, LibraryError, Limits, ReadContext, RecordContext, RecordedPayload,
    Runtime, TransactionRange, block, memory,
};
use cdk_rsx_collections::nyxus::Map;
use cdk_rsx_store::{Actor, Store, binding::Memory};
use std::rc::Rc;

#[cdk_rsx_store::memory(
    owner = crate::reducer::replacement::tests,
    data = (Map<u8, u64>, u64),
    key = TABLE_KEY
)]
struct Table;

cdk_rsx_store::module_memory! {
    owner = crate::reducer::replacement::tests,
    data = u64,
    dependencies = [];
    struct Owner;
    struct Children {
        history: memory::Memory,
        accounts: Table,
    }
}

#[derive(serde::Serialize)]
struct Transfer(u8, u8, u64);

struct Transfers;
impl Chain for Transfers {
    const ID: u8 = 0;
    type Action = Transfer;

    fn record(tx: &Transfer, _: &RecordContext, _: &[u8]) -> Decision<RecordedPayload, String> {
        if tx.2 == 13 {
            return Err("unrecordable".into());
        }
        block::encode(tx).map(RecordedPayload::new)
    }
}

fn fixture(max_local_records: u64) -> (Actor<Owner>, Rc<Runtime>) {
    let configs = [ChainConfig::of::<Transfers>(
        "tx",
        "transfers",
        Limits {
            max_local_records,
            ..Limits::default()
        },
    )];
    let actor = Store::default()
        .install(&KEY, |scope| {
            let owner = scope.create(&KEY, 5)?;
            let children = owner.reference().children(scope, &KEY)?;
            children
                .history
                .attach(scope, memory::new(scope, &configs).unwrap())?;
            let rows = [(9, 15), (4, 17)].into_iter().collect();
            children
                .accounts
                .attach(scope, scope.create(&TABLE_KEY, (rows, 3))?)?;
            Ok(owner)
        })
        .unwrap();
    let runtime = actor
        .read(|scope, root| {
            let history = root
                .children(scope, &KEY)?
                .history
                .reference(scope)?
                .unwrap();
            Ok(Runtime::bind(scope, history, &configs).unwrap())
        })
        .unwrap();
    (actor, runtime)
}

fn add(value: u64, tx: &Transfer) -> Decision<u64, &'static str> {
    if tx.0 == tx.1 {
        return Err("same account");
    }
    value.checked_add(tx.2).ok_or("overflow")
}

#[test]
fn replacement_dispatch_preserves_rejections_and_records_exact_action() {
    let (actor, service) = fixture(1);
    let send = |tx: &Transfer, delivery: bool| {
        let mut observed = None;
        let result = actor
            .with(|scope, root| {
                let owner = Memory::bind(root, &KEY);
                let reducer = pure::<Transfers, _, _, _>(owner.view(scope), |_| Ok(Value), add);
                Ok(service
                    .view(scope)
                    .dispatch::<Transfers, _>(tx, &reducer, 0, |_, id| {
                        assert!(observed.is_none());
                        observed = Some((id, *root.read(scope, &KEY)?));
                        Ok(())
                    })
                    .unwrap())
            })
            .unwrap();
        assert_eq!(observed, delivery.then_some((0, 12)));
        result
    };
    let check = |expected, height| {
        actor
            .read(|scope, root| {
                assert_eq!(*root.read(scope, &KEY)?, expected);
                let stats = service.view(scope).stats(0).unwrap().unwrap();
                assert_eq!((stats.next_index, stats.local_records), (height, height));
                Ok(())
            })
            .unwrap();
    };
    assert_eq!(
        send(&Transfer(2, 2, 9), false),
        Err(DispatchError::App("same account"))
    );
    check(5, 0);
    assert_eq!(
        send(&Transfer(2, 3, 13), false),
        Err(DispatchError::Rechain(LibraryError::RecordTransformFailed(
            "unrecordable".into()
        )))
    );
    check(5, 0);
    let action = Transfer(2, 3, 7);
    assert_eq!(send(&action, true), Ok(0));
    check(12, 1);
    assert_eq!(
        send(&Transfer(3, 4, 8), false),
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    );
    check(12, 1);
    actor
        .read(|scope, root| {
            let owner = Memory::bind(root, &KEY);
            let query = pure::<Transfers, _, _, _>(owner.view(scope), |_| Ok(Value), add);
            assert!(query.prepare(&action).unwrap().is_ok());
            let blocks = service
                .view(scope)
                .get_blocks(
                    Transfers::ID,
                    &[TransactionRange {
                        start: 0,
                        length: 10,
                    }],
                    &ReadContext {
                        caller: cdk_rsx::Principal::anonymous(),
                        now_ns: 0,
                    },
                )
                .unwrap()
                .unwrap()
                .blocks;
            assert_eq!(blocks.len(), 1);
            let saved = blocks
                .into_iter()
                .next()
                .unwrap()
                .block
                .into_original()
                .unwrap();
            assert_eq!(saved.payload, block::encode(&action).unwrap());
            Ok(())
        })
        .unwrap();
    check(12, 1);
}

#[test]
fn replacement_blocks_interference_and_rejects_wrong_chain() {
    let (actor, _) = fixture(1);
    actor
        .with(|scope, root| {
            let owner = Memory::bind(root, &KEY);
            let reducer = pure::<Transfers, _, _, _>(owner.view(scope), |_| Ok(Value), add);
            let prepare = || reducer.prepare(&Transfer(2, 3, 7)).unwrap().unwrap();
            assert!(matches!(
                reducer.commit(prepare(), 0, &CommitToken { chain: 1 }),
                Err(Error::Corrupt("wrong chain for Rechain replacement"))
            ));
            assert_eq!(*root.read(scope, &KEY)?, 5);
            let prepared = prepare();
            assert!(matches!(
                root.write(scope, &KEY),
                Err(cdk_rsx_store::Error::Borrowed)
            ));
            assert_eq!(*root.read(scope, &KEY)?, 5);
            drop(prepared);
            *root.write(scope, &KEY)? = 19;
            assert_eq!(*root.read(scope, &KEY)?, 19);
            Ok(())
        })
        .unwrap();
}

#[test]
fn pair_dispatch_checks_keys_rows_summary_and_neighbors() {
    let (actor, service) = fixture(2);
    let table = actor
        .read(|scope, root| {
            let accounts = root
                .children(scope, &KEY)?
                .accounts
                .reference(scope)?
                .unwrap();
            Ok(Memory::bind(accounts, &TABLE_KEY))
        })
        .unwrap();
    let tx = Transfer(9, 2, 9);
    let select = |tx: &Transfer| {
        Keys::new([tx.0, tx.1])
            .map(|keys| (keys, Value))
            .ok_or("same account")
    };
    assert_eq!(select(&tx).unwrap().0.into_keys(), [9, 2]);
    actor
        .with(|scope, _| {
            let memory = table.view(scope);
            let reducer = pure::<Transfers, _, _, _>(memory, select, |([from, to], count), tx| {
                let debit = from
                    .unwrap_or_default()
                    .checked_sub(tx.2)
                    .ok_or("insufficient")?;
                let credit = to.unwrap_or_default().checked_add(tx.2).ok_or("overflow")?;
                Ok(([(debit > 0).then_some(debit), Some(credit)], count + 1))
            });
            let dispatch = |tx: &Transfer| {
                service
                    .view(scope)
                    .dispatch::<Transfers, _>(tx, &reducer, 0, |_, _| Ok(()))
                    .unwrap()
            };
            for (request, reason) in [
                (Transfer(9, 9, 1), "same account"),
                (Transfer(9, 2, 16), "insufficient"),
            ] {
                assert_eq!(dispatch(&request), Err(DispatchError::App(reason)));
                assert_eq!(
                    *memory.read()?,
                    ([(4, 17), (9, 15)].into_iter().collect(), 3)
                );
                assert_eq!(service.view(scope).stats(0).unwrap().unwrap().next_index, 0);
            }
            assert_eq!(dispatch(&Transfer(9, 2, 6)), Ok(0));
            assert_eq!(
                *memory.read()?,
                ([(2, 6), (4, 17), (9, 9)].into_iter().collect(), 4)
            );
            assert_eq!(dispatch(&tx), Ok(1));
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            assert_eq!(
                *table.view(scope).read()?,
                ([(2, 15), (4, 17)].into_iter().collect(), 5)
            );
            assert_eq!(service.view(scope).stats(0).unwrap().unwrap().next_index, 2);
            Ok(())
        })
        .unwrap();

    actor
        .with(|scope, _| {
            let memory = table.view(scope);
            let reducer = pure::<Transfers, _, _, _>(
                memory,
                |tx| Keys::new([tx.0, tx.1]).map(|keys| (keys, Value)).ok_or(()),
                |_, _| Ok(([None, None], 0)),
            );
            let prepare = || reducer.prepare(&tx).unwrap().unwrap();
            let prepared = prepare();
            assert!(matches!(
                memory.write(),
                Err(cdk_rsx_store::Error::Borrowed)
            ));
            let collision = prepare();
            assert!(
                reducer
                    .commit(prepared, 0, &CommitToken { chain: 0 })
                    .is_err()
            );
            assert_eq!(
                *memory.read()?,
                ([(2, 15), (4, 17)].into_iter().collect(), 5)
            );
            drop(collision);
            memory.write()?.1 = 6;
            assert_eq!(memory.read()?.1, 6);
            Ok(())
        })
        .unwrap();
}

// An app-defined selection can use a domain-specific representation. Here
// one row is visible, the summary and all other keys are outside the write set.
struct Balance(u8);

impl Projection<(Map<u8, u64>, u64)> for Balance {
    type State = Option<u64>;
    fn snapshot(&self, data: &(Map<u8, u64>, u64)) -> Self::State {
        data.0.get(&self.0).copied()
    }
    fn apply(&self, data: &mut (Map<u8, u64>, u64), _: Self::State, after: Self::State) {
        data.0
            .insert(self.0, after.expect("balance must be present"));
    }
}

#[test]
fn pure_dispatch_combines_custom_and_builtin_owners() {
    let (actor, service) = fixture(2);
    actor
        .with(|scope, root| {
            let owner = Memory::bind(root, &KEY);
            let table = Memory::bind(
                root.children(scope, &KEY)?
                    .accounts
                    .reference(scope)?
                    .unwrap(),
                &TABLE_KEY,
            );
            let memory = table.view(scope);
            let reducers = (
                pure::<Transfers, _, _, _>(owner.view(scope), |_| Ok(Value), add),
                pure::<Transfers, _, _, _>(
                    memory,
                    |tx| Ok(Balance(tx.0)),
                    |before, tx| {
                        let current = before.ok_or("absent")?;
                        Ok(Some(current.checked_sub(tx.2).ok_or("insufficient")?))
                    },
                ),
            );
            let send = |tx| {
                service
                    .view(scope)
                    .dispatch::<Transfers, _>(&tx, &reducers, 0, |_, _| Ok(()))
                    .unwrap()
            };
            assert_eq!(send(Transfer(2, 4, 1)), Err(DispatchError::App("absent")));
            assert_eq!(
                send(Transfer(9, 4, 16)),
                Err(DispatchError::App("insufficient"))
            );
            assert_eq!(*root.read(scope, &KEY)?, 5);
            assert_eq!(
                *memory.read()?,
                ([(4, 17), (9, 15)].into_iter().collect(), 3)
            );
            assert_eq!(send(Transfer(9, 4, 3)), Ok(0));
            assert_eq!(*root.read(scope, &KEY)?, 8);
            assert_eq!(
                *memory.read()?,
                ([(4, 17), (9, 12)].into_iter().collect(), 3)
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn sparse_projection_keeps_absence_distinct_from_zero_and_skips_unrelated_fields() {
    use cdk_rsx_collections::nyxus::Set;
    assert!(Keys::new([2, 9, 2]).is_none());
    let keys = Keys::new([9, 2, 4]).unwrap();
    let projection = (keys, keys, Skip);
    let mut data: (Map<i32, u64>, Set<i32>, Vec<u8>) = (
        [(9, 0), (4, 1), (8, 99)].into_iter().collect(),
        [4, 8].into_iter().collect(),
        vec![7],
    );
    let before = projection.snapshot(&data);
    assert_eq!(before, ([Some(0), None, Some(1)], [false, false, true], ()));
    let after = ([Some(0), Some(1), None], [false, true, false], ());
    projection.apply(&mut data, before, after);
    assert_eq!(projection.snapshot(&data), after);
    assert_eq!(data.0, [(9, 0), (2, 1), (8, 99)].into_iter().collect());
    assert_eq!(data.1, [2, 8].into_iter().collect());
    assert_eq!(data.2, [7]);
}
