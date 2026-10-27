#[derive(cdk_rsx_takt_derive::Progress)]
enum Progress {
    Request(u64),
}

type Request = <Progress as __takt_Progress::Request>::Payload;

fn request(value: Request) -> Progress {
    Progress::Request(value)
}

fn main() {
    request(3u32);
}
