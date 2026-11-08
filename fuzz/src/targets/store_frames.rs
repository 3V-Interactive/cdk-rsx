//! Store's actual buffered Hylix records over a transparent real-Arena ledger.
//! Header selects the small Arena cache (see store_support). Each frame begins
//! with flags: low2 bits select 1..4 commands, bit6 read-only, bit7 returns a
//! business Err. Every command is [op, handle, key, value, extra]. op modulo9:
//! create/replace, repeated scalar edit, replace owned bytes, remove, temporary
//! dirty orphan, borrowed-alias checks, held-guard/cache growth, repeated reads,
//! field edit. Keys modulo8; live handles select creation-order retained rows.
//! Read-only frames interpret every command as repeated reads/alias checks.
//! No guard/ticket leaves its frame. Consuming failures are never injected.
use super::store_support::{Bytes, Ledger, index, pattern, quiescent, store};
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_hylix::{Block, Codec, HylixValue};
use cdk_rsx_store::{Access, Actor, ChildMap, Error, ModuleRef, Result, Scope, hylix};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

#[derive(Codec, HylixValue)]
struct Row {
    value: u64,
    bytes: Bytes,
}
#[cdk_rsx_store::memory(owner = crate::targets::store_frames, data = Row, hylix, key = ROW_KEY, sources = [include_str!("store_support.rs")])]
struct Memory;
cdk_rsx_store::module_children! { struct Children { rows: ChildMap<u8, Memory> } }
#[cdk_rsx_store::memory(owner = crate::targets::store_frames, data = (), children = Children, key = ROOT_KEY)]
struct Root;
struct Expected {
    reference: ModuleRef<Memory>,
    value: u64,
    bytes: Vec<u8>,
    owner: Block,
    record: Block,
    live: bool,
}
struct Model {
    rows: Vec<Expected>,
    keys: BTreeMap<u8, usize>,
}
impl Model {
    fn live(&self) -> Vec<usize> {
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| row.live.then_some(i))
            .collect()
    }
    fn create(
        &mut self,
        s: &Scope<'_>,
        root: ModuleRef<Root>,
        key: u8,
        value: u8,
        extra: u8,
        ledger: &RefCell<Ledger>,
        attach: bool,
    ) -> Result<usize> {
        let bytes = pattern(1 + extra as usize % 129, value);
        let owned = Bytes::new(&bytes)?;
        let owner = owned.0;
        let ticket = hylix::create(
            s,
            &ROW_KEY,
            Row {
                value: value as u64,
                bytes: owned,
            },
        )?;
        let record = ledger.borrow().last();
        let i = self.rows.len();
        self.rows.push(Expected {
            reference: ticket.reference(),
            value: value as u64,
            bytes,
            owner,
            record,
            live: attach,
        });
        if attach {
            let previous = root.children(s, &ROOT_KEY)?.rows.attach(s, key, ticket)?;
            let expected = self.keys.insert(key, i);
            assert_eq!(
                previous.as_ref().map(|r| r.reference().identity()),
                expected.map(|j| self.rows[j].reference.identity())
            );
            if let Some(j) = expected {
                self.rows[j].live = false;
            }
        } else {
            std::mem::forget(ticket);
        }
        Ok(i)
    }
    fn check(&self, root: ModuleRef<Root>, access: &impl Access, finalized: bool) -> Result<()> {
        let children = root.children(access, &ROOT_KEY)?;
        assert_eq!(
            children.rows.keys()?,
            self.keys.keys().copied().collect::<Vec<_>>()
        );
        for (key, i) in &self.keys {
            assert_eq!(
                children.rows.reference(access, key)?.unwrap().identity(),
                self.rows[*i].reference.identity()
            );
        }
        for row in &self.rows {
            if row.live {
                let actual = hylix::read(row.reference, access, &ROW_KEY)?;
                assert_eq!(actual.value, row.value);
                assert_eq!(actual.bytes.0, row.owner);
                assert_eq!(actual.bytes.value()?, row.bytes);
                // Field and binding projections read the same decoded record.
                let field = hylix::read_field(row.reference, access, &ROW_KEY, Row::FIELDS.value)?;
                assert_eq!(*field, row.value);
                let binding = hylix::binding::Memory::bind(row.reference, &ROW_KEY);
                let view = binding.view(access);
                assert_eq!(view.read()?.value, row.value);
                assert_eq!(*view.field(Row::FIELDS.value).read()?, row.value);
            } else if finalized {
                assert!(matches!(
                    hylix::read(row.reference, access, &ROW_KEY),
                    Err(Error::Stale)
                ));
            }
        }
        Ok(())
    }
    fn owners(&self) -> Vec<(Block, u64)> {
        self.rows
            .iter()
            .filter(|row| row.live)
            .flat_map(|row| {
                [
                    (row.record, Row::SIZE as u64),
                    (row.owner, row.bytes.len() as u64),
                ]
            })
            .collect()
    }
}
fn check(actor: &Actor<Root>, model: &Model, ledger: &RefCell<Ledger>) {
    ledger.borrow().check(&model.owners());
    let writes = ledger.borrow().total_writes();
    let before: Vec<_> = model
        .rows
        .iter()
        .map(|row| ledger.borrow().writes(row.record))
        .collect();
    actor.read(|s, root| model.check(root, s, true)).unwrap();
    ledger.borrow().closed();
    assert_eq!(
        ledger.borrow().total_writes(),
        writes,
        "queries never write provider bytes"
    );
    for (i, row) in model.rows.iter().enumerate() {
        assert_eq!(
            ledger.borrow().writes(row.record),
            before[i],
            "queries never publish records"
        );
    }
}

pub fn run(data: &[u8]) {
    quiescent();
    let mut input = Input::new(data);
    let (store, ledger): (_, Rc<RefCell<Ledger>>) = store(input.byte());
    let actor = store
        .install(&ROOT_KEY, |s| s.create(&ROOT_KEY, ()))
        .unwrap();
    let mut model = Model {
        rows: Vec::new(),
        keys: BTreeMap::new(),
    };
    let mut steps = 0;
    while steps < MAX_STEPS {
        let Some(flags) = input.next() else { break };
        let count = (1 + (flags & 3) as usize).min(MAX_STEPS - steps);
        let commands: Vec<_> = (0..count)
            .map(|_| {
                [
                    input.byte(),
                    input.byte(),
                    input.byte(),
                    input.byte(),
                    input.byte(),
                ]
            })
            .collect();
        steps += count;
        let before: Vec<_> = model
            .rows
            .iter()
            .map(|row| ledger.borrow().writes(row.record))
            .collect();
        let old_len = model.rows.len();
        let mut dirty = Vec::new();
        let finish_before = ledger.borrow().finishes;
        let result: Result<()> = if flags & 64 != 0 {
            actor.read(|s, root| {
                for command in &commands {
                    let live = model.live();
                    if let Some(j) = index(command[1], live.len()) {
                        let row = &model.rows[live[j]];
                        for _ in 0..1 + command[4] % 4 {
                            let a = hylix::read(row.reference, s, &ROW_KEY)?;
                            let b = hylix::read(row.reference, s, &ROW_KEY)?;
                            assert_eq!(a.value, row.value);
                            assert_eq!(b.bytes.value()?, row.bytes);
                        }
                    }
                }
                model.check(root, s, true)?;
                if flags & 128 != 0 {
                    Err(Error::WrongOwner)
                } else {
                    Ok(())
                }
            })
        } else {
            actor.with(|s, root| {
                for &[op, handle, key, value, extra] in &commands {
                    let live = model.live();
                    let selected = index(handle, live.len()).map(|j| live[j]);
                    match op % 9 {
                        0 if live.len() < 16 => {
                            model.create(s, root, key % 8, value, extra, &ledger, true)?;
                        }
                        1 | 8 => {
                            if let Some(i) = selected {
                                for _ in 0..1 + extra % 4 {
                                    if op % 9 == 8 {
                                        *hylix::write_field(
                                            model.rows[i].reference,
                                            s,
                                            &ROW_KEY,
                                            Row::FIELDS.value,
                                        )? = value as u64;
                                    } else {
                                        hylix::write(model.rows[i].reference, s, &ROW_KEY)?.value =
                                            value as u64;
                                    }
                                    model.rows[i].value = value as u64;
                                    dirty.push(i);
                                    assert_eq!(
                                        hylix::read(model.rows[i].reference, s, &ROW_KEY)?.value,
                                        value as u64
                                    );
                                }
                            }
                        }
                        2 => {
                            if let Some(i) = selected {
                                let bytes = pattern(1 + extra as usize % 129, value);
                                let replacement = Bytes::new(&bytes)?;
                                let owner = replacement.0;
                                let mut edit = hylix::write(model.rows[i].reference, s, &ROW_KEY)?;
                                let displaced = std::mem::replace(&mut edit.bytes, replacement);
                                drop(edit);
                                displaced.retire()?;
                                model.rows[i].owner = owner;
                                model.rows[i].bytes = bytes;
                                dirty.push(i);
                            }
                        }
                        3 => {
                            let old = root.children(s, &ROOT_KEY)?.rows.take(s, &(key % 8))?;
                            let expected = model.keys.remove(&(key % 8));
                            assert_eq!(
                                old.as_ref().map(|r| r.reference().identity()),
                                expected.map(|i| model.rows[i].reference.identity())
                            );
                            if let Some(i) = expected {
                                model.rows[i].live = false;
                            }
                        }
                        4 => {
                            let i = model.create(s, root, 0, value, extra, &ledger, false)?;
                            let bytes = pattern(1 + extra as usize % 129, value.wrapping_add(1));
                            let replacement = Bytes::new(&bytes)?;
                            let mut edit = hylix::write(model.rows[i].reference, s, &ROW_KEY)?;
                            edit.value = 1000 + value as u64;
                            let displaced = std::mem::replace(&mut edit.bytes, replacement);
                            drop(edit);
                            displaced.retire()?;
                            dirty.push(i);
                        }
                        5 => {
                            if let Some(i) = selected {
                                let reference = model.rows[i].reference;
                                let held = hylix::read(reference, s, &ROW_KEY)?;
                                assert!(matches!(
                                    hylix::write(reference, s, &ROW_KEY),
                                    Err(Error::Borrowed)
                                ));
                                assert_eq!(held.value, model.rows[i].value);
                                drop(held);
                                let edit = hylix::write(reference, s, &ROW_KEY)?;
                                dirty.push(i);
                                assert!(matches!(
                                    hylix::read(reference, s, &ROW_KEY),
                                    Err(Error::Borrowed)
                                ));
                                assert!(matches!(
                                    hylix::write_field(reference, s, &ROW_KEY, Row::FIELDS.value),
                                    Err(Error::Borrowed)
                                ));
                                drop(edit);
                            }
                        }
                        6 => {
                            if let Some(i) = selected {
                                let held = hylix::read(model.rows[i].reference, s, &ROW_KEY)?;
                                for n in 0..1 + extra % 5 {
                                    let orphan = hylix::create(
                                        s,
                                        &ROW_KEY,
                                        Row {
                                            value: n as u64,
                                            bytes: Bytes::new(&[value, n])?,
                                        },
                                    )?;
                                    hylix::write(orphan.reference(), s, &ROW_KEY)?.value += 1;
                                }
                                assert_eq!(held.value, model.rows[i].value);
                                assert_eq!(held.bytes.value()?, model.rows[i].bytes);
                            }
                        }
                        7 => {
                            if let Some(i) = selected {
                                for _ in 0..1 + extra % 4 {
                                    assert_eq!(
                                        hylix::read(model.rows[i].reference, s, &ROW_KEY)?
                                            .bytes
                                            .value()?,
                                        model.rows[i].bytes
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                    model.check(root, s, false)?;
                }
                // Record writes wait until finish; creations alone encode once.
                for (i, row) in model.rows.iter().enumerate() {
                    assert_eq!(
                        ledger.borrow().writes(row.record),
                        if i < old_len { before[i] } else { 1 }
                    );
                }
                if flags & 128 != 0 {
                    Err(Error::WrongOwner)
                } else {
                    Ok(())
                }
            })
        };
        assert_eq!(
            result,
            if flags & 128 != 0 {
                Err(Error::WrongOwner)
            } else {
                Ok(())
            }
        );
        assert_eq!(
            ledger.borrow().finishes,
            finish_before + usize::from(flags & 64 == 0)
        );
        for (i, row) in model.rows.iter().enumerate() {
            let initial = if i < old_len { before[i] } else { 1 };
            assert_eq!(
                ledger.borrow().writes(row.record),
                initial + usize::from(row.live && dirty.contains(&i)),
                "one publication per surviving dirty record"
            );
        }
        check(&actor, &model, &ledger);
    }
    while let Some((&key, &i)) = model.keys.first_key_value() {
        actor
            .with(|s, root| {
                root.children(s, &ROOT_KEY)?.rows.take(s, &key)?;
                Ok(())
            })
            .unwrap();
        model.keys.remove(&key);
        model.rows[i].live = false;
        check(&actor, &model, &ledger);
    }
    drop(actor);
    drop(store);
    ledger.borrow().check(&[]);
    quiescent();
}
