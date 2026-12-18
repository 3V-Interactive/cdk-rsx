//! Emit independent Map and Set pages for the TLC comparison. Key encoding
//! is private to this fixture. Return prices and arrival IDs to the model.
use cdk_rsx_collections::{hylix, nyxus};
use cdk_rsx_engine_hylix::{Arena, using};
use cdk_rsx_platform::memory::VecMemory;
use std::fmt::Write;
use std::ops::Bound::{Excluded, Included, Unbounded};

fn rank(price: u32, arrival: u32) -> u64 {
    (u64::from(!price) << 32) | u64::from(arrival)
}

fn key(i: u32) -> u64 {
    rank(5 + i % 5, i)
}

fn decode(k: u64) -> [u32; 2] {
    [!(k >> 32) as u32, k as u32]
}

macro_rules! observe {
    ($module:ident, $output:ident) => {{
        let mut book = $module::Map::<u64, u64>::default();
        let mut marked = $module::Set::<u64>::default();
        for phase in 0..4 {
            match phase {
                1 => {
                    for i in (0..40).rev() {
                        assert_eq!(book.insert(key(i), u64::from(i * 2)), None);
                        if i % 3 != 0 {
                            assert!(marked.insert(key(i)));
                        }
                    }
                }
                2 => {
                    assert_eq!(book.remove(&key(4)), Some(8));
                    assert!(marked.remove(&key(4)));
                }
                3 => {
                    assert_eq!(book.insert(key(9), 0), Some(18));
                    assert_eq!(book.insert(key(44), 75), None);
                    assert!(marked.insert(key(44)));
                }
                _ => {}
            }
            let mut query = |after, floor, n: usize, repeat| {
                let left = match (after, repeat) {
                    (0, _) => Unbounded,
                    (_, true) => Included(key(after)),
                    (_, false) => Excluded(key(after)),
                };
                let right = if floor == 0 {
                    Unbounded
                } else {
                    Included(rank(floor, u32::MAX))
                };
                let rows: Vec<_> = book
                    .range((left, right))
                    .take(n)
                    .map(|(k, v)| {
                        let [price, arrival] = decode(*k);
                        [u64::from(price), u64::from(arrival), *v]
                    })
                    .collect();
                let members: Vec<_> = marked
                    .range((left, right))
                    .take(n)
                    .map(|k| decode(*k))
                    .collect();
                writeln!(
                    $output,
                    "[{phase},{after},{floor},{n},{rows:?},{members:?}]"
                )
                .unwrap();
            };
            for after in [0, 4, 9, 44] {
                for floor in [0, 7] {
                    for n in [0, 2, 17] {
                        query(after, floor, n, false);
                    }
                }
            }
            query(0, 0, 50, false);
            if phase == 1 {
                // Capture a real bad read. The page includes its own cursor.
                query(4, 0, 2, true);
            }
        }
        (book, marked)
    }};
}

#[test]
fn pages() {
    let output = std::path::PathBuf::from(std::env::var_os("OWNER_OBSERVATIONS").unwrap());
    let mut heap = String::new();
    let _ = observe!(nyxus, heap);
    let mut stable = String::new();
    let mut arena = Arena::format(VecMemory::new(), [73; 32]).unwrap();
    using(&mut arena, || {
        let (book, marked) = observe!(hylix, stable);
        hylix::retire(book);
        hylix::retire(marked);
        Ok(())
    })
    .unwrap();
    std::fs::write(output.join("nyxus.jsonl"), heap).unwrap();
    std::fs::write(output.join("hylix.jsonl"), stable).unwrap();
}
