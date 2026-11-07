use std::cell::Cell;
// Lawful caller-owned zero-capacity provider. This bridge exercises actual
// frame/loan control, not allocation or field-memory permission.
struct Provider {word:u8,begins:Cell<u8>,finishes:u8,discards:Cell<u8>}
impl Provider {fn new(word:u8)->Self{Self{word,begins:Cell::new(0),finishes:0,discards:Cell::new(0)}}}
impl Storage for Provider {
 fn frame_begin(&self,_:bool)->Result<()>{self.begins.set(self.begins.get()+1);Ok(())}
 fn frame_finish(&mut self)->Result<()>{self.finishes+=1;Ok(())}
 fn frame_discard(&self){self.discards.set(self.discards.get()+1);}
 fn allocate(&mut self,_:u64)->Result<Block>{Err(Error::Bounds)}
 fn deallocate(&mut self,_:Block)->Result<()>{Err(Error::Bounds)}
 fn resize(&mut self,_:Block,_:u64)->Result<Block>{Err(Error::Bounds)}
 fn len(&self,_:Block)->Result<u64>{Err(Error::Bounds)}
 fn read(&self,_:Block,_:u64,_:&mut[u8])->Result<()>{Err(Error::Bounds)}
 fn write(&mut self,_:Block,_:u64,_:&[u8])->Result<()>{Err(Error::Bounds)}
}
struct Plain(u8);
impl Codec for Plain {
 const __CODEC_POLICY:[u8;32]=[1;32];const SIZE:usize=1;
 fn encode(&self,out:&mut[u8]){out[0]=self.0;}
 fn decode(bytes:&[u8])->Result<Self>{if bytes.len()!=1{return Err(Error::Bounds)}Ok(Self(bytes[0]))}
}
unsafe impl HylixValue for Plain {fn retire(self,_:&mut dyn Storage)->Result<()>{Ok(())}}
