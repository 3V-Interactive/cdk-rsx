// Executable finite resident-map and initialized buffer allocation instances.
// The target is the selected load protocol, not std HashMap or pooled geometry.
#[derive(Default)]
struct ResidentMap { slots:[Option<(u64,Rc<Segment>)>;2] }
impl ResidentMap {
    fn len(&self)->usize {usize::from(self.slots[0].is_some())+usize::from(self.slots[1].is_some())}
    fn get(&self,key:&u64)->Option<&Rc<Segment>> {
        if self.slots[0].as_ref().is_some_and(|(k,_)|k==key) {return self.slots[0].as_ref().map(|(_,v)|v);}
        self.slots[1].as_ref().filter(|(k,_)|k==key).map(|(_,v)|v)
    }
    fn get_mut(&mut self,key:&u64)->Option<&mut Rc<Segment>> {
        let i=if self.slots[0].as_ref().is_some_and(|(k,_)|k==key) {0}else{1};
        self.slots[i].as_mut().filter(|(k,_)|k==key).map(|(_,v)|v)
    }
    fn remove(&mut self,key:&u64)->Option<Rc<Segment>> {
        let i=if self.slots[0].as_ref().is_some_and(|(k,_)|k==key) {0}else{1};
        if self.slots[i].as_ref().is_some_and(|(k,_)|k==key) {self.slots[i].take().map(|(_,v)|v)}else{None}
    }
    fn insert(&mut self,key:u64,value:Rc<Segment>)->Option<Rc<Segment>> {
        let i=if self.slots[0].as_ref().is_some_and(|(k,_)|*k==key) {0}
            else if self.slots[1].as_ref().is_some_and(|(k,_)|*k==key) {1}
            else if self.slots[0].is_none(){0}else if self.slots[1].is_none(){1}else{panic!("finite resident capacity")};
        self.slots[i].replace((key,value)).map(|(_,v)|v)
    }
}
impl State {
    fn buffer(&mut self,segment_bytes:usize)->Buffer {Buffer::Scoped(vec![0;segment_bytes/8])}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Error { Bounds, Overflow, InvalidInput(&'static str), Refill }
type Result<T> = core::result::Result<T,Error>;
trait Memory {
    fn read(&self,at:u64,out:&mut[u8])->Result<()>;
    fn write(&mut self,at:u64,bytes:&[u8])->Result<()>;
    fn abort(&self,error:Error)->! {panic!("model abort: {error:?}")}
}
struct Image { bytes:[u8;24],fail:Cell<bool>,writes:usize }
impl Memory for Image {
    fn read(&self,at:u64,out:&mut[u8])->Result<()> {
        let at=at as usize;
        let source=self.bytes.get(at..at+out.len()).ok_or(Error::Bounds)?;
        if self.fail.replace(false) {
            out[..3].copy_from_slice(&source[..3]);return Err(Error::Refill);
        }
        out.copy_from_slice(source);Ok(())
    }
    fn write(&mut self,at:u64,bytes:&[u8])->Result<()> {
        let at=at as usize;
        self.bytes.get_mut(at..at+bytes.len()).ok_or(Error::Bounds)?.copy_from_slice(bytes);
        self.writes+=1;Ok(())
    }
}
fn segment(word:u64)->Rc<Segment> {
    Rc::new(Segment{buffer:Buffer::Scoped(vec![word]),dirty_start:Cell::new(usize::MAX),dirty_end:Cell::new(0),dirty_position:Cell::new(0)})
}
fn world(victim:u64,neighbor:u64,bytes:[u8;24],reverse:bool)->WorkingSet<Image> {
    let mut state=State::default();
    state.segments.insert(0,segment(victim));state.segments.insert(8,segment(neighbor));
    state.mark_dirty(0,1,4);state.mark_dirty(8,2,7);
    if reverse {state.fifo.push_back(8);state.fifo.push_back(0);}else{state.fifo.push_back(0);state.fifo.push_back(8);}
    WorkingSet{memory:RefCell::new(Image{bytes,fail:Cell::new(true),writes:0}),state:RefCell::new(state),
        config:WorkingSetConfig{segment_bytes:8,max_segments:2,retain_clean:true},active:Cell::new(true),writable:Cell::new(true),views:Cell::new(0)}
}
