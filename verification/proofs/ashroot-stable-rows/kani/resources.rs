// Concrete lawful exclusive lower Storage: each fresh identity owns one actual
// independently initialized Box byte; descriptors do not create permission.
struct Image {a:Option<Box<u8>>,b:Option<Box<u8>>,c:Option<Box<u8>>,created:u8,retired:[u8;3],finishes:u8}
impl Image{fn new()->Self{Self{a:None,b:None,c:None,created:0,retired:[0;3],finishes:0}}}
impl Storage for Image {
 fn frame_begin(&self,_:bool)->Result<()>{Ok(())}
 fn frame_finish(&mut self)->Result<()>{self.finishes+=1;Ok(())}
 fn frame_discard(&self){}
 fn allocate(&mut self,n:u64)->Result<Block>{if n!=1{return Err(Error::Bounds)}self.created+=1;match self.created{
  1=>{self.a=Some(Box::new(0));Ok(Block{offset:1,generation:1})},2=>{self.b=Some(Box::new(0));Ok(Block{offset:2,generation:1})},3=>{self.c=Some(Box::new(0));Ok(Block{offset:3,generation:1})},_=>Err(Error::Bounds)}}
 fn deallocate(&mut self,b:Block)->Result<()>{if b.generation()!=1{return Err(Error::Bounds)}let edge=match b.offset(){1=>self.a.take(),2=>self.b.take(),3=>self.c.take(),_=>None};if edge.is_none(){return Err(Error::Bounds)}drop(edge);self.retired[(b.offset()-1) as usize]+=1;Ok(())}
 fn resize(&mut self,_:Block,_:u64)->Result<Block>{Err(Error::Bounds)}
 fn len(&self,b:Block)->Result<u64>{if b.generation()!=1{return Err(Error::Bounds)}match b.offset(){1 if self.a.is_some()=>Ok(1),2 if self.b.is_some()=>Ok(1),3 if self.c.is_some()=>Ok(1),_=>Err(Error::Bounds)}}
 fn read(&self,b:Block,at:u64,out:&mut[u8])->Result<()>{self.len(b)?;if at!=0||out.len()!=1{return Err(Error::Bounds)}out[0]=match b.offset(){1=>**self.a.as_ref().unwrap(),2=>**self.b.as_ref().unwrap(),_=>**self.c.as_ref().unwrap()};Ok(())}
 fn write(&mut self,b:Block,at:u64,v:&[u8])->Result<()>{self.len(b)?;if at!=0||v.len()!=1{return Err(Error::Bounds)}match b.offset(){1=>**self.a.as_mut().unwrap()=v[0],2=>**self.b.as_mut().unwrap()=v[0],_=>**self.c.as_mut().unwrap()=v[0]};Ok(())}
}
struct Row{edge:Block,scalar:u8}
impl Codec for Row {
 const SIZE:usize=17;const __CODEC_POLICY:[u8;32]=[1;32];
 fn encode(&self,out:&mut[u8]){self.edge.encode(&mut out[..16]);out[16]=self.scalar;}
 fn decode(bytes:&[u8])->Result<Self>{if bytes.len()!=17{return Err(Error::Bounds)}Ok(Self{edge:Block::decode(&bytes[..16])?,scalar:bytes[16]})}
}
unsafe impl HylixValue for Row {fn retire(self,s:&mut dyn Storage)->Result<()>{s.deallocate(self.edge)}}
fn fresh<'s>(owners:&'s ownership::Owners,value:u8)->ownership::Owned<'s,Row>{unsafe{owners.__produce(||with_storage(|s|{let edge=s.allocate(1)?;s.write(edge,0,&[value])?;Ok(Row{edge,scalar:value})}).unwrap())}}
fn byte(row:&Row)->u8{with_storage(|s|{let mut out=[0];s.read(row.edge,0,&mut out)?;Ok(out[0])}).unwrap()}
type AppResult<T>=core::result::Result<T,AppError>;
