#![deny(warnings)]

mod memory {
    pub mod v1 {
        pub struct Request {
            pub units: u64,
        }

        #[repr(C, u8)]
        #[derive(cdk_rsx_takt_derive::Progress)]
        pub enum Progress {
            Request(Request) = 7,
            // Multiple stages may carry the very same payload type.
            Retrying(Request) = 19,
            Reply(u64) = 31,
            // rustc selects the actual enum before invoking the derive.
            #[cfg(any())]
            Excluded {
                unsupported: (),
            },
        }
    }
}

use memory::v1 as M;
type Progress = M::Progress;
type Request = <Progress as M::__takt_Progress::Request>::Payload;
type Retrying = <Progress as M::__takt_Progress::Retrying>::Payload;
type Reply = <Progress as M::__takt_Progress::Reply>::Payload;

// These are the same constructors/projections that workflow generation owns.
fn request(value: Request) -> Progress {
    Progress::Request(value)
}
fn selected(value: &Progress) -> Option<&Request> {
    if let Progress::Request(value) = value {
        Some(value)
    } else {
        None
    }
}
fn exhaustive(value: &Progress) -> u64 {
    match value {
        Progress::Request(value) | Progress::Retrying(value) => value.units,
        Progress::Reply(value) => *value,
    }
}

fn main() {
    let value = request(Request { units: 5 });
    assert_eq!(selected(&value).unwrap().units, 5);
    let retrying: Retrying = Request { units: 8 };
    assert_eq!(exhaustive(&Progress::Retrying(retrying)), 8);
    let reply: Reply = 13;
    assert_eq!(exhaustive(&Progress::Reply(reply)), 13);
}
