//! Native RTree policy diagnostics: node visits and correctness, not IC instructions.
use cdk_rsx_store::collections::spatial::{RTree, Rect};
use cdk_rsx_store::{OwnerId, Store, VecMemory};
fn next(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s
}
fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "10000".into())
        .parse()
        .unwrap();
    println!("geometry,size,queries,visited_nodes,result_count");
    for kind in [
        "horizontal",
        "vertical",
        "narrow-grid",
        "square-grid",
        "uniform",
        "overlap",
    ] {
        let mut seed = 7u64;
        let data: Vec<Rect> = (0..n)
            .map(|i| match kind {
                "horizontal" => Rect::point(i as i64, 0),
                "vertical" => Rect::point(0, i as i64),
                "narrow-grid" => Rect::point((i % 1024) as i64, (i / 1024) as i64),
                "square-grid" => {
                    let side = (n as f64).sqrt().ceil() as usize;
                    Rect::point((i % side) as i64, (i / side) as i64)
                }
                "uniform" => Rect::point(
                    (next(&mut seed) % 100000) as i64,
                    (next(&mut seed) % 100000) as i64,
                ),
                _ => {
                    let x = (next(&mut seed) % 10000) as i64;
                    let y = (next(&mut seed) % 10000) as i64;
                    Rect::new(x, y, x + 200, y + 200).unwrap()
                }
            })
            .collect();
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = next(&mut seed) as usize % (i + 1);
            order.swap(i, j);
        }
        let mut store = Store::format(VecMemory::new()).unwrap();
        let tree = store.write(OwnerId(30), |w| RTree::create(w)).unwrap();
        for batch in order.chunks(512) {
            store
                .write(OwnerId(30), |w| {
                    for i in batch {
                        tree.insert(w, data[*i], *i as u64)?;
                    }
                    Ok(())
                })
                .unwrap();
        }
        let store = Store::open(store.into_memory()).unwrap();
        let mut visits = 0;
        let mut count = 0;
        for q in 0..32 {
            let query = data[q * (n - 1) / 31];
            let mut cursor = None;
            let mut found = vec![];
            loop {
                let page = store
                    .read(OwnerId(30), |r| {
                        tree.search_page(r, query, 256, 128, cursor.take())
                    })
                    .unwrap();
                assert!(page.visited_nodes <= 128);
                visits += page.visited_nodes;
                found.extend(page.entries.into_iter().map(|e| e.value));
                cursor = page.next;
                if cursor.is_none() {
                    break;
                }
            }
            found.sort_unstable();
            let expected: Vec<u64> = data
                .iter()
                .enumerate()
                .filter(|(_, r)| r.intersects(query))
                .map(|(i, _)| i as u64)
                .collect();
            assert_eq!(found, expected, "{kind}");
            count += found.len();
        }
        println!("{kind},{n},32,{visits},{count}");
    }
}
