//! Actual native Store ownership graph. Each fixed 5-byte command is
//! [op, parent, key, other, value]; (op&127) modulo10 selects create-in-map, create-in-
//! slot, move-map, move-slot, clear-map(limit=other%5), clear-slot, edit,
//! orphan/forget-ticket, rejected ancestor cycle, or frame/binding checks.
//! Handles select the model's currently live creation-order nodes. Keys are
//! modulo8. Every command completes one synchronous frame; bit7 returns an
//! ordinary business Err after its changes. No terminal failure is caught.
use super::store_support::quiescent;
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_store::{
    Access, Actor, ChildMap, ChildSlot, Error, Identity, ModuleRef, Result, Store,
};
use std::{cell::RefCell, collections::BTreeMap};

thread_local! { static DROPS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) }; }
// Pointer-free retained data. The native-only observer detects premature,
// missing and duplicate typed destruction independently of directory liveness.
#[derive(cdk_rsx_store::NyxusData)]
struct Data {
    serial: u64,
    value: u64,
}
impl Drop for Data {
    fn drop(&mut self) {
        DROPS.with(|drops| drops.borrow_mut().push(self.serial));
    }
}

cdk_rsx_store::module_children! { struct Children { map: ChildMap<u8, Memory>, slot: ChildSlot<Memory> } }
#[cdk_rsx_store::memory(owner = crate::targets::store_tree, data = Data, children = Children)]
struct Memory;
const MAX_LIVE: usize = 16;
struct Node {
    reference: ModuleRef<Memory>,
    value: u64,
    live: bool,
    map: BTreeMap<u8, usize>,
    slot: Option<usize>,
}
struct Model {
    nodes: Vec<Node>,
}
impl Model {
    fn live(&self) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| n.live.then_some(i))
            .collect()
    }
    fn retire(&mut self, i: usize) {
        assert!(i != 0 && self.nodes[i].live);
        let children: Vec<_> = self.nodes[i]
            .map
            .values()
            .copied()
            .chain(self.nodes[i].slot)
            .collect();
        self.nodes[i].live = false;
        for child in children {
            self.retire(child);
        }
    }
    fn add(&mut self, reference: ModuleRef<Memory>, value: u64) -> usize {
        assert!(
            self.nodes
                .iter()
                .all(|node| node.reference.identity() != reference.identity())
        );
        let i = self.nodes.len();
        self.nodes.push(Node {
            reference,
            value,
            live: true,
            map: BTreeMap::new(),
            slot: None,
        });
        i
    }
    fn descendant(&self, ancestor: usize, candidate: usize) -> bool {
        ancestor == candidate
            || self.nodes[ancestor]
                .map
                .values()
                .copied()
                .chain(self.nodes[ancestor].slot)
                .any(|child| self.descendant(child, candidate))
    }
    fn check(&self, access: &impl Access) -> Result<()> {
        let mut owners = vec![0; self.nodes.len()];
        owners[0] = 1;
        for (i, node) in self.nodes.iter().enumerate().filter(|(_, node)| node.live) {
            let data = node.reference.read(access, &KEY)?;
            assert_eq!((data.serial, data.value), (i as u64, node.value));
            drop(data);
            let children = node.reference.children(access, &KEY)?;
            assert_eq!(
                children.map.keys()?,
                node.map.keys().copied().collect::<Vec<_>>()
            );
            assert_eq!(children.map.len(), node.map.len());
            for key in 0..8 {
                let actual = children.map.reference(access, &key)?.map(|r| r.identity());
                assert_eq!(
                    actual,
                    node.map
                        .get(&key)
                        .map(|i| self.nodes[*i].reference.identity())
                );
            }
            assert_eq!(
                children.slot.reference(access)?.map(|r| r.identity()),
                node.slot.map(|i| self.nodes[i].reference.identity())
            );
            for child in node.map.values().copied().chain(node.slot) {
                assert!(self.nodes[child].live);
                owners[child] += 1;
            }
        }
        for (i, node) in self.nodes.iter().enumerate() {
            if node.live {
                assert_eq!(owners[i], 1, "exactly one owning attachment/root");
            } else {
                assert!(matches!(
                    node.reference.read(access, &KEY),
                    Err(Error::Stale)
                ));
            }
        }
        DROPS.with(|drops| {
            let mut actual = drops.borrow().clone();
            actual.sort_unstable();
            let expected: Vec<_> = self
                .nodes
                .iter()
                .enumerate()
                .filter_map(|(i, node)| (!node.live).then_some(i as u64))
                .collect();
            assert_eq!(actual, expected, "exact typed retirement");
        });
        Ok(())
    }
}
fn check_foreign(actor: &Actor<Memory>) {
    actor
        .read(|s, root| {
            let data = root.read(s, &KEY)?;
            assert_eq!((data.serial, data.value), (u64::MAX, 123));
            let children = root.children(s, &KEY)?;
            assert!(children.map.keys()?.is_empty());
            assert!(children.slot.reference(s)?.is_none());
            Ok(())
        })
        .unwrap();
}
fn check(actor: &Actor<Memory>, model: &Model, foreign: &Actor<Memory>) {
    actor.read(|s, _| model.check(s)).unwrap();
    check_foreign(foreign);
}

pub fn run(data: &[u8]) {
    quiescent();
    DROPS.with(|drops| assert!(drops.borrow().is_empty()));
    let store = Store::default();
    let actor = store
        .install(&KEY, |s| {
            s.create(
                &KEY,
                Data {
                    serial: 0,
                    value: 0,
                },
            )
        })
        .unwrap();
    let foreign_store = Store::default();
    let foreign = foreign_store
        .install(&KEY, |s| {
            s.create(
                &KEY,
                Data {
                    serial: u64::MAX,
                    value: 123,
                },
            )
        })
        .unwrap();
    let root_id: Identity = actor.root().identity();
    let mut model = Model { nodes: Vec::new() };
    model.add(actor.root(), 0);
    let mut input = Input::new(data);
    for _ in 0..MAX_STEPS {
        let Some(raw) = input.next() else { break };
        let parent = input.byte();
        let key = input.byte() % 8;
        let other = input.byte();
        let value = input.byte();
        let live = model.live();
        let p = live[parent as usize % live.len()];
        let q = live[other as usize % live.len()];
        let mut retired = Vec::new();
        let result: Result<()> = actor.with(|scope, _| {
            let parent = model.nodes[p].reference;
            let other_ref = model.nodes[q].reference;
            match (raw & 127) % 10 {
                0 | 1 if live.len() < MAX_LIVE => {
                    let ticket = scope.create(
                        &KEY,
                        Data {
                            serial: model.nodes.len() as u64,
                            value: value as u64,
                        },
                    )?;
                    let i = model.add(ticket.reference(), value as u64);
                    let children = parent.children(scope, &KEY)?;
                    if (raw & 127) % 10 == 0 {
                        let old = children.map.attach(scope, key, ticket)?;
                        let expected = model.nodes[p].map.insert(key, i);
                        assert_eq!(
                            old.as_ref().map(|r| r.reference().identity()),
                            expected.map(|j| model.nodes[j].reference.identity())
                        );
                        retired.extend(expected);
                    } else {
                        let old = children.slot.attach(scope, ticket)?;
                        let expected = model.nodes[p].slot.replace(i);
                        assert_eq!(
                            old.as_ref().map(|r| r.reference().identity()),
                            expected.map(|j| model.nodes[j].reference.identity())
                        );
                        retired.extend(expected);
                    }
                }
                2 | 3 => {
                    let source = model.nodes[p].map.get(&key).copied();
                    if let Some(child) = source {
                        if !model.descendant(child, q) {
                            let ticket = parent
                                .children(scope, &KEY)?
                                .map
                                .take(scope, &key)?
                                .unwrap();
                            assert_eq!(
                                ticket.reference().identity(),
                                model.nodes[child].reference.identity()
                            );
                            model.nodes[p].map.remove(&key);
                            let children = other_ref.children(scope, &KEY)?;
                            if (raw & 127) % 10 == 2 {
                                let target_key = value % 8;
                                let old = children.map.attach(scope, target_key, ticket)?;
                                let expected = model.nodes[q].map.insert(target_key, child);
                                assert_eq!(
                                    old.as_ref().map(|r| r.reference().identity()),
                                    expected.map(|j| model.nodes[j].reference.identity())
                                );
                                retired.extend(expected);
                            } else {
                                let old = children.slot.attach(scope, ticket)?;
                                let expected = model.nodes[q].slot.replace(child);
                                assert_eq!(
                                    old.as_ref().map(|r| r.reference().identity()),
                                    expected.map(|j| model.nodes[j].reference.identity())
                                );
                                retired.extend(expected);
                            }
                        }
                    }
                }
                4 => {
                    let limit = other as usize % 5;
                    let removed: Vec<_> = model.nodes[p]
                        .map
                        .iter()
                        .take(limit)
                        .map(|(k, i)| (*k, *i))
                        .collect();
                    let held = removed
                        .first()
                        .map(|(_, i)| model.nodes[*i].reference.read(scope, &KEY).unwrap());
                    assert_eq!(
                        parent.children(scope, &KEY)?.map.clear(scope, limit)?,
                        removed.len()
                    );
                    if let Some(held) = held {
                        assert_eq!(held.value, model.nodes[removed[0].1].value);
                    }
                    for (key, i) in removed {
                        model.nodes[p].map.remove(&key);
                        retired.push(i);
                    }
                }
                5 => {
                    parent.children(scope, &KEY)?.slot.clear(scope)?;
                    retired.extend(model.nodes[p].slot.take());
                }
                6 => {
                    parent.write(scope, &KEY)?.value = value as u64;
                    model.nodes[p].value = value as u64;
                }
                7 => {
                    if live.len() < MAX_LIVE {
                        let ticket = scope.create(
                            &KEY,
                            Data {
                                serial: model.nodes.len() as u64,
                                value: value as u64,
                            },
                        )?;
                        let i = model.add(ticket.reference(), value as u64);
                        assert_eq!(ticket.reference().read(scope, &KEY)?.value, value as u64);
                        if other & 1 != 0 {
                            std::mem::forget(ticket);
                        }
                        retired.push(i);
                    }
                }
                8 => {
                    if let Some(child) = model.nodes[p].map.get(&key).copied() {
                        let descendant = live
                            .iter()
                            .copied()
                            .filter(|i| model.descendant(child, *i))
                            .last()
                            .unwrap();
                        let ticket = parent
                            .children(scope, &KEY)?
                            .map
                            .take(scope, &key)?
                            .unwrap();
                        model.nodes[p].map.remove(&key);
                        assert!(matches!(
                            model.nodes[descendant]
                                .reference
                                .children(scope, &KEY)?
                                .slot
                                .attach(scope, ticket),
                            Err(Error::Cycle)
                        ));
                        retired.push(child);
                    }
                }
                9 => {
                    let a = parent.read(scope, &KEY)?;
                    assert!(matches!(parent.write(scope, &KEY), Err(Error::Borrowed)));
                    assert_eq!(a.value, model.nodes[p].value);
                    drop(a);
                    let w = parent.write(scope, &KEY)?;
                    assert!(matches!(parent.read(scope, &KEY), Err(Error::Borrowed)));
                    drop(w);
                    assert_eq!(store.with(|_| Ok(())), Err(Error::ActiveScope));
                    assert_eq!(foreign_store.read(|_| Ok(())), Err(Error::ActiveScope));
                    assert!(matches!(
                        foreign.root().read(scope, &KEY),
                        Err(Error::WrongNamespace)
                    ));
                }
                _ => {}
            }
            if raw & 128 != 0 {
                Err(Error::WrongOwner)
            } else {
                Ok(())
            }
        });
        assert_eq!(
            result,
            if raw & 128 != 0 {
                Err(Error::WrongOwner)
            } else {
                Ok(())
            }
        );
        for i in retired {
            model.retire(i);
        }
        assert_eq!(actor.root().identity(), root_id);
        check(&actor, &model, &foreign);
    }
    // Retire one model leaf per frame. A release must preserve every remaining
    // nested owner, including the independent Store, before any later cleanup.
    while model.live().len() > 1 {
        let leaf = model
            .live()
            .into_iter()
            .rev()
            .find(|&i| i != 0 && model.nodes[i].map.is_empty() && model.nodes[i].slot.is_none())
            .expect("finite ownership tree has a non-root leaf");
        let (parent, key) = model
            .live()
            .into_iter()
            .find_map(|p| {
                model.nodes[p]
                    .map
                    .iter()
                    .find(|(_, child)| **child == leaf)
                    .map(|(&key, _)| (p, Some(key)))
                    .or_else(|| (model.nodes[p].slot == Some(leaf)).then_some((p, None)))
            })
            .expect("every non-root owner has one attachment");
        actor
            .with(|s, _| {
                let children = model.nodes[parent].reference.children(s, &KEY)?;
                if let Some(key) = key {
                    let ticket = children.map.take(s, &key)?.unwrap();
                    assert_eq!(
                        ticket.reference().identity(),
                        model.nodes[leaf].reference.identity()
                    );
                } else {
                    let ticket = children.slot.take(s)?.unwrap();
                    assert_eq!(
                        ticket.reference().identity(),
                        model.nodes[leaf].reference.identity()
                    );
                }
                Ok(())
            })
            .unwrap();
        if let Some(key) = key {
            model.nodes[parent].map.remove(&key);
        } else {
            model.nodes[parent].slot = None;
        }
        model.retire(leaf);
        check(&actor, &model, &foreign);
    }
    drop(actor);
    let reopened = store.open(&KEY).unwrap();
    check(&reopened, &model, &foreign);
    drop(reopened);
    drop(store);
    check_foreign(&foreign);
    drop(foreign);
    drop(foreign_store);
    DROPS.with(|drops| {
        let mut actual = std::mem::take(&mut *drops.borrow_mut());
        actual.sort_unstable();
        let mut expected: Vec<_> = (0..model.nodes.len() as u64).collect();
        expected.push(u64::MAX);
        assert_eq!(actual, expected, "complete native owner cleanup");
    });
    quiescent();
}
