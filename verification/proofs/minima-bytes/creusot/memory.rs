// Owning native byte provider. No second image or writable observer exists.

pub struct Image<'a> { pub bytes: &'a mut [u8] }
unsafe impl Memory for Image<'_> {
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<(), ()> {
        if offset > self.bytes.len() as u64 { return Err(()); }
        let start = offset as usize;
        if input.len() > self.bytes.len() - start { return Err(()); }
        self.bytes[start..start + input.len()].copy_from_slice(input);
        Ok(())
    }
}
