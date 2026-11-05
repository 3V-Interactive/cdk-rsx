//! Ordinary callee expressions run before arguments, even for function items.
//! These valid native loans model call order only; they do not prove Perm rules.
struct Header { words: [u64; 1], marker: u64 }
unsafe fn shared<'a>(pointer: *const Header, _permission: ()) -> &'a Header {
    unsafe { &*pointer }
}
unsafe fn exclusive<'a>(pointer: *mut Header, _permission: ()) -> &'a mut Header {
    unsafe { &mut *pointer }
}
fn tag(trace: &mut usize, value: usize) { *trace = *trace * 10 + value; }

fn main() {
    let mut header = Header { words: [7], marker: 13 };
    let pointer = &mut header as *mut Header;
    let mut calls = 0;
    let quiet = unsafe { (*pointer).words[0] };
    assert_eq!((quiet, calls), (7, 0));
    let observed = unsafe { (*({ calls += 1; shared })(pointer, ())).words[0] };
    assert_eq!((observed, calls), (7, 1));
    let observed = unsafe { (*({ calls += 1; shared })(pointer, ())).marker };
    assert_eq!((observed, calls), (13, 2));
    let observed = unsafe { (*({ calls += 1; exclusive })(pointer, ())).marker };
    assert_eq!((observed, calls), (13, 3));
    unsafe { (*({ calls += 1; exclusive })(pointer, ())).words[0] = 42; }
    assert_eq!((header.words[0], calls), (42, 4));

    let mut trace = 0;
    let observed = unsafe {
        (*({ tag(&mut trace, 1); shared })(pointer, { tag(&mut trace, 2); () })).marker
    };
    assert_eq!((observed, trace), (13, 12));
    trace = 0;
    let permission = { tag(&mut trace, 2); () };
    let observed = unsafe { (*({ tag(&mut trace, 1); shared })(pointer, permission)).marker };
    assert_eq!((observed, trace), (13, 21));
    trace = 0;
    unsafe {
        (*({ tag(&mut trace, 1); exclusive })(pointer, { tag(&mut trace, 2); () })).words[0] = 9;
    }
    assert_eq!((header.words[0], trace), (9, 12));
    trace = 0;
    let permission = { tag(&mut trace, 2); () };
    unsafe { (*({ tag(&mut trace, 1); exclusive })(pointer, permission)).words[0] = 10; }
    assert_eq!((header.words[0], trace), (10, 21));
    println!("CALLEE_EFFECT_ONCE; CALLEE_BEFORE_PERMISSION_ARGUMENT; SHARED_AND_MUTABLE_VALUE_AND_PLACE");
}
