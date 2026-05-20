# Phase 1 Plan – `GENESIS.ASM`
*Scope: Act I baseline. Stages 1–4 playable end-to-end with the simplified 12-instruction ISA from [specifications.md](specifications.md).*

This plan operationalises the subsystem architecture in [subsystem.md](subsystem.md) for the first shippable slice. Bio-mechanical machinery (heat, stress, decay, biological registers, synaptic cache) is **deferred to Phase 2** — but Phase 1 is designed so that adding it later is purely additive.

---

## 1. Phase 1 Definition of Done

A new player can:
1. Launch the game and see the Stage 1 contract briefing.
2. Type the Stage 1 solution in the terminal, click **Compile**, see no errors.
3. Click **STIMULATE**, watch the program run, see register/memory/port state update.
4. See the success screen with cycle count and code size on the histogram.
5. Progress through Stages 2, 3, 4 with no additional setup.
6. Quit and resume — their solutions and progress persist.

If all six work, Phase 1 ships.

---

## 2. Subsystem Coverage

Cross-reference with [subsystem.md](subsystem.md). "Minimal" = the smallest viable implementation for the Phase 1 DoD; "Full" = matches the subsystem.md spec.

| # | Subsystem | Phase 1 scope | Notes |
|---|-----------|---------------|-------|
| 1 | **Assembler** | Minimal | 12 Act I instructions, `.DATA` / `.CODE` directives, named labels, decimal immediates only. No type-checking warnings yet. Contract-injected port symbols. |
| 2 | **Virtual Machine** | Minimal | 12 instructions only. Registers `M`, `M1`, `M2`, `E`, `T`, `PC`. Two run modes: STEP and STIMULATE. Halts on `HALT`, breakpoint, or contract-defined runtime trap. |
| 3 | **Bio-Mechanical State** | **Deferred** | Not in Phase 1. The VM hooks (`OnRegisterRead/Write`, `OnMemoryAccess`) are stubbed but call no-ops, so Phase 2 can drop in the real implementation without modifying VM dispatch. |
| 4 | **Contract** | Minimal | `ScriptableObject`-based contract assets in `Assets/Levels/`. Each carries: title, briefing text, ports + initial streams, instruction limit, expected output stream, cycle ceiling, bronze/silver/gold cycle thresholds. |
| 5 | **Code Editor / Terminal** | Minimal | Monospaced multi-line text input, line numbers, simple syntax colouring (comments + mnemonics + labels), inline error markers tied to assembler diagnostics. |
| 6 | **Hardware View** | Minimal | A *panel* (not yet a stylised symbiote diagram): register values, current PC + executing line, `.DATA` memory table, input/output port queues. Animations come in Phase 2. |
| 7 | **Diagnostic Filters** | **Deferred** | Nothing to overlay yet (no heat/stress in Act I). |
| 8 | **Step/Stimulate Control** | Full | COMPILE, STEP, STIMULATE, STOP, RESET. Breakpoint toggle on click of the editor gutter. Stimulate runs at adjustable cycles/sec. |
| 9 | **Metrics & Histogram** | Minimal | Track cycle count and code size (bytes). On submission: show metrics + bronze/silver/gold medal. No global leaderboard, no act-aware re-labelling yet. |
| 10 | **Narrative / Progression** | Minimal | Linear unlock: Stage 1 → 2 → 3 → 4. Briefing text per contract. No Act II glitch UI yet (those land when Phase 2 introduces Act II). |
| 11 | **Save** | Minimal | Local JSON: per-contract source + best metrics + medals; global current-stage pointer. Versioned file (`save_v1.json`). |
| 12 | **Audio** | **Deferred** (stretch) | Optional: typing clicks, run-start hum, error buzz. Drop if it slows the milestone. |
| 13 | **Input** | Minimal | Hotkeys: F5 = Stimulate, F10 = Step, F9 = breakpoint toggle, Esc = stop. Reuse existing `InputSystem_Actions.inputactions`. |
| 14 | **Game Manager** | Minimal | Scene flow: menu → contract briefing → workshop → submission → next contract. Owns the singletons and event bus. |

---

## 3. Concrete File-Level Deliverables

Anchored to the existing scaffolding under [Assets/Scripts](../Assets/Scripts).

### 3.1 Assembler — [Assets/Scripts/GenesisASM_Core](../Assets/Scripts/GenesisASM_Core)
- [Lexer.cs](../Assets/Scripts/GenesisASM_Core/Lexer.cs)
  - Tokens: mnemonic, register, immediate (`#42`, `#-3`), label-def (`LOOP:`), label-ref, named-ref (`[name]`), directive (`.DATA`, `.CODE`), comma, comment, newline, EOF.
  - Decimal-only immediates. Reject hex (`0x..`) with a clear error so we don't accidentally re-introduce it later.
- [Parser.cs](../Assets/Scripts/GenesisASM_Core/Parser.cs)
  - Grammar covers `.DATA` / `.CODE` sections, label declarations, the 12 Act I mnemonics, and three operand forms (register, immediate, `[name]`).
  - Surface contextual errors with line + column.
- [SymbolTable.cs](../Assets/Scripts/GenesisASM_Core/SymbolTable.cs)
  - `Dictionary<string, Symbol>` where `Symbol = { Kind: Label | DataLabel | Port, Address: int }`.
  - Pre-population API: `Inject(string name, int address, SymbolKind kind)` — used by the Contract subsystem to seed port names before assembly.
- [ByteCodeEncoder.cs](../Assets/Scripts/GenesisASM_Core/ByteCodeEncoder.cs)
  - 5-bit opcode table for the 12 Act I instructions (slot reservations documented in code so Phase 2 additions don't collide).
  - Sizes per [ISA §5](ISA_Documentation.md).
- [Assembly.cs](../Assets/Scripts/GenesisASM_Core/Assembly.cs)
  - Entry point `Assemble(source, contract) → AssemblyResult { byte[] code; SymbolTable symbols; Dictionary<int, int> addressToSourceLine; List<Diagnostic> diagnostics; }`.
  - Enforce the contract's instruction-count limit after the second pass.

### 3.2 Virtual Machine — [Assets/Scripts/GenesisASM_Core](../Assets/Scripts/GenesisASM_Core)
- [VMState.cs](../Assets/Scripts/GenesisASM_Core/VMState.cs)
  - Fields: `sbyte M, M1, M2, E, T; ushort PC; sbyte[] mechRam (256); Queue<sbyte>[] inputPorts; List<sbyte>[] outputPorts; long cycleCount; Stack<ushort> callStack;`
  - Reset method takes the contract.
- [Execution.cs](../Assets/Scripts/GenesisASM_Core/Execution.cs)
  - One handler per opcode. Each handler returns `cycleCost` and the new `PC`.
  - **No** heat/stress mutation in Phase 1 — handlers call `bioState.OnAccess(...)` but the implementation is a no-op stub.
- [VM.cs](../Assets/Scripts/GenesisASM_Core/VM.cs)
  - `LoadProgram(AssemblyResult)`, `Step()`, `Stimulate(int cyclesPerTick)`, `Stop()`, `Reset()`.
  - Halt reasons: `Success`, `HaltOpcode`, `Breakpoint`, `RuntimeError(string)`. (`Success` is set by the Contract subsystem after `HALT`.)

### 3.3 Contract — [Assets/Scripts/Game_Core/Level](../Assets/Scripts/Game_Core/Level)
- New: `Assets/Scripts/Game_Core/Level/Contract.cs` (`ScriptableObject`).
  - Fields: title, briefing, list of `PortSpec { name, direction, initialStream }`, instruction-count limit, cycle ceiling, list of `DataLabelSpec { name, initialValue }` (optional pre-seeded memory), `ExpectedOutput { portName, expectedStream }`, `MedalThresholds { bronze, silver, gold }`.
- Update [LevelManager.cs](../Assets/Scripts/Game_Core/Level/LevelManager.cs) and [LevelLoader.cs](../Assets/Scripts/Game_Core/Level/LevelLoader.cs) to enumerate contracts in unlock order.
- Author Stage 1–4 contracts in `Assets/Levels/Phase1/` as `Contract` assets.
- Stage examples to ship:
  - **Stage 1 — Plumbing.** Input: `[3, 7, 2, 0]`. Expected `WASTE_OUTPUT`: `[3, 7, 2]`. Instruction limit: 5.
  - **Stage 2 — Accumulator.** Input: same. Expected `REPORT_OUTPUT`: `3`. Instruction limit: 10.
  - **Stage 3 — Pipeline.** Input: same. Expected `WASTE_OUTPUT`: `[2, 6, 1]`, `E` final: `3`. Instruction limit: 14.
  - **Stage 4 — Largest.** Input: `[3, 7, 2, 7, 5, 0]`. Expected `REPORT_OUTPUT`: `7`. Instruction limit: 18.

### 3.4 UI — [Assets/Scripts/UI](../Assets/Scripts/UI)
- [ControlPanel.cs](../Assets/Scripts/UI/ControlPanel.cs)
  - Wire the COMPILE / STEP / STIMULATE / STOP / RESET buttons. Bind to hotkeys.
- [HardwareView.cs](../Assets/Scripts/UI/HardwareView.cs)
  - Bind to `VMState`. Show register values, executing source line, memory table, port queues. Refresh on every VM tick.
- New: `Assets/Scripts/UI/CodeEditor.cs`
  - Wrap a `TMP_InputField` for monospace input. Render line numbers in a sibling panel. Show inline error markers from the assembler diagnostics. Allow breakpoint toggle via gutter click.
- New: `Assets/Scripts/UI/HistogramPanel.cs`
  - Shows cycle / size / medal after `HALT`. Single bar chart, no leaderboard comparison yet.

### 3.5 Save & Progression
- Update [Progression_Manager.cs](../Assets/Scripts/Game_Core/Level/Progression_Manager.cs) to gate Stage 2/3/4 on previous completion.
- Update [Checkpoint.cs](../Assets/Scripts/Game_Core/SaveSystem/Checkpoint.cs) to serialise `{ stageId → { source, bestCycles, bestSize, medal } }` and `currentStageId` to `save_v1.json`.

### 3.6 Bootstrap
- [GameManager.cs](../Assets/Scripts/Game_Core/GameManager.cs) wires the singletons (`Assembler`, `VM`, `Contract`, `Progression`, `Save`) and the scene flow.

---

## 4. Milestones

Each milestone yields a runnable build. Skip a milestone only if you can demonstrate it's already covered.

### M1.0 — VM passes unit tests (no UI)
- VMState + Execution implement the 12 instructions.
- Hand-author bytecode for Stage 1 in a unit test; assert correct output.
- Acceptance: `dotnet test` (or Unity Test Framework) green for all 12 opcodes; `HALT` adjudication returns `Success`.

### M1.1 — Assembler round-trip
- Lexer + Parser + SymbolTable + ByteCodeEncoder + Assembly produce bytecode from Stage 1–4 example source.
- Round-trip test: assemble → VM.LoadProgram → run → produces the expected output stream for each stage.
- Acceptance: all four Stage example sources from [ISA §2.4](ISA_Documentation.md) and [specifications.md](specifications.md) execute correctly.

### M1.2 — Stage 1 playable
- Contract data model + Stage 1 asset + minimal UI (CodeEditor + ControlPanel + HardwareView panel).
- Player can type the Stage 1 solution, click STIMULATE, see success.
- Acceptance: DoD items 1–3 work for Stage 1.

### M1.3 — Stages 2–4 + Step + Errors
- Stages 2–4 contracts authored and unlocked sequentially.
- STEP works; current line highlighted; breakpoints toggleable.
- Assembler diagnostics surface inline in the editor.
- Acceptance: DoD items 1–4 work for all four stages.

### M1.4 — Histogram, progression, save
- HistogramPanel shows cycle/size + medal after success.
- Progression unlocks the next stage on completion.
- Save persists progress + source per stage.
- Acceptance: All six DoD items pass; close the game, reopen, resume at correct stage.

### M1.5 (Stretch) — Polish pass
- Audio (typing clicks, success hum, error buzz).
- Visual styling: scanlines on terminal, neon-green palette per [GDD §5.1](GDD.md).
- Skip if M1.4 is at risk.

---

## 5. Forward-Compatibility Checklist

These guard against re-work when Phase 2 lands the Act II machinery.

- [ ] VM dispatch calls `bioState.OnRegisterRead`, `bioState.OnRegisterWrite`, `bioState.OnMemAccess`, `bioState.OnCycleTick` at the right points — even though the implementations are no-ops in Phase 1.
- [ ] Symbol table has a `Kind` field distinguishing `Label` / `DataLabel` / `Port` / `BioLabel` (last is unused but reserved).
- [ ] Opcode encoder reserves slot ranges for the Act II additions in comments — do not shuffle existing slots later.
- [ ] Contract `ScriptableObject` has a `contractType` enum (`Stage` for now; `Ignition` and `Voyage` reserved).
- [ ] HardwareView lays out register/memory panels in slots that will accommodate `B0-B3`, `HM`, `P`, `F`, `MU` without re-layout.
- [ ] Save format versioned (`save_v1.json`) so Phase 2 can migrate.
- [ ] Metrics struct includes `cycleCount`, `codeSize` now and has reserved fields for `biomassDiscarded`, `mtbf`, `faithYield`.

---

## 6. Out of Scope for Phase 1

Captured explicitly so reviewers don't ask. All deferred to Phase 2 unless noted.

- Biological registers (`B0`–`B3`), `HM`, flag registers `P` / `F` / `MU`.
- Bio-RAM disk and the `.BIOSEG` directive.
- Heat counters, stress counters, decay timers, energy ledger.
- Synaptic cache (jump cache + synapse cache).
- Act II instructions: `TRANS`, `GROW`, `SYNAPSE`, `XOR`, `SHL`, `SHR`, `HEAL`, `TOXIN`, `ANTIDOTE`, `NUMB`, `REGEN`, `BREAK`.
- Burst / Sustain contract types.
- Diagnostic filters (heat scan, necrosis sim, pain overlay).
- Act II/III narrative glitches and label renaming on the histogram.
- Cloud leaderboards and gold/silver/bronze across the player community.
- Sandbox mode, multi-creature networks, corrupted puzzles ([GDD §12](GDD.md)).

---

## 7. Risks & Open Questions

1. **`E` register's dual role.** Act I treats `E` as a freely writable accumulator; Act II adds an automatic energy budget. Phase 2 must ship the budget without breaking Act I solutions — verify that "no decrement" is the Phase 1 default and that the Contract can opt into budget mode in Phase 2.
2. **Editor performance.** A naïve `TMP_InputField` may stutter past a few hundred lines. Phase 1 puzzles are short (~20 lines), but profile during M1.2.
3. **Contract authoring ergonomics.** `ScriptableObject` works but is awkward for editing input/output streams. If it slows down the four Phase 1 contracts, switch to JSON files under `Assets/Levels/Phase1/` and a simple loader.
4. **Hardware view scope creep.** The full GDD-spec symbiote diagram is a Phase 2 deliverable. Resist the temptation to ship it in Phase 1 — a tabular panel is enough to verify the loop.
5. **Determinism contract.** RNG isn't needed in Phase 1, but seed the VM's RNG hook anyway so Act II mutations land deterministically when Phase 2 turns them on.

---

*This plan is the source of truth for Phase 1 scope. Any addition requires a written justification against the DoD in §1 and the forward-compatibility list in §5.*
