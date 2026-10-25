//! Focused native Store probes, not application or IC performance benchmarks.
//! Uses the unchanged SDK through its public APIs. The read-only census is tied
//! to this prototype's FORMAT=9 byte layout; it changes no runtime behavior.
#![allow(dead_code)]

mod directory;
mod document;
mod tracker;

use cdk_rsx_collections::{cell::Cell, map::Map};
use cdk_rsx_store::codec::{BoundedString, BoundedVec};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradePlan, WorkBudget};
use cdk_rsx_store::{
    Codec, HybridMemory, Memory, MemoryContract, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Backend = HybridMemory<VecMemory, VecMemory>;
const PLAN: [u8; 32] = [7; 32];
const MIB: u64 = 1 << 20;
const BAND_META: u64 = 32 * (512 + 8192);
const BAND_STRIDE: u64 = BAND_META + 32 * MIB;

fn layout<T: Codec>() -> Value {
    json!({"canonical_max": T::MAX_SIZE, "canonical_fixed": T::FIXED_SIZE,
        "object_size": T::OBJECT_SIZE, "object_prefix": T::OBJECT_PREFIX_SIZE,
        "object_max": T::OBJECT_MAX_SIZE, "object_align": T::OBJECT_ALIGN})
}

fn object_profile<T: Codec>(read: &impl StoreRead, id: ResourceId, value: &T) -> Result<Value> {
    let meta = read.meta(id)?;
    let requested = read.block_len(id, meta.root.unwrap())?;
    let object_len = cdk_rsx_store::codec::object::with_encoded(value, |bytes| Ok(bytes.len()))?;
    let header_aware_payload = cdk_rsx_store::storage::allocation_capacity(object_len as u64)?
        .min(T::OBJECT_MAX_SIZE as u64);
    Ok(
        json!({"layout": layout::<T>(), "canonical_bytes": cdk_rsx_store::codec::to_bytes(value)?.len(),
        "object_bytes": object_len, "saved_len": meta.len, "reserved_payload_len": requested,
        "buddy_block_bytes": cdk_rsx_store::storage::allocation_capacity(requested)? + 64,
        "header_aware_proposed_payload_len": header_aware_payload,
        "header_aware_proposed_buddy_bytes": cdk_rsx_store::storage::allocation_capacity(header_aware_payload)? + 64}),
    )
}

fn word(memory: &impl Memory, at: u64) -> Result<u64> {
    let mut b = [0; 8];
    memory.read(at, &mut b)?;
    Ok(u64::from_le_bytes(b))
}

fn census(store: &Store<Backend>) -> Result<Value> {
    let mem = store.memory();
    let mut kinds = BTreeMap::<String, (u64, u64)>::new();
    let mut allocated_by_storage = [0u64; 2];
    let mut group_allocated = 0;
    for tier in 0..2 {
        let tag = (tier as u64) << 63;
        let count = word(mem, if tier == 0 { 88 } else { 152 })?;
        for index in 0..count {
            let slot = index % 32;
            let base = tag | (512 + index / 32 * BAND_STRIDE);
            let data = base
                + if slot == 0 {
                    32 * 512 + 8192
                } else {
                    BAND_META + slot * MIB
                };
            let mut live = [0; 512];
            mem.read(base + slot * 512, &mut live)?;
            for granule in 0..4096 {
                if live[granule / 8] & (1 << (granule % 8)) == 0 {
                    continue;
                }
                let at = data + granule as u64 * 256;
                let mut header = [0; 64];
                mem.read(at, &mut header)?;
                let slot = u64::from_le_bytes(header[8..16].try_into().unwrap());
                let serial = u64::from_le_bytes(header[16..24].try_into().unwrap());
                let size = 256u64 << header[28];
                let flags = header[29];
                let len = u32::from_le_bytes(header[24..28].try_into().unwrap());
                let kind = if slot == 0 && serial == 0 {
                    0
                } else {
                    word(mem, slot / 64 * 256 + 64 + slot % 64 * 240 + 24)?
                };
                let tier_name = if tier == 0 { "retained" } else { "stable" };
                let key = format!("{tier_name}:kind={kind}:flags={flags}:len={len}:class={size}");
                let row = kinds.entry(key).or_default();
                row.0 += 1;
                row.1 += size;
                allocated_by_storage[tier] += size;
                if u64::from_le_bytes(header[48..56].try_into().unwrap()) != 0 {
                    group_allocated += size;
                }
            }
        }
    }
    let mut free = BTreeMap::<String, (u64, u64)>::new();
    let mut free_totals = [0; 2];
    for tier in 0..2 {
        for order in 0..=12 {
            let mut next = word(mem, if tier == 0 { 256 } else { 384 } + order * 8)?;
            let mut seen = BTreeSet::new();
            while next != 0 {
                assert!(seen.insert(next));
                free_totals[tier] += 256 << order;
                next = word(mem, next + 40)?;
            }
            if !seen.is_empty() {
                free.insert(
                    format!(
                        "{}:class={}",
                        if tier == 0 { "retained" } else { "stable" },
                        256 << order
                    ),
                    (seen.len() as u64, seen.len() as u64 * (256 << order)),
                );
            }
        }
    }
    let s = store.stats()?;
    assert_eq!(allocated_by_storage.iter().sum::<u64>(), s.allocated_bytes);
    assert_eq!(
        s.allocated_bytes + free_totals.iter().sum::<u64>() + s.group_reserved_bytes
            - group_allocated,
        s.arena_count * MIB
    );
    Ok(
        json!({"allocated_by_storage": allocated_by_storage, "global_free_by_storage": free_totals,
        "group_free_bytes": s.group_reserved_bytes - group_allocated,
        "blocks_by_kind_flags_length_class": kinds, "global_free_classes": free}),
    )
}

fn snapshot(store: &Store<Backend>, name: &str) -> Result<Value> {
    let s = store.stats()?;
    let retained = store.storage_stats(Storage::Retained)?;
    let stable = store.storage_stats(Storage::Stable)?;
    Ok(
        json!({"name":name, "physical":s.physical_bytes, "logical":s.logical_bytes,
        "retained":retained.physical_bytes,"stable":stable.physical_bytes,
        "allocated_bytes":s.allocated_bytes,"allocated_blocks":s.allocated_blocks,
        "live":s.live_resources,"retired":s.retired_resources,"descriptor_pages":s.descriptor_pages,
        "arenas":s.arena_count,"groups":s.allocation_groups,"group_reserved":s.group_reserved_bytes,
        "private_slots":s.private_slots,"private_bytes":s.private_slot_bytes,"pool_reserved":s.pool_reserved_bytes,
        "census":census(store)?}),
    )
}

fn convert<S: MemoryContract, T: MemoryContract>(
    store: &mut Store<Backend>,
    root: &Module<S>,
    plan: UpgradePlan<S, T>,
    name: &str,
    out: &mut Vec<Value>,
) -> Result<Module<T>> {
    let job = plan.begin(root, store)?;
    out.push(snapshot(store, &format!("{name}:begin"))?);
    let mut last_phase = MigrationPhase::Copying;
    loop {
        let p = job.step(store, WorkBudget::new(128, 64 * 1024 * 1024))?;
        if p.phase != last_phase {
            out.push(snapshot(store, &format!("{name}:{:?}", p.phase))?);
            last_phase = p.phase;
        }
        if p.phase == MigrationPhase::Complete {
            break;
        }
    }
    let mut drain_turns = 0;
    while store.stats()?.retired_resources != 0 {
        store.write(job.owner(), |w| w.reclaim_step(128))?;
        drain_turns += 1;
        assert!(drain_turns < 100000);
    }
    out.push(snapshot(store, &format!("{name}:drained"))?);
    // No in-message rebinding: these are separate native host commands.
    Ok(Module::open(store)?)
}

fn issue(n: usize) -> Result<tracker::memory::v1::Issue> {
    Ok(tracker::memory::v1::Issue {
        title: BoundedString::new("title")?,
        description: BoundedString::new("d".repeat(if n % 10 == 0 { 1024 } else { 160 }))?,
        open: true,
        assignee: Some(ic_principal::Principal::from_slice(&[9; 29])),
        labels: BoundedVec::new(vec![BoundedString::new("bug")?])?,
    })
}

fn tracker_run(n: usize) -> Result<Value> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let source = Module::create(&mut store, |w| {
        let issues = Map::new(w)?;
        for i in 0..n {
            let value = Cell::new(w, issue(i)?)?;
            issues.put(w, i as u64, value)?;
        }
        Ok(tracker::memory::v1::State { issues })
    })?;
    let old_profiles = source.read(&store, |r, s| {
        Ok([0, 1]
            .into_iter()
            .map(|i| {
                let c = s.issues.get(r, &i).unwrap().unwrap();
                object_profile(r, c.resource(), &c.get(r).unwrap()).unwrap()
            })
            .collect::<Vec<_>>())
    })?;
    let mut samples = vec![snapshot(&store, "seeded")?];
    let target = convert(
        &mut store,
        &source,
        UpgradePlan::new(PLAN, tracker::memory::v2::upgrade),
        "v1-v2",
        &mut samples,
    )?;
    let new_profiles = target.read(&store, |r, s| {
        assert_eq!(s.issues.len(r)?, n as u64);
        (0..n).try_for_each(|i| {
            assert_eq!(s.issues.get(r, &(i as u64))?.unwrap().get(r)?.priority, 2);
            Ok(())
        })?;
        Ok([0, 1]
            .into_iter()
            .map(|i| {
                let c = s.issues.get(r, &i).unwrap().unwrap();
                object_profile(r, c.resource(), &c.get(r).unwrap()).unwrap()
            })
            .collect::<Vec<_>>())
    })?;
    let third = convert(
        &mut store,
        &target,
        UpgradePlan::new(PLAN, tracker::memory::v3::upgrade),
        "v2-v3",
        &mut samples,
    )?;
    // A later full population of the same shape tests whether freed staging
    // extents and descriptor slots serve ordinary allocation, then can retire.
    third.update(&mut store, |w, s| {
        for i in n..2 * n {
            let old = issue(i)?;
            let value = Cell::new(
                w,
                tracker::memory::v3::Issue {
                    title: old.title,
                    description: old.description,
                    open: old.open,
                    assignee: old.assignee,
                    labels: old.labels,
                    severity: 2,
                },
            )?;
            s.issues.put(w, i as u64, value)?;
        }
        Ok(())
    })?;
    samples.push(snapshot(&store, "v3:double_population")?);
    third.read(&store, |r, s| {
        assert_eq!(s.issues.len(r)?, (2 * n) as u64);
        Ok(())
    })?;
    Ok(
        json!({"shape":"tracker_cell_map","n":n,"v2_priorities_verified":n,
        "later_population_verified":2*n,"old_profiles":old_profiles,"new_profiles":new_profiles,"samples":samples}),
    )
}

fn directory_run(n: usize) -> Result<Value> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let source = Module::create(&mut store, |w| {
        let catalog = Map::new(w)?;
        let folder = cdk_rsx_store::storage::with_storage(w, Storage::Stable, |w| Map::new(w))?;
        for i in 0..n {
            let doc = document::new(w, i as u64)?;
            catalog.put(w, i as u64, doc)?;
            folder.put(w, i as u64, doc)?;
        }
        Ok(directory::memory::v1::State { catalog, folder })
    })?;
    let (blobs, old_profile) = source.read(&store, |r, s| {
        let mut blobs = Vec::new();
        let mut profile = Value::Null;
        for i in 0..n {
            let (b, p) = document::inspect_v1(r, s.catalog.get(r, &(i as u64))?.unwrap())?;
            blobs.push(b);
            profile = p;
        }
        Ok((blobs, profile))
    })?;
    let editor_cases = source.read(&store, |r, s| {
        document::editor_layout_cases(r, s.catalog.get(r, &0)?.unwrap())
    })?;
    let mut samples = vec![snapshot(&store, "seeded")?];
    let target = convert(
        &mut store,
        &source,
        UpgradePlan::new(PLAN, directory::memory::v2::upgrade),
        "v1-v2",
        &mut samples,
    )?;
    let new_profile = target.read(&store, |r, s| {
        let mut p = Value::Null;
        for i in 0..n {
            let h = s.catalog.get(r, &(i as u64))?.unwrap();
            assert_eq!(
                cdk_rsx_store::codec::to_bytes(&h)?,
                cdk_rsx_store::codec::to_bytes(&s.folder.get(r, &(i as u64))?.unwrap())?
            );
            p = document::verify_v2(r, h, blobs[i])?;
        }
        Ok(p)
    })?;
    let third = convert(
        &mut store,
        &target,
        UpgradePlan::new(PLAN, directory::memory::v3::upgrade),
        "v2-v3",
        &mut samples,
    )?;
    third.read(&store, |r, s| {
        for i in 0..n {
            document::verify_v3(r, s.catalog.get(r, &(i as u64))?.unwrap(), blobs[i])?;
        }
        Ok(())
    })?;
    let fourth = convert(
        &mut store,
        &third,
        UpgradePlan::new(PLAN, directory::memory::v4::upgrade),
        "v3-v4",
        &mut samples,
    )?;
    fourth.read(&store, |r, s| {
        for i in 0..n {
            document::verify_v4(r, s.catalog.get(r, &(i as u64))?.unwrap(), blobs[i])?;
        }
        Ok(())
    })?;
    Ok(
        json!({"shape":"stable_documents_adopted_blobs_two_alias_maps","n":n,
        "blob_identities_and_content_verified_per_conversion":[n,n,n],"v2_alias_pairs_verified":n,
        "editor_encoding_and_class_cases":editor_cases,
        "layouts":document::layouts(),"old_profile":old_profile,"new_profile":new_profile,"samples":samples}),
    )
}

fn main() -> Result<()> {
    let mut runs = Vec::new();
    for n in [256, 2048] {
        runs.push(tracker_run(n)?);
        runs.push(directory_run(n)?);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"scope":"native unchanged-SDK kernel microprobes; not IC costs", "runs":runs})
        )
        .unwrap()
    );
    Ok(())
}
