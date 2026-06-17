pub enum OpCode {
    MOV,
    ADD,
    SUB,
    JMP,
    JEQ,
    JNE,
    JGT,
    JLT,
    CALL,
    RET,
    HALT,
    NOP,

    //PHASE 2
    TRANS,
    GROW,
    SYNAPSE,
    XOR,
    SHL,
    SHR,

    HEAL,
    TOXIN,
    ANTIDOTE, 
    NUMB,
    REGEN,
    BREAK

}

pub enum RegisterId {
    M0, M1, M2, M3,
    B0, B1, B2, B3,
    HM, E, T, P, F, MU,
}

pub enum OperandClass {
    WritableRegister,
    ReadableValue,
    MemOrPort,
    Label
}

pub enum CfKind {
    Sequential,
    Jump,
    CondJump,
    Call,
    Ret,
    Halt
}


pub struct OpSig {
    pub mnemonic: &'static str,  //instruction name
    pub operands: &'static [OperandClass], //operand classes associated 
    pub cycles: u8, //base cycle cost instruction runs,
    pub opcodes: Vec<OpCode>, 
    pub control_flow: CfKind
}

pub fn signature(op: Opcode) -> &'static OpSign;
pub fn lookup_mnemonic(s: &str) -> Optino<OpCode>;
pub fn lookup_register(s: &str) -> Option<RegisterId>;

