// Tiny native fixture with no Cargo dependencies. The Busy and Trap cases
// model a refusal to install a plan. Exercise an actual trap on PocketIC.
mod graph {
    include!(env!("CDK_RSX_GRAPH_HELPER"));
}

use graph::Outcome::*;

struct Bank {
    cash: i32,
    escrow: i32,
    neighbor: i32,
    payments: Vec<i32>,
}

fn main() {
    let fault = std::env::args().nth(1).unwrap_or_default();
    let actions: Vec<_> = (0..=4)
        .flat_map(|amount| (0..=2).map(move |mode| (amount, mode)))
        .collect();
    graph::explore(
        || Bank {
            cash: 3,
            escrow: 0,
            neighbor: 7,
            payments: vec![],
        },
        &actions,
        |&(amount, mode)| {
            let observed = match (fault.as_str(), amount) {
                ("label", 1) => 2,
                ("label", 2) => 1,
                _ => amount,
            };
            vec![observed, mode]
        },
        |s| {
            let mut row = vec![s.cash, s.escrow, s.neighbor];
            row.extend_from_slice(&s.payments);
            row
        },
        |s, &(amount, mode)| {
            if amount == 0 {
                if fault == "refusal" {
                    s.neighbor += 1;
                }
                return (Refusal, vec![1]);
            }
            if amount > s.cash {
                return (Refusal, vec![if fault == "reply" { 1 } else { 2 }]);
            }
            if mode == 2 || s.payments.len() == 2 {
                return (Busy, vec![]);
            }
            if mode == 1 {
                return (Trap, vec![]);
            }
            s.cash -= amount;
            s.escrow += amount + i32::from(fault == "credit");
            s.payments.push(amount);
            (Commit, vec![])
        },
    );
}
