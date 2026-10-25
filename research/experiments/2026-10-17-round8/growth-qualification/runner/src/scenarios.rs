use super::*;
use api::ReadManySample;

pub(super) fn hint_lifecycle(case: &Case, cid: Principal, entries: u64) -> Value {
    let original = case.hint.unwrap_or(0);
    let changed = if original == 1_000_000 {
        100_000u64
    } else {
        1_000_000
    };
    let initial = case.state(cid, 0);
    assert_eq!(initial.expected_len, original);
    let trap = case.trap(
        cid,
        0,
        "set_expected_len_trap",
        (0u8, changed),
        "intentional growth hint rollback",
    );
    case.sequence(cid, 0, 0, 1, entries);
    unit(&case.pic, cid, "set_expected_len", (0u8, changed));
    let altered = case.state(cid, 0);
    assert_eq!(altered.expected_len, changed);
    assert_eq!(altered.stats, initial.stats);
    assert_eq!(altered.len, entries);
    let changed_keep = case.keep(cid, 0);
    case.sequence(cid, 0, 0, 1, entries);
    unit(&case.pic, cid, "set_expected_len", (0u8, original));
    let reverted = case.state(cid, 0);
    assert_eq!(reverted.expected_len, original);
    assert_eq!(reverted.stats, altered.stats);
    let reverted_keep = case.keep(cid, 0);
    let mut remaining = entries;
    let mut clear = Vec::new();
    while remaining != 0 {
        let sample: Sample = update(&case.pic, cid, "clear", (0u8, 1024u32));
        assert_eq!(sample.count, remaining.min(1024));
        remaining -= sample.count;
        clear.push(sample);
    }
    assert_eq!(case.state(cid, 0).len, 0);
    assert_eq!(case.state(cid, 0).expected_len, original);
    let empty = case.memory(cid, 0);
    let refill = case.fill(cid, 0, 0, 1, 4096);
    case.sequence(cid, 0, 0, 1, 4096);
    assert_eq!(case.state(cid, 0).len, 4096);
    assert_eq!(case.state(cid, 0).expected_len, original);
    json!({"original":original,"changed":changed,"setter_trap":trap,"setter_changes_no_allocation":true,
        "changed_keep":changed_keep,"reverted_keep":reverted_keep,"clear":clear,"empty":empty,"refill":refill,"after_refill":case.memory(cid,0)})
}

// This proof is specific to the selected allocation policy. Keep pool and group
// accounting independent; changing policy requires reviewing this assertion.
fn refill_proof(before: &State, grown: &State, hinted: bool) -> Value {
    let delta = grown
        .stats
        .pool_reserved_bytes
        .checked_sub(before.stats.pool_reserved_bytes)
        .unwrap();
    assert!(
        delta > 0,
        "directed growth did not reserve a fresh pool extent"
    );
    assert_eq!(before.stats.group_reserved_bytes, 0);
    assert_eq!(grown.stats.group_reserved_bytes, 0);
    if hinted {
        // At committed 100k occupancy every Hash private allocation requests
        // SixteenSlabs. Consuming an existing fragment adds no reserve bytes.
        assert_eq!(delta % 65_536, 0, "fresh hinted extents must be 64 KiB");
    }
    json!({"accounting":"embedded","pool_reserved_growth_asserted":true,
        "group_reserved_zero_asserted":true,"fresh_pool_reserved_bytes":delta,
        "hinted_extent_bytes":if hinted {Some(65_536u64)} else {None}})
}

fn growth_lifecycle(case: &Case, cid: Principal, entries: u64, seeded: &[u8]) -> Value {
    let before = case.state(cid, 1);
    let normal = case.fill(cid, 1, BASE + 32 * STRIDE, STRIDE, 4064);
    let grown = case.state(cid, 1);
    assert_eq!(grown.len, entries + 4096);
    let refill_proof = refill_proof(&before, &grown, case.hint.is_some());
    case.sequence(cid, 1, 0, 1, entries);
    case.sequence(cid, 1, BASE, STRIDE, 4096);
    case.restore(cid, seeded);
    let trap = case.trap(
        cid,
        1,
        "fill_trap",
        (1u8, BASE + 32 * STRIDE, STRIDE, 4064u32),
        "intentional growth probe rollback",
    );
    case.sequence(cid, 1, 0, 1, entries);
    case.sequence(cid, 1, BASE, STRIDE, 32);
    for offset in (32..4096).step_by(512) {
        let keys: Vec<_> = (offset..4096.min(offset + 512))
            .map(|rank| BASE + rank * STRIDE)
            .collect();
        case.check(cid, 1, &keys, &vec![None; keys.len()]);
    }
    let retry = case.fill(cid, 1, BASE + 32 * STRIDE, STRIDE, 4064);
    assert_eq!(case.state(cid, 1), grown);
    let keep = case.keep(cid, 1);
    case.sequence(cid, 1, 0, 1, entries);
    case.sequence(cid, 1, BASE, STRIDE, 4096);
    json!({"before":before,"after":grown,"normal_fill":normal,"late_trap":trap,"retry":retry,"keep":keep,
        "refill_proof":refill_proof,"full_known_key_readback":true})
}

pub(super) fn directed(case: &Case) -> Value {
    let cid = case.install();
    let mut previous = 0;
    let mut population = Vec::new();
    let mut checkpoints = Vec::new();
    let mut timings = Vec::new();
    let mut lifecycle = Value::Null;
    for entries in [0, 100, 10_000, 100_000] {
        population.extend(case.fill(cid, 1, previous, 1, entries - previous));
        case.sequence(cid, 1, 0, 1, entries);
        assert_eq!(case.state(cid, 1).len, entries);
        let instructions: u64 = population
            .iter()
            .map(|s| s["instructions"].as_u64().unwrap())
            .sum();
        checkpoints.push(json!({"entries":entries,"population_instructions":instructions,"memory":case.memory(cid,1)}));
        previous = entries;
        if entries == 0 {
            continue;
        }
        let base = case.snapshot(cid);
        let seed = case.fill(cid, 1, BASE, STRIDE, 32);
        case.sequence(cid, 1, BASE, STRIDE, 32);
        assert_eq!(case.state(cid, 1).len, entries + 32);
        let seeded = case.snapshot(cid);
        for trial in 1..=3 {
            case.restore(cid, &seeded);
            let before = case.memory(cid, 1);
            let key = BASE + 32 * STRIDE;
            let sample: WriteSample = update(&case.pic, cid, "put", (1u8, key, key));
            assert!(sample.inserted);
            case.sequence(cid, 1, BASE, STRIDE, 33);
            assert_eq!(case.state(cid, 1).len, entries + 33);
            timings.push(json!({"operation":"put_directed_split","entries":entries,"trial":trial,"instructions":sample.instructions,"response":sample,"seed":seed,"before":before,"after":case.memory(cid,1)}));
        }
        case.restore(cid, &seeded);
        if entries == 100_000 {
            lifecycle = growth_lifecycle(case, cid, entries, &seeded);
        }
        case.restore(cid, &base);
        case.discard_snapshot(cid, seeded);
        case.discard_snapshot(cid, base);
    }
    case.delete(cid);
    json!({"checkpoints":checkpoints,"population":population,"timings":timings,"growth_rollback_keep":lifecycle,
        "directed_keys":{"base":BASE,"stride":STRIDE,"seed_count":32,"timed_rank":32},"main_population_separate_canister":true})
}

pub(super) fn interleaved(case: &Case) -> Value {
    let cid = case.install();
    let mut previous = 0;
    let mut population = Vec::new();
    let mut checkpoints = Vec::new();
    for entries in [0, 1, 100, 100_000] {
        for start in (previous..entries).step_by(4096) {
            let count = (entries - start).min(4096) as u32;
            let sample: Sample = update(&case.pic, cid, "fill_interleaved", (start, count));
            assert_eq!(sample.count, u64::from(count));
            population
                .push(json!({"start":start,"count":count,"instructions":sample.instructions}));
        }
        let mut lengths = Vec::new();
        for slot in 0..8 {
            let len = entries / 8 + u64::from(slot < entries % 8);
            let kind = slot as u8 + 2;
            assert_eq!(case.state(cid, kind).len, len);
            case.sequence(cid, kind, 0, 1, len);
            lengths.push(len);
        }
        let instructions: u64 = population
            .iter()
            .map(|s| s["instructions"].as_u64().unwrap())
            .sum();
        checkpoints.push(json!({"entries":entries,"map_lengths":lengths,"population_instructions":instructions,"memory":case.memory(cid,2)}));
        previous = entries;
    }
    for kind in [0, 1] {
        assert_eq!(case.state(cid, kind).len, 0);
    }
    let mut points = Vec::new();
    for kind in 2..10u8 {
        let nonce = case.next_nonce();
        let key = 6250u64;
        let sample: ReadSample = query(&case.pic, cid, "lookup", (kind, key, nonce));
        assert_eq!(sample.value, Some(key));
        points.push(json!({"operation":"lookup_hit","kind":kind,"key":key,"trial":1,"nonce":nonce,"instructions":sample.instructions,"response":sample}));
    }
    let requests: Vec<_> = [0u64, 4166, 8333, 12499]
        .into_iter()
        .flat_map(|key| (2..10u8).map(move |kind| (kind, key)))
        .collect();
    let mut batches = Vec::new();
    for trial in 1..=3 {
        let nonce = case.next_nonce();
        let sample: ReadManySample = query(&case.pic, cid, "get_many", (requests.clone(), nonce));
        assert_eq!(
            sample.values,
            requests
                .iter()
                .map(|(_, key)| Some(*key))
                .collect::<Vec<_>>()
        );
        batches.push(json!({"operation":"get_many32","trial":trial,"nonce":nonce,"instructions":sample.instructions,"response":sample,"requests":requests}));
    }
    let final_memory = case.memory(cid, 2);
    case.delete(cid);
    json!({"total_entries":100_000,"entries_per_map":12_500,"maps":8,"checkpoints":checkpoints,"population":population,
        "point_samples":points,"batch_samples":batches,"final_memory":final_memory,"ordinary_and_directed_maps_remain_empty":true})
}
