#[derive(cdk_rsx_takt_derive::Progress)]
enum Progress {
    Unit,
    Empty(),
    Tuple(u64, u64),
    Record { value: u64 },
}

fn main() {}
