//! Actual emitted lifecycle and actual Store finish/write bodies, controlled leaves.
include!("context.rs");
include!("lifecycle.rs");
mod frames {
    use std::{cell::RefCell,marker::PhantomData};
    type Result<T> = std::result::Result<T,()>;
    struct Error;
    impl Error { #[allow(non_upper_case_globals)] const Hylix:()=(); }
    #[derive(Default)] pub struct Store;
    pub struct Scope<'s> { cx:&'s Context<'s>, marker:PhantomData<&'s ()> }
    struct Entry { identity:u8, destroy:fn(&Context<'_>,u8)->Result<()> }
    struct Records;
    impl Records { fn finish(&self)->Result<()> { super::event(6); Ok(()) } }
    struct Context<'s> { pending:RefCell<Vec<Entry>>, records:Records, marker:PhantomData<&'s Store> }
    impl<'s> Context<'s> {
        fn new(_: &'s Store,_:bool)->Self {
            Self { pending:RefCell::new(vec![Entry { identity:1,destroy:destroy }]),records:Records,marker:PhantomData }
        }
        fn no_loans(&self)->Result<()> { super::event(3); Ok(()) }
    }
    include!("finish.rs");
    fn destroy(cx:&Context<'_>,id:u8)->Result<()> {
        super::event(5);
        if id==1 { cx.pending.borrow_mut().push(Entry { identity:2,destroy }); }
        Ok(())
    }
    mod cdk_rsx_engine_hylix { pub fn check_no_loans()->Result<(),()> { super::super::event(4); Ok(()) } }
    fn fatal(_:())->! { panic!("controlled fatal") }
    struct Active;
    impl Active { fn enter(_: &Context<'_>)->Result<Self> {super::event(1);Ok(Self)} }
    impl Drop for Active {fn drop(&mut self) {super::event(7);} }
    include!("write.rs");
    pub fn run(error:bool) {
        super::TRACE.set(0);
        let result=execute_write(&Store,|scope| {let _=scope.cx;super::event(2);if error {Err(())} else {Ok(())}});
        assert_eq!(result.is_err(),error);
        assert_eq!(super::TRACE.get(),12345567,"NATIVE_ORDINARY_ERR_FINALIZES_FRAME");
    }
}
mod provider {
    type Result<T> = std::result::Result<T,()>;
    trait Storage {
        fn frame_begin(&self,writable:bool)->Result<()>;
        fn frame_finish(&mut self)->Result<()>;
        fn frame_discard(&self);
    }
    struct Memory { fail:bool }
    impl Storage for Memory {
        fn frame_begin(&self,writable:bool)->Result<()> {assert!(writable);super::event(8);Ok(())}
        fn frame_finish(&mut self)->Result<()> {super::event(9);if self.fail {Err(())} else {Ok(())}}
        fn frame_discard(&self) {super::event(0);}
    }
    enum Active { Write(*mut (dyn Storage+'static)) }
    fn enter<R>(active:Active,f:impl FnOnce()->Result<R>)->Result<R> {
        let Active::Write(pointer)=active;assert!(!pointer.is_null());f()
    }
    include!("working.rs");
    include!("using.rs");
    pub fn run(fail:bool,error:bool) {
        super::TRACE.set(0);
        let mut memory=Memory { fail };
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
            using(&mut memory,|| {super::event(2);if error {Err(())} else {Ok(())}})));
        if fail {assert!(result.is_err());assert_eq!(super::TRACE.get(),8290,"NATIVE_PROVIDER_FAILURE_FATAL_AND_DISCARD");}
        else {assert_eq!(result.unwrap().is_err(),error);assert_eq!(super::TRACE.get(),829,"NATIVE_PROVIDER_ORDINARY_ERR_FLUSHES");}
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    reset(false,true);assert_eq!(__cdk_rsx_restore_root(),Ok(()));assert_eq!(TRACE.get(),1214);
    reset(true,true);assert_eq!(__cdk_rsx_restore_root(),Err(Error));assert_eq!(TRACE.get(),12);assert!(!PUBLISHED.get());
    reset(false,false);assert!(std::panic::catch_unwind(__cdk_rsx_restore_root).is_err());assert!(!PUBLISHED.get());
    reset(false,true);assert_eq!(__cdk_rsx_initialize_root(()),Ok(()));assert!(PUBLISHED.get());
    frames::run(false);frames::run(true);
    for fail in [false,true] {for error in [false,true] {provider::run(fail,error);}}
    println!("MIGRATION_NATIVE_OK");
}
