use craete::compiler::lexer::token::Token;
use crate::compiler::shared::diagnostic::AssemblyDiagnostic;
use crate::compiler::ast::ASTNode;

pub struct Parser {
    tokens: Vec<Token>,
    first_pass: bool,
    pos: usize,
    bytecode: Vec<u8>,
}

impl Parser {

    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            first_pass: true,
            pos: 0,
            bytecode: Vec::new(),
        }
    }

    pub fn parse(&self, tokens: Vec<Token>, first_pass: bool) -> Result<> {
        // Implement the parsing logic here, converting tokens into an abstract syntax tree (AST)
        // This will involve applying the rules defined in the AssemblyRule struct and generating diagnostics as needed
        
    }


}