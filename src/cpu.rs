use crate::RISCV;
mod decoder;

pub struct Cpu {
    pub state : RISCV,
}

impl Cpu {
    pub fn new(state : RISCV) -> Self {
        Cpu { state }
    }

    pub fn fetch(&mut self) {
        self.state.registers.ir = self.state.memory.read_32le(self.state.registers.pc as usize).unwrap();
    }

    pub fn decode(&mut self) {
        let inst = decoder::decode(self.state.registers.ir).unwrap();
    }

    pub fn execute(&mut self) {
        let ir = self.state.registers.ir;
        println!("ir: {ir}");
    }
}