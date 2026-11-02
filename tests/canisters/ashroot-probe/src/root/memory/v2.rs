ashroot::memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) fleet: ashroot::Memory<crate::schema::v2::Fleet>,
    }
}
