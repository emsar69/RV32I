pub struct Memory {
    pub raw : Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub enum MemError {
    OutOfBounds
}

impl Memory {
    pub fn new(size : usize) -> Self {
        Memory { raw: vec![0; size] }
    }

    pub fn read_32le(&self, addr : usize) -> Result<u32, MemError> {
        match self.raw.get(addr..addr+4) {
            None => Err(MemError::OutOfBounds),
            Some(_) => Ok(self.raw[addr] as u32 |
                ((self.raw[addr+1] as u32) << 8) |
                ((self.raw[addr+2] as u32) << 16) |
                ((self.raw[addr+3] as u32) << 24))
        }
    }
}