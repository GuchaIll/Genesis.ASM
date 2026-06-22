# VM Build Checklist — `GENESIS.ASM`

A practical, **ISA-specific** checklist for implementing the bio-mechanical VM core first,
then attaching the parser (we already have a [lexer](../../src-tauri/src/compiler/lexer/lexer.rs)).
Build **Act I baseline first** — it is the Phase 1 contract per [ISA §2](../ISA_Documentation.md).
Act II side-effects are scaffolded as no-op hooks now and filled in later.

Source of truth: [ISA_Documentation.md](../ISA_Documentation.md), [GDD.md](../GDD.md),
[subsystem.md](../subsystem.md). Where this checklist and the ISA disagree, the ISA wins.

---

## ✅ Phase 0: Decisions already locked (do NOT re-litigate)

The generic "decide X" questions are already answered by the GDD/ISA. Implement these as-is:

| Question | Locked answer (ISA) |
|---|---|
| Data size / types | **Signed 8-bit** (-128..127). Two type tags: `MECH` and `BIO`. Crossing requires `TRANS`. |
| Register set (Act I) | `M`, `M1`, `M2` (mech), `E` (energy), `T` (test/overflow). Note: first mech reg is `M`, **not** `M0`. |
| Register set (Act II) | adds `M3`, `B0`–`B3` (bio), `HM` (humor 0–255), flag regs `P`/`F`/`MU`. All readable like any reg. |
| `PC` | 14-bit, auto-increment, **not directly writable**. |
| Flags | No `Z`/`C` byte. `T`/`P`/`F`/`MU` are ordinary readable 0/1 registers; branch via `JNE T, #0, …`. |
| Memory model | Two 256-byte disks: **mech RAM** (heat per byte, no decay) + **bio RAM** (stress per byte, -1 per 10 idle cycles). |
| Addressing of memory | **Named labels only** (`[largest]`, `[FOOD_INTAKE]`). Players never type raw addresses. |
| Ports | Input ports pre-loaded by contract. Faith output = canonical port `0x20`. Named ports e.g. `WASTE_OUTPUT`, `REPORT_OUTPUT`. |
| Encoding | 5-bit opcode (32 slots, 22 used) + 4-bit register fields (16-register namespace). |
| Addressing modes | reg-direct (2B), immediate Imm8 decimal (3B), named mem/port→14-bit abs (4B), PC-relative jump ±127 promotes to abs (3–4B), reg-indirect `[M1]` (2B, Act II). |
| Program layout | `.DATA` section (one byte/entry) then `.CODE`; files without `.DATA` may omit `.CODE`. |
| Determinism | All RNG (mutation, `CALL` corruption) behind a **seeded** interface → `(program, contract, seed)` reproducible. |

---

## ✅ Phase 1: VM state container (Act I subset)

- [ ] Registers: `M`, `M1`, `M2`, `E`, `T` as `i8`. (Reserve slots for `M3`, `B0`–`B3`, `HM`, `P`, `F`, `MU` — gated off in Act I.)
- [ ] `PC` as 14-bit (`u16` masked to 0x3FFF).
- [ ] Mech RAM: `[i8; 256]`. (Bio RAM `[i8; 256]` reserved, Act II.)
- [ ] Return-address stack for `CALL`/`RET`.
- [ ] Cycle counter (`u64`), monotonic — drives every decay timer later.
- [ ] Faith accumulator (`i64`) — sum of writes to port `0x20`.
- [ ] Input-port read cursor(s) + output-port sinks, keyed by resolved address.
- [ ] Energy ledger (`E` register is player-visible in Act I; auto-decrement budget is Act II).
- [ ] **Wrap the whole thing so `Reset(contract)` restores the contract's initial state exactly.**

---

## ✅ Phase 2: Fetch–decode–execute for the 12 Act I instructions

- [ ] Loop: fetch opcode at `PC` → decode operands by addressing mode → execute → advance `PC` by instruction length (jumps overwrite `PC`).
- [ ] Implement, with cycle costs from [ISA §2.2](../ISA_Documentation.md):
  - [ ] `MOV dst, src` — types must match (Act I is all `MECH`, so trivially true). 1 cyc.
  - [ ] `ADD dst, src` — set `T=1` on signed overflow else `T=0`. 1 cyc.
  - [ ] `SUB dst, src` — set `T=1` on borrow else `T=0`. 1 cyc.
  - [ ] `JMP label` — unconditional. 1 cyc. (Act II: strengthens jump cache — leave a hook.)
  - [ ] `JEQ a, b, label` / `JNE` / `JGT` / `JLT` — compare two operands, branch. 1 cyc each.
  - [ ] `CALL label` — push return addr, jump. 2 cyc.
  - [ ] `RET` — pop return addr, jump. 2 cyc. (Act II: increment return-addr scar — leave a hook.)
  - [ ] `HALT` — terminate, adjudicate contract. 0 cyc.
  - [ ] `NOP` — 1 cyc.
- [ ] Decode all five addressing modes (reg-direct, immediate, named mem/port, PC-relative, reg-indirect-deferred).
- [ ] Tiny harness: hand-authored **bytecode** for the [ISA §2.4 examples](../ISA_Documentation.md) (pass-food-through, accumulate-energy, track-largest); print state per step.

---

## ✅ Phase 3: Bio-Mechanical State subsystem (the differentiator)

This is what makes it more than a toy VM. Per [subsystem.md §3](../subsystem.md), keep it in its own
module; instruction handlers call into it (`bio.on_mech_access(M1)`) rather than mutating counters inline.
Scaffold the hooks in Act I (they observe but mostly stay inert); fill the rules in Act II.

- [ ] **Heat counters** — per `M`–`M3` reg (4) + per mech-RAM byte (256). `+1` per read/write; `-1`/cycle cooling, floor 0; `>100` → **Thermal Overload**.
- [ ] **Stress counters** — per `B0`–`B3` (4) + per bio-RAM byte (256). `+1` per access; `-1`/cycle **only if** `HEAL`/`NUMB` ran in last 3 cycles; `>100` → **Necrosis/Rupture**.
- [ ] **Bio-RAM atrophy** — decrement any bio byte untouched for 10 cycles.
- [ ] **Energy ledger rules** — debits: `HEAL -5`, `GROW -1`, `ANTIDOTE -2`. `REGEN +10` but `PC -= 2`; >3 `REGEN` in a routine → **Spiral Scar** crash. Underflow → `HEAL` degrades to `HARM`; other ops → **Metabolic Collapse** next cycle.
- [ ] **Flag transitions** — `P` on `BIO`-overflow / `TOXIN` when `HM>200`; `F` on 3 consecutive uses of one mech reg w/o `HEAL`/gap; `MU` on `XOR` when `HM>128` and 25% roll (seeded). Cleared by `ANTIDOTE` / `HEAL` / idle window.
- [ ] **Synaptic cache** — jump cache `(srcPC,tgtPC)` and synapse cache `(srcReg,dstReg)`, strength 0–7, reset each run; reduces effective cycle cost (floor 1).
- [ ] **Scar counters** — return-addr scars (`>3` on a target → **Synaptic Scarring** on next `RET`); grow-scars (after 4 `GROW` on a reg, writes cost +1 cyc).
- [ ] **Per-cycle background tick** — runs *after* each instruction: cooling, atrophy, conditional stress decay.
- [ ] **Single fail-state evaluator** — `check_failures() -> Option<FailureReason>` covering Thermal Overload, Necrosis/Rupture, Metabolic Collapse, **Type Rejection** (bad `MECH`/`BIO` move w/o `TRANS`), Synaptic Scarring, **Starvation** (cycle cap / energy exhaustion).

---

## ✅ Phase 4: Run modes & debug control

- [ ] `step()` — one instruction, run the per-cycle tick, return a state snapshot, halt.
- [ ] `stimulate(rate)` — run until `BREAK`, a fail state, or contract success; stoppable.
- [ ] `stop()` and `reset(contract)`.
- [ ] Breakpoints by **source line** (resolved to bytecode address via the debug map) and the `BREAK` instruction (halts in step mode, ignored in stimulate).
- [ ] **Cycle cap** from the contract — prevents infinite loops; hitting it is a Starvation-class fail/timeout.
- [ ] Halt reason enum: `Success | Fail(reason) | Break | CycleCap`.

---

## ✅ Phase 5: Contract integration

- [ ] Contract data model: instruction limit, cycle cap, energy budget, input-port pre-loads, expected output behaviour, **bronze/silver/gold thresholds**, type (`Ignition`/`Voyage`), narrative copy, unlocks.
- [ ] VM init from contract (starting regs, energy, input stream).
- [ ] **Adjudication** — burst (`Ignition`): success the moment faith threshold is hit (death after is fine). Sustain (`Voyage`): *N* consecutive cycles with no fail state **and** a minimum average faith/cycle.
- [ ] Live metrics: cycles, faith yield (`0x20` writes), biomass discarded (overflow + mutation + decay), MTBF (cycles to first fail), shackle weight (instruction count + `.DATA` bytes, static from assembler).
- [ ] Contracts authored as **data** (JSON in e.g. `Assets/Levels/` equivalent), not code.

---

## ✅ Phase 6: Testing & validation

- [ ] Each Act I opcode in isolation (incl. `T` set/clear on `ADD`/`SUB` boundaries).
- [ ] Boundary conditions: 8-bit signed overflow (wrap), out-of-range immediates, RAM bounds.
- [ ] Control flow: loops, the four conditional jumps, nested `CALL`/`RET`.
- [ ] Fail states fire correctly (drive heat/stress past 100, exhaust energy, mismatched type).
- [ ] **Determinism**: same `(program, contract, seed)` → identical trace (golden tests for leaderboards).
- [ ] Fixture contracts: at least one `Ignition` and one `Voyage` to prove both adjudication paths.

---

## ✅ Phase 7: Integration with Tauri / React (state out, no Bevy yet)

- [ ] Expose `#[tauri::command]`s: `assemble`, `step`, `stimulate`, `stop`, `reset` — return a serializable state snapshot (regs, RAM regions, PC, flags, cycle/faith counters, heat/stress maps, halt reason, diagnostics).
- [ ] For now load **pre-written bytecode**; the future parser fills the "Assemble" path.
- [ ] React renders the snapshot (registers, memory dump, current line). Bevy is reserved for the later animated Hardware View — don't block on it.

---

## Act II extension backlog (deferred — unlock per contract)

Implement only when a contract needs them; the Phase 3 hooks make these incremental:

- [ ] Data movement: `TRANS` (only legal MECH↔BIO cross, 2 cyc), `GROW`, `SYNAPSE`.
- [ ] ALU: `XOR` (mutation roll), `SHL`/`SHR` (strain rule). `ADD`/`SUB` gain `P`-flag + `HM` adjust on `BIO`.
- [ ] Specials: `HEAL`/`HARM`, `TOXIN`, `ANTIDOTE`, `NUMB`, `REGEN`.
- [ ] Debug: `BREAK` (already in Phase 4).
- [ ] Reg-indirect addressing `[M1]`.

---

## 🎯 What to skip for now (do later)

- ❌ Full Act II side-effect rules — scaffold the hooks (Phase 3), but Act I VM runs without them firing.
- ❌ The elegant recursive-descent parser / AST — drive the VM from **bytecode fixtures** first; we already have a lexer to build on once the bytecode shape is proven.
- ❌ Symbol table / label resolution beyond what the fixtures need (real two-pass comes with the assembler).
- ❌ Diagnostic overlays, histogram, narrative gating, audio — all downstream of a working VM.

---

### Naming reconciliation note
The ISA register set is `M, M1, M2, M3` / `B0–B3` (+ `HM, E, T, P, F, MU`). Our current
[lexer](../../src-tauri/src/compiler/lexer/lexer.rs) still uses placeholder `M0–M4` / `B0–B4`
and generic mnemonics (`MOVE`, `JZ`, …). Reconcile the lexer to this ISA **before** wiring the
assembler to the VM (tracked in [.claude/memory.md](../../.claude/memory.md)).
