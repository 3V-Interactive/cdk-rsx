use core::mem::MaybeUninit;
include!(concat!(env!("TRIPWIRE_PROOFS"), "/kani/publication_support.rs"));
struct Virtual;
impl Source for Virtual {
    fn len(&self) -> usize { usize::MAX }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { panic!("virtual source copied") }
}
fn main() {
    let input = *b"0123456789abcdef";
    let source = SliceSource::new(&input);
    let parent = SourceWindow::new(&source, 2..14).unwrap();
    let child = parent.slice(3..9).unwrap();
    let mut storage = [0x7b; 10];
    child.copy_range(1, &mut storage[2..6]).unwrap();
    assert_eq!(storage, [0x7b,0x7b,b'6',b'7',b'8',b'9',0x7b,0x7b,0x7b,0x7b]);
    assert_eq!(child.borrow_range(1,4).unwrap().as_ptr(), input[6..].as_ptr());
    let mut uninit = [MaybeUninit::uninit();4];
    let pointer = uninit.as_mut_ptr().cast::<u8>();
    let initialized = child.copy_range_uninit(1,&mut uninit).unwrap();
    assert_eq!(initialized.as_mut_ptr(),pointer);
    assert_eq!(initialized,b"6789");
    assert_eq!(BytesView::<16>::new(&child,1,4).read_in(Global).unwrap(),b"6789");
    let virtual_source = Virtual;
    let edge = SourceWindow::new(&virtual_source,usize::MAX..usize::MAX).unwrap();
    assert!(edge.slice(0..0).unwrap().copy_range(0,&mut []).is_ok());
    assert!(edge.copy_range(usize::MAX,&mut [0]).is_err());
    assert!(SourceWindow::new(&virtual_source,7..3).is_err());
    for count in 1..=4 {
        let partial=PartialFailure{calls:Cell::new(0),changed:Cell::new(false)};
        assert!(matches!(BytesView::<8>::new(&partial,0,count).read_in(Global),Err(Error::Source)));
        assert_eq!(partial.calls.get(),1); assert!(partial.changed.get());
        let foreign=ForeignSource{calls:Cell::new(0)};
        assert!(matches!(BytesView::<8>::new(&foreign,0,count).read_in(Global),Err(Error::Source)));
        assert_eq!(foreign.calls.get(),1);
    }
    let short=ShortSource{calls:Cell::new(0)};
    assert!(matches!(BytesView::<8>::new(&short,0,4).read_in(Global),Err(Error::Source)));
    assert_eq!(short.calls.get(),1);
    println!("TRIPWIRE_WINDOW_NATIVE_OK");
}
