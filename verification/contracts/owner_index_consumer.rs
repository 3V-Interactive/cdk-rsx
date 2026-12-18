//! Observe fresh, unlogged Store dispatches through the caller's locked SDK.
//! The checker independently enumerates every input and feeds both projections
//! and the actual reply to the shared SMT transition. No proof code in the app.
use cdk_rsx_collections::nyxus::{Map, Set};
use cdk_rsx_store::{
    Result, Store,
    binding::Memory,
    reducer::{dispatch, pure},
};
use std::io::{BufWriter, Write};

type Balances = Map<u64, u64>;
type Index = Set<u64>;

#[cdk_rsx_store::memory(owner = crate, data = Balances, key = ROWS)]
struct Rows;
#[cdk_rsx_store::memory(owner = crate, data = Index, key = MARKS)]
struct Marks;
cdk_rsx_store::module_memory! {
    owner = crate, data = bool, dependencies = [];
    struct Gate;
    struct Children { rows: Rows, marks: Marks }
}

const KEYS: [u64; 2] = [0, u64::MAX];
const VALUES: [Option<u64>; 4] = [None, Some(0), Some(1), Some(u64::MAX)];

struct Change {
    key: u64,
    amount: u64,
    expected: Option<u64>,
    indexed: bool,
}

fn membership(marks: &mut Index, (key, active): (u64, bool)) {
    if active {
        marks.insert(key);
    } else {
        marks.remove(&key);
    }
}

fn snapshot(rows: &Balances, marks: &Index) -> String {
    let values = KEYS.map(|k| rows.get(&k).copied());
    let bits = KEYS.map(|k| marks.contains(&k));
    // The logical projection has exactly two possible keys. Reject extra rows.
    assert_eq!(rows.len(), values.iter().flatten().count());
    assert_eq!(marks.len(), bits.iter().filter(|&&b| b).count());
    format!(
        "{} {} {} {}",
        slot(values[0]),
        slot(values[1]),
        bits[0],
        bits[1]
    )
}

fn slot(row: Option<u64>) -> String {
    row.map_or_else(|| "-".into(), |v| v.to_string())
}

fn observe(
    output: &mut impl Write,
    seed: [Option<u64>; 2],
    gate: bool,
    action: Change,
    control: &str,
) -> Result<()> {
    let actor = Store::default().install(&KEY, |s| {
        let root = s.create(&KEY, gate)?;
        let kids = root.reference().children(s, &KEY)?;
        let mut rows = Balances::default();
        let mut marks = Index::default();
        for (key, amount) in KEYS.into_iter().zip(seed) {
            if let Some(value) = amount {
                rows.insert(key, value);
                membership(&mut marks, (key, value > 0));
            }
        }
        kids.rows.attach(s, s.create(&ROWS, rows)?)?;
        kids.marks.attach(s, s.create(&MARKS, marks)?)?;
        Ok(root)
    })?;
    actor.with(|s, root| {
        let kids = root.children(s, &KEY)?;
        let parent = Memory::bind(root, &KEY);
        let rows = Memory::bind(kids.rows.reference(s)?.unwrap(), &ROWS);
        let marks = Memory::bind(kids.marks.reference(s)?.unwrap(), &MARKS);
        let (parent, rows, marks) = (parent.view(s), rows.view(s), marks.view(s));
        let before = snapshot(&*rows.read()?, &*marks.read()?);
        assert_eq!(*parent.read()?, gate);
        let children = (
            pure(
                rows,
                |m, a: &Change| {
                    (m.get(&a.key).copied() == a.expected)
                        .then_some((a.key, a.amount))
                        .ok_or(2u8)
                },
                |m, (k, v)| {
                    m.insert(k, v);
                },
            ),
            pure(
                marks,
                |m, a: &Change| {
                    (m.contains(&a.key) == a.indexed)
                        .then_some((a.key, a.amount > 0))
                        .ok_or(3u8)
                },
                if control == "stale-index" {
                    |_, _| {}
                } else {
                    membership
                },
            ),
        );
        let tree = (
            pure(
                parent,
                |b, _: &Change| b.then_some(()).ok_or(1u8),
                |_, _| {},
            ),
            &children,
        );
        let reason = dispatch(&action, &tree)?.err().unwrap_or(0);
        // Negative control: mistakenly persist a prepared plan after late refusal.
        if control == "leaked-plan" {
            rows.write()?.insert(action.key, action.amount);
        }
        assert_eq!(*parent.read()?, gate);
        let after = snapshot(&*rows.read()?, &*marks.read()?);
        writeln!(
            output,
            "{control} {before} {gate} {} {} {} {} {reason} {after}",
            action.key,
            action.amount,
            slot(action.expected),
            action.indexed
        )
        .unwrap();
        Ok(())
    })
}

#[test]
fn nested_private_index() -> Result<()> {
    let mut output = BufWriter::new(std::fs::File::create_new("observations.txt").unwrap());
    for x in VALUES {
        for y in VALUES {
            for gate in [false, true] {
                for key in KEYS {
                    for amount in [0, 1, u64::MAX] {
                        for expected in VALUES {
                            for indexed in [false, true] {
                                observe(
                                    &mut output,
                                    [x, y],
                                    gate,
                                    Change {
                                        key,
                                        amount,
                                        expected,
                                        indexed,
                                    },
                                    "check",
                                )?;
                            }
                        }
                    }
                }
            }
        }
    }
    for (name, indexed) in [("stale-index", true), ("leaked-plan", false)] {
        observe(
            &mut output,
            [Some(1), None],
            true,
            Change {
                key: 0,
                amount: 0,
                expected: Some(1),
                indexed,
            },
            name,
        )?;
    }
    output.flush().unwrap();
    Ok(())
}
