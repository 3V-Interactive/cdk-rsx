// Fixed leaf payload with a bystander field. Both owners have the same type.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Account {
    balance: u64,
    tag: u64,
}

// Two plain scalars and a fixture contract tag. No retained ABI claim.
unsafe impl NyxusData for Account {
    const __NYXUS_POLICY: [u8; 32] = [9; 32];
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Refusal {
    Zero,
    Insufficient,
    Overflow,
}

// The plan identifies the old account and the one field to replace.
// Application callbacks carry values only. Neither one can use a sibling view.
struct Change {
    original: Account,
    next_balance: u64,
}

#[cfg_attr(target_family = "wasm", inline(never))]
fn debit(owner: &Account, amount: &u64) -> std::result::Result<Change, Refusal> {
    if *amount == 0 {
        return Err(Refusal::Zero);
    }
    owner
        .balance
        .checked_sub(*amount)
        .map(|next_balance| Change {
            original: *owner,
            next_balance,
        })
        .ok_or(Refusal::Insufficient)
}

#[cfg_attr(target_family = "wasm", inline(never))]
fn credit(owner: &Account, amount: &u64) -> std::result::Result<Change, Refusal> {
    owner
        .balance
        .checked_add(*amount)
        .map(|next_balance| Change {
            original: *owner,
            next_balance,
        })
        .ok_or(Refusal::Overflow)
}

fn install(owner: &mut Account, change: Change) {
    if *owner != change.original {
        panic!("account changed between preparation and installation");
    }
    owner.balance = change.next_balance;
}

type Outcome = Result<std::result::Result<(), Refusal>>;

fn transfer(
    from: binding::MemoryView<'_, Scope<'_>, M>,
    to: binding::MemoryView<'_, Scope<'_>, M>,
    amount: u64,
) -> Outcome {
    let source = reducer::pure(from, debit, install);
    let destination = reducer::pure(to, credit, install);
    reducer::dispatch(&amount, &(source, (destination,)))
}
