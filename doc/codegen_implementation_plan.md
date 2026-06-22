# Codegen Implementation Plan — GENESIS.ASM → VM bytecode

Status: design. Prerequisite track (lexer → parser → AST → resolver) is implemented and
green. This plan covers the final front-end stage — **lowering a resolved AST to VM
bytecode** — and the matching **VM decode/execute** half, because the two share one
encoding contract and must be co-designed.

Authoritative references: `ISA_Documentation.md` §5 (encoding), §1.2 (registers), §1.3
(memory/ports), §6 (metrics); `shared/isa.rs` (vocabulary + signatures);
`virtual_machine/virtual_machine.rs` (VM state).

---

## 0. Where codegen sits

```
Tokens → Parser → AST → Resolver → [Codegen] → Bytecode ──► VirtualMachine::load()
                          │                        │
                    SymbolTable ───────────────────┘ (codegen reads resolved addrs + SymbolType)
```

Public entry (mirrors the originally-planned `lower_to_bytecode`):

```rust
// compiler/codegen/codegen.rs  (Program = the resolved ast::Program)
pub fn generate(program: &Program, symbols: &SymbolTable) -> Result<Artifact, Vec<AssemblyDiagnostic>>;

pub struct Artifact {
    pub code: Vec<u8>,        // the encoded instruction stream (PC indexes this)
    pub mech_image: Vec<i8>,  // initial mech RAM contents from .DATA
    pub bio_image: Vec<i8>,   // initial bio RAM contents from .BIOSEG
    pub debug: DebugMap,      // addr ↔ source line, for VM stepping + IntelliSense
    pub shackle_weight: u32,  // §6 metric: code bytes + data bytes
}
```

Codegen takes `&SymbolTable` (not just the AST) because a `[name]` operand's region
(mech RAM vs bio RAM vs port) is determined by the symbol's `SymbolType`, which lives in
the table, not the `SymRef`.

### Module layout
```
compiler/codegen/
  mod.rs          // pub mod codegen; pub mod encoding;
  codegen.rs      // generate(), the two-pass driver, data emission, diagnostics
  encoding.rs     // pure byte-level encode/decode of one instruction (shared with VM)
  codegen_tests.rs
```
`encoding.rs` is the single encode/decode authority. The VM imports the **decode** half
from here so the encoder and decoder can never drift (same reason `isa.rs` is shared).

---

## 1. The address model (fixes a latent resolver bug)

`[name]` operands carry a 14-bit absolute address (§5). But the VM has three disjoint
backing stores — `mech_ram[256]`, `bio_ram[256]`, and `input/output_ports: HashMap<u16,_>`
— and the resolver currently assigns `mech_addr` and `bio_addr` **both starting at 0**
(`resolver.rs`). So a mech data label and a bio label can both resolve to address `0`,
which is ambiguous once flattened into one operand field.

**Decision: a single region-partitioned 14-bit flat address space.** Codegen translates
each symbol's `(SymbolType, per-segment address)` into a flat address:

| Region | Flat range | Source |
|--------|-----------|--------|
| Mech RAM | `0x0000–0x00FF` | `DataLabel`, segment addr `a` → `a` |
| Bio RAM  | `0x0100–0x01FF` | `BioLabel`, segment addr `a` → `0x0100 + a` |
| Ports    | `0x2000–0x20FF` | `InputPort`/`OutputPort`, port number `p` → `0x2000 + p` |

These constants live in one place (`encoding.rs::region`) and the VM's load/store routes
by the same ranges. This means the canonical faith port `0x20` (§1.3) is **port number**
`0x20`, addressed in code as flat `0x2020`. (If you prefer the operand to carry the raw
port number `0x20` and disambiguate by a mode bit instead, that is the alternative in §10.)

Codegen resolves an operand address as:
```rust
fn flat_address(sym: &SymRef, symbols: &SymbolTable) -> Result<u16, Diag> {
    let symbol = symbols.try_get(&sym.name).ok_or_else(|| undefined(sym))?;
    let a = symbol.address;
    Ok(match symbol.value {            // SymbolType
        DataLabel               => a,                 // mech region
        BioLabel                => 0x0100 + a,
        InputPort | OutputPort  => 0x2000 + a,
        CodeLabel               => return Err(mem_operand_is_code_label(sym)),
    })
}
```
(The resolver already rejects a code label used as a `[mem]` operand; this is the codegen
backstop.)

---

## 2. Instruction encoding (formalizes ISA §5)

§5 fixes the *sizes* and *fields* (5-bit opcode, 4-bit registers, `imm8`, 14-bit address,
signed PC-relative offset) but not the exact bit packing. This section pins the canonical
layout; it is the part that needs sign-off (§10).

### Header byte (every instruction)
```
bit  7 6 5 4 3 | 2 1 0
     opcode(5) | mode(3)
```
- `opcode(5)`: a stable numeric id per `OpCode`. Add `OpCode::encode(self) -> u8` /
  `OpCode::decode(u8) -> Option<OpCode>` to `isa.rs` (numbering = the `ALL` array index,
  so it is already defined and stable).
- `mode(3)`: addressing mode, selects the operand layout that follows.

### Register nibble numbering
Add to `isa.rs` (single source of truth, mirrored by VM):
```rust
impl RegisterId { pub fn encode(self) -> u8 { /* ALL index, 0..=13 */ } 
                  pub fn decode(n: u8) -> Option<RegisterId> { … } }
// M=0 M1=1 M2=2 M3=3 B0=4 B1=5 B2=6 B3=7 HM=8 E=9 T=10 P=11 F=12 MU=13  (14,15 reserved)
```

### Modes and operand bytes

| `mode` | Name | Layout after header | Size | Used by |
|--------|------|---------------------|------|---------|
| 0 | `NONE` | — | 1 | RET, HALT, NOP, ANTIDOTE, REGEN, BREAK |
| 1 | `REG_REG` | `b1 = dst<<4 \| src` | 2 | MOV M,B1 / ADD / SUB / SYNAPSE / XOR / GROW / TRANS |
| 2 | `REG_IMM` | `b1 = dst<<4`, `b2 = imm8` | 3 | ADD M,#42 / MOV M,#5 / SHL / SHR / TOXIN¹ |
| 3 | `REG_MEM` | `b1 = dst<<4`, `b2..b3 = addr14 (LE)` | 4 | MOV M,[largest] (load) |
| 4 | `MEM_REG` | `b1..b2 = addr14 (LE)`, `b3 = src` | 4 | MOV [largest],M (store) |
| 5 | `REG_IND` | `b1 = dst<<4 \| ptr` | 2 | MOV M,[M1] (Act II, register-indirect) |
| 6 | `LBL_ABS` | `b1..b2 = addr14 (LE)` | 3 | JMP/CALL (absolute) |
| 7 | `LBL_REL` | `b1 = i8 offset` | 2 | JMP/CALL (short, PC-relative) |

¹ Single-operand reg ops (HEAL, NUMB → `REG_ONLY`) reuse `REG_REG` with `src` nibble = 0.
  `TOXIN`/single-immediate ops (`IMM_ONLY`) reuse `REG_IMM` with `dst` nibble = 0.

### Conditional branches (the one irregular case)
`JEQ/JNE/JGT/JLT` are `[ReadableValue, ReadableValue, Label]` (3 operands). §5 sizes them
3–4 bytes, which only fits if the two compare operands are **registers** (one packed byte)
plus a label (rel = 1 byte → 3 total; abs = 2 bytes → 4 total):
```
header | b1 = a<<4 | b  | <label: i8 rel (mode 7-style) or addr14 LE (mode 6-style)>
```
v1 constrains compare operands to registers (the resolver/validator already type-checks
`ReadableValue`; we tighten codegen to reject immediate compare operands with a clear
"compare operands must be registers in v1" diagnostic). Immediate compare operands are a
documented follow-up (§10).

---

## 3. The two-pass layout algorithm

Variable-length encoding means a label's PC is a **byte offset**, which is only known once
every preceding instruction's size is known. The resolver's current `code_addr += 1`
per-instruction counter is an *instruction index* and is wrong for jumps — codegen owns the
real layout.

**Pass A — layout / sizing.** Walk `.CODE`/`.BIOSEG` statements in order. For each
instruction, compute its encoded size from its chosen mode (which depends on operand kinds
and, for jumps, whether the target fits the short form). Maintain a running byte offset;
when a statement carries labels, record `label → current_offset`. Output: a
`code_label_addr: HashMap<String, u16>` keyed by label name, plus a per-instruction
`(offset, size, mode)` plan.

This **supersedes the resolver's CodeLabel addresses**. Cleanest fix: have codegen call
`symbols.update_address(name, byte_offset)` for every `CodeLabel` after Pass A (the
`update_address` API already exists), so downstream consumers and the debug map agree on
byte-addressed PCs. (Alternative: move byte-aware layout into the resolver and delete its
naive counter — heavier, deferred.)

Short-vs-absolute jump selection is a fixed-point: choosing the short form shrinks later
offsets, which can make a forward jump that *didn't* fit now fit. v1 keeps it simple and
correct: **assume absolute (max size) for any not-yet-known forward target in Pass A**, then
in Pass B downgrade to short form only when the now-final offset is in range. This never
under-allocates, so offsets stay valid; it can leave a 1-byte-larger encoding on some
backward-resolvable jumps (a size optimization, not correctness — note for §6 Shackle
Weight, revisit later with iterative relaxation).

**Pass B — emit.** Walk again; for each instruction call
`encoding::encode(opcode, operands, resolved_addrs, here_pc) -> ArrayVec<u8>` and append.
PC-relative offset = `target_pc - (here_pc + instr_size)`. Record `debug.line_at(pc)` per
emitted instruction.

```rust
pub fn generate(program: &Program, symbols: &SymbolTable) -> Result<Artifact, Vec<Diag>> {
    let mut errors = Vec::new();
    let plan = layout_pass(program, symbols, &mut errors);   // Pass A
    if !errors.is_empty() { return Err(errors); }
    let (code, debug) = emit_pass(program, symbols, &plan, &mut errors); // Pass B
    let (mech_image, bio_image) = emit_data(program, symbols);
    if !errors.is_empty() { return Err(errors); }
    Ok(Artifact { code, mech_image, bio_image, debug,
                  shackle_weight: (code.len() + mech_image.len() + bio_image.len()) as u32 })
}
```

---

## 4. Data / bioseg image emission

`.DATA` declarations (`DataDecl { name, value: i8 }`) initialize mech RAM; `.BIOSEG`
initializes bio RAM. The resolver already assigns each its per-segment address. Codegen
builds the initial RAM images:
```rust
let mut mech_image = vec![0i8; 256];
for decl in data_decls { mech_image[symbols.try_get(&decl.name)?.address as usize] = decl.value; }
```
These become the VM's RAM at load time (below). Data bytes also feed `shackle_weight` (§6).

---

## 5. Debug map

```rust
pub struct DebugMap { line_by_pc: Vec<(u16 /*pc*/, usize /*line*/)> } // sorted by pc
impl DebugMap { pub fn line_at(&self, pc: u16) -> Option<usize>; }
```
Built in Pass B (one entry per instruction start). Consumers: VM step/breakpoint UI
("currently executing line N"), runtime-error attribution ("overflow at line N"), and the
diagnostics bridge — a *runtime* fault can be surfaced through the same `DiagnosticDto`
channel the parser already uses.

---

## 6. VM connection — the decode/execute half

The VM today has register/RAM state but **no code store and empty `run()`/`step()`**. Codegen's
output plugs in here. Required VM changes (`virtual_machine.rs`):

### 6.1 Add a code store + loader
```rust
code: Vec<u8>,                 // new field; PC indexes this (14-bit, ≤ 16K per §1.2)
pub fn load(&mut self, art: &Artifact) {
    self.code = art.code.clone();
    self.mech_ram = to_array(&art.mech_image);
    self.bio_ram  = to_array(&art.bio_image);
    self.PC = 0; self.sp = 0;
}
```

### 6.2 Fetch–decode–execute (`step`)
```rust
pub fn step(&mut self) -> StepOutcome {
    let pc = self.PC as usize;
    let (instr, size) = encoding::decode(&self.code[pc..])?;  // SAME module as encoder
    self.advance_pc(size);            // sequential default; jumps overwrite PC below
    match instr.opcode { … }          // dispatch (below)
    self.cycle_counter += signature(instr.opcode).cycles as u64;
    outcome                            // Running / Halted / Fault(line)
}
pub fn run(&mut self) { while let StepOutcome::Running = self.step() { /* + energy/guard checks */ } }
```
Note `run()` currently is `while (true) {}` — an empty infinite loop; it gets replaced.

### 6.3 Register routing (mirrors `isa.rs` numbering)
The 4-bit register code from decode maps to the VM's split storage:
```rust
fn read_reg(&self, code: u8) -> i8 {
    match code { 0..=3 => self.mech_registers[code as usize],
                 4..=7 => self.bio_registers[(code-4) as usize],
                 8 => self.HM, 9 => self.E, 10 => self.T, 11 => self.P, 12 => self.F, 13 => self.MU, _ => 0 }
}
fn write_reg(&mut self, code: u8, v: i8) { /* same mapping; flag regs may be read-only */ }
```

### 6.4 Address routing (mirrors §1 region map)
```rust
fn load_mem(&mut self, addr: u16) -> i8 {
    match addr {
        0x0000..=0x00FF => self.mech_ram[addr as usize],
        0x0100..=0x01FF => self.bio_ram[(addr-0x0100) as usize],
        0x2000..=0x20FF => self.input_ports.get(&(addr-0x2000)).map_or(0, |p| p.consume()),
        _ => 0, // out-of-range → fault in strict mode
    }
}
fn store_mem(&mut self, addr: u16, v: i8) { /* symmetric; writes to 0x2020 feed faith_accum */ }
```
This is exactly why the §1 partition matters: the same `addr14` the encoder produced routes
unambiguously back to mech RAM / bio RAM / port here.

### 6.5 Control flow
`JMP/CALL` set `PC` (absolute) or add the decoded signed offset; `CALL` pushes
`return_address_stack[sp]=PC; sp+=1`; `RET` pops. Conditional jumps compute
`read_value(a) cmp read_value(b)` and branch. `HALT`→`Halted`, `BREAK`→debugger break.

---

## 7. Cross-cutting concerns

- **Act gating** (reject an Act II op/register in an Act I contract) belongs in the
  *validator* pass (reads `OpCode::act()` / `RegisterId::act()` vs the contract's act), **not**
  codegen. Codegen assumes a validated AST and only emits. If validation is not yet wired,
  add a thin `validate_act(program, contract)` before `generate`.
- **Register-indirect parse gap:** `[M1]` currently fails the parser — `parse_memory_operand`
  requires an `Identifier`, but `M1` lexes as `Register`. Mode 5 (`REG_IND`) is unreachable
  until the parser accepts a register inside brackets. Track as a parser follow-up; codegen
  mode 5 can land first and sit dormant.
- **Diagnostics:** codegen returns `Vec<AssemblyDiagnostic>` (same type as every other pass),
  so the `compile` command appends a `"codegen"` stage exactly like `lex`/`parse`/`resolve`.
- **Metrics:** `shackle_weight = code.len() + data bytes` (§6). Cycle cost per op is already
  in `signature().cycles`; the VM sums it at runtime for Agony Duration.

---

## 8. Testing strategy

1. **Round-trip unit tests** (`encoding.rs`): for every opcode×mode, `decode(encode(x)) == x`
   and the byte length matches the §5 table. This is the cheapest guard against
   encoder/decoder drift.
2. **Golden vectors**: a handful of hand-checked `source → exact bytes` cases (e.g.
   `MOV M, #5` → `[0x.., 0x00, 0x05]`), so the bit layout is pinned and reviewable.
3. **Layout tests**: forward/backward jumps, short-vs-absolute selection, label at EOF,
   `.DATA` address → mech_image index.
4. **VM execution tests**: `generate` → `VirtualMachine::load` → `run`, assert final
   register/RAM/faith state for small programs (a loop that sums a `.DATA` array; a
   `CALL`/`RET` pair). These exercise both halves through the shared encoding.
5. **Bridge test**: extend the `compile` command (or a new `assemble` command) to return
   bytes + debug map; assert a clean program yields `ok` with non-empty `code`.

---

## 9. Phasing

- **M1 — encoding core.** `isa.rs` opcode/register `encode`/`decode`; `encoding.rs`
  encode+decode for modes 0–4, 6–7; round-trip + golden tests. No VM yet.
- **M2 — codegen driver.** Two-pass layout, data images, debug map, `generate()`,
  `update_address` reconciliation; layout tests.
- **M3 — VM execute.** Code store + `load`; `step`/`run`; register/address routing; Act I
  opcodes (MOV/ADD/SUB/J*/CALL/RET/HALT/NOP); execution tests.
- **M4 — Act II + ports + indirect.** Bio ops, ports/faith, mode 5 (after the parser gap),
  conditional-branch immediate operands.
- **M5 — bridge.** `assemble`/run command + frontend wiring (separate from this plan).

---

## 10. Open decisions requiring sign-off

1. **Conditional-branch encoding.** Confirm v1 restricts `JEQ/JNE/JGT/JLT` compare operands
   to registers (matches §5's 3–4 byte sizing). Immediate compare operands need a larger
   form — defer or design now?
2. **Port addressing.** Region-partitioned flat address (`0x2000 | port`, this plan) vs.
   carrying the raw port number with a mode/region tag bit. Affects the §1 map and VM
   routing.
3. **Opcode numbering source.** Use the `OpCode::ALL` index as the on-wire 5-bit id (stable,
   zero extra code) vs. an explicit hand-assigned map (lets you reserve §8 future slots in
   specific positions). Recommend the array index for v1.
4. **Resolver vs codegen for byte addresses.** This plan has codegen reconcile CodeLabel
   addresses via `update_address` after layout. Alternative: make the resolver byte-size
   aware and delete its instruction-index counter. Recommend codegen-owns-layout for v1.
