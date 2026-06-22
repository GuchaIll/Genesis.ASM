
use std::collections::HashSet as Hash;
use crate::compiler::shared::diagnostic::{DiagnosticSeverity, AssemblyDiagnostic};
use crate::compiler::shared::isa;
use super::token::{Token, TokenType};

pub struct Lexer {
    pub menemonics: Hash<String>,
    pub registers: Hash<String>,
    pub directives: Hash<String>,
    // MemoryLocation contains the list of location outputs for controlling the symbiote
    pub memory_location: Hash<String>,
    // Diagnostics contains the list of diagnostics for error reporting and debugging
    pub diagnostics: Vec<AssemblyDiagnostic>,
    pub pos_: usize,
    pub line_: usize,
    pub column_: usize,
}

impl Lexer {
    pub fn new() -> Self {
        // Vocabulary is sourced from the canonical ISA definitions (shared::isa) so the
        // lexer, parser, codegen, and VM never drift apart. See doc/parser_implementation_plan.md §1.
        let menemonics = isa::OpCode::ALL
            .iter()
            .map(|op| op.as_str().to_string())
            .collect();
        let registers = isa::RegisterId::ALL
            .iter()
            .map(|r| r.as_str().to_string())
            .collect();
        let directives = isa::DIRECTIVES
            .iter()
            .map(|s| s.to_string())
            .collect();
        // Named ports/memory are *contract-supplied* (ISA §1.3), not a fixed vocabulary:
        // they lex as plain identifiers and are resolved later against the symbol table.
        // These canonical examples (ISA §2.4) are kept only for reference/tests; tokenize()
        // does not consult this set when classifying tokens.
        let memory_location = ["FOOD_INTAKE", "WASTE_OUTPUT", "REPORT_OUTPUT"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        Self {
            menemonics,
            registers,
            directives,
            memory_location,
            diagnostics: Vec::new(),
            pos_: 0,
            line_: 1,
            column_: 1,
        }
    }

    pub fn handle_immediate(&mut self, source: &str) -> Option<Token> {
        // Read an immediate value from the source code starting from the given position
        // Return the immediate value as a string and the position after the immediate value
        let start_col = self.column_;
        self.pos_ += 1; // Skip the '#' character
        self.column_ += 1;

        let mut sign = 1;
        // Peek safely: a bare trailing '#' leaves nothing after the cursor. Don't
        // unwrap or early-return here — fall through so the digit_count == 0 path
        // below emits the "must be followed by a digit" diagnostic.
        match source.chars().nth(self.pos_) {
            Some('-') => { sign = -1; self.pos_ += 1; self.column_ += 1; }
            Some('+') => { self.pos_ += 1; self.column_ += 1; }
            _ => {}
        }

        //TODO: Currently only supports decimal immediates, need to add support for hexadecimal and binary immediates
        let is_zero_prefix = source.chars().nth(self.pos_) == Some('0');
        let radix_marker = source.chars().nth(self.pos_ + 1);
        if is_zero_prefix
            && matches!(radix_marker, Some('b') | Some('B') | Some('x') | Some('X'))
        {
            self.diagnostics.push(AssemblyDiagnostic::new(
                "Hexadecimal immediates are not supported yet".to_string(),
                self.line_,
                start_col,
                DiagnosticSeverity::Error,
            ));
            // Consume the rest of the malformed literal ('0', the radix marker, and any
            // following digits) so the cursor lands cleanly on the next token instead of
            // cascading into spurious "unexpected character" diagnostics.
            self.pos_ += 2;
            self.column_ += 2;
            while self.pos_ < source.len() && source.chars().nth(self.pos_).unwrap().is_alphanumeric() {
                self.pos_ += 1;
                self.column_ += 1;
            }
            return None;
        }

        let mut v: i32 = 0;
        let mut digit_count = 0;
        while self.pos_ < source.len() && source.chars().nth(self.pos_).unwrap().is_digit(10) {
            let digit = source.chars().nth(self.pos_).unwrap().to_digit(10).unwrap() as i32;
            // Saturating math: a very long digit run can exceed i32 and would panic on
            // overflow in debug; saturating to i32::MAX still trips the range check below.
            v = v.saturating_mul(10).saturating_add(digit);
            self.pos_ += 1;
            self.column_ += 1;
            digit_count += 1;
        }

        if digit_count == 0 {
            self.diagnostics.push(AssemblyDiagnostic::new(
                "Immediate '#' must be followed by a digit".to_string(),
                self.line_,
                start_col,
                DiagnosticSeverity::Error,
            ));
            return None;
        }

        v *= sign;

        if v < -128 || v > 127 {
            self.diagnostics.push(AssemblyDiagnostic::new(
                "Immediate value out of range (-128 to 127)".to_string(),
                self.line_,
                start_col,
                DiagnosticSeverity::Error,
            ));
            return None;
        } else {
        Some(Token::new(
            TokenType::Immediate,
            v.to_string(),
            None,
            Some(v as i8), // v is validated to -128..=127 above, so this cast is lossless
            self.line_,
            start_col,
        ))
        }

    }   

    pub fn handle_directive(&mut self, source: &str) -> Option<Token> {
        // Read a directive from the source code starting from the given position
        // Return the directive as a string and the position after the directive
        let start_col = self.column_;
        let start_pos = self.pos_;
        self.pos_ += 1; // Skip the '.' character
        self.column_ += 1;

        while self.pos_ < source.len() && (source.chars().nth(self.pos_).unwrap().is_alphanumeric() || source.chars().nth(self.pos_).unwrap() == '_') {
            self.pos_ += 1;
            self.column_ += 1;
        }

        // Skip the leading '.' so the lookup matches the bare names in `directives`.
        let directive = &source[start_pos + 1..self.pos_];
        if !self.directives.contains(directive) {
            
            self.diagnostics.push(AssemblyDiagnostic::new(
                format!("LEX_ERROR_005: Unknown directive '{}'", directive),
                self.line_,
                start_col,
                DiagnosticSeverity::Error,
            ));
            return None;
        }

        Some(Token::new(
                TokenType::Directive,
                directive.to_string(),
                None,
                None,
                self.line_,
                start_col,
            ))

    }

    pub fn handle_identifier_or_label(&mut self, source: &str) -> Option<Token> {
        // Read an identifier from the source code starting from the given position
        // Return the identifier as a string and the position after the identifier
        let start_col = self.column_;
        let start_pos = self.pos_;

        while self.pos_ < source.len() && (source.chars().nth(self.pos_).unwrap().is_alphanumeric() || source.chars().nth(self.pos_).unwrap() == '_') {
            self.pos_ += 1;
            self.column_ += 1;
        }

        let identifier = &source[start_pos..self.pos_].to_uppercase();
        
        if self.pos_ < source.len() && source.chars().nth(self.pos_).unwrap() == ':' {
            // This is a label definition
            self.pos_ += 1; // Skip the ':' character
            self.column_ += 1;
            return Some(Token::new(
                TokenType::LabelDef,
                identifier.to_string(),
                None,
                None,
                self.line_,
                start_col,
            ));
        }
        else if self.menemonics.contains(identifier) {
            return Some(Token::new(
                TokenType::Mnemonic,
                identifier.to_string(),
                None,
                None,
                self.line_,
                start_col,
            ));
        }
        else if self.registers.contains(identifier) {
            return Some(Token::new(
                TokenType::Register,
                identifier.to_string(),
                None,
                None,
                self.line_,
                start_col,
            ));
        }

        Some(Token::new(
            TokenType::Identifier,
            identifier.to_string(),
            None,
            None,
            self.line_,
            start_col,
        ))
    }


    pub fn tokenize(&mut self, source: &str) -> Vec<Token> {
        // Tokenization logic goes here
        // This function will read the source code, identify tokens, and populate the diagnostics vector with any errors encountered during tokenization
        if source.is_empty() {
            self.diagnostics.push(AssemblyDiagnostic::new(
                "Source code is empty".to_string(),
                0,
                0,
                DiagnosticSeverity::Error,
            ));
            // Still emit the EOF sentinel so the token stream always ends with one,
            // the invariant the parser relies on.
            return vec![Token::new(
                TokenType::EndOfFile,
                String::new(),
                None,
                None,
                self.line_,
                self.column_,
            )];
        }
        self.pos_ = 0;
        self.line_ = 1;
        self.column_ = 1;

        let mut tokens: Vec<Token> = Vec::new();
        let source_len = source.len();

        // Tokenization logic to be implemented here, including handling of menemonics, registers, directives, memory locations, and error diagnostics
        while self.pos_ < source_len {
            let c = source.chars().nth(self.pos_).unwrap();

            // Skip whitespace characters
            if c == ' ' || c == '\t' || c == '\r' {
                
                self.pos_ += 1;
                self.column_ += 1;
                continue;
            }   
            //Handle new line — emit an explicit NewLine token so the parser has a
            //statement terminator / error-recovery sync point.
            if c == '\n' {
                tokens.push(Token::new(
                    TokenType::NewLine,
                    "\n".to_string(),
                    None,
                    None,
                    self.line_,
                    self.column_,
                ));
                self.pos_ += 1;
                self.line_ += 1;
                self.column_ = 1;
                continue;
            }
            //Handle comments starting with ';' until the end of the line
            if c == ';' {
                while self.pos_ < source_len && source.chars().nth(self.pos_).unwrap() != '\n' {
                    self.pos_ += 1;
                    self.column_ += 1;
                }
                continue;
            }

            if c == '[' {
                tokens.push(Token::new(
                    TokenType::OpenBracket,
                    '['.to_string(),
                    None,
                    None,
                    self.line_,
                    self.column_,
                ));
            }
            else if c == ']' {
                tokens.push(Token::new(
                    TokenType::CloseBracket,
                    ']'.to_string(),
                    None,
                    None,
                    self.line_,
                    self.column_,
                ));
            }
            else if c == ',' {
                tokens.push(Token::new(
                    TokenType::Comma,
                    ','.to_string(),
                    None,
                    None,
                    self.line_,
                    self.column_,
                ));
            }
            else if c == '#' {
                if let Some(token) = self.handle_immediate(source) {
                    tokens.push(token);
                }
                // handle_immediate already advanced past the whole literal.
                continue;
            }
            else if c == '.' {
                if let Some(token) = self.handle_directive(source) {
                    tokens.push(token);
                }
                // handle_directive already advanced past the directive name.
                continue;
            }
            else if c.is_alphabetic() || c == '_' {
                // Handle mnemonics, registers, labels, and memory locations.
                if let Some(token) = self.handle_identifier_or_label(source) {
                    tokens.push(token);
                }
                // handle_identifier_or_label already advanced past the identifier.
                continue;
            }

            else {
                self.diagnostics.push(AssemblyDiagnostic::new(
                    format!("Unexpected character '{}'", c),
                    self.line_,
                    self.column_,
                    DiagnosticSeverity::Error,
                ));
                self.pos_ += 1;
                self.column_ += 1;
                continue;
            }

            // Single-character tokens ('[', ']', ',') fall through to here;
            // advance past the one character that was just consumed.
            self.pos_ += 1;
            self.column_ += 1;
        }
        // Terminal sentinel so the parser always has a guaranteed end-of-input token
        // to peek at, rather than relying on the slice running out.
        tokens.push(Token::new(
            TokenType::EndOfFile,
            String::new(),
            None,
            None,
            self.line_,
            self.column_,
        ));
        tokens
    }


}

#[cfg(test)]
mod lexer_tests {
    use super::*;

    // The lexer upper-cases identifiers, mnemonics, registers, and labels, and now
    // emits explicit NewLine/EndOfFile tokens for the parser's line-oriented grammar.
    fn assert_token(tok: &Token, ty: TokenType, lexeme: &str) {
        assert_eq!(tok.token_type, ty, "wrong token type for lexeme '{}'", tok.lexeme);
        assert_eq!(tok.lexeme, lexeme);
    }

    #[test]
    fn test_tokenize_empty_input() {
        let mut lexer = Lexer::new();
        let source = "";
        let tokens = lexer.tokenize(source);
        // Even empty source yields the terminal EOF sentinel.
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::EndOfFile);
        assert_eq!(lexer.diagnostics.len(), 1);
        assert_eq!(lexer.diagnostics[0].message, "Source code is empty");
        assert_eq!(lexer.diagnostics[0].severity, DiagnosticSeverity::Error);
    }

    #[test]
    fn test_tokenize_whitespace_only() {
        let mut lexer = Lexer::new();
        let source = "   \t  \r\n  ";
        let tokens = lexer.tokenize(source);
        // Only the NewLine and the terminal EndOfFile survive.
        assert!(lexer.diagnostics.is_empty());
        assert_token(&tokens[0], TokenType::NewLine, "\n");
        assert_eq!(tokens.last().unwrap().token_type, TokenType::EndOfFile);
    }

    #[test]
    fn test_tokenize_valid_input() {
        let mut lexer = Lexer::new();
        let source = "MOV M, #10\nADD M1, M";
        let tokens = lexer.tokenize(source);

        assert!(lexer.diagnostics.is_empty());
        // 8 content tokens + 1 NewLine (between the two lines) + 1 EndOfFile.
        assert_eq!(tokens.len(), 10);
        assert_token(&tokens[0], TokenType::Mnemonic, "MOV");
        assert_token(&tokens[1], TokenType::Register, "M");
        assert_token(&tokens[2], TokenType::Comma, ",");
        assert_token(&tokens[3], TokenType::Immediate, "10");
        assert_token(&tokens[4], TokenType::NewLine, "\n");
        assert_token(&tokens[5], TokenType::Mnemonic, "ADD");
        assert_token(&tokens[6], TokenType::Register, "M1");
        assert_token(&tokens[7], TokenType::Comma, ",");
        assert_token(&tokens[8], TokenType::Register, "M");
        assert_token(&tokens[9], TokenType::EndOfFile, "");
    }

    #[test]
    fn test_tokenize_with_comments() {
        let mut lexer = Lexer::new();
        let source = "MOV M, #10 ; load food\nADD M1, M ; accumulate";
        let tokens = lexer.tokenize(source);

        // Comments are stripped entirely; same token stream as the comment-free version.
        assert!(lexer.diagnostics.is_empty());
        assert_eq!(tokens.len(), 10);
        assert_token(&tokens[0], TokenType::Mnemonic, "MOV");
        assert_token(&tokens[4], TokenType::NewLine, "\n");
        assert_token(&tokens[5], TokenType::Mnemonic, "ADD");
    }

    #[test]
    fn test_unknown_mnemonic_lexes_as_identifier() {
        // The lexer does not validate the instruction set — an unknown mnemonic is a
        // plain Identifier (semantic validation rejects it later). `MOVE` is no longer
        // in the ISA (it is `MOV`), so it must lex as an Identifier, not a Mnemonic.
        let mut lexer = Lexer::new();
        let tokens = lexer.tokenize("MOVE M, #1");
        assert!(lexer.diagnostics.is_empty());
        assert_token(&tokens[0], TokenType::Identifier, "MOVE");
    }

    #[test]
    fn test_tokenize_bad_immediate_reports_error() {
        let mut lexer = Lexer::new();
        let source = "MOV M, #x"; // '#' not followed by a digit
        let tokens = lexer.tokenize(source);

        assert_token(&tokens[0], TokenType::Mnemonic, "MOV");
        assert_token(&tokens[1], TokenType::Register, "M");
        assert_token(&tokens[2], TokenType::Comma, ",");
        assert_eq!(lexer.diagnostics.len(), 1);
        assert_eq!(lexer.diagnostics[0].message, "Immediate '#' must be followed by a digit");
    }

    #[test]
    fn test_tokenize_with_directives() {
        let mut lexer = Lexer::new();
        // ISA directives are .DATA / .CODE / .BIOSEG (matched case-sensitively, upper-case).
        let source = ".DATA\n.CODE\n.BIOSEG";
        let tokens = lexer.tokenize(source);

        assert!(lexer.diagnostics.is_empty());
        assert_eq!(tokens.len(), 6);
        assert_token(&tokens[0], TokenType::Directive, "DATA");
        assert_token(&tokens[1], TokenType::NewLine, "\n");
        assert_token(&tokens[2], TokenType::Directive, "CODE");
        assert_token(&tokens[3], TokenType::NewLine, "\n");
        assert_token(&tokens[4], TokenType::Directive, "BIOSEG");
        assert_token(&tokens[5], TokenType::EndOfFile, "");
    }

    #[test]
    fn test_tokenize_unknown_directive_reports_error() {
        let mut lexer = Lexer::new();
        // Old v2 directives (ORG/DB/DW/END) are gone; they must now be rejected.
        let tokens = lexer.tokenize(".ORG");
        assert_eq!(tokens.len(), 1);
        assert_token(tokens.last().unwrap(), TokenType::EndOfFile, "");
        assert_eq!(lexer.diagnostics.len(), 1);
        assert!(lexer.diagnostics[0].message.contains("Unknown directive 'ORG'"));
    }

    #[test]
    fn test_tokenize_with_labels() {
        let mut lexer = Lexer::new();
        let source = "START:\nMOV M, #10\nJMP START";
        let tokens = lexer.tokenize(source);

        assert!(lexer.diagnostics.is_empty());
        assert_eq!(tokens.len(), 10);
        assert_token(&tokens[0], TokenType::LabelDef, "START");
        assert_token(&tokens[1], TokenType::NewLine, "\n");
        assert_token(&tokens[6], TokenType::NewLine, "\n");
        assert_token(&tokens[7], TokenType::Mnemonic, "JMP");
        // A bare label reference (jump target) lexes as an Identifier, resolved later.
        assert_token(&tokens[8], TokenType::Identifier, "START");
        assert_token(&tokens[9], TokenType::EndOfFile, "");
    }

    #[test]
    fn test_tokenize_named_memory_reference() {
        let mut lexer = Lexer::new();
        // Named ports/memory lex as bracketed Identifiers; resolution happens later.
        let source = "MOV M, [FOOD_INTAKE]";
        let tokens = lexer.tokenize(source);

        assert!(lexer.diagnostics.is_empty());
        assert_eq!(tokens.len(), 7);
        assert_token(&tokens[0], TokenType::Mnemonic, "MOV");
        assert_token(&tokens[1], TokenType::Register, "M");
        assert_token(&tokens[2], TokenType::Comma, ",");
        assert_token(&tokens[3], TokenType::OpenBracket, "[");
        assert_token(&tokens[4], TokenType::Identifier, "FOOD_INTAKE");
        assert_token(&tokens[5], TokenType::CloseBracket, "]");
        assert_token(&tokens[6], TokenType::EndOfFile, "");
    }

    #[test]
    fn test_tokenize_with_immediates() {
        let mut lexer = Lexer::new();
        let source = "MOV M, #10\nMOV M1, #-5\nMOV M2, #0xFF";
        let tokens = lexer.tokenize(source);

        // The hex immediate is rejected (decimal-only); the other two are fine.
        assert_token(&tokens[3], TokenType::Immediate, "10");
        assert_token(&tokens[8], TokenType::Immediate, "-5");
        assert_eq!(lexer.diagnostics.len(), 1);
        assert_eq!(lexer.diagnostics[0].message, "Hexadecimal immediates are not supported yet");
    }

    #[test]
    fn test_tokenize_with_unexpected_characters() {
        let mut lexer = Lexer::new();
        let source = "MOV M, #10\n@INVALID";
        let tokens = lexer.tokenize(source);

        // The '@' is reported; the rest of the stream still lexes.
        assert_token(&tokens[0], TokenType::Mnemonic, "MOV");
        assert_token(&tokens[5], TokenType::Identifier, "INVALID");
        assert_eq!(lexer.diagnostics.len(), 1);
        assert_eq!(lexer.diagnostics[0].message, "Unexpected character '@'");
    }
}
