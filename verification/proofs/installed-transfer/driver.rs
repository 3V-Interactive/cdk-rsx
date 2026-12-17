// Feed the very same execute/readback path as the symbolic balances harness.
// One line is one call. The host compares successive installed queries and
// chooses the prior state for the next call, including after IC rollback.
fn main() {
    for line in std::io::stdin().lines() {
        let line = line.expect("trace input");
        let mut words = line
            .split_whitespace()
            .map(|word| word.parse::<u64>().expect("u64"));
        let [x, y, a, b, q] = std::array::from_fn(|_| words.next().expect("five fields"));
        assert!(words.next().is_none());
        let (decision, left, right) = execute(
            Account { balance: x, tag: a },
            Account { balance: y, tag: b },
            q,
        );
        let label = match decision.expect("healthy Store") {
            Ok(()) => "Success",
            Err(Refusal::Zero) => "Zero",
            Err(Refusal::Insufficient) => "Insufficient",
            Err(Refusal::Overflow) => "Overflow",
        };
        println!(
            "{label} {} {} {} {}",
            left.balance, right.balance, left.tag, right.tag
        );
    }
}
