# ISA – `GENESIS.ASM`
*Version 3.0 – Hybrid Bio-Mechanical Architecture (Act I baseline + Act II extensions)*

This ISA supports the GDD's hybrid constraints, dual contract types (burst / sustain), and diagnostic metrics. Every instruction has explicit mechanical and biological side effects that feed into the evaluation histogram.

**Changes vs. v2.0**
- Control flow simplified per [specifications.md](specifications.md): unified `JMP` + `JEQ` / `JNE` / `JGT` / `JLT` replace the implicit flag-and-jump pattern.
- `PAIN_JMP` and `FATIGUE_JMP` removed; their flags (`P`, `F`) are now exposed as ordinary readable registers, so the player branches with `JNE P, #0, PAIN_HANDLER`.
- `M` (mutation) bit renamed to `MU` to avoid collision with the mechanical register namespace; also exposed as a readable register.
- Architecture overview reorganised around an explicit **State Catalog** (§3) enumerating flags, caches, disks, heat, and stress.
- Act II machinery is now in its own labelled section (§5).

---

## 1. Architecture Overview

### 1.1 Data Types
| Type | Representation | Storage Location | Transducer Required? |
|------|----------------|------------------|----------------------|
| `MECH` | Signed 8-bit integer (-128 to 127) | Mechanical registers, mech RAM, I/O ports | No |
| `BIO`  | Signed 8-bit integer, treated as enzyme/hormone concentration | Biological registers, bio RAM (synaptic clusters) | Yes — `TRANS` to move between `MECH` and `BIO` |

Arithmetic on `BIO` values has a chance of mutation (random bit flip) when `HM > 128`.

### 1.2 Register Set

| Name | Type | Count | Available | Description |
|------|------|-------|-----------|-------------|
| `M`, `M1`, `M2`, `M3` | MECH | 4 | M from Stage 1; M1/M2 from Stage 3; M3 from Act II | Silicon registers. Heat accumulates per use. |
| `B0`–`B3` | BIO | 4 | Act II | Synaptic registers. Stress accumulates per use. |
| `HM` | BIO | 1 | Act II | Humor (toxin/hormone level, 0–255). Affects ALU error rates. |
| `E`  | MECH | 1 | Stage 2 | Energy register. Player-controlled in Act I; gains an automatic decrement (energy budget) in Act II. |
| `T`  | MECH | 1 | Stage 4 | Test register. Set to 1 by `ADD` overflow or `SUB` borrow, else 0. Readable like any register. |
| `P`  | MECH | 1 | Act II | Pain flag (0 or 1). Set by overflow on `BIO` ops or by `TOXIN` when `HM > 200`. Cleared by `ANTIDOTE`. |
| `F`  | MECH | 1 | Act II | Fatigue flag (0 or 1). Set when a mechanical register is used 3 times in a row without a `HEAL` or cycle gap. Cleared by `HEAL` on that register or by a 4-cycle idle window. |
| `MU` | MECH | 1 | Act II | Mutation flag (0 or 1). Set by `XOR` (or other ops) when `HM > 128` and the mutation roll succeeds. Cleared by `ANTIDOTE`. |
| `PC` | MECH | 1 | implicit | Program counter (14-bit, addressable up to 16k instructions). Not directly writable. |

Flag registers `T`, `P`, `F`, `MU` are read with the same syntax as any other register. The old v2 `FLAGS` byte with `Z` / `C` bits is removed — the combined `JEQ` / `JNE` / `JGT` / `JLT` instructions make `Z` and `C` unnecessary.

### 1.3 Memory & I/O
- **Mechanical RAM** (the *mech disk*): 256 bytes. No decay. Heat counter per byte.
- **Bio RAM / Synaptic Clusters** (the *bio disk*): 256 bytes. Stress counter per byte. Values decay by 1 every 10 cycles if not refreshed.
- **Input ports:** Pre-loaded with contract data (e.g., enzyme packets, pain signals, the `FOOD_INTAKE` stream).
- **Output ports:** Faith yield is calculated from data written to specific output addresses (canonical: `0x20`). Contract may declare additional named ports such as `WASTE_OUTPUT`, `REPORT_OUTPUT`.

Both RAM segments are accessed exclusively through the assembler's named-label syntax (`[largest]`, `[FOOD_INTAKE]`) — players never type raw addresses.

---

## 2. Act I Baseline ISA

The Act I surface that the player learns in Stages 1–4 (per [specifications.md](specifications.md)). It is a strict subset of the full ISA; nothing here is overridden in Act II.

### 2.1 Available State (Act I only)
- Registers: `M`, `M1`, `M2`, `E`, `T`.
- Memory: mech disk only, declared via `.DATA` section with named labels.
- Ports: contract-supplied names (`FOOD_INTAKE`, `WASTE_OUTPUT`, `REPORT_OUTPUT`, …).
- No biological registers, no `HM`, no `P` / `F` / `MU`, no heat or stress counters (those are gated in Act II).

### 2.2 Act I Instructions (12 total)

| Mnemonic | Operands | Operation | Cycles |
|----------|----------|-----------|--------|
| `MOV`  | `dst, src`        | `dst ← src`. Types must match. | 1 |
| `ADD`  | `dst, src`        | `dst ← dst + src`. Sets `T = 1` on overflow, else `T = 0`. | 1 |
| `SUB`  | `dst, src`        | `dst ← dst - src`. Sets `T = 1` on borrow, else `T = 0`. | 1 |
| `JMP`  | `label`           | Unconditional jump. (In Act II, strengthens the synaptic cache entry for `(PC, label)`.) | 1 |
| `JEQ`  | `a, b, label`     | Jump if `a == b`. | 1 |
| `JNE`  | `a, b, label`     | Jump if `a != b`. | 1 |
| `JGT`  | `a, b, label`     | Jump if `a > b`. | 1 |
| `JLT`  | `a, b, label`     | Jump if `a < b`. | 1 |
| `CALL` | `label`           | Push return address, jump. | 2 |
| `RET`  | —                 | Pop return address, jump. | 2 |
| `HALT` | —                 | Terminate execution. Contract is adjudicated. | 0 |
| `NOP`  | —                 | No operation. | 1 |

`JGE` / `JLE` are reserved post-Act I; every Stage 1–4 puzzle is solvable with the four base comparisons.

### 2.3 Source Structure

```asm
; semicolons start comments
.DATA                ; optional section
    largest: 0       ; one byte per entry
    counter: 0
.CODE                ; required if .DATA appears
LABEL:
    INSTRUCTION ...
```

Files without `.DATA` may omit the `.CODE` directive.

### 2.4 Act I Examples

**Stage 1 — pass food through:**
```asm
    MOV M, [FOOD_INTAKE]
    MOV [WASTE_OUTPUT], M
    HALT
```

**Stage 2 — accumulate energy:**
```asm
    MOV E, #0
LOOP:
    MOV M, [FOOD_INTAKE]
    JEQ M, #0, DONE
    ADD E, #1
    JMP LOOP
DONE:
    MOV [REPORT_OUTPUT], E
    HALT
```

**Stage 4 — track largest with named memory:**
```asm
.DATA
    largest: 0
.CODE
LOOP:
    MOV M1, [FOOD_INTAKE]
    JEQ M1, #0, DONE
    JGT M1, [largest], REPLACE
    JMP LOOP
REPLACE:
    MOV [largest], M1
    JMP LOOP
DONE:
    MOV M1, [largest]
    MOV [REPORT_OUTPUT], M1
    HALT
```

---

## 3. State Catalog (Explicit Enumeration)

This section names every piece of VM-tracked state. Use it as the index when implementing the [Bio-Mechanical State Subsystem](subsystem.md). Anything listed here must round-trip through the diagnostic UI.

### 3.1 Flag Registers
| Flag | Width | Set by | Cleared by | Player checks with |
|------|-------|--------|------------|--------------------|
| `T`  | 1 byte (0/1) | `ADD` overflow, `SUB` borrow | Any subsequent `ADD` / `SUB` that does not overflow | `JNE T, #0, ...` |
| `P`  | 1 byte (0/1) | Arithmetic overflow on `BIO` ops; `TOXIN` when `HM > 200` | `ANTIDOTE` | `JNE P, #0, ...` |
| `F`  | 1 byte (0/1) | Mechanical register used 3 times consecutively without `HEAL` or cycle gap | `HEAL` on that register, or 4-cycle idle window on that register | `JNE F, #0, ...` |
| `MU` | 1 byte (0/1) | `XOR` (and select Act II ops) when `HM > 128` and 25% roll succeeds | `ANTIDOTE` | `JNE MU, #0, ...` |

### 3.2 Heat Counters (Mechanical)
- **Where:** one counter per `M`–`M3` register (4 total) + one per byte of mech RAM (256 total).
- **Increment:** `+1` on every read or write of that location.
- **Decay:** `-1` per cycle of natural cooling, floor 0.
- **Fail threshold:** any heat counter `> 100` → **Thermal Overload** failure.
- **Visualised by:** Heat Scan diagnostic filter ([GDD §5.1](GDD.md)).

### 3.3 Stress Counters (Biological)
- **Where:** one counter per `B0`–`B3` register (4 total) + one per byte of bio RAM (256 total).
- **Increment:** `+1` on every read or write of that location.
- **Decay:** `-1` per cycle, **but only if `HEAL` or `NUMB` executed in the last 3 cycles**. Otherwise stress monotonically accumulates.
- **Fail threshold:** any stress counter `> 100` → **Necrosis / Rupture** failure.
- **Visualised by:** Necrosis Sim and Pain Overlay filters.

### 3.4 Synaptic Cache (the *cache*)
The cache is a sparse table of *(source, target) → strength* counters that lets repeated synaptic operations execute faster. Two sub-tables:

| Sub-cache | Key | Populated by | Effect |
|-----------|-----|--------------|--------|
| **Jump cache** | `(source PC, target PC)` | `JMP` (Act II behaviour) | Each visit `+1`. Effective cycle cost of that `JMP` = `1 - strength_clamped`, floor 1. Strengthening resets the cooldown on adjacent mech RAM heat. |
| **Synapse cache** | `(src_reg, dst_reg)` pair | `SYNAPSE` | Each invocation `+1`. Effective cycle cost of future `SYNAPSE` between same pair = `base - strength`, floor 1. Strengthening also resets the bio-RAM stress-decay timer associated with `dst_reg`. |

- **Strength range:** 0–7 (3 bits per entry).
- **Decay:** none — synapses strengthen monotonically across a run. They are reset at the start of each run.
- **Act I behaviour:** `JMP` runs at fixed 1-cycle cost; the cache exists but no instruction strengthens entries.

### 3.5 Disks (RAM Segments)
| Disk | Capacity | Decay | Side counter | Notes |
|------|----------|-------|--------------|-------|
| **Mechanical RAM (mech disk)** | 256 bytes | None | Heat counter per byte | Accessed via `[name]` after `.DATA` declaration. Stable storage. |
| **Bio RAM (bio disk)** | 256 bytes | `-1` per byte per 10 cycles untouched, floor 0 | Stress counter per byte | Tissue atrophy. Bio-typed; cross-type access requires `TRANS`. |

Both disks share the named-label addressing model. The assembler routes labels declared inside `.BIOSEG` to the bio disk and all other `.DATA` labels to the mech disk.

### 3.6 Energy Ledger
- **One unsigned counter**, contract-defined initial value.
- **Decremented by:** `HEAL` (-5), `GROW` (-1), `ANTIDOTE` (-2), other Act II maintenance ops.
- **Restored by:** `REGEN` (+10, but rewinds PC -2 instructions; >3 uses in one routine crashes).
- **Fail threshold:** if any debit would make energy < 0, the offending op degrades:
  - `HEAL` becomes `HARM` (adds heat/stress instead of removing).
  - All others trigger **Metabolic Collapse** failure on the next cycle.

### 3.7 Cycle Counter, Faith Accumulator, Scar Counters
- **Cycle counter:** monotonic, incremented by each instruction's cycle cost. Drives all decay timers.
- **Faith accumulator:** sum of values written to faith output port (`0x20`). Drives burst/sustain success.
- **Return-address scars:** one counter per address that has been `RET`-targeted. Increments on each `RET` to that address; `>3` scars → **Synaptic Scarring** failure on next `RET`.
- **Grow scars:** per `M` register; after 4 `GROW`s on the same register, subsequent writes to it cost +1 cycle.

---

## 4. Act II ISA Extensions

Everything in §2 still applies. The additions below unlock progressively across Act II contracts.

### 4.1 New Registers Available
- `M3` (fourth mechanical register).
- `B0`–`B3` (biological).
- `HM` (humor / toxin level).
- `P`, `F`, `MU` (flag registers, §3.1).

### 4.2 Data Movement Additions

| Instruction | Syntax | Operation | Side Effects |
|-------------|--------|-----------|--------------|
| `TRANS` | `TRANS Rd, Rs` | Convert `Rs` to opposite type, store in `Rd`. The only legal way to cross MECH/BIO. | 2 cycles. Mech path: heat +2 on `Rd`. Bio path: stress +2 on `Rd`. |
| `GROW`  | `GROW Rd, Rs`  | `Rd ← Rs`, then expand `Rd`'s effective bit-width by 1 (max 16). | Consumes 1 energy. After 4 `GROW`s on same register, future writes to it cost +1 cycle (grow-scar). |
| `SYNAPSE` | `SYNAPSE Rd, Rs` | `Rd ← Rs` and strengthen the synaptic-cache entry for `(Rs, Rd)`. Bio registers only. | Stress +1 on both `Rs` and `Rd`. Resets stress-decay timer for `Rd`. |

### 4.3 ALU Additions

All ALU additions are two-operand (`dst ← dst OP src`) for consistency with Act I `ADD` / `SUB`. Mixing `MECH` and `BIO` operands without `TRANS` is illegal — the VM raises **Type Rejection**.

| Instruction | Syntax | Operation | Side Effects |
|-------------|--------|-----------|--------------|
| `XOR` | `XOR Rd, Rs` | `Rd ← Rd ^ Rs` | If `HM > 128`, 25% chance to flip one random bit in `Rd` and set `MU`. |
| `SHL` | `SHL Rd, #imm` | `Rd ← Rd << imm` | Shift > 4 → next instruction on `Rd` costs +1 cycle (strain). |
| `SHR` | `SHR Rd, #imm` | `Rd ← Rd >> imm` | Same strain rule as `SHL`. |

`ADD` / `SUB` keep their Act I semantics; in Act II they additionally:
- Set `P = 1` (pain) on overflow if any operand is `BIO`.
- Adjust `HM` (`+result >> 4` for `ADD`, `-1` for `SUB` borrow).

### 4.4 Bio-Mechanical Specials

| Instruction | Syntax | Operation | Side Effects |
|-------------|--------|-----------|--------------|
| `HEAL` | `HEAL Rd` | If `Rd` is bio: stress -20. If mech: heat -20. | Consumes 5 energy. If energy underflows, `HEAL` degrades to `HARM` (adds 20 stress/heat instead). |
| `TOXIN` | `TOXIN #imm` | `HM ← clamp(HM + imm, 0, 255)` | If new `HM > 200`, next ALU instruction has 50% chance to produce wrong result. |
| `ANTIDOTE` | `ANTIDOTE` | `HM ← HM / 2`. Clear `MU` and `P`. | 2 cycles. All bio registers gain +5 stress (withdrawal). |
| `NUMB` | `NUMB Rd` | Stress on bio `Rd` -10. Stored value -1. | Lowers downstream faith yield. Required for sustain maintenance loops. |
| `REGEN` | `REGEN` | Energy +10. PC -= 2 (replay previous two instructions). | After 3 uses in same routine, **Spiral Scar** crash. |

### 4.5 Debug

| Instruction | Syntax | Effect |
|-------------|--------|--------|
| `BREAK` | `BREAK` | Halts execution in STEP mode. Ignored in STIMULATE. |

### 4.6 Removed vs. v2
- `PAIN_JMP`, `FATIGUE_JMP` — removed. Branch on the flag register directly: `JNE P, #0, PAIN_HANDLER`.
- `FLAGS` byte (`Z` / `C` bits) — removed. The combined `JEQ` / `JNE` family makes them redundant.

---

## 5. Addressing Modes & Encoding

| Mode | Syntax Example | Size | Notes |
|------|----------------|------|-------|
| Register direct | `MOV M, B1` | 2 bytes | Source and destination encoded in 4 bits each (16-register namespace). |
| Immediate | `ADD M, #42` | 3 bytes | `Imm8` follows opcode. Decimal only. |
| Named memory / port | `MOV M, [largest]` | 4 bytes | Assembler resolves name to 14-bit absolute address. |
| PC-relative jump | `JMP LOOP`, `JEQ a, b, LOOP` | 3–4 bytes | Assembler computes offset (-128 to 127) for short form; promotes to absolute on overflow. |
| Register indirect | `MOV M, [M1]` | 2 bytes | Treats `M1` as a pointer into mech RAM. Act II only. |

**Opcode map:** 5 bits → 32 instructions. Act I + Act II currently uses 22 mnemonics; the remaining slots are reserved for the §8 future extensions.

---

## 6. Side Effects & Metrics Mapping

| Game Metric | ISA Mechanism | Player Lever |
|-------------|---------------|--------------|
| **Agony Duration (Cycles)** | Every instruction increments cycle counter by its cost. | Optimise loops; avoid `NOP` and unnecessary `TRANS`; strengthen synaptic cache for hot paths. |
| **Shackle Weight** | Instruction count + `.DATA` bytes (set at assembly time). | Reuse registers, drop dead code, use synapse-cached idioms. |
| **Biomass Discarded** | Data lost to overflow, mutation bit flips, or bio-RAM decay. | Avoid `ADD` overflow, refresh bio RAM, use `HEAL` before stress-driven failures. |
| **Faith / Despair Yield** | Data written to faith output port (`0x20`). | High writes; for sustain, steady rate without rupture. |
| **Subject Resilience (MTBF)** | Cycles to first heat/stress fail. | Balance work cycles against `HEAL` / `NUMB` cadence. |

---

## 7. Burst vs. Sustain – ISA Support

### 7.1 For Burst Contracts (Ignition)
- Use `TOXIN` + `ADD` on bio registers to maximise faith quickly, ignoring stress.
- `GROW` registers to hold larger values.
- Branch on `JNE P, #0, ...` to feed pain into positive-feedback loops.
- Risk: rapid stress/heat rise → rupture after goal reached (acceptable for burst).

### 7.2 For Sustain Contracts (Voyage)
- Required instructions in a maintenance loop: `HEAL`, `NUMB`, `ANTIDOTE`.
- Use `SYNAPSE` to strengthen the synapse cache, reducing the cycle cost of the maintenance subroutine over time.
- Monitor `HM` — keep below 200 to avoid random mutations.
- Sample sustain pattern (Act II syntax):
  ```asm
  LOOP:
      ADD B0, #1          ; generate faith
      JLT B0, #100, OK    ; if too high, jump to recovery
      JMP HEAL_NOW
  OK:
      JMP LOOP
  HEAL_NOW:
      HEAL B0
      NUMB B0
      JMP LOOP
  ```

---

## 8. Example Program – Hybrid Maintenance Loop (Act II)

```asm
; Sustain contract: Run for 500 cycles, keep B0 stress < 80, generate average faith > 50/cycle
START:
    TRANS M, [IN_PORT]      ; read enzyme packet, mech → bio via transducer
    ADD B0, M               ; convert to faith
    JLT B0, #120, SAFE      ; check overflow risk
    HEAL B0                 ; emergency heal
    NUMB B0                 ; reduce value slightly
SAFE:
    JNE P, #0, RECOVER      ; if pain flag set, recover
    JLT B1, #80, START      ; if local stress counter below 80, loop
RECOVER:
    ANTIDOTE                ; lower HM, clear MU and P
    HEAL B0
    HEAL B1
    JMP START
```

---

## 9. Future ISA Extensions (Post-Act III)

- **Parallel execution** – `FORK` / `JOIN` for multi-core symbiotes.
- **Spreading corruption** – `INFECT` that propagates mutation to adjacent registers.
- **Sacrificial burst** – `SACRIFICE` that kills creature for massive one-time faith.

---

*This ISA is finalised for prototype development. The Act I baseline (§2) is the contract for Phase 1 implementation — see [phase1_plan.md](phase1_plan.md). Any change to the Act I instruction set, register set, or `.DATA` syntax requires a corresponding update to [specifications.md](specifications.md) and the Phase 1 milestone checklists.*
