//! A compact operation bytecode. Missing operand bytes are deterministically zero.
//! Handle indices are mapped to live objects by each target, preserving unsafe contracts.
pub struct Input<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Input<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }
    pub fn next(&mut self) -> Option<u8> {
        let value = self.bytes.get(self.offset).copied()?;
        self.offset += 1;
        Some(value)
    }
    pub fn byte(&mut self) -> u8 {
        self.next().unwrap_or(0)
    }
    pub fn word(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    pub fn pick(&mut self, count: usize) -> Option<usize> {
        if count == 0 {
            None
        } else {
            Some(self.word() as usize % count)
        }
    }
}
