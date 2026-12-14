//! Diagnostic only. The thread driving aggregate enters the synchronous
//! stage spans. Process CPU already includes its helpers, so never install
//! another subscriber on their threads or add their CPU a second time.
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    io::Write,
    sync::{Arc, Mutex},
    time::Instant,
};
use tracing::{
    Event, Metadata, Subscriber,
    span::{Attributes, Id, Record},
    subscriber::DefaultGuard,
};

fn cpu_ns() -> u64 {
    let mut time = std::mem::MaybeUninit::uninit();
    // SAFETY: the OS initializes this timespec on success. A failing clock
    // invalidates this diagnostic, so fail before reading an uninitialized value.
    unsafe {
        assert_eq!(
            libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, time.as_mut_ptr()),
            0
        );
        let time = time.assume_init();
        time.tv_sec as u64 * 1_000_000_000 + time.tv_nsec as u64
    }
}

#[derive(Default)]
struct Totals {
    calls: usize,
    wall: u64,
    cpu: u64,
    own_wall: u64,
    own_cpu: u64,
}

struct Frame {
    id: Id,
    wall: Instant,
    cpu: u64,
    child_wall: u64,
    child_cpu: u64,
}

#[derive(Default)]
struct Trace {
    names: Vec<&'static str>,
    stack: Vec<Frame>,
    totals: BTreeMap<Vec<&'static str>, Totals>,
}

#[derive(Default, Clone)]
struct Collector(Arc<Mutex<Trace>>);

impl Subscriber for Collector {
    fn enabled(&self, meta: &Metadata<'_>) -> bool {
        meta.is_span()
    }

    fn new_span(&self, attrs: &Attributes<'_>) -> Id {
        let mut trace = self.0.lock().unwrap();
        trace.names.push(attrs.metadata().name());
        Id::from_u64(trace.names.len() as u64)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, _: &Event<'_>) {}

    fn enter(&self, id: &Id) {
        self.0.lock().unwrap().stack.push(Frame {
            id: id.clone(),
            wall: Instant::now(),
            cpu: cpu_ns(),
            child_wall: 0,
            child_cpu: 0,
        });
    }

    fn exit(&self, id: &Id) {
        let mut trace = self.0.lock().unwrap();
        let path = trace
            .stack
            .iter()
            .map(|f| trace.names[f.id.into_u64() as usize - 1])
            .collect();
        let frame = trace.stack.pop().unwrap();
        assert_eq!(&frame.id, id, "overlapping phase intervals");
        let cpu = cpu_ns() - frame.cpu;
        let wall = frame.wall.elapsed().as_nanos() as u64;
        if let Some(parent) = trace.stack.last_mut() {
            parent.child_wall += wall;
            parent.child_cpu += cpu;
        }
        let total = trace.totals.entry(path).or_default();
        total.calls += 1;
        total.wall += wall;
        total.cpu += cpu;
        total.own_wall += wall.checked_sub(frame.child_wall).unwrap();
        total.own_cpu += cpu.checked_sub(frame.child_cpu).unwrap();
    }
}

pub struct Measurement(Collector, DefaultGuard);

impl Measurement {
    pub fn start() -> Self {
        let collector = Collector::default();
        let guard = tracing::subscriber::set_default(collector.clone());
        Self(collector, guard)
    }

    pub fn finish(self, count: usize) {
        drop(self.1);
        let trace = self.0.0.lock().unwrap();
        assert!(trace.stack.is_empty());
        let spans: Vec<_> = trace
            .totals
            .iter()
            .map(|(path, t)| {
                json!({
                    "path": path, "calls": t.calls, "wall_ns": t.wall, "cpu_ns": t.cpu,
                    "exclusive_wall_ns": t.own_wall, "exclusive_cpu_ns": t.own_cpu,
                })
            })
            .collect();
        let result = json!({"count": count, "spans": spans});
        if let Some(path) = std::env::var_os("LEANVM_PHASES") {
            let mut out = OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)
                .unwrap();
            writeln!(out, "{result}").unwrap();
        } else {
            eprintln!("{result}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_totals_reconcile_and_repeated_names_keep_the_parent() {
        let Measurement(collector, guard) = Measurement::start();
        tracing::info_span!("outer").in_scope(|| {
            for _ in 0..3 {
                tracing::info_span!("work").in_scope(|| {});
            }
            tracing::info_span!("sub").in_scope(|| tracing::info_span!("work").in_scope(|| {}));
        });
        drop(guard);
        let trace = collector.0.lock().unwrap();
        let rows = &trace.totals;
        assert!(trace.stack.is_empty());
        assert_eq!(rows[&vec!["outer", "work"]].calls, 3);
        assert_eq!(rows[&vec!["outer", "sub", "work"]].calls, 1);
        let root = &rows[&vec!["outer"]];
        assert_eq!(root.wall, rows.values().map(|t| t.own_wall).sum::<u64>());
        assert_eq!(root.cpu, rows.values().map(|t| t.own_cpu).sum::<u64>());
    }
}
