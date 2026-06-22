// The concrete text of each token is carried separately in `Token::lexeme`,
// so the variants themselves are unit variants used purely as a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    Mnemonic,      // e.g. "MOVE", "ADD", "SUB", etc., mapping to OpCode
    Register,      // e.g. "M0", "M1", "B0", etc., mapping to Register enum
    Immediate,     // e.g. "#10", "#-5", etc., mapping to u8 or i8
    Identifier,    // e.g. "variable_name", "function_name", etc., mapping to identifiers
    LabelDef,      // e.g. "label:", marks points in the execution code, translating to a memory address where an instruction lives
    Directive,     // e.g. ".data", ".text", etc., assembler management commands, organize the physical hardware memory
    OpenBracket,   // "[", mapping to left bracket
    CloseBracket,  // "]", mapping to right bracket
    Comma,         // ",", mapping to comma
    NewLine,       // "\n", mapping to new line
    EndOfFile,     // end of file
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String, // the original text of the token for error reporting and debugging
    pub value: Option<String>, // the parsed value of the token, e.g. the numeric value for immediates, or the register number for registers
    pub int_value: Option<i8>, // the parsed integer value for immediates, if applicable (signed: -128..=127)
    pub line: usize,   // line number in the source code for error reporting
    pub column: usize, // column number in the source code for error reporting
}

impl Token {
    pub fn new (
        token_type: TokenType,
        lexeme: String,
        value: Option<String>,
        int_value: Option<i8>,
        line: usize,
        column: usize
    ) -> Token {
        Token {
            token_type,
            lexeme,
            value,
            int_value,
            line,
            column
        }
    }
}
