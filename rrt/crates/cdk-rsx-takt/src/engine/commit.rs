//! Callback-free publication of detached rows into their existing saved slots.
//!
//! Copy metadata directly and exchange owning fields with the caller's scratch
//! row. That row is dropped immediately after the saved guards are released.
//! The complete Task remains one authoritative value; transitions do not split
//! its identity, saved request, uncertainty, retry or physical-call state.
use crate::state::{Execution, Node};
use cdk_rsx_collections::nyxus::NyxusData;
use std::mem::swap;

pub(super) fn execution<D: NyxusData, E: NyxusData>(
    saved: &mut Execution<D, E>,
    detached: &mut Execution<D, E>,
) {
    // Exhaustive: a new persisted field requires a deliberate commit update.
    let Execution {
        id,
        version,
        signature,
        input,
        created_at,
        nodes,
        status,
        finished_at,
        expiry,
        next_node,
        history,
        history_capacity,
        trace_sequence,
        trace_generation,
    } = detached;
    saved.id = *id;
    saved.version = *version;
    saved.signature = *signature;
    swap(&mut saved.input, input);
    saved.created_at = *created_at;
    swap(&mut saved.nodes, nodes);
    swap(&mut saved.status, status);
    saved.finished_at = *finished_at;
    saved.expiry = *expiry;
    saved.next_node = *next_node;
    swap(&mut saved.history, history);
    saved.history_capacity = *history_capacity;
    saved.trace_sequence = *trace_sequence;
    saved.trace_generation = *trace_generation;
}

pub(super) fn node<D: NyxusData, E: NyxusData>(saved: &mut Node<D, E>, detached: &mut Node<D, E>) {
    // Exhaustive: a new persisted field requires a deliberate commit update.
    let Node {
        id,
        parent,
        step,
        data,
        visit,
        visit_finished,
        phase,
        task,
        wake,
        queued,
        continuation,
        producer,
        children,
        results,
        remaining,
    } = detached;
    saved.id = *id;
    saved.parent = *parent;
    saved.step = *step;
    swap(&mut saved.data, data);
    saved.visit = *visit;
    saved.visit_finished = *visit_finished;
    saved.phase = *phase;
    swap(&mut saved.task, task);
    saved.wake = *wake;
    saved.queued = *queued;
    saved.continuation = *continuation;
    saved.producer = *producer;
    swap(&mut saved.children, children);
    swap(&mut saved.results, results);
    saved.remaining = *remaining;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Phase, memory::current as Mem};
    use cdk_rsx_collections::nyxus::Rc;
    use std::cell::Cell;

    thread_local! {
        static COMMITTING: Cell<bool> = const { Cell::new(false) };
        static DROPPED: Cell<usize> = const { Cell::new(0) };
        static DROPPED_IN_COMMIT: Cell<usize> = const { Cell::new(0) };
    }
    #[repr(C)]
    #[derive(NyxusData)]
    struct Watched(u64);
    impl Drop for Watched {
        fn drop(&mut self) {
            if COMMITTING.get() {
                DROPPED_IN_COMMIT.set(DROPPED_IN_COMMIT.get() + 1);
            }
            DROPPED.set(DROPPED.get() + 1);
        }
    }
    fn row(value: u64) -> Node<Watched, u32> {
        Node {
            id: 0,
            parent: Mem::StoredOption::None,
            step: 0,
            data: Rc::new(Watched(value)),
            visit: 0,
            visit_finished: false,
            phase: Phase::Ready,
            task: Mem::StoredOption::None,
            wake: Mem::StoredOption::None,
            queued: false,
            continuation: Mem::StoredOption::None,
            producer: Mem::StoredOption::None,
            children: Mem::StoredOption::None,
            results: Mem::StoredOption::None,
            remaining: 0,
        }
    }
    #[test]
    fn owning_payloads_move_without_clone_or_drop_until_detached_release() {
        let mut saved = row(11);
        let mut detached = row(22);
        let dropped = DROPPED.get();
        let dropped_in_commit = DROPPED_IN_COMMIT.get();
        COMMITTING.set(true);
        node(&mut saved, &mut detached);
        COMMITTING.set(false);
        assert_eq!(DROPPED.get(), dropped);
        assert_eq!(DROPPED_IN_COMMIT.get(), dropped_in_commit);
        assert_eq!(saved.data.0, 22);
        assert_eq!(detached.data.0, 11);
        assert_eq!(Rc::strong_count(&saved.data), 1);
        assert_eq!(Rc::strong_count(&detached.data), 1);
        drop(detached);
        assert_eq!(DROPPED.get(), dropped + 1);
        assert_eq!(saved.data.0, 22);
        drop(saved);
        assert_eq!(DROPPED.get(), dropped + 2);
    }
}
