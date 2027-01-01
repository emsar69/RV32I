pub mod op {
    /* Groups */
    pub const IMM : u8 = 0b0010011; // Addi, Slti, ...
    pub const OP : u8 = 0b0110011; // Add, Sub, ... (I'm kinda concerned to call this OP but the group itself is called OP)
    pub const FENCE : u8 = 0b0001111; // Kinda special, may not be even group so nvm
    pub const SYSTEM : u8 = 0b1110011;
    pub const LOAD : u8 = 0b0000011;
    pub const STORE : u8 = 0b0100011;
    pub const BRANCH : u8 = 0b1100011;

    /* Singular */
    pub const LUI : u8 = 0b0110111;
    pub const AUIPC : u8 = 0b0010111;
    pub const JAL : u8 = 0b1101111;
    pub const JALR : u8 = 0b1100111;
}

pub mod funct3 {
    /* I-type */
    pub const ADDI : u8 = 0b000;
    pub const SLLI : u8 = 0b001;
    pub const SLTI : u8 = 0b010;
    pub const SLTIU : u8 = 0b011;
    pub const XORI : u8 = 0b100;
    pub const SRXI : u8 = 0b101; // srli + srai both have same funct3.
    pub const ORI : u8 = 0b110;
    pub const ANDI : u8 = 0b111;

    pub const CSRRW : u8 = 0b001;
    pub const CSRRS : u8 = 0b010;
    pub const CSRRC : u8 = 0b011;
    pub const CSRRWI : u8 = 0b101;
    pub const CSRRSI : u8 = 0b110;
    pub const CSRRCI : u8 = 0b111;

    pub const ECALL : u8 = 0b000;
    pub const EBREAK : u8 = 0b001;
    pub const XRET : u8 = 0b010;
    pub const WFI : u8 = 0b101;

    pub const LB : u8 = 0b000;
    pub const LH : u8 = 0b001;
    pub const LW : u8 = 0b010;
    pub const LBU : u8 = 0b100;
    pub const LHU : u8 = 0b101;

    /* R-type */
    pub const ADDSUB : u8 = 0b000;
    pub const SLL : u8 = 0b001;
    pub const SLT : u8 = 0b010;
    pub const SLTU : u8 = 0b011;
    pub const XOR : u8 = 0b100;
    pub const SRX : u8 = 0b101; // srl + sra
    pub const OR : u8 = 0b110;
    pub const AND : u8 = 0b111;

    /* S-type */
    pub const SB : u8 = 0b000;
    pub const SH : u8 = 0b001;
    pub const SW : u8 = 0b010;

    /* B-type */
    pub const BEQ : u8 = 0b000;
    pub const BNE : u8 = 0b001;
    pub const BLT : u8 = 0b100;
    pub const BGE : u8 = 0b101;
    pub const BLTU : u8 = 0b110;
    pub const BGEU : u8 = 0b111;

    /* M-extension */
    pub const MUL : u8 = 0b000;
    pub const MULH : u8 = 0b001;
    pub const MULHSU : u8 = 0b010;
    pub const MULHU : u8 = 0b011;
    pub const DIV : u8 = 0b100;
    pub const DIVU : u8 = 0b101;
    pub const REM : u8 = 0b110;
    pub const REMU : u8 = 0b111;
}

pub mod funct7 {
    /* R-type */
    pub const ADD : u8 = 0b0000000;
    pub const SUB : u8 = 0b0100000;
    pub const SRL : u8 = 0b0000000;
    pub const SRA : u8 = 0b0100000;

    ///////////////////////////////
    pub const URET : u8 = 0b00000;
    pub const SRET : u8 = 0b00010;
    pub const MRET : u8 = 0b00110;
}

pub const OPCODE_MASK : u32 = 0b11111_11;
pub const RD_MASK : u32 = 0b11111_00000_00;

pub const IMM_U : u32 = 0b11111111111111111111_000000000000; // immediate mask for U-type
//pub const IMM_I : u32 = 0b111111111111_00000000000000000000; // immediate mask for I-type
pub const IMM_S1 : u32 = 0b11111_0000000;
pub const IMM_S2 : u32 = 0b1111111_0000000000000000000000000;

pub const FUNCT3_I : u32 = 0b111_000000000000; // funct3 mask for I-type
pub const FUNCT3_R : u32 = 0b111_000000000000; // funct3 mask for R-type
pub const FUNCT3_S : u32 = 0b111_000000000000; // funct3 mask for S-type
pub const FUNCT3_B : u32 = 0b111_000000000000; // funct3 mask for B-type

pub const RS1_I : u32 = 0b11111_000000000000000; // rs1 mask for I-type
pub const RS1_R : u32 = 0b11111_000000000000000; // rs1 mask for R-type
pub const RS1_S : u32 = 0b11111_000000000000000; // rs1 mask for S-type
pub const RS1_B : u32 = 0b11111_000000000000000; // rs1 mask for B-type

// I'm aware of duplications, yet still doing it because it's way more clear.
// TODO: ykwhat I'll remove unnecessary duplications when decoding is done.
// because all RS1's and RS2's are in same pos for every type. Probably intentional by Risc-V team.

pub const RS2_R : u32 = 0b11111_00000000000000000000;
pub const RS2_S : u32 = 0b11111_00000000000000000000;
pub const RS2_B : u32 = 0b11111_00000000000000000000;

pub const OFFSET_J_19_12 : u32 = 0b11111111_000000000000;
pub const OFFSET_J_10_1 : u32 = 0b1111111111_000000000000000000000;
pub const OFFSET_J_20 : u32 = 0b1_0000000000000000000000000000000;
pub const OFFSET_J_11 : u32 = 0b1_00000000000000000000;

pub const OFFSET_B_4_1 : u32 = 0b1111_00000000;
pub const OFFSET_B_10_5 : u32 = 0b111111_0000000000000000000000000;
pub const OFFSET_B_12 : u32 = 0b1_0000000000000000000000000000000;
pub const OFFSET_B_11 : u32 = 0b1_0000000;

pub const FUNCT7_R : u32 = 0b1111111_0000000000000000000000000;