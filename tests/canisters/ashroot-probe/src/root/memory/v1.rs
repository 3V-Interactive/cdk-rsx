ashroot::memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) fleet: crate::driver::SourceMemory,
    }
}
