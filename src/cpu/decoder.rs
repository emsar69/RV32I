// https://msyksphinz-self.github.io/riscv-isadoc/html/rvi.html

use crate::constants;

pub struct UTypeFields {
    rd: u8,
    imm: u32,
}

pub struct ITypeFields {
    rd: u8,
    rs1: u8,
    //funct3: u8,
    //functs are removed because instruction enum already holds it. Same with next structs, won't @ it again.
    imm : u32, // actually 12 bits which u16 can hold but u32 for compatibility
}

pub struct RTypeFields {
    rd: u8,
    rs1: u8,
    rs2: u8,
}

pub struct STypeFields {
    rs1: u8,
    rs2: u8,
    imm: u32,
}

pub struct JTypeFields {
    rd: u8,
    offset: u32,
}

pub struct BTypeFields {
    rs1: u8,
    rs2: u8,
    offset: u32,
}

pub enum DecodedInst {
    Lui(UTypeFields),
    Auipc(UTypeFields),

    Addi(ITypeFields),
    Slli(ITypeFields),
    Slti(ITypeFields),
    Sltiu(ITypeFields),
    Xori(ITypeFields),
    Srli(ITypeFields),
    Srai(ITypeFields),
    Ori(ITypeFields),
    Andi(ITypeFields),

    Add(RTypeFields),
    Sll(RTypeFields),
    Slt(RTypeFields),
    Sltu(RTypeFields),
    Xor(RTypeFields),
    Srl(RTypeFields),
    Sra(RTypeFields),
    Or(RTypeFields),
    And(RTypeFields),
    Sub(RTypeFields),

    Fence{predsucc: u8},
    Fencei(),

    Csrrw(ITypeFields),
    Csrrs(ITypeFields),
    Csrrc(ITypeFields),
    Csrrwi(ITypeFields),
    Csrrsi(ITypeFields),
    Csrrci(ITypeFields),

    Ecall(),
    Ebreak(),
    Wfi(),
    Uret(),
    Sret(),
    Mret(),
    Sfencevma(RTypeFields),

    Lb(ITypeFields),
    Lh(ITypeFields),
    Lw(ITypeFields),
    Lbu(ITypeFields),
    Lhu(ITypeFields),

    Sb(STypeFields),
    Sh(STypeFields),
    Sw(STypeFields),

    Jal(JTypeFields),
    Jalr(ITypeFields),

    Beq(BTypeFields),
    Bne(BTypeFields),
    Blt(BTypeFields),
    Bge(BTypeFields),
    Bltu(BTypeFields),
    Bgeu(BTypeFields),

    Mul(RTypeFields),
    Mulh(RTypeFields),
    Mulhsu(RTypeFields),
    Mulhu(RTypeFields),
    Div(RTypeFields),
    Divu(RTypeFields),
    Rem(RTypeFields),
    Remu(RTypeFields),
}

#[derive(Debug, Clone, Copy)]
pub enum DecodeFault {
    InvalidInstruction
}

pub fn signext_32(number : u32, from : u32) -> u32 {
    let shift = 32-from;
    (((number << shift) as i32) >> shift) as u32
}

// opcode = 0b0110011 , uses R-type
pub fn decode_op(inst : u32) -> Result<DecodedInst, DecodeFault> { // Add, Sub, ...
    let rd = (inst & constants::RD_MASK) as u8;
    let rs1 = (inst & constants::RS1_R) as u8;
    let rs2 = (inst & constants::RS2_R) as u8;
    let funct3 = (inst & constants::FUNCT3_R) as u8;
    let funct7 = (inst & constants::FUNCT7_R) as u8;
    
    let fields = RTypeFields {rd, rs1, rs2};

    if funct7 == 1 { // M extension arithmetics
        return match funct3 {
            constants::funct3::MUL => Ok(DecodedInst::Mul(fields)),
            constants::funct3::MULH => Ok(DecodedInst::Mulh(fields)),
            constants::funct3::MULHSU => Ok(DecodedInst::Mulhsu(fields)),
            constants::funct3::MULHU => Ok(DecodedInst::Mulhu(fields)),
            constants::funct3::DIV => Ok(DecodedInst::Div(fields)),
            constants::funct3::DIVU => Ok(DecodedInst::Divu(fields)),
            constants::funct3::REM => Ok(DecodedInst::Rem(fields)),
            constants::funct3::REMU => Ok(DecodedInst::Remu(fields)),

            _ => Err(DecodeFault::InvalidInstruction),
        };
    }

    match funct3 {
        constants::funct3::SLL => Ok(DecodedInst::Sll(fields)),
        constants::funct3::SLT => Ok(DecodedInst::Slt(fields)),
        constants::funct3::SLTU => Ok(DecodedInst::Sltu(fields)),
        constants::funct3::XOR => Ok(DecodedInst::Xor(fields)),
        constants::funct3::OR => Ok(DecodedInst::Or(fields)),
        constants::funct3::AND => Ok(DecodedInst::And(fields)),

        constants::funct3::SRX => match funct7 {
            constants::funct7::SRL => Ok(DecodedInst::Srl(fields)),
            constants::funct7::SRA => Ok(DecodedInst::Sra(fields)),
            _ => Err(DecodeFault::InvalidInstruction),
        }

        constants::funct3::ADDSUB => match funct7 {
            constants::funct7::ADD => Ok(DecodedInst::Add(fields)),
            constants::funct7::SUB => Ok(DecodedInst::Sub(fields)),
            _ => Err(DecodeFault::InvalidInstruction),
        }

        _ => Err(DecodeFault::InvalidInstruction),
    }
}

// Csr's & e* & *ret are I-type.
// sfence.vma is R-type
pub fn decode_system(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let rd = (inst & constants::RD_MASK) as u8;
    let rs1 = (inst & constants::RS1_I) as u8;
    let imm = (inst as i32 >> 20) as u32; // CSR, already does signext.
    let func3 = (inst & constants::FUNCT3_I) as u8;

    let fields = ITypeFields{rd, rs1, imm};

    match func3 {
        constants::funct3::CSRRW => Ok(DecodedInst::Csrrw(fields)),
        constants::funct3::CSRRS => Ok(DecodedInst::Csrrs(fields)),
        constants::funct3::CSRRC => Ok(DecodedInst::Csrrc(fields)),
        constants::funct3::CSRRWI => Ok(DecodedInst::Csrrwi(fields)),
        constants::funct3::CSRRSI => Ok(DecodedInst::Csrrsi(fields)),
        constants::funct3::CSRRCI => Ok(DecodedInst::Csrrci(fields)),

        //TODO: holy shit I hate this bruh change this as soon as possible (I'm talking to myself not to an ai)
        0 => {
            let rs2 = (imm & 0x1F) as u8;
            let funct7 = (imm >> 7) as u8;
            match (imm >> 5) & 1 {
                0 => match rs2 {
                    constants::funct3::ECALL => Ok(DecodedInst::Ecall()),
                    constants::funct3::EBREAK => Ok(DecodedInst::Ebreak()),
                    constants::funct3::WFI => Ok(DecodedInst::Wfi()),
                    constants::funct3::XRET => match funct7 {
                        constants::funct7::URET => Ok(DecodedInst::Uret()),
                        constants::funct7::SRET => Ok(DecodedInst::Sret()),
                        constants::funct7::MRET => Ok(DecodedInst::Mret()),

                        _ => Err(DecodeFault::InvalidInstruction),
                    }

                    _ => Err(DecodeFault::InvalidInstruction),
                },
                1 => Ok(DecodedInst::Sfencevma(RTypeFields {rd, rs1, rs2})),

                _ => Err(DecodeFault::InvalidInstruction),
            }
        }

        _ => Err(DecodeFault::InvalidInstruction),
    }
}

// R-type alike
pub fn decode_fence(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let func3 = (inst & constants::FUNCT3_R) as u8;

    match func3 {
        0 => Ok(DecodedInst::Fence { predsucc: ((inst >> 20) & 0xFF) as u8 }),
        1 => Ok(DecodedInst::Fencei()),
        _ => Err(DecodeFault::InvalidInstruction),
    }
}

// opcode = 0b0010011, uses I-type
pub fn decode_imm(inst : u32) -> Result<DecodedInst, DecodeFault> { // Addi, Slti, ...
    let rd = (inst & constants::RD_MASK) as u8;
    let rs1 = (inst & constants::RS1_I) as u8;
    let imm = (inst as i32 >> 20) as u32; // already does signext.
    let funct3 = (inst & constants::FUNCT3_I) as u8;

    let i_fields = ITypeFields{rd, rs1, imm};

    match funct3 {
        constants::funct3::ADDI => Ok(DecodedInst::Addi(i_fields)),
        constants::funct3::SLLI => Ok(DecodedInst::Slli(i_fields)),
        constants::funct3::SLTI => Ok(DecodedInst::Slti(i_fields)),
        constants::funct3::SLTIU => Ok(DecodedInst::Sltiu(i_fields)),
        constants::funct3::XORI => Ok(DecodedInst::Xori(i_fields)),
        constants::funct3::ORI => Ok(DecodedInst::Ori(i_fields)),
        constants::funct3::ANDI => Ok(DecodedInst::Andi(i_fields)),

        constants::funct3::SRXI => { // srli + srai
            let u5 = ((inst >> 27) & 0x1F) as u8; // upper 5 bits of inst
            match u5 {
                0x0 => Ok(DecodedInst::Srli(i_fields)),
                0x10 => Ok(DecodedInst::Srai(i_fields)),
                _ => Err(DecodeFault::InvalidInstruction),
            }
        },

        _ => Err(DecodeFault::InvalidInstruction),
    }
}

pub fn decode_store(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let rs1 = (inst & constants::RS1_S) as u8;
    let rs2 = (inst & constants::RS2_S) as u8;
    let mut imm =
    ((inst & constants::IMM_S1) >> 7) |
    ((inst & constants::IMM_S2) >> 25);
    imm = signext_32(imm, 12);

    let funct3 = (inst & constants::FUNCT3_S) as u8;

    let field = STypeFields {rs1, rs2, imm};
    
    match funct3 {
        constants::funct3::SB => Ok(DecodedInst::Sb(field)),
        constants::funct3::SH => Ok(DecodedInst::Sh(field)),
        constants::funct3::SW => Ok(DecodedInst::Sw(field)),

        _ => Err(DecodeFault::InvalidInstruction),
    }
}

pub fn decode_load(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let rd = (inst & constants::RD_MASK) as u8;
    let rs1 = (inst & constants::RS1_I) as u8;
    let imm = (inst as i32 >> 20) as u32; // already does signext.
    let funct3 = (inst & constants::FUNCT3_I) as u8;

    let fields = ITypeFields {rd, rs1, imm};

    match funct3 {
        constants::funct3::LB => Ok(DecodedInst::Lb(fields)),
        constants::funct3::LH => Ok(DecodedInst::Lh(fields)),
        constants::funct3::LW => Ok(DecodedInst::Lw(fields)),
        constants::funct3::LBU => Ok(DecodedInst::Lbu(fields)),
        constants::funct3::LHU => Ok(DecodedInst::Lhu(fields)),

        _ => Err(DecodeFault::InvalidInstruction),        
    }
}

pub fn decode_branch(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let rs1 = (inst & constants::RS1_B) as u8;
    let rs2 = (inst & constants::RS2_B) as u8;
    let mut offset =
        (inst & constants::OFFSET_B_10_5) >> 20 |   // inst[30:25] = offset[10:5]
        (inst & constants::OFFSET_B_4_1) >> 7 |     // inst[11:8] = offset[4:1]
        (inst & constants::OFFSET_B_12) >> 19 |     // inst[31] = offset[12]
        (inst & constants::OFFSET_B_11) << 4;       // inst[7] = offset[11]
    offset = signext_32(offset, 13);

    let funct3 = (inst & constants::FUNCT3_B) as u8;

    let fields = BTypeFields {rs1, rs2, offset};

    match funct3 {
        constants::funct3::BEQ => Ok(DecodedInst::Beq(fields)),
        constants::funct3::BNE => Ok(DecodedInst::Bne(fields)),
        constants::funct3::BLT => Ok(DecodedInst::Blt(fields)),
        constants::funct3::BGE => Ok(DecodedInst::Bge(fields)),
        constants::funct3::BLTU => Ok(DecodedInst::Bltu(fields)),
        constants::funct3::BGEU => Ok(DecodedInst::Bgeu(fields)),

        _ => Err(DecodeFault::InvalidInstruction),
    }
}

pub fn decode_jal(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let rd = (inst & constants::RD_MASK) as u8;
    let mut offset = inst & constants::OFFSET_J_19_12; // offset[19:12]
    offset |= (inst & constants::OFFSET_J_10_1) >> 20;// inst[30:21] = offset[10:1]
    offset |= (inst & constants::OFFSET_J_20) >> 11; // inst[31] = offset[20]
    offset |= (inst & constants::OFFSET_J_11) >> 9; // inst[20] = offset[11]
    offset = signext_32(offset, 21);

    let fields = JTypeFields { rd, offset };

    Ok(DecodedInst::Jal(fields))
}

pub fn decode(inst : u32) -> Result<DecodedInst, DecodeFault> {
    let opcode = (inst & constants::OPCODE_MASK) as u8;
    let rd = (inst & constants::RD_MASK) as u8;

    let u_fields = UTypeFields { rd, imm: inst & constants::IMM_U }; // signext not needed since they're already 32bits.
    let i_fields = ITypeFields { rd, rs1: (inst & constants::RS1_I) as u8, imm: (inst as i32 >> 20) as u32}; // already does signext.

    match opcode {
        constants::op::LUI => Ok(DecodedInst::Lui(u_fields)),
        constants::op::AUIPC => Ok(DecodedInst::Auipc(u_fields)),
        constants::op::JALR => Ok(DecodedInst::Jalr(i_fields)),
        constants::op::JAL => decode_jal(inst),

        constants::op::OP => decode_op(inst),
        constants::op::IMM => decode_imm(inst),
        constants::op::FENCE => decode_fence(inst),
        constants::op::SYSTEM => decode_system(inst),
        constants::op::LOAD => decode_load(inst),
        constants::op::STORE => decode_store(inst),
        constants::op::BRANCH => decode_branch(inst),

        _ => Err(DecodeFault::InvalidInstruction)
    }
}