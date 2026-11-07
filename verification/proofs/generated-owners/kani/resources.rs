// Two independently allocated backing bytes. Fresh allocation is the only
// constructor of an Edge; the descriptor itself supplies no memory permission.
struct Image {a:Option<Box<u8>>,b:Option<Box<u8>>,created:u8,retired:u8,finishes:u8}
impl Image {fn new()->Self{Self{a:None,b:None,created:0,retired:0,finishes:0}}}
impl Storage for Image {
 fn frame_begin(&self,_:bool)->Result<()>{Ok(())}
 fn frame_finish(&mut self)->Result<()>{self.finishes+=1;Ok(())}
 fn frame_discard(&self){}
 fn allocate(&mut self,n:u64)->Result<Block>{if n!=1{return Err(Error::Bounds)}self.created+=1;match self.created{
  1=>{self.a=Some(Box::new(0));Ok(Block{offset:1,generation:1})},
  2=>{self.b=Some(Box::new(0));Ok(Block{offset:2,generation:1})},_=>Err(Error::Bounds)}}
 fn deallocate(&mut self,b:Block)->Result<()>{if b.generation()!=1{return Err(Error::Bounds)}let edge=match b.offset(){1=>self.a.take(),2=>self.b.take(),_=>None};if edge.is_none(){return Err(Error::Bounds)}drop(edge);self.retired+=1;Ok(())}
 fn resize(&mut self,_:Block,_:u64)->Result<Block>{Err(Error::Bounds)}
 fn len(&self,b:Block)->Result<u64>{if b.generation()!=1{return Err(Error::Bounds)}match b.offset(){1 if self.a.is_some()=>Ok(1),2 if self.b.is_some()=>Ok(1),_=>Err(Error::Bounds)}}
 fn read(&self,b:Block,at:u64,out:&mut[u8])->Result<()>{self.len(b)?;if at!=0||out.len()!=1{return Err(Error::Bounds)}out[0]=match b.offset(){1=>**self.a.as_ref().unwrap(),_=>**self.b.as_ref().unwrap()};Ok(())}
 fn write(&mut self,b:Block,at:u64,v:&[u8])->Result<()>{self.len(b)?;if at!=0||v.len()!=1{return Err(Error::Bounds)}match b.offset(){1=>**self.a.as_mut().unwrap()=v[0],_=>**self.b.as_mut().unwrap()=v[0]};Ok(())}
}
