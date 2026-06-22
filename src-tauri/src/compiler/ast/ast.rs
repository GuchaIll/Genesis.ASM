
use crate::compiler::shared::span::Span;
use crate::compiler::shared::diagnostic::AssemblyDiagnostic;
use crate::compiler::shared::isa::OpCode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
 pub sections: Vec<Section>,
 pub span: Span
}

//Root AST node,
//Program onwing sectiosn
//Sections own statements/declarations
//Statements own labels and instructions
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub kind: SectionKind,
    pub instructions: Vec<SectionItem>,
    pub span: Span
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Data,
    BioSeg,
    Code
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionItem {
    DataDecl(DataDecl),
    Stmt(Stmt),
}

//Data declaration nodes and Statement nodes
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDecl {
    pub name: String,
    pub name_span: Span, // Span of the name of the data declaration
    pub value: i8,
    pub span: Span // Span of the entire data declaration
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelDef {
    pub name: String,
    pub span: Span
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub labels: Vec<LabelDef>,
    pub instruction: Option<Instruction>,
    pub span: Span
}

//instruction and operand nodes, symbolic at parse stage

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymRef {
    pub name: String,
    pub span: Span,
    pub resolved: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperandKind {
    Register(String), //M, M1, M2, M3, B0, B1, B2, B3, HM, E, T, P, F, MU
    Immediate(i8),  //#n
    Mem(SymRef), //[name]
    Label(SymRef), // bare identifier in a control-flow operand position
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operand {
    pub kind: OperandKind,
    pub span: Span
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub opcode: OpCode,
    pub op_span: Span, // Span of the opcode
    pub operands: Vec<Operand>,
    pub span: Span // Span of the entire instruction
}

//Parse output contract 
#[derive(Debug, Clone)]
pub struct ParseResult {
    pub program: Program,
    pub errors: Vec<AssemblyDiagnostic>
}

//frotn end pipeline interface
//used in later stages for CFG, IntelliSense, pretty-printer, and analysis pass
pub trait AstVisitor {
    fn visit_program(&mut self, node: &Program);
    fn visit_section(&mut self, node: &Section);
    fn visit_data_decl(&mut self, node: &DataDecl);
    fn visit_stmt(&mut self, node: &Stmt);
    fn visit_label_def(&mut self, node: &LabelDef);
    fn visit_instruction(&mut self, node: &Instruction);
    fn visit_operand(&mut self, node: &Operand);
    fn visit_sym_ref(&mut self, node: &SymRef);
}
 
