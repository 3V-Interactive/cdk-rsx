// A real owned payload; the ledger observes Drop but grants no authority.
use std::cell::Cell;
thread_local! {static DROPS:Cell<[u8;3]>=const{Cell::new([0;3])};}
struct Payload {tag:u8,byte:u8}
impl Drop for Payload {fn drop(&mut self){let mut v=DROPS.get();v[self.tag as usize]+=1;DROPS.set(v);}}
// GlobalData is the explicitly substituted transient admission marker, not
// NyxusData or a retained-allocation/admission proof.
unsafe impl GlobalData for u8 {const __NYXUS_POLICY:[u8;32]=[0;32];}
unsafe impl GlobalData for Payload {const __NYXUS_POLICY:[u8;32]=[0;32];}
struct Row {payload:Box<Payload>}
unsafe impl GlobalData for Row {const __NYXUS_POLICY:[u8;32]=[0;32];}
fn row(tag:u8,byte:u8)->Row {Row{payload:Box::new(Payload{tag,byte})}}
fn address(row:&Row)->*const Payload {std::ptr::from_ref(&*row.payload)}
fn drops()->[u8;3]{DROPS.get()}
fn fixture(old:u8,neighbor:u8)->(Map<u8,Row>,Context<'static>){
 DROPS.set([0;3]);let mut rows=Map::new();rows.insert(0,row(0,old));rows.insert(1,row(1,neighbor));
 static RESOURCES:Resources=Resources{};
 (rows,Context::new(&RESOURCES))
}
