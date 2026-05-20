# Game Subsystems – `GENESIS.ASM`
*Proposed subsystem breakdown derived from [GDD.md](GDD.md), [ISA_Documentation.md](ISA_Documentation.md), and [task_list.md](task_list.md).*

This document enumerates the subsystems required to deliver the core loop described in [GDD §3](GDD.md) — *Write → Stimulate → Analyse → Debug → Submit*. Each subsystem lists its purpose, responsibilities, primary dependencies, and the GDD/ISA sections it implements.

---

## 0. Architecture at a Glance

```
                ┌──────────────────────────────────────────┐
                │            Narrative / Progression       │
                │     (Acts I–III, unlocks, story gating)  │
                └─────────────▲────────────────────────────┘
                              │ contract unlocked / story event
┌─────────────────────────────┼──────────────────────────────┐
│                       Contract Subsystem                    │
│  (specs, success criteria, burst vs sustain, constants)     │
└─────────────▲────────────────────────┬──────────────────────┘
              │ contract data           │ success/failure → metrics
              │                         ▼
┌─────────────┴─────────┐   ┌─────────────────────────────────┐
│  Code Editor / Term   │   │     Metrics & Histogram         │
│  (diegetic terminal,  │   │  (cycles, faith, MTBF, biomass) │
│   syntax highlight)   │   └────────────────────▲────────────┘
└────────┬──────────────┘                        │
         │ source text                            │ counters
         ▼                                        │
┌────────────────────────┐    ┌──────────────────┴───────────┐
│   Assembler Subsystem  │───▶│        Virtual Machine        │
│ (lex, parse, 2-pass)   │    │   (fetch/decode/execute,      │
│                        │    │    PC, registers, RAM)        │
└────────────────────────┘    └────────────┬──────────────────┘
                                           │ state per cycle
                                           ▼
                          ┌────────────────────────────────────┐
                          │  Bio-Mechanical State Subsystem    │
                          │ (heat, stress, pain, fatigue,      │
                          │  mutation, decay, energy, HM)      │
                          └────────────┬───────────────────────┘
                                       │ render state
                                       ▼
              ┌─────────────────────────────────────────────┐
              │   Hardware View & Diagnostic Filters (UI)   │
              │  (symbiote diagram, heat/necrosis overlays) │
              └─────────────────────────────────────────────┘
                                       │
                          ┌────────────┴───────────────┐
                          │   Audio + Save/Profile     │
                          └────────────────────────────┘
```

The remainder of this document defines each box.

---

## 1. Assembler Subsystem
Implements [task_list.md §2–§4](task_list.md) and supports the GDD core loop.

**Purpose.** Translate the player's source code into bytecode the VM can execute, with errors surfaced in the UI.

**Responsibilities**
- **Lexer** — tokenise mnemonics, registers (`M0–M3`, `B0–B3`, `HM`, `PC`, `FLAGS`), immediates (`#42`), labels (`LOOP:`), directives (`.ORG`, `.DATA`, `.RESERVE`, `.BIOSEG` / `.MECH` / `.BIO`), comments (`;`).
- **Symbol Table** — resolve labels and **contract-injected equates** (e.g. `PAIN_SENSOR = 0x20`). Pre-populated by the Contract Subsystem before assembly begins ([task_list.md §4c](task_list.md)).
- **Parser / First Pass** — walk lines, advance a location counter, record `label → address`, switch segments on `.BIO` / `.MECH`.
- **Bytecode Encoder / Second Pass** — emit per the encoding rules in [ISA §3](ISA_Documentation.md): 5-bit opcode + 4-bit register fields + addressing-mode payload. Outputs a flat `byte[]`.
- **Validation** — undefined labels, immediate out-of-range, instruction-count limit (contract-defined), optional type-mismatch warning for `MOV` between `MECH`/`BIO` without `TRANS`.
- **Debug Map** — return a `address → sourceLine` map so STEP mode can highlight the executing line.

**Inputs.** Source string, contract constants & instruction limit.
**Outputs.** `byte[]` program image, `SymbolTable`, debug map, diagnostic list.
**Existing scaffolding.** [Lexer.cs](Assets/Scripts/GenesisASM_Core/Lexer.cs), [Parser.cs](Assets/Scripts/GenesisASM_Core/Parser.cs), [SymbolTable.cs](Assets/Scripts/GenesisASM_Core/SymbolTable.cs), [ByteCodeEncoder.cs](Assets/Scripts/GenesisASM_Core/ByteCodeEncoder.cs), [Assembly.cs](Assets/Scripts/GenesisASM_Core/Assembly.cs).

---

## 2. Virtual Machine (VM) Subsystem
Implements [ISA_Documentation.md §2 and §3](ISA_Documentation.md) and the execution loop in [task_list.md §3](task_list.md).

**Purpose.** Deterministic fetch/decode/execute engine for the bio-mechanical ISA. Owns the canonical hardware state.

**Responsibilities**
- **State container** — `M0–M3`, `B0–B3`, `HM`, `PC` (14-bit), `FLAGS` (`P`/`F`/`M`/`Z`/`C`), 256 B mechanical RAM, 256 B bio-RAM, energy budget, cycle counter, faith accumulator, input/output ports.
- **Fetch / Decode** — read opcode + operand bytes from the program image, resolve addressing mode (register direct, immediate, absolute, PC-relative, register-indirect).
- **Execute** — dispatch table covering all 23 mnemonics across the four ISA groups: Data Movement, ALU, Control Flow, Bio-Mechanical Specials, NOP/BREAK.
- **Run modes** — `Step()` (single cycle, halts), `Stimulate()` (run until breakpoint, fail, or success), `Stop()`, `Reset(contract)`.
- **Determinism boundary** — wraps the RNG used by mutation/`CALL` corruption behind a seeded interface so a given (program, contract, seed) is reproducible for testing and leaderboards.

**Inputs.** Program image, contract initial state, input port stream.
**Outputs.** Per-cycle state snapshots, halt reason (`Success`, `Fail(reason)`, `Break`).
**Existing scaffolding.** [VM.cs](Assets/Scripts/GenesisASM_Core/VM.cs), [VMState.cs](Assets/Scripts/GenesisASM_Core/VMState.cs), [Execution.cs](Assets/Scripts/GenesisASM_Core/Execution.cs).

---

## 3. Bio-Mechanical State Subsystem
Implements the side-effect model in [GDD §6](GDD.md), [ISA §1.4 and §4](ISA_Documentation.md), and the per-cycle background updates in [task_list.md §3.2](task_list.md).

**Purpose.** Sit *between* the VM and the UI, applying the organic/silicon side-effects that make the ISA more than a regular VM. This is the differentiating subsystem of the game and deserves its own module rather than being tangled into instruction handlers.

**Responsibilities**
- **Per-node counters** — heat (per `M` register, per mech RAM byte), stress (per `B` register, per bio-RAM byte), fatigue tracker (last-N-uses per mechanical register), scar counter (per return address), grow-scar counter (per register).
- **Per-cycle background tick** (runs *after* the instruction):
  - Mechanical natural cooling (heat `−1`/cycle, floor 0).
  - Bio-RAM atrophy: decrement values not touched in 10 cycles.
  - Conditional stress decay: only if `HEAL`/`NUMB` ran within the last 3 cycles.
- **Flag transitions** — `P` on overflow / `TOXIN`-with-high-HM, `F` on three consecutive uses of the same mech register, `M` on mutation rolls (`HM > 128` → 25% bit flip on `XOR`).
- **Fail-condition evaluator** — Thermal Overload, Necrosis/Rupture, Metabolic Collapse, Type Rejection, Synaptic Scarring, Starvation. Single API: `CheckFailures() → FailureReason?`.
- **Energy ledger** — separate mechanical (electricity) and biological (nutrient) budgets per [GDD §6](GDD.md). Some ops (`HEAL`, `GROW`, `REGEN`) read/write this; underflow triggers Metabolic Collapse or the `HEAL → HARM` degradation in [ISA §2.4](ISA_Documentation.md).

**Why a dedicated subsystem.** Instruction handlers should call into this module (`bio.OnRegisterWritten(B1)`, `bio.OnMechRead(M0)`) instead of mutating counters inline. Keeps the VM dispatch table readable and makes the rules a single source of truth for both execution and the diagnostic overlays.

**Existing scaffolding.** Currently embedded inside [Execution.cs](Assets/Scripts/GenesisASM_Core/Execution.cs) / [VMState.cs](Assets/Scripts/GenesisASM_Core/VMState.cs); recommend extracting into its own class.

---

## 4. Contract Subsystem
Implements [GDD §3 (step 1), §8 (burst/sustain), §9 (gating)](GDD.md).

**Purpose.** Define what each puzzle *is*: the inputs, the goal, the constraints, and the criteria for success.

**Responsibilities**
- **Contract data model** — instruction limit, cycle cap, energy budget, input-port pre-loads, expected output behaviour, gold/silver/bronze thresholds, contract type (`Ignition` / `Voyage`), narrative copy, unlocks-on-completion.
- **Symbol injection** — feed contract-specific equates (e.g. `PAIN_SENSOR = 0x20`) into the assembler.
- **VM initialisation** — hand the VM its starting registers, energy budget, and input port stream.
- **Success/failure adjudication** — burst contracts succeed the moment the faith threshold is hit (death thereafter is fine); sustain contracts require *N* consecutive cycles with no fail state *and* a minimum average faith/cycle per [task_list.md §5](task_list.md).
- **Authoring format** — contracts live as data assets (Unity `ScriptableObject` or JSON in `Assets/Levels/`) so design can iterate without code changes.

**Existing scaffolding.** [LevelManager.cs](Assets/Scripts/Game_Core/Level/LevelManager.cs), [LevelLoader.cs](Assets/Scripts/Game_Core/Level/LevelLoader.cs), [Assets/Levels](Assets/Levels) — extend rather than rebuild.

---

## 5. Code Editor / Terminal UI Subsystem
Implements the editor in [GDD §5.2](GDD.md).

**Purpose.** The diegetic terminal where the player writes assembly. Visually styled per [GDD §5.1](GDD.md) (black background, scanlines, `#39FF14` monospace on `#4B5320`).

**Responsibilities**
- Multi-line text input with monospace font, line numbers, scroll.
- Syntax highlighting for mnemonics, registers, immediates, labels, directives, comments.
- Inline error markers from the Assembler's diagnostic list.
- Current-line caret driven by the VM debug map when in STEP mode.
- Optional: simple autocomplete / register popups (Act I only — disable as UI "glitches" in Act II).

**Existing scaffolding.** [ControlPanel.cs](Assets/Scripts/UI/ControlPanel.cs) and the broader [Assets/Scripts/UI](Assets/Scripts/UI) tree.

---

## 6. Hardware View Subsystem
Implements [GDD §5.1–§5.2](GDD.md).

**Purpose.** Render the symbiote — the visual metaphor for the VM state — and host the diagnostic overlays. The visual gradually shifts from mechanical to organic across Acts I–III.

**Responsibilities**
- Per-register and per-RAM-region node placement on a 2D/flat-3D diagram.
- Bind node visuals to live VM/bio state (label, current value, heat/stress level).
- Animate data flow on `MOV`, `TRANS`, `SYNAPSE`, `JMP` (per [GDD §5.2](GDD.md)'s "STEP click / wet heartbeat").
- Act-aware asset swap: same nodes, different sprites/shaders for mechanical vs. fleshy variants.

**Existing scaffolding.** [HardwareView.cs](Assets/Scripts/UI/HardwareView.cs).

---

## 7. Diagnostic Filters / Overlay Subsystem
Implements [GDD §5.1 filter overlays](GDD.md) and [task_list.md §3.6](task_list.md).

**Purpose.** Toggleable visual layers that surface invisible bio-mechanical state to the player so they can debug visually.

**Responsibilities**
- **Heat Scan** — red glow intensity = `heat / 100` per mechanical node.
- **Necrosis Sim** — black splotches when `stress > 80`, full grey at `stress > 95`.
- **Pain / Stress Overlay** — yellow highlights on biological nodes when `P` flag is set or stress is rising fast.
- Filters are pure *views* on the Bio-Mechanical State Subsystem — they must not mutate VM state.
- Story-gated: Necrosis filter is unlocked at Act II ([GDD §9.1](GDD.md)).

---

## 8. Step / Stimulate Control Subsystem
Implements [GDD §5.3](GDD.md) and [task_list.md §3.5](task_list.md).

**Purpose.** The run-control bar — the player's primary interaction with the VM after writing code.

**Responsibilities**
- **Compile** button (or auto-compile on Stimulate) → call Assembler, surface errors.
- **STEP** → one VM cycle, refresh all UI panels.
- **STIMULATE** → coroutine that pulses the VM at a configurable cycle/sec, stoppable. Halts on `BREAK`, fail state, or contract success.
- **STOP / RESET** → halt and rewind to contract initial state.
- Breakpoint management (toggle on a source line; the debug map resolves it to a bytecode address).

---

## 9. Metrics & Histogram Subsystem
Implements [GDD §7](GDD.md), [ISA §4](ISA_Documentation.md), and [task_list.md §3.4](task_list.md).

**Purpose.** Track the five canonical run metrics, evaluate them against contract thresholds, and present the post-run histogram.

**Responsibilities**
- Live metric counters during execution: cycles, faith yield (writes to `0x20`), biomass discarded (overflow + mutation + decay events), MTBF (cycles before any fail), shackle weight (from assembler output, static).
- Bronze/silver/gold evaluation against the contract's thresholds.
- **Act-aware labelling** — same metric, different label per [GDD §7](GDD.md): *Clock Cycles* → *Agony Duration*, *Energy Output* → *Faith / Despair Yield*, etc. Story state decides which label is shown.
- Histogram view that compares the player's run to scripted "Organisation averages" (and optionally cloud leaderboards later).

---

## 10. Narrative / Progression Subsystem
Implements [GDD §2 (Acts I–III), §9 (gating)](GDD.md).

**Purpose.** Drive the macro state of the game — which Act is active, which contracts are available, which ISA instructions/filters are unlocked, which UI flourishes "glitch".

**Responsibilities**
- Persistent progression state: completed contracts, medals earned, current Act, unlocked instructions/filters.
- Trigger Act transitions on completion milestones (gates UI shifts in 5, 6, 7, 9).
- Deliver narrative beats: snapshot images on submission ([GDD §3 step 6](GDD.md)), flavour text on gold ([GDD §9.2](GDD.md)), "developer commentary" from the Organisation.
- Optional: glitch effects on UI (text corruption, panel flicker) as Act II–III progress.

**Existing scaffolding.** [Progression_Manager.cs](Assets/Scripts/Game_Core/Level/Progression_Manager.cs).

---

## 11. Save & Profile Subsystem
Implements [GDD §11 save data](GDD.md).

**Purpose.** Persist the player's solutions, medals, and progression locally.

**Responsibilities**
- Per-contract: serialise source code, best metrics, medals.
- Global: current Act, unlocked features, settings (volume, scanline intensity, etc.).
- Versioned file format (so a future ISA change doesn't brick old saves).
- Optional online leaderboard payload (deferred).

**Existing scaffolding.** [Checkpoint.cs](Assets/Scripts/Game_Core/SaveSystem/Checkpoint.cs).

---

## 12. Audio Subsystem
Implements [GDD §10](GDD.md).

**Purpose.** Sell the diegesis. Audio is tightly coupled to VM events.

**Responsibilities**
- **Per-instruction SFX** — mechanical click on mech ops, wet heartbeat on bio ops, distinct sound for `TRANS`.
- **Failure SFX** — modem screech (Act I) crossfading to visceral tearing (Act II+).
- **Success SFX** — resonant hum on contract complete.
- **Ambient bed** — droning industrial pads; layer in heartbeats/breathing as Act II–III progresses (driven by Narrative Subsystem).
- One simple `AudioEvents` API the VM/UI call into — no Unity-specific code in the gameplay layers.

---

## 13. Input Subsystem
Implements the [GDD §1 PC mouse + keyboard](GDD.md) requirement.

**Purpose.** Centralise the Unity Input System bindings so editor shortcuts (e.g., F5 = Stimulate, F10 = Step, F9 = toggle breakpoint) and UI navigation stay consistent.

**Responsibilities**
- Action map for editor (typing) vs. global (run-controls, filter toggles).
- Rebinding hooks (post-launch nice-to-have).

**Existing scaffolding.** [InputSystem_Actions.inputactions](Assets/InputSystem_Actions.inputactions).

---

## 14. Game Manager / Bootstrap
Wires the rest together.

**Purpose.** Top-level coordinator. Owns scene transitions, instantiates the singletons (VM, Bio state, Assembler, Contract, Narrative), and brokers events between them.

**Responsibilities**
- Service locator (or simple dependency injection) for the subsystems above.
- Scene flow: menu → contract briefing → workshop (main game) → submission/histogram → next contract.
- Global event bus (`OnContractLoaded`, `OnCycleTick`, `OnFailure`, `OnSubmissionAccepted`).

**Existing scaffolding.** [GameManager.cs](Assets/Scripts/Game_Core/GameManager.cs).

---

## Subsystem Dependency Summary

| Subsystem | Depends on |
|---|---|
| Assembler | Contract (constants), Lexer/Parser primitives |
| VM | Assembler output, Bio-Mechanical State, Contract |
| Bio-Mechanical State | — (pure data + rules) |
| Contract | Narrative (which are unlocked) |
| Code Editor | Assembler (errors), VM (current line) |
| Hardware View | VM state, Bio state, Narrative (Act visuals) |
| Diagnostic Filters | Bio state, Narrative (which are unlocked) |
| Step/Stimulate Control | VM, Assembler, Metrics |
| Metrics & Histogram | VM, Bio state, Contract (thresholds), Narrative (labels) |
| Narrative / Progression | Save |
| Save | All persistent producers |
| Audio | VM events, Narrative (mix) |
| Input | — |
| Game Manager | All of the above |

---

## Suggested Implementation Order
Mirrors [task_list.md §8](task_list.md) and minimises throwaway work:

1. **VM + Bio-Mechanical State** with hand-authored bytecode and a fixture contract. No UI yet — verify fail states and side-effects via unit tests.
2. **Minimal Assembler** — labels and the core instructions; flat output. Drop the hardcoded bytecode.
3. **Contract Subsystem (data model + one Voyage + one Ignition contract)** — proves burst/sustain adjudication end-to-end.
4. **Code Editor + Step/Stimulate Control + basic Hardware View** — the first playable loop.
5. **Diagnostic Filters + Metrics histogram** — closes the debug → optimise loop in GDD §3.
6. **Narrative / Progression + Save** — links contracts into a campaign and gates unlocks.
7. **Audio + UI polish (scanlines, glitch effects)** — Act-aware presentation.
8. **Assembler directives (`.ORG`, `.DATA`, `.BIOSEG`) and type-check warnings** — only when a puzzle needs them.

Each step yields a runnable build; later steps refine rather than replace earlier ones.
