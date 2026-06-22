# Parser Test Plan

This plan is based on the current draft parser in [src-tauri/src/compiler/parser/parser.rs](/Users/guchaill/Coding/BevyTauriExample/src-tauri/src/compiler/parser/parser.rs:1) and the ISA vocabulary in [src-tauri/src/compiler/shared/isa.rs](/Users/guchaill/Coding/BevyTauriExample/src-tauri/src/compiler/shared/isa.rs:1).

## Current parser blockers

These are the main reasons parser tests cannot be enabled as active crate tests yet:

1. `compiler/mod.rs` still excludes `ast` and `parser`, so the parser is not compiled into the crate.
2. The parser expects `NewLine` and `EndOfFile` tokens, but the lexer currently emits neither.
3. Directive lexemes are mismatched: the lexer emits `DATA` / `CODE` / `BIOSEG`, while the parser currently matches `.data` / `.code`.
4. The parser and AST disagree on field names and shapes:
   `Section.items` vs `Section.instructions`, `ParseResult.sections` vs `ParseResult.program`, `Instruction.op_scan` vs `Instruction.op_span`, `OperationKind` vs `OperandKind`.
5. `.BIOSEG` exists in `isa.rs`, but the current section-header match does not accept it.
6. The bracketed-memory branch in `parse_operand()` advances too many times and is likely to skip tokens after `[IDENT]`.

## Phase 1: unit-test coverage

These are the first parser unit tests worth landing once the parser is brought back into the build:

1. Parse a minimal `.DATA` + `.CODE` program.
2. Parse a label-only line in `.CODE`.
3. Parse a label and instruction on the same line.
4. Parse register, immediate, and `[IDENT]` operands.
5. Parse `.BIOSEG` as a valid section.
6. Recover from a malformed line and continue parsing the next statement.
7. Report a diagnostic when a code line starts with a bare identifier that is neither a label nor a mnemonic.

The draft test file for these cases lives at [src-tauri/src/compiler/parser/parser_phase1_tests.rs](/Users/guchaill/Coding/BevyTauriExample/src-tauri/src/compiler/parser/parser_phase1_tests.rs:1).

## Phase 2: text-fixture testing

Use a single fixture file containing short assembly snippets separated by comment headers:

```asm
; CASE: minimal_data_and_code
.DATA
VALUE #5
.CODE
MOV M, #1
HALT
```

Recommended harness flow:

1. Read the fixture file.
2. Split on `; CASE:`.
3. Lex and parse each snippet independently.
4. Assert success or failure by case name.
5. Keep each snippet short enough that a failed parse points to one idea, not a full program.

The initial fixture file lives at [src-tauri/tests/fixtures/parser/isa_short_snippets.asm](/Users/guchaill/Coding/BevyTauriExample/src-tauri/tests/fixtures/parser/isa_short_snippets.asm:1).

## Edge cases to watch closely

1. Newline-sensitive recovery. The parser syncs on newline, so missing newline tokens will collapse multiple statements into one failure.
2. Case normalization. The lexer upper-cases identifiers and labels, so `start:` and `START:` collide intentionally.
3. Unknown mnemonics. The lexer turns them into `Identifier`, so the parser should emit a statement-start error, not silently accept them.
4. Missing commas. `MOV M #1` should not be accepted as two operands without a separator.
5. Trailing commas. `MOV M,` should produce a diagnostic and not consume the next line as an operand.
6. Unterminated brackets. `MOV M, [PORT` should report one focused error and recover cleanly.
7. Empty sections and blank lines. `.DATA` followed by `.CODE` should be valid, and extra blank lines should not create phantom statements.
8. Label-only lines. `LOOP:` should produce a statement with labels and `instruction: None`.
9. Multiple labels on one line. `A: B: MOV M, #1` should preserve both labels in order.
10. ISA drift. Parser tests should only use mnemonics, registers, and directives defined in `shared/isa.rs`.
