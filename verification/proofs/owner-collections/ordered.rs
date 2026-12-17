//! One book side per owner. Report the full range and its head separately,
//! then pop each tree's first entry and report its complete remaining contents.
use super::{Arena, CONTRACT, VecMemory, hylix, nyxus, using};
use std::fmt::Write;
use std::ops::Bound::{self, Excluded, Included, Unbounded};

type Row = (u64, u64);
type Bounds = (Bound<u64>, Bound<u64>);

fn rank(bid: bool, price: u32, arrival: u32) -> u64 {
    let ticks = if bid { !price } else { price };
    (u64::from(ticks) << 32) | u64::from(arrival)
}

// Null quantities are absent rows. The Set is deliberately independent.
fn seed(i: u32) -> (u32, u32, Option<u64>, bool) {
    match i {
        0 => (0, 0, Some(0), false),
        1 => (7, 1, Some(u64::MAX), true),
        2 => (7, u32::MAX, Some(2), true),
        3 => (u32::MAX, 0, None, true),
        4 => (u32::MAX, u32::MAX, Some(4), false),
        5 => (0, u32::MAX, None, true),
        i => (7, i - 3, Some(i.into()), i % 4 != 0),
    }
}

fn windows(bid: bool) -> Vec<(String, Bounds)> {
    let mut bounds = vec![Unbounded];
    for key in [
        0,
        1 << 63,
        rank(bid, 7, 1),
        rank(bid, 7, 2),
        rank(bid, 7, u32::MAX),
        u64::MAX,
    ] {
        bounds.extend([Included(key), Excluded(key)]);
    }
    let mut queries = Vec::new();
    for (i, &low) in bounds.iter().enumerate() {
        for (j, &high) in bounds.iter().enumerate() {
            // Restrict calls to bounds accepted by both backends.
            let valid = match (low, high) {
                (Unbounded, _) | (_, Unbounded) => true,
                (Excluded(l), Excluded(h)) => l < h,
                (Included(l) | Excluded(l), Included(h) | Excluded(h)) => l <= h,
            };
            if valid {
                queries.push((format!("r{i}.{j}"), (low, high)));
            }
        }
    }
    for limit in [0, 6, 7, 8, u32::MAX] {
        queries.push((
            format!("m{limit}"),
            (Unbounded, Included(rank(bid, limit, u32::MAX))),
        ));
    }
    queries
}

fn rows(items: impl IntoIterator<Item = Row>) -> String {
    let mut out = String::new();
    for (key, value) in items {
        write!(out, "{key}:{value},").unwrap();
    }
    out.push('-');
    out
}

fn members(items: impl IntoIterator<Item = u64>) -> String {
    let mut out = String::new();
    for key in items {
        write!(out, "{key},").unwrap();
    }
    out.push('-');
    out
}

macro_rules! side {
    ($module:ident, $output:ident, $bid:ident, $start:ident, $end:ident) => {{
        let mut book = $module::Map::<u64, u64>::default();
        let mut index = $module::Set::<u64>::default();
        for i in ($start..$end).rev() {
            let (price, arrival, qty, mark) = seed(i);
            let k = rank($bid, price, arrival);
            if let Some(qty) = qty {
                assert_eq!(book.insert(k, qty), None);
            }
            if mark {
                assert!(index.insert(k));
            }
        }
        let label = format!("{} {} {}", $bid, $start, $end);
        let mut queries = windows($bid);
        if $start == 1 {
            // Actual bad reads over the two tied orders. The expected
            // windows stay fixed in the separate solver comparison.
            if $bid {
                queries.push(("Late".into(), (Unbounded, Unbounded)));
                queries.push((
                    "Limit".into(),
                    (Unbounded, Excluded(rank(true, 7, u32::MAX))),
                ));
            } else {
                queries.push(("Skip".into(), (Included(rank(false, 7, 1)), Unbounded)));
            }
        }
        for (name, bounds) in queries {
            let mut range = book.range(bounds);
            let head = if name == "Late" {
                range.nth(1)
            } else {
                range.next()
            };
            let index_bounds = if name == "Skip" {
                (Excluded(rank(false, 7, 1)), Unbounded)
            } else {
                bounds
            };
            let first = index.range(index_bounds).next().map(|k| *k);
            writeln!(
                $output,
                "{label} {name} {} {} {} {}",
                rows(head.map(|(k, v)| (*k, *v))),
                members(first),
                rows(book.range(bounds).map(|(k, v)| (*k, *v))),
                members(index.range(index_bounds).map(|k| *k)),
            )
            .unwrap();
        }

        let first = book.first_key_value().map(|(k, v)| (*k, *v));
        let member = index.first().map(|k| *k);
        let old_index = members(index.iter().map(|k| *k));
        assert_eq!(book.pop_first(), first);
        assert_eq!(members(index.iter().map(|k| *k)), old_index);
        assert_eq!(index.pop_first(), member);
        let mut report = |name: &str, map: &$module::Map<u64, u64>| {
            let remaining: Vec<_> = map.iter().map(|(k, v)| (*k, *v)).collect();
            let marked: Vec<_> = index.iter().map(|k| *k).collect();
            assert_eq!(map.len(), remaining.len());
            assert_eq!(index.len(), marked.len());
            writeln!(
                $output,
                "{label} {name} {} {} {} {}",
                rows(first),
                members(member),
                rows(remaining),
                members(marked),
            )
            .unwrap();
        };
        report("pop", &book);
        if !$bid && $start == 1 {
            // Same reply and lengths, but the wrong order was consumed.
            assert_eq!(book.remove(&rank(false, 7, u32::MAX)), Some(2));
            let (key, value) = first.unwrap();
            assert_eq!(book.insert(key, value), None);
            report("WrongPop", &book);
        }
        (book, index)
    }};
}

#[test]
fn selection() {
    let (mut heap, mut stable) = (String::new(), String::new());
    for bid in [false, true] {
        for (start, end) in [(0, 0), (0, 1), (5, 6), (1, 3), (0, 6), (0, 46)] {
            let _ = side!(nyxus, heap, bid, start, end);
            let mut arena = Arena::format(VecMemory::new(), CONTRACT).unwrap();
            using(&mut arena, || {
                let (book, index) = side!(hylix, stable, bid, start, end);
                hylix::retire(book);
                hylix::retire(index);
                Ok(())
            })
            .unwrap();
        }
    }
    let output = std::path::PathBuf::from(std::env::var_os("OWNER_OBSERVATIONS").unwrap());
    std::fs::write(output.join("nyxus-ordered.txt"), heap).unwrap();
    std::fs::write(output.join("hylix-ordered.txt"), stable).unwrap();
}
