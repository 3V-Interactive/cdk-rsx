#[derive(cdk_rsx_takt_derive::Progress)]
enum Progress {
    Request(u64),
    Reply(u64),
}

// Workflow generation retains this exhaustive check, with no wildcard arm.
fn check_carrier(value: &Progress) {
    match value {
        Progress::Request(_) => (),
    }
}

fn main() {}
