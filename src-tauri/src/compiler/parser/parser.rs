// ============================================================================
// DISABLED — not declared in compiler/mod.rs. This is a draft, not compiling.
//
// Compile-blocking issues to clear before re-enabling (see doc/parser_implementation_plan.md §11):
//   1. `use craete::...` — typo for `crate`.
//   2. `use crate::compiler::ast::ASTNode` — `ASTNode` does not exist; ast.rs is a
//      placeholder. Blocked on Step 1 (AST schema) of the parser plan.
//   3. `fn parse(...) -> Result<>` — `Result` is missing its type arguments; invalid
//      syntax. Body is empty.
//   4. No `parser/mod.rs` exists to declare this module.
//
// Architectural note: this draft emits `bytecode: Vec<u8>` directly with a `first_pass`
// flag. The agreed design (plan §0/§4) is parse → AST (no bytecode here); codegen is a
// separate pass that lowers the resolved AST. These fields should be removed when the
// parser is rewritten against the AST.
// ============================================================================
use crate::compiler::lexer::token::Token;
use crate::compiler::shared::diagnostic::AssemblyDiagnostic;
use crate::compiler::ast::{ASTNode};

pub struct Parser {
    tokens: Vec<Token>,
    //first_pass: bool,
    pos: usize,
    bytecode: Vec<u8>,
    ast_root: ASTNode,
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

    pub fn parse(&self, tokens: Vec<Token>, first_pass: bool) -> Result<Vec<u8>, AssemblyDiagnostic> {
        // Implement the parsing logic here, converting tokens into an abstract syntax tree (AST)
        // This will involve applying the rules defined in the AssemblyRule struct and generating diagnostics as needed
        
        if (tokens.len() == 0) {
            return Err(AssemblyDiagnostic::new(
                "LEX_ERROR_001: No tokens found when parsing".to_string(),
                0,
                0,
                DiagnosticSeverity::Error,
            ));
        }


        for token in &tokens {
            println!("Token: {}", token.lexeme);

        }
        
        
        return Ok(Vec::new());
    }


}