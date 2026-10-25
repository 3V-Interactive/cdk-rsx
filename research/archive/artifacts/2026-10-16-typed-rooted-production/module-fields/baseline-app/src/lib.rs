mod client;
mod fields;
pub mod protocol;
pub mod root;
use cdk_rsx::{query, update};
use protocol::{Measurement, State, Work};

#[update]
fn measure(work: Work, pairs: u64) -> Measurement {
    assert!([1, 32, 1024].contains(&pairs));
    let mut loop_instructions = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let checksum = if work.is_read() {
        root::read(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let mut sum = 0;
            for _ in 0..pairs {
                sum += app.first().read(work)?;
                sum += app.second().read(work)?;
            }
            loop_instructions = cdk_rsx::api::instruction_counter() - start;
            Ok(sum)
        })
    } else {
        root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            for i in 0..pairs {
                app.first().write(work, 1000 + 2 * i + 1)?;
                app.second().write(work, 1000 + 2 * i + 2)?;
            }
            loop_instructions = cdk_rsx::api::instruction_counter() - start;
            Ok(0)
        })
    };
    Measurement {
        instructions: cdk_rsx::api::instruction_counter() - begin,
        loop_instructions,
        checksum,
    }
}

#[query]
fn state() -> State {
    let mut state = root::read(|app| app.fields().snapshot());
    let (stats, _, _) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    state.allocated_bytes = stats.allocated_bytes;
    state.allocated_blocks = stats.allocated_blocks;
    state.live_resources = stats.live_resources;
    state
}
