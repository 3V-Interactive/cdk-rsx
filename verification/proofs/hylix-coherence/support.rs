// Fixed owning Scoped residents; no pool construction or physical-provider origin.
fn resident_seed(first: [u64;64], second: [u64;64], dirty: bool) -> State {
    let mut state = State { segments: HashMap::with_capacity_and_hasher(2, Default::default()),
        fifo: VecDeque::from([0,512]), dirty: Vec::with_capacity(2),
        pools: Vec::new(), stats: WorkingSetStats::default() };
    for (offset, words, position, start) in [(0,first,0,8),(512,second,1,24)] {
        state.segments.insert(offset, Rc::new(Segment { buffer: Buffer::Scoped(words.to_vec()),
            dirty_start: Cell::new(if dirty { start } else { usize::MAX }),
            dirty_end: Cell::new(if dirty { start+8 } else { 0 }), dirty_position: Cell::new(position) }));
    }
    if dirty { state.dirty.extend_from_slice(&[0,512]); }
    state
}
// Exact two-position representation predicate. Fixed cases avoid expanding
// impossible Vec-length iterations under the word-owner unwind66 bound.
fn coherent_pair(dirty:&[u64],first:Option<&Segment>,second:Option<&Segment>,detached:Option<(u64,&Segment)>)->bool {
    if dirty.len()>2 || (dirty.len()==2 && dirty[0]==dirty[1]) {return false;}
    if (dirty.len()>0 && dirty[0]!=0 && dirty[0]!=512)
        || (dirty.len()>1 && dirty[1]!=0 && dirty[1]!=512)
        || detached.is_some_and(|(key,_)|key!=0 && key!=512) {return false;}
    let valid=|key,resident:Option<&Segment>| {
        let extra=detached.filter(|(id,_)|*id==key).map(|(_,s)|s);
        if resident.is_some() && extra.is_some() {return false;}
        let at_zero=dirty.len()>0 && dirty[0]==key;
        let at_one=dirty.len()>1 && dirty[1]==key;
        match resident.or(extra) {
            Some(segment)=>match segment.range() {
                Some((start,end))=>start<end && end<=segment.buffer.len() && (at_zero||at_one)
                    && segment.dirty_position.get()==if at_zero {0} else {1},
                None=>!at_zero && !at_one,
            },
            None=>!at_zero && !at_one,
        }
    };
    valid(0,first) && valid(512,second)
}
fn coherent(state:&State,detached:Option<(u64,&Segment)>)->bool {
    let first=state.segments.get(&0).map(|s|s.as_ref());
    let second=state.segments.get(&512).map(|s|s.as_ref());
    state.segments.len()==usize::from(first.is_some())+usize::from(second.is_some())
        && coherent_pair(&state.dirty,first,second,detached)
}
fn coherent_core(index:&DirtyIndex,first:Option<&Segment>,second:Option<&Segment>,detached:Option<(u64,&Segment)>)->bool {
    coherent_pair(&index.dirty,first,second,detached)
}
struct DirtyIndex { dirty: Vec<u64>, stats: WorkingSetStats }
fn local_seed(first:[u64;64],second:[u64;64],dirty:bool)->(DirtyIndex,Rc<Segment>,Rc<Segment>) {
    let segment=|words:[u64;64],position,start| Rc::new(Segment { buffer:Buffer::Scoped(words.to_vec()),
        dirty_start:Cell::new(if dirty {start} else {usize::MAX}),dirty_end:Cell::new(if dirty {start+8} else {0}),dirty_position:Cell::new(position) });
    let mut index=DirtyIndex {dirty:Vec::with_capacity(2),stats:WorkingSetStats::default()};
    if dirty {index.dirty.extend_from_slice(&[0,512]);}
    (index,segment(first,0,8),segment(second,1,24))
}
struct Image {
    bytes: [u8;1024], writes: [(u64,usize);2], count: usize, fail_on: Option<usize>,
}
// One exclusive initialized native image. Observer fields never expose its bytes.
// This is an admitted host Memory fixture, not an IC stable-world constructor.
unsafe impl Memory for Image {
    fn len(&self)->u64 { 1024 }
    fn grow_to(&mut self,end:u64)->Result<()> { if end<=1024 { Ok(()) } else { Err(Error::Bounds) } }
    fn read(&self,at:u64,out:&mut[u8])->Result<()> {
        let start=usize::try_from(at).map_err(|_|Error::Bounds)?;
        let end=start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);Ok(())
    }
    fn write(&mut self,at:u64,input:&[u8])->Result<()> {
        let start=usize::try_from(at).map_err(|_|Error::Bounds)?;
        let end=start.checked_add(input.len()).ok_or(Error::Bounds)?;
        let output=self.bytes.get_mut(start..end).ok_or(Error::Bounds)?;
        self.writes[self.count]=(at,input.len());self.count+=1;
        if self.fail_on==Some(self.count) {
            if !input.is_empty() { output[0]=input[0]; }
            return Err(Error::Bounds);
        }
        output.copy_from_slice(input);Ok(())
    }
}
fn working_seed(state:State,fail_on:Option<usize>)->WorkingSet<Image> {
    WorkingSet { memory:RefCell::new(Image { bytes:[0;1024], writes:[(0,0);2], count:0, fail_on }),
        state:RefCell::new(state),config:WorkingSetConfig { segment_bytes:512,max_segments:2,retain_clean:true },
        active:Cell::new(true),writable:Cell::new(true),views:Cell::new(0) }
}
