use crate::compiler::ast::ast::{
    DataDecl, Instruction, LabelDef, Operand, OperandKind, ParseResult, Program, Section,
    SectionItem, SectionKind, Stmt, SymRef,
};
use crate::compiler::lexer::token::{Token, TokenType};
use crate::compiler::shared::diagnostic::AssemblyDiagnostic;
use crate::compiler::shared::isa::{lookup_mnemonic, signature, OperandClass};
use crate::compiler::shared::span::Span;

pub struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    errors: Vec<AssemblyDiagnostic>,
}

pub fn parse(tokens: &[Token]) -> ParseResult {
    Parser::new(tokens).parse_program()
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            pos: 0,
            errors: Vec::new(),
        }
    }

    fn parse_program(&mut self) -> ParseResult {
        let start = self
            .tokens
            .iter()
            .find(|tok| tok.token_type != TokenType::EndOfFile)
            .map_or(Span::empty(), Span::from_token);

        let mut sections = Vec::new();
        while !self.is_at_end() {
            self.skip_newlines();
            if self.is_at_end() {
                break;
            }

            if !self.check(&TokenType::Directive) {
                self.error("expected a section directive");
                self.recover_to_next_section();
                continue;
            }

            if let Some(section) = self.parse_section() {
                sections.push(section);
            } else {
                self.recover_to_next_section();
            }
        }

        // An input with no sections (e.g. empty or whitespace/comment-only source) is
        // not a usable program; surface it rather than returning a silent empty AST.
        if sections.is_empty() && self.errors.is_empty() {
            self.error("expected at least one section (.DATA, .CODE, or .BIOSEG)");
        }

        let program = Program {
            sections,
            span: start.join(self.prev_span()),
        };
        ParseResult {
            program,
            errors: std::mem::take(&mut self.errors),
        }
    }

    fn parse_section(&mut self) -> Option<Section> {
        let header = self.expect(TokenType::Directive)?.clone();
        let start = Span::from_token(&header);
        let kind = match header.lexeme.as_str() {
            "DATA" => SectionKind::Data,
            "CODE" => SectionKind::Code,
            "BIOSEG" => SectionKind::BioSeg,
            _ => {
                self.error(&format!("unknown directive '{}'", header.lexeme));
                return None;
            }
        };

        let mut instructions = Vec::new();
        loop {
            self.skip_newlines();

            match self.peek().map(|tok| &tok.token_type) {
                None | Some(TokenType::EndOfFile) | Some(TokenType::Directive) => break,
                _ => {}
            }

            let before = self.pos;
            let item = match kind {
                SectionKind::Data | SectionKind::BioSeg => self.parse_data_decl().map(SectionItem::DataDecl),
                SectionKind::Code => self.parse_stmt().map(SectionItem::Stmt),
            };

            match item {
                Some(item) => instructions.push(item),
                None => self.recover_to_newline(),
            }

            if self.pos == before {
                self.advance();
            }
        }

        let span = if instructions.is_empty() {
            start
        } else {
            start.join(self.prev_span())
        };

        Some(Section {
            kind,
            instructions,
            span,
        })
    }

    fn parse_data_decl(&mut self) -> Option<DataDecl> {
        let name_tok = self.expect(TokenType::Identifier)?;
        let name_span = Span::from_token(name_tok);
        let name = name_tok.lexeme.clone();

        let value_tok = self.expect(TokenType::Immediate)?;
        let value_span = Span::from_token(value_tok);
        let (value_line, value_col) = (value_tok.line, value_tok.column);
        let int_value = match value_tok.int_value {
            Some(v) => v,
            None => {
                self.error_at("immediate value is missing or invalid", value_line, value_col);
                return None;
            }
        };

        // Each data declaration occupies its own line; reject trailing tokens.
        if !self.at_statement_end() {
            self.error("expected end of line after data declaration");
            return None;
        }

        Some(DataDecl {
            name,
            name_span,
            value: int_value,
            span: name_span.join(value_span),
        })
    }

    fn parse_stmt(&mut self) -> Option<Stmt> {
        let start = self.peek().map(Span::from_token)?;
        let mut labels = Vec::new();

        while let Some(tok) = self.peek() {
            if tok.token_type != TokenType::LabelDef {
                break;
            }

            let label_span = Span::from_token(tok);
            let name = tok.lexeme.clone();
            self.advance();
            labels.push(LabelDef { name, span: label_span });
        }

        let attempted_instruction =
            matches!(self.peek(), Some(tok) if tok.token_type == TokenType::Mnemonic);
        let instruction = if attempted_instruction {
            self.parse_instruction()
        } else {
            None
        };

        if labels.is_empty() && instruction.is_none() {
            // If we tried to parse an instruction and it failed, parse_instruction
            // already emitted a precise diagnostic — don't pile on a second one.
            if !attempted_instruction {
                // An unknown mnemonic lexes as an Identifier (only known mnemonics
                // become TokenType::Mnemonic), so name it while keeping the generic
                // "label or instruction" phrasing other call sites/tests rely on.
                let ident = self
                    .peek()
                    .filter(|tok| tok.token_type == TokenType::Identifier)
                    .map(|tok| (tok.lexeme.clone(), tok.line, tok.column));
                match ident {
                    Some((name, line, column)) => self.error_at(
                        &format!(
                            "'{}' is not a known instruction; expected a label or instruction",
                            name
                        ),
                        line,
                        column,
                    ),
                    None => self.error("expected a label or instruction"),
                }
            }
            return None;
        }

        Some(Stmt {
            labels,
            instruction,
            span: start.join(self.prev_span()),
        })
    }

    fn parse_instruction(&mut self) -> Option<Instruction> {
        let tok = self.expect(TokenType::Mnemonic)?;
        let op_span = Span::from_token(tok);

        let opcode = match lookup_mnemonic(&tok.lexeme) {
            Some(opcode) => opcode,
            None => {
                // Defensive: the lexer only tags known mnemonics as Mnemonic, so this
                // branch is unreachable unless the lexer/ISA vocabularies drift apart.
                let mnemonic = tok.lexeme.clone();
                self.error(&format!("unknown mnemonic '{}'", mnemonic));
                return None;
            }
        };

        let mut operands = Vec::new();
        if !self.at_statement_end() {
            operands.push(self.parse_operand()?);

            while self.check(&TokenType::Comma) {
                self.advance();
                if self.at_statement_end() {
                    self.error("expected an operand after ','");
                    return None;
                }
                operands.push(self.parse_operand()?);
            }
        }

        if !self.at_statement_end() {
            self.error("expected a comma or end of line after operand");
            return None;
        }

        Some(Instruction {
            opcode,
            op_span,
            operands,
            span: op_span.join(self.prev_span()),
        })
        .and_then(|instruction| self.validate_instruction_signature(instruction))
    }

    fn parse_operand(&mut self) -> Option<Operand> {
        let tok = self.peek()?;
        let span = Span::from_token(tok);
        let ty = tok.token_type.clone();

        match ty {
            TokenType::Register => {
                let name = tok.lexeme.clone();
                self.advance();
                Some(Operand {
                    kind: OperandKind::Register(name),
                    span,
                })
            }
            TokenType::Immediate => {
                let value = tok.int_value;
                let (line, column) = (tok.line, tok.column);
                self.advance();
                match value {
                    Some(v) => Some(Operand {
                        kind: OperandKind::Immediate(v),
                        span,
                    }),
                    None => {
                        self.error_at("immediate value is missing or invalid", line, column);
                        None
                    }
                }
            }
            TokenType::OpenBracket => self.parse_memory_operand(),
            TokenType::Identifier => {
                let name = tok.lexeme.clone();
                self.advance();
                Some(Operand {
                    kind: OperandKind::Label(SymRef {
                        name,
                        span,
                        resolved: None,
                    }),
                    span,
                })
            }
            other => {
                self.error(&format!("expected an operand, got {:?}", other));
                None
            }
        }
    }

    fn parse_memory_operand(&mut self) -> Option<Operand> {
        let open = self.expect(TokenType::OpenBracket)?;
        let start = Span::from_token(open);

        let ident = self.expect(TokenType::Identifier)?;
        let ident_span = Span::from_token(ident);
        let name = ident.lexeme.clone();

        let close = self.expect(TokenType::CloseBracket)?;
        let close_span = Span::from_token(close);

        Some(Operand {
            kind: OperandKind::Mem(SymRef {
                name,
                span: ident_span,
                resolved: None,
            }),
            span: start.join(close_span),
        })
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<&Token> {
        let token = self.tokens.get(self.pos);
        self.pos += 1;
        token
    }

    fn prev_span(&self) -> Span {
        self.tokens
            .get(self.pos.saturating_sub(1))
            .map_or(Span::empty(), Span::from_token)
    }

    fn expect(&mut self, ty: TokenType) -> Option<&Token> {
        if self.check(&ty) {
            self.advance()
        } else {
            self.error(&format!("expected token type {:?}", ty));
            None
        }
    }

    fn check(&self, ty: &TokenType) -> bool {
        self.peek().is_some_and(|tok| &tok.token_type == ty)
    }

    fn is_at_end(&self) -> bool {
        matches!(
            self.peek().map(|tok| &tok.token_type),
            None | Some(TokenType::EndOfFile)
        )
    }

    fn skip_newlines(&mut self) {
        while self.check(&TokenType::NewLine) {
            self.advance();
        }
    }

    /// True when the cursor is at a statement/line terminator: a newline, the EOF
    /// sentinel, or the end of the token stream. Single source of truth for the
    /// terminator set so every call site stays in sync.
    fn at_statement_end(&self) -> bool {
        matches!(
            self.peek().map(|tok| &tok.token_type),
            None | Some(TokenType::NewLine) | Some(TokenType::EndOfFile)
        )
    }

    fn error(&mut self, msg: &str) {
        let (line, column) = self.peek().map_or((0, 0), |tok| (tok.line, tok.column));
        self.error_at(msg, line, column);
    }

    /// Push an error diagnostic at an explicit source position (when the offending
    /// token is not the one currently under the cursor).
    fn error_at(&mut self, msg: &str, line: usize, column: usize) {
        self.errors
            .push(AssemblyDiagnostic::error(msg.to_string(), line, column));
    }

    fn recover_to_newline(&mut self) {
        while !self.at_statement_end() {
            self.advance();
        }
        if self.check(&TokenType::NewLine) {
            self.advance();
        }
    }

    fn recover_to_next_section(&mut self) {
        while !matches!(
            self.peek().map(|tok| &tok.token_type),
            None | Some(TokenType::Directive) | Some(TokenType::EndOfFile)
        ) {
            self.advance();
        }
    }

    fn validate_instruction_signature(&mut self, instruction: Instruction) -> Option<Instruction> {
        let sig = signature(instruction.opcode);
        if instruction.operands.len() != sig.operands.len() {
            self.errors.push(AssemblyDiagnostic::error(
                format!(
                    "{} expects {} operand(s), got {}",
                    instruction.opcode.as_str(),
                    sig.operands.len(),
                    instruction.operands.len()
                ),
                instruction.op_span.line,
                instruction.op_span.column,
            ));
            return None;
        }

        for (operand, class) in instruction.operands.iter().zip(sig.operands.iter()) {
            if !operand_matches_class(&operand.kind, *class) {
                self.errors.push(AssemblyDiagnostic::error(
                    format!(
                        "{} operand '{}' does not satisfy {:?}",
                        instruction.opcode.as_str(),
                        render_operand_kind(&operand.kind),
                        class
                    ),
                    operand.span.line,
                    operand.span.column,
                ));
                return None;
            }
        }

        Some(instruction)
    }
}

fn operand_matches_class(kind: &OperandKind, class: OperandClass) -> bool {
    match class {
        OperandClass::WritableLocation => {
            matches!(kind, OperandKind::Register(_) | OperandKind::Mem(_))
        }
        OperandClass::WritableRegister => matches!(kind, OperandKind::Register(_)),
        OperandClass::ReadableValue => {
            matches!(kind, OperandKind::Register(_) | OperandKind::Immediate(_) | OperandKind::Mem(_))
        }
        OperandClass::ReadableRegister => matches!(kind, OperandKind::Register(_)),
        OperandClass::Immediate => matches!(kind, OperandKind::Immediate(_)),
        OperandClass::Label => matches!(kind, OperandKind::Label(_)),
    }
}

fn render_operand_kind(kind: &OperandKind) -> String {
    match kind {
        OperandKind::Register(name) => name.clone(),
        OperandKind::Immediate(value) => format!("#{}", value),
        OperandKind::Mem(sym) => format!("[{}]", sym.name),
        OperandKind::Label(sym) => sym.name.clone(),
    }
}
