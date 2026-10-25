mod child;
pub mod protocol;
mod records;
pub mod root;
use cdk_rsx::{query, update};
use protocol::{Measurement, State, Work};

#[update]
fn measure(work: Work, operations: u64) -> Measurement {
    assert!([100, 2048].contains(&operations));
    let mut loop_instructions = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let checksum = match work {
        Work::ScalarRead => root::read(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let mut sum = 0;
            for _ in 0..operations {
                sum += app.records().counter()?;
            }
            loop_instructions = cdk_rsx::api::instruction_counter() - start;
            Ok(sum)
        }),
        Work::ScalarWrite => root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            for i in 0..operations {
                app.records().set_counter(1000 + i)?;
            }
            loop_instructions = cdk_rsx::api::instruction_counter() - start;
            Ok(0)
        }),
        Work::DuplicateHandleWrite => root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            app.records().alternate_primary(operations)?;
            loop_instructions = cdk_rsx::api::instruction_counter() - start;
            Ok(0)
        }),
    };
    Measurement {
        instructions: cdk_rsx::api::instruction_counter() - begin,
        loop_instructions,
        checksum,
    }
}

#[query]
fn state() -> State {
    let mut state = root::read(|app| app.records().snapshot());
    let (stats, _, _) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    state.allocated_bytes = stats.allocated_bytes;
    state.allocated_blocks = stats.allocated_blocks;
    state.live_resources = stats.live_resources;
    state
}

// Untimed qualification endpoints live in this benchmark fixture only.
#[update]
fn remove_first_attachment() {
    root::with(|app| app.records().replace_first_with_second());
}

#[update]
fn remove_duplicate_attachments() {
    root::with(|app| app.records().replace_primary_with_second());
}
