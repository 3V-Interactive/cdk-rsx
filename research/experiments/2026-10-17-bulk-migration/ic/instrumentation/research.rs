//! Research snapshot only; never part of the production Store.
//! Observes every shared-counter write, including allocate-before-free peaks.
use super::*;
use std::collections::BTreeMap;
#[derive(Default)]
struct Trace {
    enabled:bool,
    initial_bytes:u64, bytes:u64, peak_bytes:u64,
    initial_reserved:u64, reserved:u64, peak_reserved:u64,
    source:Option<ResourceId>,target:Option<ResourceId>,
    freed:BTreeMap<u64,(u64,u64)>,free_count:u64,reused:u64,reused_bytes:u64,
    samples:Vec<[u64;5]>,
}
thread_local! {static TRACE:RefCell<Trace>=RefCell::new(Trace::default());}
pub fn begin(bytes:u64,reserved:u64) {
    TRACE.with(|t|*t.borrow_mut()=Trace {enabled:true,initial_bytes:bytes,bytes,peak_bytes:bytes,
        initial_reserved:reserved,reserved,peak_reserved:reserved,..Default::default()});
}
pub fn resources(source:ResourceId,target:ResourceId) {
    TRACE.with(|t| {let mut t=t.borrow_mut();assert!(t.enabled);
        if let Some(saved)=t.source {assert_eq!(saved,source);assert_eq!(t.target,Some(target));}
        t.source=Some(source);t.target=Some(target);
    });
}
pub fn header_write(offset:u64,bytes:&[u8]) {
    TRACE.with(|t| {let mut t=t.borrow_mut();if !t.enabled {return;}
        let covered=|field:u64|->Option<u64> {
            if offset<=field && field+8<=offset.saturating_add(bytes.len() as u64) {
                let at=(field-offset) as usize;Some(u64::from_le_bytes(bytes[at..at+8].try_into().unwrap()))
            } else {None}
        };
        if let Some(value)=covered(H_BYTES) {t.bytes=value;t.peak_bytes=t.peak_bytes.max(value);}
        if let Some(value)=covered(H_GROUP_RESERVED) {t.reserved=value;t.peak_reserved=t.peak_reserved.max(value);}
    });
}
pub fn source_free(resource:ResourceId,id:BlockId,order:u64,flags:u64) {
    TRACE.with(|t| {let mut t=t.borrow_mut();
        if t.enabled && Some(resource)==t.source && flags==0 {
            t.free_count+=1;t.freed.insert(id.offset,(id.incarnation,MIN_BLOCK<<order));
        }
    });
}
pub fn allocation(resource:ResourceId,id:BlockId,order:u64) {
    TRACE.with(|t| {let mut t=t.borrow_mut();
        if t.enabled && Some(resource)==t.target {
            if let Some((old,size))=t.freed.remove(&id.offset) {
                assert_ne!(old,id.incarnation);let next=MIN_BLOCK<<order;
                t.reused+=1;t.reused_bytes+=size.min(next);
                if t.samples.len()<16 {t.samples.push([id.offset,old,id.incarnation,size,next]);}
            }
        }
    });
}
pub fn finish() {TRACE.with(|t|t.borrow_mut().enabled=false);}
pub fn report()->Vec<u64> {TRACE.with(|t| {let t=t.borrow();
    let mut out=vec![t.initial_bytes,t.peak_bytes,t.bytes,t.initial_reserved,t.peak_reserved,t.reserved,t.free_count,t.reused,t.reused_bytes,t.samples.len() as u64];
    for sample in &t.samples {out.extend(sample);}out
})}
