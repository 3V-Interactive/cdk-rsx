use cdk_rsx_ashroot::planner::{self, Dependent, Graph};
use cdk_rsx_ashroot::{DeleteRule, Error, Limits, Result, RowId};
use std::collections::{BTreeMap, BTreeSet};

type Id = RowId<u64>;

fn id(table: usize, key: u64) -> Id {
    RowId { table, key }
}

fn cascade(row: Id) -> Dependent<u64> {
    Dependent {
        index: 0,
        row,
        rule: DeleteRule::Cascade,
    }
}

fn restrict(row: Id) -> Dependent<u64> {
    Dependent {
        index: 0,
        row,
        rule: DeleteRule::Restrict,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct MemoryGraph {
    live: BTreeSet<Id>,
    incoming: BTreeMap<Id, Vec<Dependent<u64>>>,
}

impl MemoryGraph {
    fn new(rows: impl IntoIterator<Item = Id>) -> Self {
        Self {
            live: rows.into_iter().collect(),
            incoming: BTreeMap::new(),
        }
    }

    fn edge(&mut self, parent: Id, dependent: Dependent<u64>) {
        self.incoming.entry(parent).or_default().push(dependent);
    }
}

impl Graph<u64> for MemoryGraph {
    fn exists(&self, row: Id) -> Result<bool> {
        Ok(self.live.contains(&row))
    }

    fn incoming(&self, row: Id, mut visit: impl FnMut(Dependent<u64>) -> Result<()>) -> Result<()> {
        for dependent in self.incoming.get(&row).into_iter().flatten() {
            visit(*dependent)?;
        }
        Ok(())
    }
}

fn generous() -> Limits {
    Limits {
        rows: 128,
        edges: 4096,
        bytes: 1 << 20,
    }
}

fn payload(rows: usize) -> usize {
    rows * core::mem::size_of::<Id>() * 2
}

#[test]
fn diamond_and_duplicate_edges_plan_each_row_once_without_changing_graph() {
    let root = id(0, 1);
    let left = id(1, 1);
    let right = id(2, 1);
    let leaf = id(3, 1);
    let mut graph = MemoryGraph::new([root, left, right, leaf]);
    graph.edge(root, cascade(left));
    graph.edge(root, cascade(right));
    graph.edge(root, cascade(left));
    graph.edge(left, cascade(leaf));
    graph.edge(right, cascade(leaf));
    let before = graph.clone();

    let plan = planner::plan(&graph, [root], generous()).unwrap();

    assert_eq!(plan.rows(), &[root, left, right, leaf]);
    assert_eq!(plan.len(), 4);
    assert!(!plan.is_empty());
    assert_eq!(graph, before);
}

#[test]
fn late_restriction_refuses_the_whole_plan_and_keeps_every_source_row() {
    let root = id(0, 1);
    let first = id(1, 2);
    let second = id(1, 3);
    let blocker = id(2, 4);
    let mut graph = MemoryGraph::new([root, first, second, blocker]);
    graph.edge(root, cascade(first));
    graph.edge(first, cascade(second));
    graph.edge(second, restrict(blocker));
    let before = graph.clone();

    assert_eq!(
        planner::plan(&graph, [root], generous()).unwrap_err(),
        Error::Restricted { table: 2 },
    );
    assert_eq!(graph, before);
}

#[test]
fn restrict_blocks_even_a_row_already_planned_by_cascade_or_explicit_root() {
    let root = id(0, 1);
    let child = id(1, 2);
    let mut graph = MemoryGraph::new([root, child]);
    graph.edge(root, cascade(child));
    graph.edge(root, restrict(child));

    for roots in [vec![root], vec![root, child]] {
        assert_eq!(
            planner::plan(&graph, roots, generous()).unwrap_err(),
            Error::Restricted { table: 1 },
        );
    }
}

#[test]
fn defensive_cycles_terminate_and_multiple_roots_share_one_visited_set() {
    let a = id(0, 1);
    let b = id(0, 2);
    let c = id(1, 1);
    let d = id(1, 2);
    let mut graph = MemoryGraph::new([a, b, c, d]);
    graph.edge(a, cascade(a));
    graph.edge(a, cascade(b));
    graph.edge(b, cascade(c));
    graph.edge(c, cascade(a));
    graph.edge(d, cascade(c));

    let plan = planner::plan(&graph, [a, d, a], generous()).unwrap();

    assert_eq!(plan.rows(), &[a, d, b, c]);
}

#[test]
fn bounds_admit_exact_row_edge_and_two_copy_payload_budget() {
    let root = id(0, 1);
    let a = id(0, 2);
    let b = id(0, 3);
    let mut graph = MemoryGraph::new([root, a, b]);
    graph.edge(root, cascade(a));
    graph.edge(a, cascade(b));
    let exact = Limits {
        rows: 3,
        edges: 2,
        bytes: payload(3),
    };
    let before = graph.clone();

    assert_eq!(planner::plan(&graph, [root], exact).unwrap().len(), 3);
    for limits in [
        Limits { rows: 2, ..exact },
        Limits { edges: 1, ..exact },
        Limits {
            bytes: payload(3) - 1,
            ..exact
        },
    ] {
        assert_eq!(
            planner::plan(&graph, [root], limits).unwrap_err(),
            Error::Limit
        );
        assert_eq!(graph, before);
    }
}

#[test]
fn duplicate_edges_consume_traversal_budget_even_when_no_row_is_added() {
    let root = id(0, 1);
    let mut graph = MemoryGraph::new([root]);
    for _ in 0..5 {
        graph.edge(root, cascade(root));
    }
    let limits = Limits {
        rows: 1,
        edges: 4,
        bytes: payload(1),
    };

    assert_eq!(
        planner::plan(&graph, [root], limits).unwrap_err(),
        Error::Limit
    );
    assert_eq!(
        planner::plan(&graph, [root], Limits { edges: 5, ..limits })
            .unwrap()
            .rows(),
        &[root],
    );
}

#[test]
fn repeated_seed_input_is_bounded_even_when_every_seed_is_the_same_row() {
    let root = id(0, 1);
    let graph = MemoryGraph::new([root]);
    let limits = Limits {
        rows: 4,
        edges: 1,
        bytes: payload(1),
    };

    assert_eq!(
        planner::plan(&graph, [root; 4], limits).unwrap().rows(),
        &[root]
    );
    // An infinite iterator is refused after inspecting the first excess seed.
    assert_eq!(
        planner::plan(&graph, std::iter::repeat(root), limits).unwrap_err(),
        Error::Limit,
    );
}

#[test]
fn empty_input_is_valid_but_every_zero_limit_is_rejected() {
    let graph = MemoryGraph::default();
    assert!(planner::plan(&graph, [], generous()).unwrap().is_empty());
    for limits in [
        Limits {
            rows: 0,
            ..generous()
        },
        Limits {
            edges: 0,
            ..generous()
        },
        Limits {
            bytes: 0,
            ..generous()
        },
    ] {
        assert_eq!(planner::plan(&graph, [], limits).unwrap_err(), Error::Limit);
    }
}

#[test]
fn explicit_missing_roots_and_dangling_reverse_entries_are_distinct_errors() {
    let root = id(0, 1);
    let missing = id(1, 2);
    let mut graph = MemoryGraph::new([root]);
    assert_eq!(
        planner::plan(&graph, [root, missing], generous()).unwrap_err(),
        Error::MissingRow,
    );
    for edge in [cascade(missing), restrict(missing)] {
        graph.incoming.insert(root, vec![edge]);
        assert_eq!(
            planner::plan(&graph, [root], generous()).unwrap_err(),
            Error::Corrupt
        );
    }
}

#[test]
fn graph_errors_propagate_and_a_swallowed_visitor_error_cannot_publish_a_plan() {
    struct Broken;
    impl Graph<u64> for Broken {
        fn exists(&self, _: Id) -> Result<bool> {
            Err(Error::Resource)
        }
        fn incoming(&self, _: Id, _: impl FnMut(Dependent<u64>) -> Result<()>) -> Result<()> {
            panic!("must not traverse after a failed source read")
        }
    }
    assert_eq!(
        planner::plan(&Broken, [id(0, 1)], generous()).unwrap_err(),
        Error::Resource
    );

    struct Swallows;
    impl Graph<u64> for Swallows {
        fn exists(&self, _: Id) -> Result<bool> {
            Ok(true)
        }
        fn incoming(
            &self,
            row: Id,
            mut visit: impl FnMut(Dependent<u64>) -> Result<()>,
        ) -> Result<()> {
            let _ = visit(restrict(row));
            let _ = visit(cascade(id(1, 2)));
            Ok(())
        }
    }
    assert_eq!(
        planner::plan(&Swallows, [id(0, 1)], generous()).unwrap_err(),
        Error::Restricted { table: 0 },
    );
}

#[test]
fn generated_graphs_match_an_independent_fixed_point_model() {
    let ids: Vec<_> = (0..12)
        .map(|n| id((n % 3) as usize, (n / 3) as u64))
        .collect();
    let mut random = 0x43de_891a_829c_107bu64;
    let mut next = || {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        random
    };
    for _ in 0..192 {
        let mut graph = MemoryGraph::new(ids.iter().copied());
        for _ in 0..40 {
            let parent = next() as usize % ids.len();
            let child = next() as usize % ids.len();
            let rule = if next() % 11 == 0 {
                DeleteRule::Restrict
            } else {
                DeleteRule::Cascade
            };
            graph.edge(
                ids[parent],
                Dependent {
                    index: 0,
                    row: ids[child],
                    rule,
                },
            );
        }
        let roots = [next() as usize % ids.len(), next() as usize % ids.len()];
        let mut reachable = [false; 12];
        for root in roots {
            reachable[root] = true;
        }
        loop {
            let before = reachable;
            for (index, row) in ids.iter().enumerate() {
                if !before[index] {
                    continue;
                }
                for edge in graph.incoming.get(row).into_iter().flatten() {
                    if edge.rule == DeleteRule::Cascade {
                        let child = ids.iter().position(|id| *id == edge.row).unwrap();
                        reachable[child] = true;
                    }
                }
            }
            if before == reachable {
                break;
            }
        }
        let blocked = ids.iter().enumerate().any(|(index, row)| {
            reachable[index]
                && graph
                    .incoming
                    .get(row)
                    .into_iter()
                    .flatten()
                    .any(|edge| edge.rule == DeleteRule::Restrict)
        });
        let before = graph.clone();
        let actual = planner::plan(&graph, roots.map(|index| ids[index]), generous());
        if blocked {
            assert!(matches!(actual, Err(Error::Restricted { .. })));
        } else {
            let expected: BTreeSet<_> = ids
                .iter()
                .enumerate()
                .filter_map(|(index, row)| reachable[index].then_some(*row))
                .collect();
            let actual = actual.unwrap();
            assert_eq!(actual.len(), expected.len());
            assert_eq!(
                actual.rows().iter().copied().collect::<BTreeSet<_>>(),
                expected
            );
        }
        assert_eq!(graph, before);
    }
}
