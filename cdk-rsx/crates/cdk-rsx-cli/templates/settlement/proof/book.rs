// The explorer replays a prefix afresh for each edge. Use the actual owner
// decisions and the same Wire request and reply mapping as the workflow.
use super::*;
use crate::workflows::payout::rules;
use cdk_rsx_takt::{RemotePlan, Reply};

#[allow(dead_code, unused_imports)]
mod graph {
    include!(env!("CDK_RSX_GRAPH_HELPER"));
}

#[test]
fn settlement_graph() {
    let desk = Principal::from_slice(&[1]);
    let vault = Principal::from_slice(&[2]);
    let spender = Principal::from_slice(&[3]);
    let actions = [
        [0, 0, 0, 0],
        [1, 7, 37, 0],
        [1, 7, 37, 1],
        [1, 7, 38, 1],
        [1, 8, 26, 2],
        [2, 0, 37, 0],
        [2, 0, 64, 0],
        [3, 0, 0, 0],
    ];
    graph::explore(
        || {
            let mut receiver = Mem::Data::empty();
            assert!(receiver.configure(desk, true, true, spender));
            (Mem::Data::empty(), receiver, None::<Payment>)
        },
        &actions,
        |action| action.to_vec(),
        |(p, v, pending)| {
            [
                p.available,
                p.held,
                p.settled,
                p.withdrawn,
                p.order,
                p.amount,
                p.expires,
                v.credited,
                v.order,
                v.amount,
                v.expires,
                u64::from(pending.is_some()),
            ]
            .map(|x| i32::try_from(x).unwrap())
            .to_vec()
        },
        |(payer, receiver, pending), action| {
            let [op, order, amount, expires] = action.map(|x| u64::try_from(x).unwrap());
            let accepted = match op {
                0 => payer.configure(vault, false, false, spender),
                1 => payer
                    .payment(order, amount, expires, 0)
                    .is_some_and(|payment| {
                        payer.reserve(payment, order, 0);
                        let RemotePlan::Call { canister, args } = rules::request(&payment) else {
                            panic!("expected a credit call")
                        };
                        assert_eq!(canister, vault);
                        let reply = receiver.credit(desk, args, 0);
                        assert!(matches!(rules::accept(&payment, (reply,)), Reply::Unknown));
                        assert!(pending.replace(payment).is_none());
                        true
                    }),
                2 => payer.withdraw(spender, amount),
                3 => pending.take().is_some_and(|payment| {
                    let Reply::Ok(confirmed) = rules::accept(&payment, (receiver.receipt(desk),))
                    else {
                        panic!("expected an exact receipt")
                    };
                    payer.settle(&confirmed);
                    true
                }),
                _ => unreachable!(),
            };
            let kind = if accepted {
                graph::Outcome::Commit
            } else {
                graph::Outcome::Refusal
            };
            (kind, vec![i32::from(accepted)])
        },
    );
}
