// Include this file inside a native test module. The command that runs the
// test is trusted to exercise the production code and project it faithfully.
use std::collections::{HashSet, VecDeque};
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Commit,
    Refusal,
    Trap,
    Busy,
}

fn vector(values: &[i32]) -> String {
    format!(
        "<<{}>>",
        values
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// Start a fresh owner for each edge. Reconstruct the source by replaying
/// its shortest observed commit prefix. A projection must distinguish all
/// states that can change future outcomes, including immutable context if it
/// varies. Only the finite actions supplied here are explored.
pub fn explore<S, A>(
    fresh: impl Fn() -> S,
    actions: &[A],
    label: impl Fn(&A) -> Vec<i32>,
    project: impl Fn(&S) -> Vec<i32>,
    step: impl Fn(&mut S, &A) -> (Outcome, Vec<i32>),
) {
    let path = env::var_os("CDK_RSX_GRAPH_OUT").expect("run with reducer_graph.py");
    let nonce = env::var("CDK_RSX_GRAPH_NONCE").unwrap();
    let limit: usize = env::var("CDK_RSX_GRAPH_LIMIT").unwrap().parse().unwrap();
    let mut out = BufWriter::new(File::create_new(path).unwrap());
    let initial = project(&fresh());
    let labels: Vec<_> = actions.iter().map(|a| vector(&label(a))).collect();
    writeln!(out, "RG|begin|{nonce}").unwrap();
    writeln!(out, "RG|initial|{}|{}", vector(&initial), labels.len()).unwrap();
    for action in &labels {
        writeln!(out, "RG|action|{action}").unwrap();
    }
    let mut seen = HashSet::from([initial.clone()]);
    let mut queue = VecDeque::from([(initial, Vec::<usize>::new())]);
    while let Some((before, path)) = queue.pop_front() {
        for (i, action) in actions.iter().enumerate() {
            let mut state = fresh();
            for &prior in &path {
                assert_eq!(step(&mut state, &actions[prior]).0, Outcome::Commit);
            }
            assert_eq!(project(&state), before, "unstable replay of {path:?}");
            let (kind, reply) = step(&mut state, action);
            let after = project(&state);
            let status = match kind {
                Outcome::Commit => "commit",
                Outcome::Refusal => "refusal",
                Outcome::Trap => "trap",
                Outcome::Busy => "busy",
            };
            writeln!(
                out,
                "RG|step|{}|{}|{status}|{}|{}",
                vector(&before),
                labels[i],
                vector(&reply),
                vector(&after)
            )
            .unwrap();
            if kind == Outcome::Commit && seen.insert(after.clone()) {
                // A faulty implementation can introduce an unbounded counter.
                // Keep its first mismatching edge for the diagnostic.
                if seen.len() > limit {
                    writeln!(out, "RG|overflow|{nonce}").unwrap();
                    out.flush().unwrap();
                    return;
                }
                let mut prefix = path.clone();
                prefix.push(i);
                queue.push_back((after, prefix));
            }
        }
    }
    writeln!(out, "RG|end|{nonce}").unwrap();
    out.flush().unwrap();
}
