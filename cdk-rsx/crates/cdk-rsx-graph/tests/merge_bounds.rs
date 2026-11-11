use cdk_rsx_graph::{MergeProgress, Neighbor, merge_neighbors};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Edge {
    relation: u32,
    target: u64,
    weight: u32,
}

impl Neighbor for Edge {
    type Key = (u32, u64);

    fn key(self) -> Self::Key {
        (self.relation, self.target)
    }
    fn target(self) -> u64 {
        self.target
    }
    fn relation(self) -> u32 {
        self.relation
    }
    fn weight(self) -> u32 {
        self.weight
    }
}

#[test]
fn bounded_merge_resumes_across_maximum_ids_and_preserves_both_weights() {
    let edge = |relation, target, weight| Edge {
        relation,
        target,
        weight,
    };
    let left = [
        edge(0, u64::MAX, 10),
        edge(u32::MAX, 0, 20),
        edge(u32::MAX, u64::MAX, 30),
    ];
    let right = [
        edge(0, u64::MAX, 40),
        edge(u32::MAX, 1, 50),
        edge(u32::MAX, u64::MAX, 60),
    ];
    let mut matches = Vec::new();

    let first = merge_neighbors(&left, &right, 10, 1, |l, r| matches.push((l, r)));
    assert_eq!(
        first,
        MergeProgress {
            left_consumed: 1,
            right_consumed: 1,
            written: 1,
            work: 1
        }
    );
    assert_eq!(matches, [(left[0], right[0])]);

    let rest = merge_neighbors(
        &left[first.left_consumed..],
        &right[first.right_consumed..],
        3,
        1,
        |l, r| matches.push((l, r)),
    );
    assert_eq!(
        rest,
        MergeProgress {
            left_consumed: 2,
            right_consumed: 2,
            written: 1,
            work: 3
        }
    );
    assert_eq!(matches, [(left[0], right[0]), (left[2], right[2])]);
}
