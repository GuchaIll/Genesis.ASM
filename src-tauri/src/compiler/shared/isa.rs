//! Single source of truth for the `GENESIS.ASM` instruction set.
//!
//! Every component that needs to know "what is a valid mnemonic / register" reads
//! from here: the lexer (recognition), the parser (arity / type validation), codegen
//! (encoding), the VM (decode), and IntelliSense (signature help). Do not re-declare
//! the vocabulary anywhere else — extend this module instead.
//!
//! Authoritative reference: ISA_Documentation.md §2 (Act I), §4 (Act II), §5 (encoding).

/// Which act unlocks a given opcode / register. The lexer *recognizes* every mnemonic
/// regardless of act; Act-gating (rejecting an Act II op in an Act I program) is a
/// later semantic-validation concern, not a lexing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    I,
    II,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    // --- Act I baseline (ISA §2.2): 12 instructions ---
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

    // --- Act II extensions (ISA §4) ---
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
    BREAK,
}

impl OpCode {
    /// Every opcode, in canonical order. Used to seed the lexer's recognition set.
    pub const ALL: [OpCode; 24] = [
        OpCode::MOV, OpCode::ADD, OpCode::SUB, OpCode::JMP, OpCode::JEQ, OpCode::JNE,
        OpCode::JGT, OpCode::JLT, OpCode::CALL, OpCode::RET, OpCode::HALT, OpCode::NOP,
        OpCode::TRANS, OpCode::GROW, OpCode::SYNAPSE, OpCode::XOR, OpCode::SHL, OpCode::SHR,
        OpCode::HEAL, OpCode::TOXIN, OpCode::ANTIDOTE, OpCode::NUMB, OpCode::REGEN, OpCode::BREAK,
    ];

    /// Canonical uppercase mnemonic text.
    pub fn as_str(self) -> &'static str {
        match self {
            OpCode::MOV => "MOV",
            OpCode::ADD => "ADD",
            OpCode::SUB => "SUB",
            OpCode::JMP => "JMP",
            OpCode::JEQ => "JEQ",
            OpCode::JNE => "JNE",
            OpCode::JGT => "JGT",
            OpCode::JLT => "JLT",
            OpCode::CALL => "CALL",
            OpCode::RET => "RET",
            OpCode::HALT => "HALT",
            OpCode::NOP => "NOP",
            OpCode::TRANS => "TRANS",
            OpCode::GROW => "GROW",
            OpCode::SYNAPSE => "SYNAPSE",
            OpCode::XOR => "XOR",
            OpCode::SHL => "SHL",
            OpCode::SHR => "SHR",
            OpCode::HEAL => "HEAL",
            OpCode::TOXIN => "TOXIN",
            OpCode::ANTIDOTE => "ANTIDOTE",
            OpCode::NUMB => "NUMB",
            OpCode::REGEN => "REGEN",
            OpCode::BREAK => "BREAK",
        }
    }

    /// The act in which this opcode becomes legal.
    pub fn act(self) -> Act {
        match self {
            OpCode::MOV | OpCode::ADD | OpCode::SUB | OpCode::JMP | OpCode::JEQ | OpCode::JNE
            | OpCode::JGT | OpCode::JLT | OpCode::CALL | OpCode::RET | OpCode::HALT | OpCode::NOP => Act::I,
            _ => Act::II,
        }
    }
}

/// The readable register namespace (ISA §1.2). `PC` is intentionally excluded: it is
/// not directly writable and players never name it, so it is not a lexable register.
///
/// Note: the first mechanical register is `M`, **not** `M0` (ISA §1.2 / VM checklist).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterId {
    M, M1, M2, M3,      // mechanical
    B0, B1, B2, B3,     // biological
    HM,                 // humor / toxin level
    E,                  // energy
    T,                  // test / overflow flag (readable)
    P, F, MU,           // pain / fatigue / mutation flags (readable)
}

impl RegisterId {
    pub const ALL: [RegisterId; 14] = [
        RegisterId::M, RegisterId::M1, RegisterId::M2, RegisterId::M3,
        RegisterId::B0, RegisterId::B1, RegisterId::B2, RegisterId::B3,
        RegisterId::HM, RegisterId::E, RegisterId::T,
        RegisterId::P, RegisterId::F, RegisterId::MU,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            RegisterId::M => "M",
            RegisterId::M1 => "M1",
            RegisterId::M2 => "M2",
            RegisterId::M3 => "M3",
            RegisterId::B0 => "B0",
            RegisterId::B1 => "B1",
            RegisterId::B2 => "B2",
            RegisterId::B3 => "B3",
            RegisterId::HM => "HM",
            RegisterId::E => "E",
            RegisterId::T => "T",
            RegisterId::P => "P",
            RegisterId::F => "F",
            RegisterId::MU => "MU",
        }
    }

    /// The act in which this register becomes available (ISA §1.2 / §2.1).
    /// Act I exposes `M`, `M1`, `M2`, `E`, `T`; everything else is Act II.
    pub fn act(self) -> Act {
        match self {
            RegisterId::M | RegisterId::M1 | RegisterId::M2 | RegisterId::E | RegisterId::T => Act::I,
            _ => Act::II,
        }
    }
}

/// Assembler directives that switch the active source section (ISA §2.3, §3.5).
/// Stored without the leading `.` so they match the lexer's directive lookup.
pub const DIRECTIVES: [&str; 3] = ["DATA", "CODE", "BIOSEG"];

/// Resolve an uppercase mnemonic string to its `OpCode`, if any.
/// Callers are responsible for upper-casing first (the lexer already does).
pub fn lookup_mnemonic(s: &str) -> Option<OpCode> {
    OpCode::ALL.into_iter().find(|op| op.as_str() == s)
}

/// Resolve an uppercase register string to its `RegisterId`, if any.
pub fn lookup_register(s: &str) -> Option<RegisterId> {
    RegisterId::ALL.into_iter().find(|r| r.as_str() == s)
}

pub fn is_directive(s: &str) -> bool {
    DIRECTIVES.contains(&s)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandClass {
    WritableLocation,
    WritableRegister,
    ReadableValue,
    ReadableRegister,
    Immediate,
    Label,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CfKind {
    Sequential,
    Jump,
    CondJump,
    Call,
    Ret,
    Halt,
    Break,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpSig {
    pub operands: &'static [OperandClass],
    pub cycles: u8,
    pub control_flow: CfKind,
}

const RW_LOC_VALUE: [OperandClass; 2] = [OperandClass::WritableLocation, OperandClass::ReadableValue];
const RW_REG_VALUE: [OperandClass; 2] = [OperandClass::WritableRegister, OperandClass::ReadableValue];
const RW_REG_REG: [OperandClass; 2] = [OperandClass::WritableRegister, OperandClass::ReadableRegister];
const LABEL_ONLY: [OperandClass; 1] = [OperandClass::Label];
const CMP_WITH_LABEL: [OperandClass; 3] = [
    OperandClass::ReadableValue,
    OperandClass::ReadableValue,
    OperandClass::Label,
];
const REG_AND_IMMEDIATE: [OperandClass; 2] = [OperandClass::WritableRegister, OperandClass::Immediate];
const REG_ONLY: [OperandClass; 1] = [OperandClass::WritableRegister];
const IMM_ONLY: [OperandClass; 1] = [OperandClass::Immediate];
const NO_OPERANDS: [OperandClass; 0] = [];

pub fn signature(op: OpCode) -> &'static OpSig {
    match op {
        OpCode::MOV => &OpSig { operands: &RW_LOC_VALUE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::ADD => &OpSig { operands: &RW_REG_VALUE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::SUB => &OpSig { operands: &RW_REG_VALUE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::JMP => &OpSig { operands: &LABEL_ONLY, cycles: 1, control_flow: CfKind::Jump },
        OpCode::JEQ => &OpSig { operands: &CMP_WITH_LABEL, cycles: 1, control_flow: CfKind::CondJump },
        OpCode::JNE => &OpSig { operands: &CMP_WITH_LABEL, cycles: 1, control_flow: CfKind::CondJump },
        OpCode::JGT => &OpSig { operands: &CMP_WITH_LABEL, cycles: 1, control_flow: CfKind::CondJump },
        OpCode::JLT => &OpSig { operands: &CMP_WITH_LABEL, cycles: 1, control_flow: CfKind::CondJump },
        OpCode::CALL => &OpSig { operands: &LABEL_ONLY, cycles: 2, control_flow: CfKind::Call },
        OpCode::RET => &OpSig { operands: &NO_OPERANDS, cycles: 1, control_flow: CfKind::Ret },
        OpCode::HALT => &OpSig { operands: &NO_OPERANDS, cycles: 1, control_flow: CfKind::Halt },
        OpCode::NOP => &OpSig { operands: &NO_OPERANDS, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::TRANS => &OpSig { operands: &RW_REG_VALUE, cycles: 2, control_flow: CfKind::Sequential },
        OpCode::GROW => &OpSig { operands: &RW_REG_VALUE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::SYNAPSE => &OpSig { operands: &RW_REG_REG, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::XOR => &OpSig { operands: &RW_REG_VALUE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::SHL => &OpSig { operands: &REG_AND_IMMEDIATE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::SHR => &OpSig { operands: &REG_AND_IMMEDIATE, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::HEAL => &OpSig { operands: &REG_ONLY, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::TOXIN => &OpSig { operands: &IMM_ONLY, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::ANTIDOTE => &OpSig { operands: &NO_OPERANDS, cycles: 2, control_flow: CfKind::Sequential },
        OpCode::NUMB => &OpSig { operands: &REG_ONLY, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::REGEN => &OpSig { operands: &NO_OPERANDS, cycles: 1, control_flow: CfKind::Sequential },
        OpCode::BREAK => &OpSig { operands: &NO_OPERANDS, cycles: 1, control_flow: CfKind::Break },
    }
}
