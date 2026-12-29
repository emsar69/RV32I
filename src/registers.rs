pub struct Registers {
    pub x : [u32; 32],
    pub pc : u32,

    /* INTERNAL REGISTERS */
    pub ir : u32,
}

impl Registers {
    pub fn new() -> Self {
        Registers { x: [0; 32], pc: 0, ir: 0 }
    }

    pub fn get_x(&self, idx : usize) -> Result<u32, &'static str> {
        if idx == 0 { return Ok(0) };
        if idx > 31 { return Err("Out of index!") };
        Ok(self.x[idx])
    }

    pub fn set_x(&mut self, val : u32, idx : usize) -> Result<(), &'static str> {
        if idx == 0 { return Ok(()) };
        if idx > 31 { return Err("Out of index!") };
        Ok(self.x[idx] = val)
    }
}