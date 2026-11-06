use creusot_std::prelude::*;
pub struct Image<'a> { pub bytes: &'a mut [u8] }
impl Image<'_> {
    #[ensures(result@ == self.bytes@.len())]
    pub fn len(&self) -> u64 { self.bytes.len() as u64 }

 #[ensures(^(^self).bytes == ^self.bytes)]
 #[ensures((^self).bytes@.len() == self.bytes@.len())]
 #[ensures((^work)@.len() == work@.len())]
 #[ensures((result == Ok(())) == (source@ + work@.len() <= self.bytes@.len() && target@ + work@.len() <= self.bytes@.len()))]
 #[ensures(forall<i> 0 <= i && i < self.bytes@.len() ==> (^self).bytes@[i] ==
   if result == Ok(()) && target@ <= i && i < target@ + work@.len() {self.bytes@[source@ + i - target@]} else {self.bytes@[i]})]
 #[ensures(forall<i> 0 <= i && i < work@.len() ==> (^work)@[i] == if result == Ok(()) {self.bytes@[source@ + i]} else {work@[i]})]
 pub fn transfer(&mut self, source:u64, target:u64, work:&mut[u8])->Result<(),()> {
  if source > self.bytes.len() as u64 || target > self.bytes.len() as u64 {return Err(());}
  let from = source as usize;let to=target as usize;
  if work.len() > self.bytes.len() - from || work.len() > self.bytes.len() - to {return Err(());}
  let count=work.len();
  work.copy_from_slice(&self.bytes[from..from+count]);
  self.bytes[to..to+count].copy_from_slice(work);
  Ok(())
 }
}
