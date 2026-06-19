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

// ---------------------------------------------------------------------------
// TODO(parser-step): operand-signature table.
//
// The parser/validator step (see doc/parser_implementation_plan.md §1, §4) will
// add the per-opcode signature describing operand arity/classes, cycle cost, and
// control-flow kind, e.g.:
//
//   pub enum OperandClass { WritableLocation, ReadableValue, Label }
//   pub enum CfKind { Sequential, Jump, CondJump, Call, Ret, Halt }
//   pub struct OpSig { operands: &'static [OperandClass], cycles: u8, control_flow: CfKind }
//   pub fn signature(op: OpCode) -> &'static OpSig;
//
// It is deliberately left out here: the lexer only needs the vocabulary above,
// and the operand model wants to be designed alongside the parser, not guessed now.
// ---------------------------------------------------------------------------
