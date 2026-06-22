# Parser Implementation Plan — `GENESIS.ASM`

An **AST-centric** front-end design. The guiding constraint (per the architecture brief):
the AST is not a throwaway intermediate on the way to bytecode — it is the **shared
artifact** that control-flow analysis, IntelliSense, and static analysis all consume
later. So we deliberately split *parse* (text → AST) from *assemble* (AST → bytecode).

Source of truth: [ISA_Documentation.md](ISA_Documentation.md) §2 (Act I), §5 (encoding & addressing).
Where this plan and the ISA disagree, the ISA wins.

---

## 0. The core architectural decision

The existing [parser.rs](../src-tauri/src/compiler/parser/parser.rs) emits `Vec<u8>`
bytecode directly with a `first_pass` flag. **We are replacing that model.** Going
straight to bytecode throws away the structure that IntelliSense (hover, completion,
signature help), static analysis (CFG, dead-code, reachability), and good diagnostics
all require.

**New pipeline — one parse, many consumers:**

```
source ──Lexer──▶ Tokens ──Parser──▶ AST ──┬──▶ Resolver (symbol table, 2 pass)
                  (exists)   (recursive       │        │
                             descent +        │        ▼
                             error recovery)  │   Validator (semantic rules)
                                              │        │
                                              │        ▼
                                              │   Codegen ──▶ bytecode + debug map ──▶ VM
                                              │
                                              ├──▶ static_analysis::cfg   (AST in)
                                              └──▶ intellisense::hint      (AST + symtab in)
```

The AST is built **once** and held. Resolution annotates it in place (fills resolved
addresses); it is not consumed/destroyed by codegen. IDE features re-read the same AST.

---

## 1. Single source of truth: `shared/isa.rs` (NEW)

Today the ISA vocabulary is duplicated and drifting: the [lexer](../src-tauri/src/compiler/lexer/lexer.rs)
hard-codes one mnemonic/register list, the VM will hard-code another. Centralize it so
lexer (recognition), parser (arity/type validation), codegen (encoding), VM (decode),
and IntelliSense (signature help) all read the **same** definitions.

```rust
pub enum OpCode { Mov, Add, Sub, Jmp, Jeq, Jne, Jgt, Jlt, Call, Ret, Halt, Nop,
                  /* Act II */ Trans, Grow, Synapse, Xor, Shl, Shr,
                  Heal, Toxin, Antidote, Numb, Regen, Break }

pub enum RegId { M, M1, M2, M3, B0, B1, B2, B3, HM, E, T, P, F, MU } // 16-namespace, 4-bit field

pub enum Act { I, II }

/// What kind of operand each position accepts — drives parser validation AND signature help.
pub enum OperandClass { WritableReg, ReadableValue, MemOrPort, Label }

pub struct OpSig {
    pub mnemonic: &'static str,
    pub operands: &'static [OperandClass], // arity = .len()
    pub cycles: u8,
    pub act: Act,                          // gating: Act I program using an Act II op → error
    pub control_flow: CfKind,              // for the CFG builder
}

pub enum CfKind { Sequential, Jump, CondJump, Call, Ret, Halt }

pub fn signature(op: OpCode) -> &'static OpSig;       // used everywhere
pub fn lookup_mnemonic(s: &str) -> Option<OpCode>;
pub fn lookup_register(s: &str) -> Option<RegId>;
pub fn reg_act(r: RegId) -> Act;                      // M1/M2 vs M3/B* gating
```

This makes the Act-gating, arity, and cycle-cost facts **declarative and testable**, and
means the lexer/VM stop carrying private copies of the instruction set.

---

## 2. Spans everywhere: `shared/span.rs` (NEW)

Every AST node and every symbol carries a source span. Non-negotiable for diagnostics,
go-to-definition, hover ranges, and rename. Tokens already carry `line`/`column`; extend
to a length so ranges are precise.

```rust
pub struct Span { pub line: usize, pub column: usize, pub len: usize }
```

---

## 3. AST schema: `ast/ast.rs`

Currently a one-line placeholder. Design goals: (a) preserve *symbolic* references (don't
resolve to addresses at parse time — keep names so IDE can do find-refs/rename), (b) span
on every node, (c) allow a partial/recovered tree (instruction may be `None`).

```rust
pub struct Program {
    pub data:     Vec<DataDecl>,   // .DATA  → mech disk
    pub bio_data: Vec<DataDecl>,   // .BIOSEG → bio disk (Act II; parse now, gate later)
    pub code:     Vec<Stmt>,
    pub span: Span,
}

pub struct DataDecl { pub name: String, pub name_span: Span, pub init: i8, pub span: Span }

/// A source line: zero-or-more labels, then an optional instruction.
/// (`LABEL:` alone, or `LOOP: MOV M, M1`, or a bare instruction.)
pub struct Stmt {
    pub labels: Vec<LabelDef>,
    pub instr:  Option<Instruction>,
    pub span: Span,
}

pub struct LabelDef { pub name: String, pub span: Span }

pub struct Instruction { pub op: OpCode, pub op_span: Span, pub operands: Vec<Operand>, pub span: Span }

pub struct Operand { pub kind: OperandKind, pub span: Span }

pub enum OperandKind {
    Register(RegId),
    Immediate(i8),
    Mem(SymRef),         // [name]  — named mem/port, syntactically unambiguous via brackets
    RegIndirect(RegId),  // [M1]    — Act II
    Label(SymRef),       // bare identifier in a jump/call target position
}

/// Symbolic reference: name stays for the IDE; `resolved` is filled by the resolver.
pub struct SymRef { pub name: String, pub span: Span, pub resolved: Option<u16> }
```

**Why operand kinds are syntactically unambiguous:** `#n` → Immediate, a register name →
Register, `[reg]` → RegIndirect, `[ident]` → Mem, a bare `ident` → Label. The parser never
needs the symbol table to decide an operand's *shape* — only the resolver decides what a
name *points to* (data label vs port vs code label, via [SymbolType](../src-tauri/src/compiler/symbol_table/symbol.rs)).

---

## 4. Parser: `parser/parser.rs` (rewrite)

Recursive-descent, line-oriented (one statement per line, matching ISA §2.3). **Builds AST
+ collects diagnostics; does NOT resolve symbols or emit bytecode.**

- **Grammar:** `program = (directive | line)*`; `line = labeldef* instruction? NEWLINE`.
  Directives switch the active section (`.DATA` / `.BIOSEG` / `.CODE`).
- **Operand parse** by single-token lookahead per the table in §3.
- **Arity/class validation** against `isa::signature(op).operands` — e.g. `MOV` wants
  `[WritableReg, ReadableValue]`, `JEQ` wants `[ReadableValue, ReadableValue, Label]`.
  Mismatches emit a diagnostic but parsing **continues**.
- **Error recovery is mandatory** (IDE always needs a tree): on a parse error, push a
  diagnostic and *synchronize to the next newline*. A bad line yields a `Stmt` with
  `instr: None`; the rest of the file still parses.
- Output: `ParseResult { program: Program, diagnostics: Vec<AssemblyDiagnostic> }`.

This deletes the `bytecode`/`first_pass` fields from the parser — those belong to codegen.

---

## 5. Resolver + symbol table: `semantic/resolver.rs` (NEW), fix `symbol_table/`

Two passes over the AST, then validation. Reuses the existing
[SymbolTable](../src-tauri/src/compiler/symbol_table/symbol_table.rs).

- **Pass A — layout / symbol collection.** Walk `Program`; assign addresses:
  `.DATA` names → mech-RAM offsets, `.BIOSEG` → bio-RAM offsets, code labels →
  instruction addresses (running offset from `isa` instruction sizes per §5 encoding).
  Insert into `SymbolTable` with the right [SymbolType](../src-tauri/src/compiler/symbol_table/symbol.rs).
  Detect duplicate definitions.
- **Pass B — reference resolution.** For each `Mem`/`Label`/`RegIndirect` operand, look up
  the name and fill `SymRef.resolved`. Undefined name → diagnostic (recoverable; leaves
  `resolved: None`).
- **Validation** (`semantic/validate.rs`): Act gating (Act I program touching `M3`/`B*`/`HM`/
  Act II opcode → error), `MECH`/`BIO` type-mix without `TRANS` → **Type Rejection** at
  compile time, immediate range (lexer already bounds to ±127 — keep), data label used as
  jump target and vice-versa.

**Symbol-table fixes required first:** broken import path (`symbol_type::SymbolType` →
`symbol::SymbolType`), missing `Symbol` import, `AssemblyDiagnostic::error(..)` doesn't exist
(only `::new`), `symbol_table` not declared in [mod.rs](../src-tauri/src/compiler/mod.rs).
Add `def_span: Span` to `Symbol` (currently only `source_line`) and `#[derive(Clone)]` to
`SymbolType` (`export_map` clones it). The `def_span` is what powers go-to-definition.

---

## 6. Codegen: `codegen/assembler.rs` (NEW)

Lowers the **resolved** AST to bytecode for the VM, per ISA §5 encoding (or the
`Vec<Instruction>` bytecode shape decided in Phase 2 of the VM checklist — codegen targets
whichever shape that decision lands on).

- Emit `Vec<u8>` (or `Vec<Instruction>`) bytecode.
- Emit a **debug map**: `addr → source_line` and the inverse. This is what
  [VM Phase 4 breakpoints-by-source-line](virtual_machine_checklist/virtual_machine_check_list.md#L89)
  need, and it's cheap to build here because every AST node carries a span.
- This is the "Assemble" path that [VM Phase 7](virtual_machine_checklist/virtual_machine_check_list.md#L119)
  expects, and it's what finally lets us retire the hand-authored bytecode fixtures.

---

## 7. Downstream seams (design now, implement later)

These stay placeholders, but the AST above is shaped to serve them with no rework:

- **`static_analysis/cfg.rs`** — consumes `Program.code` + the code-label map. Leaders =
  first instr, every jump/call target, every instr after a `CfKind::Jump/CondJump/Call/Ret/Halt`.
  Classification comes straight from `isa::signature(op).control_flow`. Output: basic blocks
  → enables reachability, dead-code, infinite-loop hints.
- **`intellisense/hint.rs`** — consumes AST + `SymbolTable` + `isa` signatures. Completion
  (mnemonics/registers from `isa`, labels from `SymbolTable`), hover (label `def_span`,
  opcode signature), signature help (`OpSig.operands`). Replace the lowercase `hint` struct
  with a spanned `Hint`/`CompletionItem`.

---

## 8. Top-level orchestrator

A single entry the Tauri `assemble` command and the IDE both call:

```rust
pub struct Assembled {
    pub program: Program,            // for IDE re-use
    pub symbols: SymbolTable,
    pub bytecode: Vec<u8>,           // for the VM
    pub debug_map: DebugMap,
    pub diagnostics: Vec<AssemblyDiagnostic>,
}
pub fn assemble(source: &str /*, contract */) -> Assembled; // never panics; errors are diagnostics
```

For IDE-only flows (no codegen needed — file has errors), expose a cheaper
`fn analyze(source) -> (Program, SymbolTable, Vec<AssemblyDiagnostic>)` that stops after
resolution.

---

## 9. Module layout

```
compiler/
  shared/
    isa.rs          # NEW — OpCode, RegId, OpSig (arity/cycles/act/control_flow). Single source of truth.
    span.rs         # NEW — Span
    diagnostic/     # exists
    rules/          # exists (AssemblyRule — can host validator rule definitions)
  lexer/            # exists — reconcile vocabulary to isa.rs (Step 0)
  ast/ast.rs        # rewrite — schema in §3
  parser/parser.rs  # rewrite — §4, AST + recovery, no bytecode
  semantic/         # NEW
    resolver.rs     # §5 two-pass
    validate.rs     # §5 semantic rules
  symbol_table/     # exists — fix imports/derives, add def_span (§5)
  codegen/assembler.rs  # NEW — §6
  static_analysis/cfg.rs  # placeholder — §7
  intellisense/hint.rs    # placeholder — §7
  pipeline.rs       # NEW — assemble()/analyze() orchestrator (§8)
```

---

## 10. Phased checklist

**Step 0 — Vocabulary reconciliation (prerequisite, blocks everything).**
- [ ] Create `shared/isa.rs` (`OpCode`, `RegId`, `OpSig` table, lookups, Act gating, cycle costs).
- [ ] Repoint lexer mnemonic/register/directive sets at `isa.rs` (drop `MOVE/JZ/JNZ/PUSH/POP`,
      `M0–M3/B0–B4`, `ORG/DB/DW`; adopt `MOV/JEQ/JNE/JGT/JLT/…`, `M,M1,M2,M3/B0–B3`,
      `.DATA/.CODE/.BIOSEG`). Populate the immediate token's `int_value` (currently unset).
- [ ] Create `shared/span.rs`; thread length into token spans.
- [ ] Re-enable `ast`, `parser`, `symbol_table`, `semantic` in [mod.rs](../src-tauri/src/compiler/mod.rs)
      as each compiles.

**Step 1 — AST** (`ast/ast.rs`): the §3 schema.

**Step 2 — Parser** (`parser/parser.rs`): §4. Tests: each example in
[ISA §2.4](ISA_Documentation.md#L94-L133) parses to the expected tree; malformed lines
produce a diagnostic + recover.

**Step 3 — Symbol table fixes + Resolver** (`symbol_table/`, `semantic/resolver.rs`): §5.

**Step 4 — Validator** (`semantic/validate.rs`): Act gating, type rejection, target-kind checks.

**Step 5 — Codegen** (`codegen/assembler.rs`): §6, incl. debug map. Round-trip test:
source → bytecode matches the hand-authored Phase 2 fixtures.

**Step 6 — Orchestrator + Tauri command** (`pipeline.rs`): §8, wire to `assemble`.

**Step 7 — Downstream stubs** (`cfg.rs`, `hint.rs`): §7 — only the data-flow seams, full
logic later.

---

## 11. Known bugs to fix in passing
- [parser.rs](../src-tauri/src/compiler/parser/parser.rs): `craete::` typo, `use crate::compiler::ast::ASTNode`
  (doesn't exist), `Result<>` (no type args) — whole file is rewritten anyway.
- [symbol_table.rs](../src-tauri/src/compiler/symbol_table/symbol_table.rs): wrong import path,
  missing `Symbol` import, `AssemblyDiagnostic::error` nonexistent.
- [lexer.rs](../src-tauri/src/compiler/lexer/lexer.rs): immediate token never sets `int_value`;
  identifiers are upper-cased so case-insensitive label matching must be intentional (it is, but
  document it — `START:` and `start` collide).
```
