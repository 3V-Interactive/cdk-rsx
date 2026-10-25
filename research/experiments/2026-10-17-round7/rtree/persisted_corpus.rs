//! Raw-Store diagnostic: compare only serialized persistent backings and cursors.
//! Run unchanged on baseline and candidate, sharing one initially empty image.
use cdk_rsx_collections::spatial::{RTree, Rect, SearchCursor, SpatialEntry};
use cdk_rsx_store::{Codec, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory};
use std::{fs, path::Path};

type Backing = HybridMemory<VecMemory, VecMemory>;
const OWNER: OwnerId = OwnerId(931);

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

fn shuffle<T>(values: &mut [T], seed: &mut u64) {
    for i in (1..values.len()).rev() {
        let j = next(seed) as usize % (i + 1);
        values.swap(i, j);
    }
}

fn seed_image(path: &Path) -> Store<Backing> {
    let retained = path.join("retained.bin");
    let stable = path.join("stable.bin");
    if !retained.exists() && !stable.exists() {
        fs::create_dir_all(path).unwrap();
        let store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let (r, s) = store.into_memory().into_parts();
        fs::write(&retained, r.as_bytes()).unwrap();
        fs::write(&stable, s.as_bytes()).unwrap();
    }
    Store::open(HybridMemory::new(
        VecMemory::from_bytes(fs::read(retained).unwrap()),
        VecMemory::from_bytes(fs::read(stable).unwrap()),
    ))
    .unwrap()
}

fn snapshot(store: Store<Backing>, output: &Path, label: &str) -> Store<Backing> {
    let (r, s) = store.into_memory().into_parts();
    fs::write(output.join(format!("{label}-retained.bin")), r.as_bytes()).unwrap();
    fs::write(output.join(format!("{label}-stable.bin")), s.as_bytes()).unwrap();
    Store::open(HybridMemory::new(r, s)).unwrap()
}

fn query_transcript(
    store: &Store<Backing>,
    tree: RTree,
    expected: &[SpatialEntry],
) -> Result<Vec<u8>> {
    let query = Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX)?;
    let mut cursor = None;
    let mut transcript = Vec::new();
    let mut found = Vec::new();
    loop {
        let page = store.read(OWNER, |read| {
            tree.search_page(read, query, 3, 1, cursor.take())
        })?;
        transcript.extend_from_slice(&(page.visited_nodes as u64).to_le_bytes());
        transcript.extend_from_slice(&(page.entries.len() as u64).to_le_bytes());
        for entry in &page.entries {
            let (x0, y0, x1, y1) = entry.rect.bounds();
            for n in [x0, y0, x1, y1] {
                transcript.extend_from_slice(&n.to_le_bytes());
            }
            transcript.extend_from_slice(&entry.value.to_le_bytes());
        }
        found.extend(page.entries);
        let Some(next) = page.next else { break };
        let mut bytes = Vec::new();
        next.encode(&mut bytes)?;
        transcript.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        transcript.extend_from_slice(&bytes);
        cursor = Some(SearchCursor::decode(&bytes)?);
    }
    let order = |entry: &SpatialEntry| (entry.value, entry.rect.bounds());
    found.sort_by_key(order);
    let mut expected = expected.to_vec();
    expected.sort_by_key(order);
    assert_eq!(found, expected);
    Ok(transcript)
}

#[test]
fn deterministic_persisted_image_corpus() -> Result<()> {
    let seed_path = std::env::var("RTREE_CORPUS_SEED").expect("shared empty-image directory");
    let output =
        std::env::var("RTREE_CORPUS_OUTPUT").expect("separate baseline/candidate directory");
    fs::create_dir_all(&output).unwrap();
    for placement in [Storage::Retained, Storage::Stable] {
        let prefix = match placement {
            Storage::Retained => "retained",
            Storage::Stable => "stable",
        };
        let mut store = seed_image(Path::new(&seed_path));
        let tree = store.write(OWNER, |write| write.with_storage(placement, RTree::create))?;
        let mut seed = 0x726f_756e_6437;
        let mut pending = Vec::new();
        for value in 0..512 {
            let x = (next(&mut seed) % 10001) as i64 - 5000;
            let y = (next(&mut seed) % 10001) as i64 - 5000;
            let rect = match value % 4 {
                0 => Rect::point(value as i64 * 3, value as i64 * 3),
                1 => Rect::new(x, y, x + 20, y + 30)?,
                2 => Rect::new(x, 0, x + 100, 0)?,
                _ => Rect::point(17, -9),
            };
            pending.push(SpatialEntry { rect, value });
        }
        for (value, rect) in [
            (900, Rect::point(i64::MIN, i64::MAX)),
            (901, Rect::point(i64::MAX, i64::MIN)),
            (902, Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX)?),
        ] {
            pending.push(SpatialEntry { rect, value });
        }
        pending.extend(
            [SpatialEntry {
                rect: Rect::point(17, -9),
                value: 777,
            }; 17],
        );
        shuffle(&mut pending, &mut seed);
        let mut live = Vec::new();
        for (stage, end) in [("split-16", 16), ("split-128", 128), ("split-532", 532)] {
            store.write(OWNER, |write| {
                for entry in &pending[live.len()..end] {
                    tree.insert(write, entry.rect, entry.value)?;
                    live.push(*entry);
                }
                Ok(())
            })?;
            let label = format!("{prefix}-{stage}");
            fs::write(
                Path::new(&output).join(format!("{label}-cursor.bin")),
                query_transcript(&store, tree, &live)?,
            )
            .unwrap();
            store = snapshot(store, Path::new(&output), &label);
        }
        shuffle(&mut live, &mut seed);
        for (stage, remaining) in [
            ("condense-384", 384),
            ("condense-32", 32),
            ("collapse-empty", 0),
        ] {
            store.write(OWNER, |write| {
                while live.len() > remaining {
                    let entry = live.pop().unwrap();
                    assert!(tree.remove(write, entry.rect, entry.value)?);
                }
                Ok(())
            })?;
            let label = format!("{prefix}-{stage}");
            fs::write(
                Path::new(&output).join(format!("{label}-cursor.bin")),
                query_transcript(&store, tree, &live)?,
            )
            .unwrap();
            store = snapshot(store, Path::new(&output), &label);
        }
        store.write(OWNER, |write| {
            for entry in &pending[..32] {
                tree.insert(write, entry.rect, entry.value)?;
                live.push(*entry);
            }
            Ok(())
        })?;
        let label = format!("{prefix}-reuse-32");
        fs::write(
            Path::new(&output).join(format!("{label}-cursor.bin")),
            query_transcript(&store, tree, &live)?,
        )
        .unwrap();
        snapshot(store, Path::new(&output), &label);
    }
    Ok(())
}
