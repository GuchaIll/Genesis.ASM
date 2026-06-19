
use crate::compiler::shared::span::Span;


pub struct Program {
 pub sections: Vec<Section>,
 pub span: Span
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub instructions: Vec<Instruction>,
    pub span: Span
}

pub struct SourceLocation {
    pub line: u32,
    pub column: u32,
    pub source: String
}

pub enum ast_node_type {
    Program,
    DataDecl,
    Stmt,
    LabelDef,
    Instruction,
    Operand,
    SymRef,
}
pub struct ast_node {

    pub name: String,
    pub left_child: Option<Box<ast_node>>,
    pub right_child: Option<Box<ast_node>>,

    pub source_location: SourceLocation,

    pub node_type: ast_node_type
}


 impl ast_node {
    pub fn new(
        name: String,
        left_child: Option<Box<ast_node>>,
        right_child: Option<Box<ast_node>>,
        source_location: SourceLocation,
        node_type: ast_node_type
    ) -> Self {
        Self {
            name,
            left_child,
            right_child,
            source_location,
            node_type
        }
    }

 }




 

