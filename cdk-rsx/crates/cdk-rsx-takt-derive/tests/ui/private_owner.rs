#![deny(warnings)]

mod owner {
    pub mod memory {
        pub mod v1 {
            pub(in crate::owner) struct Request {
                pub(in crate::owner) units: u64,
            }

            #[derive(cdk_rsx_takt_derive::Progress)]
            pub(in crate::owner) enum Progress {
                Request(Request),
            }
        }
    }

    pub fn read() -> u64 {
        use memory::v1 as M;
        type Request = <M::Progress as M::__takt_Progress::Request>::Payload;
        let M::Progress::Request(value) = M::Progress::Request(Request { units: 7 });
        value.units
    }
}

fn main() {
    assert_eq!(owner::read(), 7);
}
