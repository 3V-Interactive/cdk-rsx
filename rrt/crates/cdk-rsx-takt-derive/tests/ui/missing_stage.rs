#[derive(cdk_rsx_takt_derive::Progress)]
enum Progress {
    Request(u64),
}

type Missing = <Progress as __takt_Progress::Reply>::Payload;

fn main() {
    let _: Missing = 3;
}
