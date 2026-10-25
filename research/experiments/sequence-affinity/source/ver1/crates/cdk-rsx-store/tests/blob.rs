mod support;
use cdk_rsx_store::collections::blob::{Blob, BlobBuilder, MAX_CHUNK_SIZE};
use cdk_rsx_store::{Codec, Error, OwnerId, Store, StoreWrite, VecMemory};

const OWNER: OwnerId = OwnerId(210);

#[test]
fn incremental_build_reopens_and_crosses_chunk_and_index_boundaries() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let mut builder = store.write(OWNER, |tx| BlobBuilder::create(tx, 7)).unwrap();
    let expected: Vec<u8> = (0..1027).map(|n| (n * 73 % 251) as u8).collect();
    for part in expected.chunks(5) {
        store.write(OWNER, |tx| builder.append(tx, part)).unwrap();
        // Construction identity is durable; neither a borrowed view nor a heap
        // builder object has to survive between messages or compatible upgrades.
        let mut encoded = vec![];
        builder.encode(&mut encoded).unwrap();
        builder = BlobBuilder::decode(&encoded).unwrap();
        store = Store::open(store.into_memory()).unwrap();
    }
    let blob = store.write(OWNER, |tx| builder.finish(tx)).unwrap();
    let stats = store.read(OWNER, |read| blob.stats(read)).unwrap();
    assert_eq!(stats.bytes, 1027);
    assert_eq!(stats.chunks, 147);
    assert_eq!(stats.index_height, 1);
    store = Store::open(store.into_memory()).unwrap();
    for offset in [0, 1, 6, 7, 442, 447, 448, 449, 895, 1026, 1027] {
        let mut actual = [0xa5; 41];
        let count = store
            .read(OWNER, |read| blob.read_range(read, offset, &mut actual))
            .unwrap();
        let end = expected.len().min(offset as usize + actual.len());
        assert_eq!(&actual[..count], &expected[offset as usize..end]);
        assert!(actual[count..].iter().all(|b| *b == 0xa5));
    }
    let mut actual = vec![0; expected.len()];
    assert_eq!(
        store
            .read(OWNER, |read| blob.read_range(read, 0, &mut actual))
            .unwrap(),
        expected.len()
    );
    assert_eq!(actual, expected);
}

#[test]
fn sealed_blob_rejects_all_old_builder_aliases() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let builder = store.write(OWNER, |tx| BlobBuilder::create(tx, 4)).unwrap();
    let alias = builder;
    let unfinished = Blob::from_resource(builder.resource_id());
    assert_eq!(
        store.read(OWNER, |read| unfinished.len(read)),
        Err(Error::Busy)
    );
    store
        .write(OWNER, |tx| builder.append(tx, b"abcd"))
        .unwrap();
    let blob = store.write(OWNER, |tx| builder.finish(tx)).unwrap();
    assert_eq!(store.write(OWNER, |tx| alias.finish(tx)).unwrap(), blob);
    assert!(support::write(&mut store, OWNER, |tx| alias.append(tx, b"x")).is_err());
    assert_eq!(store.read(OWNER, |read| blob.len(read)).unwrap(), 4);
}

#[test]
fn chunk_bound_and_empty_blob_semantics() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    assert!(support::write(&mut store, OWNER, |tx| BlobBuilder::create(tx, 0)).is_err());
    assert!(
        support::write(&mut store, OWNER, |tx| BlobBuilder::create(
            tx,
            MAX_CHUNK_SIZE + 1
        ))
        .is_err()
    );
    let builder = store.write(OWNER, |tx| BlobBuilder::create(tx, 2)).unwrap();
    assert!(support::write(&mut store, OWNER, |tx| builder.append(tx, b"abc")).is_err());
    let blob = store.write(OWNER, |tx| builder.finish(tx)).unwrap();
    let mut out = [7; 4];
    assert_eq!(
        store
            .read(OWNER, |read| blob.read_range(read, 0, &mut out))
            .unwrap(),
        0
    );
    assert_eq!(out, [7; 4]);
    assert_eq!(
        store.read(OWNER, |read| blob.read_range(read, 1, &mut out)),
        Err(Error::Bounds)
    );
    assert!(store.read(OWNER, |read| blob.is_empty(read)).unwrap());
    assert_eq!(
        store.read(OWNER, |read| blob.stats(read)).unwrap().chunks,
        0
    );
}

#[test]
fn abort_rolls_back_index_growth_payload_allocation_and_seal() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let builder = store.write(OWNER, |tx| BlobBuilder::create(tx, 1)).unwrap();
    for value in 0..64 {
        store
            .write(OWNER, |tx| builder.append(tx, &[value]))
            .unwrap();
    }
    let original = store.stats().unwrap();
    let result: cdk_rsx_store::Result<()> = support::write(&mut store, OWNER, |tx| {
        builder.append(tx, &[64])?; // Forces radix root growth and a new leaf.
        builder.finish(tx)?;
        Err(Error::InvalidInput("intentional abort"))
    });
    assert!(result.is_err());
    let after = store.stats().unwrap();
    assert_eq!(original.allocated_blocks, after.allocated_blocks);
    assert_eq!(original.allocated_bytes, after.allocated_bytes);
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(OWNER, |read| builder.stats(read)).unwrap().bytes,
        64
    );
    store.write(OWNER, |tx| builder.append(tx, &[99])).unwrap();
    let blob = store.write(OWNER, |tx| builder.finish(tx)).unwrap();
    let mut last = [0];
    store
        .read(OWNER, |read| blob.read_range(read, 64, &mut last))
        .unwrap();
    assert_eq!(last, [99]);
}

#[test]
fn cursors_and_durable_handle_codec_preserve_content_and_authority() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let blob = store
        .write(OWNER, |tx| Blob::from_bytes(tx, b"abcdefghijk", 3))
        .unwrap();
    let mut bytes = vec![];
    blob.encode(&mut bytes).unwrap();
    let blob = Blob::decode(&bytes).unwrap();
    let mut references = vec![];
    blob.visit_references(&mut |r| references.push(r));
    assert_eq!(references, vec![blob.resource_id()]);
    let mut cursor = blob.cursor();
    let mut out = [0; 4];
    store.read(OWNER, |read| cursor.seek(read, 5)).unwrap();
    assert_eq!(
        store
            .read(OWNER, |read| cursor.read(read, &mut out))
            .unwrap(),
        4
    );
    assert_eq!(&out, b"fghi");
    assert_eq!(cursor.position(), 9);
    assert_eq!(
        store
            .read(OWNER, |read| cursor.read(read, &mut out))
            .unwrap(),
        2
    );
    assert_eq!(&out[..2], b"jk");
    assert_eq!(cursor.position(), 11);
    assert_eq!(
        store.read(OwnerId(211), |read| blob.len(read)),
        Err(Error::WrongOwner)
    );
}

#[test]
fn retirement_reclaims_every_chunk_and_index_without_reading_payload() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    // Keep the shared descriptor page in the baseline. Descriptor capacity is
    // reusable allocator infrastructure, not an allocation owned by this blob.
    store
        .write(OWNER, |tx| Blob::from_bytes(tx, &[], 2))
        .unwrap();
    let baseline = store.stats().unwrap();
    let blob = store
        .write(OWNER, |tx| Blob::from_bytes(tx, &[42; 200], 2))
        .unwrap();
    assert!(store.stats().unwrap().allocated_blocks > 100);
    store.write(OWNER, |tx| blob.retire(tx)).unwrap();
    assert!(store.read(OWNER, |read| blob.len(read)).is_err());
    for _ in 0..200 {
        store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap();
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
    }
    let stats = store.stats().unwrap();
    assert_eq!(stats.retired_resources, 0);
    assert_eq!(stats.allocated_blocks, baseline.allocated_blocks);
    assert_eq!(stats.allocated_bytes, baseline.allocated_bytes);
    assert!(store.read(OWNER, |read| blob.len(read)).is_err());
}

#[test]
fn ignored_mutation_error_still_aborts_earlier_blob_writes() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let builder = store.write(OWNER, |tx| BlobBuilder::create(tx, 2)).unwrap();
    let result = support::write(&mut store, OWNER, |tx| {
        builder.append(tx, b"ab")?;
        let _ignored = builder.append(tx, b"too long");
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(
        store.read(OWNER, |read| builder.stats(read)).unwrap().bytes,
        0
    );
}

#[test]
fn default_constructor_sizes_small_payloads_and_avoids_chunk_class_slack() {
    fn allocated_bytes(payload: &[u8], explicit_chunk: Option<u32>) -> (u64, u32, u64) {
        let mut store = Store::format(VecMemory::new()).unwrap();
        // Allocate reusable descriptor infrastructure before measuring the blob.
        store.write(OWNER, |tx| Blob::new(tx, &[])).unwrap();
        let baseline = store.stats().unwrap().allocated_bytes;
        let blob = store
            .write(OWNER, |tx| match explicit_chunk {
                None => Blob::new(tx, payload),
                Some(size) => Blob::from_bytes(tx, payload, size),
            })
            .unwrap();
        let stats = store.read(OWNER, |read| blob.stats(read)).unwrap();
        let delta = store.stats().unwrap().allocated_bytes - baseline;
        let mut restored = vec![0; payload.len()];
        assert_eq!(
            store
                .read(OWNER, |read| blob.read_range(read, 0, &mut restored))
                .unwrap(),
            payload.len()
        );
        assert_eq!(restored, payload);
        (delta, stats.chunk_size, stats.chunks)
    }

    let (empty_bytes, empty_size, empty_chunks) = allocated_bytes(&[], None);
    assert_eq!((empty_bytes, empty_size, empty_chunks), (0, 1, 0));
    let small = b"small exact request";
    let (small_bytes, small_size, small_chunks) = allocated_bytes(small, None);
    assert_eq!(small_size, small.len() as u32);
    assert_eq!(small_chunks, 1);
    assert!(small_bytes <= 4096, "small blob used {small_bytes} bytes");
    assert!(small_bytes < allocated_bytes(small, Some(16_000)).0);

    let large: Vec<u8> = (0..1024 * 1024).map(|n| (n % 251) as u8).collect();
    let (default_bytes, default_size, default_chunks) = allocated_bytes(&large, None);
    let (explicit_bytes, _, explicit_chunks) = allocated_bytes(&large, Some(16_384));
    assert_eq!(default_size, 16_000);
    assert_eq!(default_chunks, 66);
    assert_eq!(explicit_chunks, 64);
    // Regression bounds for the current buddy allocator, including its block
    // headers and the complete radix index. Payload bytes alone hide class slack.
    assert!(
        default_bytes < large.len() as u64 * 11 / 10,
        "default blob used {default_bytes} bytes for {} bytes",
        large.len()
    );
    assert!(explicit_bytes >= large.len() as u64 * 2);
    assert!(
        default_bytes * 3 < explicit_bytes * 2,
        "default {default_bytes}, explicit 16 KiB {explicit_bytes}"
    );
}
