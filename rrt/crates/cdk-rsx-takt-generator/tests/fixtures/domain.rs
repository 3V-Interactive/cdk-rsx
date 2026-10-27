// Handwritten version-owned carrier for compiler and runtime fixtures.
macro_rules! fixture_memory {
 ($first:ty; $($extra:ident($extra_ty:ty),)*) => {
 fixture_memory!(@with_memory $first; cdk_rsx_takt::memory::v1::Workflow<Progress,Error>; $($extra($extra_ty),)*);
 };
 (@with_memory $first:ty; $memory:ty; $($extra:ident($extra_ty:ty),)*) => {
 pub mod memory {
 use cdk_rsx_collections::nyxus::NyxusData;
 use cdk_rsx_common::PayloadSize;
 pub type Start=u64;pub type Intermediate=u64;pub type First=$first;
 pub type Second=u64;pub type Result=u64;pub type Failure=u64;
 #[repr(C,u8)]#[derive(Clone,Debug,PartialEq,Eq,NyxusData,cdk_rsx_memory_abi::Tagged)]
 #[derive(cdk_rsx_takt::Progress)]
pub enum Progress{Start(Start)=0,Intermediate(Intermediate)=1,First(First)=2,Second(Second)=3,Result(Result)=4,Failure(Failure)=5,$($extra($extra_ty)=6,)*}
 #[repr(u8)]#[derive(Clone,Copy,Debug,PartialEq,Eq,NyxusData,cdk_rsx_memory_abi::Tagged)]pub enum Error{Rejected=0}
 impl PayloadSize for Progress{fn payload_bytes(&self)->usize{16+match self{Self::Start(v)=>v.payload_bytes(),Self::Intermediate(v)=>v.payload_bytes(),Self::First(v)=>v.payload_bytes(),Self::Second(v)=>v.payload_bytes(),Self::Result(v)=>v.payload_bytes(),Self::Failure(v)=>v.payload_bytes(),$(Self::$extra(v)=>v.payload_bytes(),)*}}}
 impl PayloadSize for Error{fn payload_bytes(&self)->usize{16}}
 unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress{const CONTRACT:[u8;32]=cdk_rsx_memory_abi::semantic_source(concat!("generator-test/",module_path!(),"/Progress"),&[]);}
 unsafe impl cdk_rsx_takt::memory::PayloadContract for Error{const CONTRACT:[u8;32]=cdk_rsx_memory_abi::semantic_source(concat!("generator-test/",module_path!(),"/Error"),&[]);}
 pub type Memory=$memory;
 }
 }
}
pub mod rules {
    use crate::memory::Error;
    use cdk_rsx_takt::{Delay, Event, Principal};
    pub type Status = bool;
    pub fn authorize(
        caller: Principal,
        _: &cdk_rsx_takt::Snapshot<crate::memory::Progress, Error>,
    ) -> bool {
        caller == Principal::anonymous()
    }
    pub fn details(_: &crate::memory::Progress) -> Vec<cdk_rsx_takt::InspectionField> {
        vec![]
    }
    pub fn status(value: &cdk_rsx_takt::Snapshot<crate::memory::Progress, Error>) -> bool {
        matches!(value.status, cdk_rsx_takt::Status::Succeeded(_))
    }
    pub fn error_text(_: &Error) -> String {
        "Rejected".into()
    }
    pub fn prepare(value: &u64) -> u64 {
        *value + 1
    }
    pub fn all(_: &Error) -> bool {
        true
    }
    pub fn safe_until(_: &u64) -> Option<u64> {
        Some(1_000_000_000)
    }
    pub fn failure(value: &u64, _: &Error) -> u64 {
        *value
    }
    pub fn ready(value: &u64) -> Option<u64> {
        (*value < 100).then_some(*value)
    }
    pub fn rejected(value: &u64) -> Option<u64> {
        (*value >= 100).then_some(*value)
    }
    pub fn delay(_: &u64) -> Delay {
        Delay::Millis(2)
    }
    pub fn branch_one(value: &u64) -> u64 {
        *value + 10
    }
    pub fn branch_two(value: &u64) -> u64 {
        *value + 20
    }
    pub fn merge(value: &u64, result: &u64) -> u64 {
        *value + *result
    }
    pub fn error(_: &u64) -> Error {
        Error::Rejected
    }
    #[allow(non_upper_case_globals)]
    pub const finished: Event<u64, u64> = Event {
        source: |_| Principal::anonymous(),
        receive: |value, bytes| bytes.first().map(|b| *value + u64::from(*b)),
    };
}
pub mod operations {
    pub struct Operations;
    impl crate::generated::Bindings for Operations {
        fn apply(
            &self,
            _context: &cdk_rsx_takt::Context,
            value: &u64,
        ) -> cdk_rsx_takt::Known<u64, crate::memory::Error> {
            cdk_rsx_takt::Known::Ok(*value + 1)
        }
    }
}
