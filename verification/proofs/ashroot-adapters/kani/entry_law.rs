// Explicit standard Entry ownership-law seam, not std BTreeMap or SDK Map.
// One admitted primary slot plus an independently owned neighbor. Every guard
// borrows the actual Option owner exclusively; no unchecked outcomes are used.
mod entry_law {
 pub struct EntryImage<V>{pub(super) target:Option<V>,pub(super) neighbor:Option<V>}
 pub enum Entry<'a,V>{Vacant(VacantEntry<'a,V>),Occupied(OccupiedEntry<'a,V>)}
 pub struct VacantEntry<'a,V>{slot:&'a mut Option<V>}
 pub struct OccupiedEntry<'a,V>{slot:&'a mut Option<V>}
 impl<V> EntryImage<V>{
  pub fn new(target:V,neighbor:V)->Self{Self{target:Some(target),neighbor:Some(neighbor)}}
  // All admitted clients below select key zero. This seam does not model the
  // arbitrary ordered-key/tree contract of BTreeMap.
  pub fn entry(&mut self,key:u8)->Entry<'_,V>{assert!(key==0,"affine Entry law admits only primary key zero");if self.target.is_some(){Entry::Occupied(OccupiedEntry{slot:&mut self.target})}else{Entry::Vacant(VacantEntry{slot:&mut self.target})}}
  pub fn get(&self,key:&u8)->Option<&V>{match key{0=>self.target.as_ref(),1=>self.neighbor.as_ref(),_=>None}}
  pub fn contains_key(&self,key:&u8)->bool{self.get(key).is_some()}
  pub fn len(&self)->usize{usize::from(self.target.is_some())+usize::from(self.neighbor.is_some())}
 }
 impl<'a,V> VacantEntry<'a,V>{pub fn insert(self,value:V)->&'a mut V{*self.slot=Some(value);self.slot.as_mut().unwrap()}}
 impl<V> OccupiedEntry<'_,V>{
  pub fn get(&self)->&V{self.slot.as_ref().unwrap()}
  pub fn insert(&mut self,value:V)->V{self.slot.replace(value).unwrap()}
  pub fn remove(self)->V{self.slot.take().unwrap()}
 }
}
use entry_law::EntryImage;
