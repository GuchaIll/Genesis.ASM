use crate::compiler::ast::ast::{DataDecl, OperandKind, ParseResult, SectionItem, SectionKind};
use crate::compiler::lexer::lexer::Lexer;
use crate::compiler::parser::parser::parse;
use crate::compiler::shared::isa::OpCode;
use crate::compiler::semantic::resolver::resolve_program;

fn parse_source(source: &str) -> ParseResult {
    let mut lexer = Lexer::new();
    let tokens = lexer.tokenize(source);
    assert!(
        lexer.diagnostics.is_empty(),
        "lexer diagnostics were not expected for test source: {:?}",
        lexer.diagnostics
    );
    parse(&tokens)
}

fn expect_data_decl(item: &SectionItem) -> &DataDecl {
    match item {
        SectionItem::DataDecl(decl) => decl,
        other => panic!("expected data declaration, got {:?}", other),
    }
}

#[test]
fn parses_minimal_data_and_code_program() {
    let result = parse_source(
        ".DATA\n\
         VALUE #5\n\
         .CODE\n\
         START:\n\
         MOV M, #10\n\
         HALT\n",
    );

    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.program.sections.len(), 2);
    assert_eq!(result.program.sections[0].kind, SectionKind::Data);
    assert_eq!(result.program.sections[1].kind, SectionKind::Code);

    let data_decl = expect_data_decl(&result.program.sections[0].instructions[0]);
    assert_eq!(data_decl.name, "VALUE");
    assert_eq!(data_decl.value, 5);

    let first_code_stmt = match &result.program.sections[1].instructions[0] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    assert_eq!(first_code_stmt.labels.len(), 1);
    assert_eq!(first_code_stmt.labels[0].name, "START");
    assert!(first_code_stmt.instruction.is_none());

    let second_code_stmt = match &result.program.sections[1].instructions[1] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    let instruction = second_code_stmt
        .instruction
        .as_ref()
        .expect("expected MOV instruction");
    assert_eq!(instruction.opcode, OpCode::MOV);
    assert_eq!(instruction.operands.len(), 2);
    assert!(matches!(
        instruction.operands[0].kind,
        OperandKind::Register(ref name) if name == "M"
    ));
    assert!(matches!(
        instruction.operands[1].kind,
        OperandKind::Immediate(10)
    ));
}

#[test]
fn parses_label_and_instruction_on_same_line() {
    let result = parse_source(".CODE\nLOOP: ADD M1, M\n");

    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.program.sections.len(), 1);

    let stmt = match &result.program.sections[0].instructions[0] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    assert_eq!(stmt.labels.len(), 1);
    assert_eq!(stmt.labels[0].name, "LOOP");

    let instruction = stmt
        .instruction
        .as_ref()
        .expect("expected ADD instruction");
    assert_eq!(instruction.opcode, OpCode::ADD);
    assert_eq!(instruction.operands.len(), 2);
}

#[test]
fn parses_memory_symbol_operand() {
    let result = parse_source(
        ".DATA\n\
         PORT #0\n\
         .CODE\n\
         MOV M, [PORT]\n",
    );

    assert!(result.errors.is_empty(), "{:?}", result.errors);

    let stmt = match &result.program.sections[1].instructions[0] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    let instruction = stmt
        .instruction
        .as_ref()
        .expect("expected MOV instruction");

    assert!(matches!(
        instruction.operands[1].kind,
        OperandKind::Mem(ref sym) if sym.name == "PORT" && sym.resolved.is_none()
    ));
}

#[test]
fn parses_label_only_statement() {
    let result = parse_source(".CODE\nLOOP:\nHALT\n");

    assert!(result.errors.is_empty(), "{:?}", result.errors);

    let first_stmt = match &result.program.sections[0].instructions[0] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    assert_eq!(first_stmt.labels.len(), 1);
    assert_eq!(first_stmt.labels[0].name, "LOOP");
    assert!(first_stmt.instruction.is_none());
}

#[test]
fn parses_bioseg_section() {
    let result = parse_source(".BIOSEG\nCELL #1\n");

    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.program.sections.len(), 1);
    assert_eq!(result.program.sections[0].kind, SectionKind::BioSeg);
}

#[test]
fn recovers_after_malformed_bracket_operand() {
    let mut lexer = Lexer::new();
    let tokens = lexer.tokenize(".CODE\nMOV M, [PORT\nHALT\n");
    assert!(lexer.diagnostics.is_empty(), "{:?}", lexer.diagnostics);

    let result = parse(&tokens);

    assert!(
        !result.errors.is_empty(),
        "expected parser diagnostic for unterminated bracket operand"
    );
    assert_eq!(result.program.sections.len(), 1);

    let last_stmt = match result.program.sections[0]
        .instructions
        .last()
        .expect("expected recovered HALT statement")
    {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    let instruction = last_stmt
        .instruction
        .as_ref()
        .expect("expected recovered HALT instruction");
    assert_eq!(instruction.opcode, OpCode::HALT);
}

#[test]
fn reports_bare_identifier_at_statement_start() {
    let result = parse_source(".CODE\nMOVE M, #1\nHALT\n");

    assert!(
        result
            .errors
            .iter()
            .any(|err| err.message.contains("label or instruction")),
        "expected a statement-start diagnostic, got {:?}",
        result.errors
    );
}

#[test]
fn rejects_wrong_operand_arity() {
    let result = parse_source(".CODE\nHALT M\n");
    assert!(
        result.errors.iter().any(|err| err.message.contains("expects 0 operand")),
        "expected arity diagnostic, got {:?}",
        result.errors
    );
}

#[test]
fn rejects_wrong_operand_kind() {
    let result = parse_source(".CODE\nJMP #1\n");
    assert!(
        result.errors.iter().any(|err| err.message.contains("does not satisfy Label")),
        "expected operand-class diagnostic, got {:?}",
        result.errors
    );
}

#[test]
fn resolves_code_and_data_symbols() {
    let mut result = parse_source(
        ".DATA\n\
         VALUE #5\n\
         .CODE\n\
         START:\n\
         MOV M, [VALUE]\n\
         JMP START\n",
    );
    assert!(result.errors.is_empty(), "{:?}", result.errors);

    let resolution = resolve_program(&mut result.program);
    assert!(resolution.errors.is_empty(), "{:?}", resolution.errors);
    assert!(resolution.symbols.contains("VALUE"));
    assert!(resolution.symbols.contains("START"));

    let mov_stmt = match &result.program.sections[1].instructions[1] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    let mov_instr = mov_stmt.instruction.as_ref().expect("expected MOV");
    assert!(matches!(
        mov_instr.operands[1].kind,
        OperandKind::Mem(ref sym) if sym.resolved == Some(0)
    ));

    let jmp_stmt = match &result.program.sections[1].instructions[2] {
        SectionItem::Stmt(stmt) => stmt,
        other => panic!("expected statement, got {:?}", other),
    };
    let jmp_instr = jmp_stmt.instruction.as_ref().expect("expected JMP");
    assert!(matches!(
        jmp_instr.operands[0].kind,
        OperandKind::Label(ref sym) if sym.resolved == Some(0)
    ));
}
