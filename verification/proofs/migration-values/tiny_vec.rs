// Explicit finite sequence embedding, not an equivalence theorem for std Vec.
// Six initialized Option slots suffice for this cohort's frames (2), child
// sizes (2), entries (2) and final observer rows (5). No operation is trusted.
pub struct Vec<T> {data:[Option<T>;6],len:usize}
impl<T> Vec<T> {
    pub fn new()->Self {Self{data:[const {None};6],len:0}}
    pub fn len(&self)->usize {self.len}
    pub fn is_empty(&self)->bool {self.len==0}
    pub fn push(&mut self,value:T) {
        crate::model_vector_room(self.len<6 && self.data[self.len].is_none());
        self.data[self.len]=Some(value);self.len+=1;
    }
    pub fn pop(&mut self)->Option<T> {
        if self.len==0 {None} else {self.len-=1;self.data[self.len].take()}
    }
    pub fn last_mut(&mut self)->Option<&mut T> {
        if self.len==0 {None} else {self.data[self.len-1].as_mut()}
    }
    pub fn iter(&self)->Iter<'_,T> {Iter{vector:self,position:0}}
}
impl<T> core::ops::Index<usize> for Vec<T> {
    type Output=T;
    fn index(&self,index:usize)->&T {crate::model_vector_index(index,self.len);self.data[index].as_ref().unwrap()}
}
pub struct Iter<'a,T> {vector:&'a Vec<T>,position:usize}
impl<'a,T> Iterator for Iter<'a,T> {
    type Item=&'a T;
    fn next(&mut self)->Option<Self::Item> {
        if self.position==self.vector.len {None} else {let i=self.position;self.position+=1;self.vector.data[i].as_ref()}
    }
}
pub struct IntoIter<T> {vector:Vec<T>,position:usize}
impl<T> Iterator for IntoIter<T> {
    type Item=T;
    fn next(&mut self)->Option<T> {
        if self.position==self.vector.len {None} else {let i=self.position;self.position+=1;self.vector.data[i].take()}
    }
}
impl<T> IntoIterator for Vec<T> {
    type Item=T;type IntoIter=IntoIter<T>;
    fn into_iter(self)->Self::IntoIter {IntoIter{vector:self,position:0}}
}
impl<T> FromIterator<T> for Vec<T> {
    fn from_iter<I:IntoIterator<Item=T>>(iter:I)->Self {let mut out=Self::new();for value in iter {out.push(value)}out}
}
