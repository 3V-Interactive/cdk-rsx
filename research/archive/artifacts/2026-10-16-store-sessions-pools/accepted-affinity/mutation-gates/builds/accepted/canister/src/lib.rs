pub mod root;
mod workload;
use cdk_rsx::{query, update};
use rsx_mutation_gates_protocol::{Kind, Operation, Probe, Sample, State};
#[update]
fn fill(kind: Kind, from: u64, count: u64) {
    assert!(count <= 1024);
    root::with(|app| app.fill(kind, from, count));
}
#[update]
fn drain(count: u64) -> Vec<u64> {
    assert!(count <= 1024);
    root::with(|app| app.drain(count))
}
#[query]
fn read(kind: Kind, keys: Vec<u64>) -> Vec<Option<u64>> {
    assert!(keys.len() <= 1024);
    root::read(|app| app.read(kind, &keys))
}
#[query]
fn state(kind: Kind) -> State {
    let len = root::read(|app| app.len(kind));
    let (s, r, t) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    State {
        len,
        counters: vec![
            ("allocated_block_bytes".into(), s.allocated_bytes),
            ("allocated_blocks".into(), s.allocated_blocks),
            ("logical_high_water_bytes".into(), s.logical_bytes),
            ("store_exposed_bytes".into(), s.physical_bytes),
            ("retained_exposed_bytes".into(), r.physical_bytes),
            ("stable_capacity_bytes".into(), t.physical_bytes),
            ("live_resources".into(), s.live_resources),
            ("retired_resources".into(), s.retired_resources),
            ("allocation_groups".into(), s.allocation_groups),
            ("group_reserved_bytes".into(), s.group_reserved_bytes),
        ],
    }
}
#[update]
fn measure(kind: Kind, operation: Operation) -> Sample {
    if let Operation::Rotate(count) = operation {
        assert!(count <= 128);
    }
    let mut inner = 0;
    let start = cdk_rsx::api::instruction_counter();
    let values = root::with(|app| {
        let start = cdk_rsx::api::instruction_counter();
        let values = app.apply(kind, operation)?;
        inner = cdk_rsx::api::instruction_counter() - start;
        Ok(values)
    });
    Sample {
        body: cdk_rsx::api::instruction_counter() - start,
        inner,
        values,
    }
}
/// Discovery only: statistics are deliberately outside every timed sample.
#[update]
fn probe(kind: Kind, start: u64, count: u64, pop: bool) -> Vec<Probe> {
    assert!(count <= 128);
    let mut output = Vec::with_capacity(count as usize);
    for index in 0..count {
        let operation = if pop {
            Operation::Pop
        } else {
            Operation::Insert(start + index)
        };
        let before = state(kind);
        root::with(|app| app.apply(kind, operation));
        let after = state(kind);
        output.push(Probe {
            before,
            after,
            operation,
        });
    }
    output
}
#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{HybridMemory, Store, VecMemory};
    #[test]
    fn rooted_workload_behaves() -> cdk_rsx_store::Result<()> {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let app = root::create(&mut store, ())?;
        app.update(&mut store, |app| {
            app.fill(Kind::Map, 0, 100)?;
            app.fill(Kind::QueueDeque, 0, 100)
        })?;
        app.read(&store, |app| {
            assert_eq!(
                app.read(Kind::Map, &[0, 99, 100])?,
                vec![Some(3), Some(1686), None]
            );
            Ok(())
        })?;
        app.update(&mut store, |app| {
            assert_eq!(
                app.apply(Kind::QueueDeque, Operation::Rotate(32))?,
                (0..32).collect::<Vec<_>>()
            );
            Ok(())
        })?;
        app.read(&store, |app| {
            assert_eq!(
                app.read(Kind::QueueDeque, &[0, 67, 68, 99])?,
                vec![Some(32), Some(99), Some(0), Some(31)]
            );
            Ok(())
        })?;
        Ok(())
    }
}
