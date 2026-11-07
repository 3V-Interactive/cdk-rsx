use super::*;

pub struct Image<'a> { pub bytes: &'a mut [u8] }

impl Image<'_> {
    #[ensures((result == Ok(())) == (at@ <= self.bytes@.len() && at@+out@.len() <= self.bytes@.len()))]
    #[ensures((^out)@.len() == out@.len())]
    #[ensures(forall<i> 0 <= i && i < out@.len() ==> (^out)@[i] ==
        if result == Ok(()) {self.bytes@[at@+i]} else {out@[i]})]
    pub fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        if at > self.bytes.len() as u64 { return Err(Error::Bounds); }
        let start = at as usize;
        if out.len() > self.bytes.len()-start { return Err(Error::Bounds); }
        out.copy_from_slice(&self.bytes[start..start+out.len()]);
        Ok(())
    }

    #[ensures(^(^self).bytes == ^self.bytes)]
    #[ensures((^self).bytes@.len() == self.bytes@.len())]
    #[ensures((result == Ok(())) == (at@ <= self.bytes@.len() && at@+input@.len() <= self.bytes@.len()))]
    #[ensures(forall<i> 0 <= i && i < self.bytes@.len() ==> (^self).bytes@[i] ==
        if result == Ok(()) && at@ <= i && i < at@+input@.len() {input@[i-at@]} else {self.bytes@[i]})]
    pub fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        if at > self.bytes.len() as u64 { return Err(Error::Bounds); }
        let start = at as usize;
        if input.len() > self.bytes.len()-start { return Err(Error::Bounds); }
        self.bytes[start..start+input.len()].copy_from_slice(input);
        Ok(())
    }
}
