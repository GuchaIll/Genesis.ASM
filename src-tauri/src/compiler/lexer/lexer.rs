
use std::collections::HashSet as Hash;
use crate::compiler::shared::diagnostic::{DiagnosticSeverity, AssemblyDiagnostic};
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
        let menemonics = ["MOVE", "ADD", "SUB", "JMP", "JZ", "JNZ", "PUSH", "POP", "CALL", "RET"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let registers = ["M0", "M1", "M2", "M3", "B0", "B1", "B2", "B3", "B4"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let directives = ["ORG", "DB", "DW", "EQU", "END"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let memory_location = ["WASTE", "FEED", "SENSOR", "EXTRACTOR"]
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
        if source.chars().nth(self.pos_).unwrap() == '-' || source.chars().nth(self.pos_).unwrap() == '+' {
            if source.chars().nth(self.pos_).unwrap() == '-' {
                sign = -1;
            }
            self.pos_ += 1;
            self.column_ += 1;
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
            return None;
        }

        let mut v = 0;
        let mut digit_count = 0;
        while self.pos_ < source.len() && source.chars().nth(self.pos_).unwrap().is_digit(10) {
            v = v * 10 + source.chars().nth(self.pos_).unwrap().to_digit(10).unwrap() as i32;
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
            None,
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
            return Vec::new();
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
            //Handle new line
            if c == '\n' {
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
        tokens
    }


}

#[cfg(test)]
mod lexer_tests {
    use super::*;

    #[test]
    fn test_tokenize_empty_input() {
        let mut lexer = Lexer::new();
        let source = "";
        let tokens = lexer.tokenize(source);
        assert!(tokens.is_empty());
        assert_eq!(lexer.diagnostics.len(), 1);
        assert_eq!(lexer.diagnostics[0].message, "Source code is empty");
        assert_eq!(lexer.diagnostics[0].severity, DiagnosticSeverity::Error);
    }

    #[test]
    fn test_tokenize_whitespace_only() {
        let mut lexer = Lexer::new();
        let source = "   \t  \r\n  ";
        let tokens = lexer.tokenize(source);
        assert!(tokens.is_empty());
        assert!(lexer.diagnostics.is_empty());
    }

    #[test]
    fn test_tokenize_valid_input() {
        let mut lexer = Lexer::new();
        let source = "MOVE R0, #10\nADD R1, R0, #5";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the tokens are correctly identified and that there are no diagnostics
    }
    
    #[test]
    fn test_tokenize_with_comments() {
        let mut lexer = Lexer::new();
        let source = "MOVE R0, #10 ; This is a comment\nADD R1, R0, #5 ; Another comment";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the tokens are correctly identified and that comments are ignored
    }

    #[test]
    fn test_tokenize_with_errors() {
        let mut lexer = Lexer::new();
        let source = "MOVE R0, #10\nINVALID R1, R0,
#5";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the valid tokens are identified and that an error diagnostic is generated for the invalid instruction
    }

    #[test]
    fn test_tokenize_with_directives() {
        let mut lexer = Lexer::new();
        let source = ".ORG 0x100\n.DB 0xFF\n.END";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the directives are correctly identified and that there are no diagnostics
    }

    #[test]
    fn test_tokenize_with_labels() {
        let mut lexer = Lexer::new();
        let source = "START:\nMOVE R0, #10\nJMP START";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the label is correctly identified and that there are no diagnostics
    }

    #[test]
    fn test_tokenize_with_immediates() {
        let mut lexer = Lexer::new();
        let source = "MOVE R0, #10\nMOVE R1, #-5\n
MOVE R2, #0xFF";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the immediates are correctly identified and that an error diagnostic is
        // generated for the hexadecimal immediate since it's not supported yet
    }


    #[test]
    fn test_tokenize_with_unexpected_characters() {
        let mut lexer = Lexer::new();
        let source = "MOVE R0, #10\nADD R1, R0, #5\n@INVALID";
        let tokens = lexer.tokenize(source);
        // Assertions to verify that the valid tokens are identified and that an error diagnostic is generated for the unexpected character
    }

    
}
