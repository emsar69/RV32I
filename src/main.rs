use crate::{cpu::Cpu, memory::Memory, registers::Registers};

mod cpu;
mod memory;
mod registers;
mod constants;

pub struct RISCV {
    pub registers : Registers,
    pub memory : Memory,
}

fn main() {
    let state = RISCV {
        registers: Registers::new(),
        memory: Memory::new(1024*1024*128),
    };

    let mut cpu: Cpu = Cpu::new(state);

    loop {
        cpu.fetch();
        cpu.decode();
        cpu.execute();
        break; // temporary
    }
}