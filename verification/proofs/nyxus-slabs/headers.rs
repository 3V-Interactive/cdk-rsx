// These callers own real distinct typed headers. The local helper theorem
// frames every counter/reserved byte; it does not assert a valid global Heap.
#[derive(Clone,Copy)]
struct Fields {free:u16,bump:u16,live:u16,reserved:[u8;SLAB_RESERVED]}
fn slab(domain:usize,fields:Fields)->Slab {
    Slab {previous:ptr::null_mut(),next:ptr::null_mut(),free:fields.free,bump:fields.bump,
        live:fields.live,domain:domain as u8,reserved:fields.reserved}
}
fn fields(node:&Slab)->Fields {Fields {free:node.free,bump:node.bump,live:node.live,reserved:node.reserved}}
fn payload_same(node:&Slab,before:Fields,r:usize,domain:usize)->bool {
    node.free==before.free && node.bump==before.bump && node.live==before.live
        && node.domain as usize==domain && node.reserved[r]==before.reserved[r]
}
struct Query {band:usize,class:usize,page_band:usize,order:usize,reserved:usize}
fn page()->PageHeader {
    PageHeader {previous:ptr::null_mut(),next:ptr::null_mut(),free:[0;TREE_WORDS],
        live_spans:0,available:0,nonempty_words:0,band:0}
}

fn prepend<const B:usize,const P:usize>(class:usize,domain:usize,populated:bool,
    data:[Fields;4],q:Query)->bool {
    let mut a=slab(domain,data[0]);let mut b=slab(domain,data[1]);
    let mut c=slab(domain,data[2]);let mut outside=slab(domain,data[3]);
    let ap=&mut a as *mut Slab;let bp=&mut b as *mut Slab;let cp=&mut c as *mut Slab;
    let dp=&mut outside as *mut Slab;
    a.previous=dp;a.next=cp; // stale links in an unlisted slab must be overwritten
    b.next=cp;c.previous=bp;
    let mut heap=AllocatorHeap::<B,P>::empty();
    let old=if populated {bp}else{ptr::null_mut()};
    heap.partial[domain][class]=old;
    heap.partial[domain][(class+1)%CLASSES]=dp;
    let mut outside_page=page();heap.pages[0][0]=&mut outside_page;
    let old_bin=heap.partial[q.band][q.class];let old_page=heap.pages[q.page_band][q.order];
    let af=fields(&a);let bf=fields(&b);let cf=fields(&c);let df=fields(&outside);
    unsafe {heap.link_slab(ap,class)};
    assert!(heap.partial[domain][class]==ap,"prepend publishes the supplied new header");
    assert!(a.previous.is_null() && a.next==old,"prepend retains exactly the old head");
    assert!(b.previous==if populated {ap}else{ptr::null_mut()},"old head reciprocal link only changes when populated");
    assert!(b.next==cp && c.previous==bp && c.next.is_null(),"prepend preserves the existing list suffix");
    assert!(outside.previous.is_null() && outside.next.is_null(),"unrelated slab links survive prepend");
    assert!(payload_same(&a,af,q.reserved,domain),"new header payload metadata survives prepend");
    assert!(payload_same(&b,bf,q.reserved,domain),"old head payload metadata survives prepend");
    assert!(payload_same(&c,cf,q.reserved,domain),"tail payload metadata survives prepend");
    assert!(payload_same(&outside,df,q.reserved,domain),"unrelated header payload survives prepend");
    assert!(heap.partial[q.band][q.class]==if q.band==domain && q.class==class {ap}else{old_bin},"all exterior partial bins survive prepend");
    assert!(heap.pages[q.page_band][q.order]==old_page,"all page bins survive slab prepend");
    a.next==old
}

fn unlink<const B:usize,const P:usize>(class:usize,domain:usize,kind:u8,
    data:[Fields;4],q:Query)->bool {
    let mut a=slab(domain,data[0]);let mut b=slab(domain,data[1]);
    let mut c=slab(domain,data[2]);let mut outside=slab(domain,data[3]);
    let ap=&mut a as *mut Slab;let bp=&mut b as *mut Slab;let cp=&mut c as *mut Slab;
    let dp=&mut outside as *mut Slab;
    if kind!=0 {a.next=bp;b.previous=ap;b.next=cp;c.previous=bp;}
    let selected=if kind<=1 {ap}else if kind==2 {bp}else{cp};
    let previous=unsafe {(*selected).previous};let next=unsafe {(*selected).next};
    let mut heap=AllocatorHeap::<B,P>::empty();heap.partial[domain][class]=ap;
    heap.partial[domain][(class+1)%CLASSES]=dp;
    let mut outside_page=page();heap.pages[0][0]=&mut outside_page;
    let old_bin=heap.partial[q.band][q.class];let old_page=heap.pages[q.page_band][q.order];
    let af=fields(&a);let bf=fields(&b);let cf=fields(&c);let df=fields(&outside);
    let old_a=(a.previous,a.next);let old_b=(b.previous,b.next);let old_c=(c.previous,c.next);
    unsafe {heap.unlink_slab(selected,class)};
    let expected=if kind==0 {ptr::null_mut()}else if kind==1 {bp}else{ap};
    assert!(heap.partial[domain][class]==expected,"unlink selects the exact surviving head");
    assert!(a.previous==if ap==next {previous}else{old_a.0},"first predecessor field obeys the unlink frame");
    assert!(a.next==if ap==previous {next}else{old_a.1},"first successor field obeys the unlink frame");
    assert!(b.previous==if bp==next {previous}else{old_b.0},"middle predecessor field obeys the unlink frame");
    assert!(b.next==if bp==previous {next}else{old_b.1},"middle successor field obeys the unlink frame");
    assert!(c.previous==if cp==next {previous}else{old_c.0},"last predecessor field obeys the unlink frame");
    assert!(c.next==if cp==previous {next}else{old_c.1},"last successor field obeys the unlink frame");
    assert!(payload_same(&a,af,q.reserved,domain),"first payload metadata survives unlink");
    assert!(payload_same(&b,bf,q.reserved,domain),"middle payload metadata survives unlink");
    assert!(payload_same(&c,cf,q.reserved,domain),"last payload metadata survives unlink");
    assert!(payload_same(&outside,df,q.reserved,domain),"unrelated payload metadata survives unlink");
    assert!(outside.previous.is_null() && outside.next.is_null(),"unrelated slab links survive unlink");
    assert!(heap.partial[q.band][q.class]==if q.band==domain && q.class==class {expected}else{old_bin},"all exterior partial bins survive unlink");
    assert!(heap.pages[q.page_band][q.order]==old_page,"all page bins survive slab unlink");
    (previous.is_null() || unsafe {(*previous).next==next}) &&
        (next.is_null() || unsafe {(*next).previous==previous}) && expected!=selected
}
