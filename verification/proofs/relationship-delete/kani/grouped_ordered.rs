impl Ordered{
 fn conflict(&self,key:u8,skip:Option<u8>)->Option<u8>{for id in 0..N{if Some(id as u8)!=skip&&self.entries[id]==Some(key){return Some(id as u8)}}None}
 fn insert(&mut self,key:u8,id:u8){assert!(self.entries[id as usize].is_none(),"LOWER_GROUP_INSERT_FRESH_PAIR");self.entries[id as usize]=Some(key);}
 fn remove(&mut self,key:u8,id:u8){assert!(self.entries[id as usize]==Some(key),"LOWER_GROUP_REMOVE_EXACT_PAIR");self.entries[id as usize]=None;}
}
