# Hand-off — Parser track

Last updated: 2026-06-19. Companion to [parser_implementation_plan.md](../parser_implementation_plan.md)
(the full design). Tracks *current state* + *open items* for the front-end
(lexer → parser → AST → resolver → codegen).

## Where we are

Step 0 of the plan (vocabulary reconciliation) is **done and compiling**; `cargo check` is green,
`cargo test compiler` → 12/12 lexer tests pass.

- **`shared/isa.rs`** is now the single source of truth: `OpCode` (24 mnemonics), `RegisterId`
  (14 readable regs, `PC` excluded — not writable/nameable), `Act` gating, `DIRECTIVES`
  (`DATA/CODE/BIOSEG`), and `lookup_mnemonic`/`lookup_register`/`is_directive`. Declared in
  `shared/mod.rs`. The operand-`OpSig` table (arity/cycles/control-flow) is intentionally a
  marked `TODO(parser-step)` — design it alongside the parser, not before.
- **`lexer/lexer.rs`** builds its mnemonic/register/directive sets *from* `isa` (no more private
  `MOVE/JZ/JNZ`, `M0–M4`, `ORG/DB/DW`). Tests rewritten to ISA syntax with real assertions.
- **`symbol_table/`** fixed and **re-enabled** (`pub mod symbol_table;` in `compiler/mod.rs`):
  derives added to `SymbolType`/`Symbol`, owns a `diagnostics: Vec`, `try_get` is a clean lookup.
  Added `symbol_table/mod.rs`.

## Open items (carried forward — NOT yet fixed)

### Lexer gaps (surfaced this session, deferred to the parser step)
1. **Bare numbers aren't lexable.** `.DATA` initializers like `largest: 0` hit the
   "unexpected character" path — numbers are only handled after `#`. Needs a decimal-number
   tokenizer for data sections before `.DATA` parsing works. The `.DATA` test currently avoids
   initializers because of this.
2. **Directive case-sensitivity inconsistency.** `.DATA` works, `.data` is rejected, yet
   identifiers/mnemonics/registers are upper-cased. Reconcile (upper-case directives too, or make
   all matching case-insensitive) when the parser consumes directives.
3. **`int_value` never populated** on immediate tokens — `handle_immediate` stores the value in
   `lexeme` only. The parser needs the parsed `i8`; fill `int_value` (or re-parse the lexeme).
4. **Register tokens carry no `RegId` index** — just `TokenType::Register` + lexeme. The parser
   maps lexeme → `isa::RegisterId` via `lookup_register`.
5. Pre-existing (still true): `chars().nth()` mixed with byte-slicing (breaks on non-ASCII);
   `handle_immediate` can `.unwrap()`-panic if `#` is the last char.

### Fixed this session (for the record)
- **Hex-immediate cascade bug**: rejecting `#0xFF` returned `None` without consuming the literal,
  cascading into a spurious "unexpected character '0'" diagnostic + a stray `XFF` token. Now
  consumes the malformed literal cleanly.

## Still DISABLED — `parser/parser.rs` + `ast/ast.rs`

Not in `compiler/mod.rs`. Issue catalogue documented in a header comment atop `parser/parser.rs`.
Blockers (plan §11):
- `parser.rs`: `craete::` typo; `ASTNode` import (doesn't exist); `fn parse(...) -> Result<>`
  invalid; carries `bytecode`/`first_pass` (wrong design — parse should produce AST, codegen
  lowers it separately); no `parser/mod.rs`.
- `ast/ast.rs`: one-line placeholder — **this is the blocker.** Nothing downstream (parser,
  resolver, CFG, intellisense) can proceed until the AST schema exists.

## Next step

**Step 1 — AST schema** (`ast/ast.rs`, plan §3): spanned `Program / DataDecl / Stmt / Instruction
/ Operand(OperandKind) / SymRef`, symbolic references preserved (`resolved: Option<u16>`). That
unblocks re-enabling the parser (Step 2) and the `OpSig` table in `isa.rs`.
