# Game Design Document (GDD)
## `GENESIS.ASM` – *Bio‑Mechanical Assembly Puzzle Game*

---

## 1. Executive Summary

`GENESIS.ASM` is a first‑person puzzle game set inside a dystopian bio‑tech corporation. Players write low‑level assembly code for a **hybrid bio‑mechanical system** – part silicon, part living tissue. The game combines the deep logic of programming puzzles (Zachtronics‑style) with a slow, atmospheric horror narrative. Over time, players discover that they are not building machines, but **engineering living batteries** to harvest faith from suffering.

- **Genre:** Programming puzzle / engineering simulator with narrative horror
- **Platform:** PC (mouse + keyboard)
- **Core Loop:** Write assembly → Simulate → Debug → Optimise → Unlock new parts → Progress story
- **Unique Selling Point:** A biomechanical ISA with organic failure modes (pain, necrosis, mutation) and a dual metric system (burst vs. sustain)

---

## 2. Narrative & Setting

### 2.1 The World
You are an **Engineer** employed by a mysterious Organisation. Your terminal connects to a remote laboratory where “symbiotes” are designed. You are told these are advanced micro‑drones for hostile environments.

### 2.2 The Twist (Progressive Revelation)
- **Act I – The Machine:** Clean, sterile interfaces. You optimise cycles and material waste. Snapshot outputs show mechanical blueprints.
- **Act II – The Flesh:** UI glitches, new metrics appear (“Pain Threshold”, “Necrosis”). Snapshots reveal teeth, sinew, eyes. The “drones” are living organisms.
- **Act III – The Ascension:** You learn the Organisation harvests “Faith” – an energy produced by despair. You are coding the **Prototype Maintainer**, a life‑support system that keeps creatures in perpetual agony to maximise energy yield. The final snapshot is the ship’s fleshy reactor.

### 2.3 The Player’s Role
You are not a biologist. You are an **assembly programmer** who writes neural imprints – the control systems that shackle the creatures.

---

## 3. Core Gameplay Loop

1. **Receive Contract** – From the Organisation (e.g., “Design a symbiote for high‑corrosion environments”). Contract specifies inputs, outputs, constraints, and success metrics.
2. **Write Code** – In a custom assembly language, inside a diegetic terminal.
3. **Stimulate (Run)** – Execute the code. Watch data move through the bio‑mechanical hardware view.
4. **Analyse** – Use diagnostic filters (heat, necrosis, stress) to find bottlenecks or failures.
5. **Debug / Optimise** – Modify code, re‑run.
6. **Submit** – If all constraints met, receive a snapshot and unlock new components / story fragments.
7. **Histogram** – Compare your solution’s metrics (cycles, waste, sustainability, faith yield) against global averages.

---

## 4. The Bio‑Mechanical ISA

### 4.1 Hybrid Architecture
- **Mechanical components** – Silicon registers, logic gates, buses. 100% reliable, but rigid and heat‑sensitive.
- **Biological components** – Synaptic clusters, neural knots, gastric processors. Powerful but volatile (pain, fatigue, necrosis).
- **Transducers** – Special nodes that convert between bio‑data (enzymes, hormones) and mechanical data (integers). Mismatched types cause immediate failure.

### 4.2 Register Set (Example)
| Name     | Type       | Description                                                                 |
|----------|------------|-----------------------------------------------------------------------------|
| `AX[0-3]`| Mechanical | Fast, but fatigues if used too many cycles in a row.                       |
| `SY[0-3]`| Biological | Slow, but can be “strengthened” (future ops faster). Accumulates stress.   |
| `HM`     | Biological | Humor (toxin / hormone level, 0–255). Affects error rates and pain flags.  |
| `PC`     | Mechanical | Program counter (synaptic). Auto‑increments.                               |
| `FLAGS`  | Mixed      | `P` (pain), `F` (fatigue), `M` (mutation).                                 |

### 4.3 Instruction Set Highlights
Full ISA in appendix. Example instructions:

- `GROW Rd, Rs` – Move + expand bit‑width of `Rd` (costs energy, can scar register).
- `SPLICE Rd, Rs, Rt` – XOR with chance of “crossing over” bits with adjacent register (mutation).
- `SYNAPSE Rd, Rs` – Copy and strengthen path between registers (future copies faster).
- `PAIN_JUMP addr` – Jump if pain flag set, then increase toxin.
- `HEAL Rd` – Reduce fatigue on `Rd`, consumes energy.
- `TOXIN imm` – Raise toxin level, risking ALU errors.

### 4.4 Addressing Modes
- Register direct
- Immediate (8‑bit)
- Absolute (16‑bit address)
- PC‑relative (for jumps)

---

## 5. User Interface & Styling

### 5.1 Visual Aesthetic (see full Style Guide in appendix)
- **Base:** Deep black background, scanlines, neon green `#39FF14` monospace text.
- **Panels:** Rounded, muted olive green `#4B5320` fills with sharp borders.
- **Hardware View:** A diagram of the symbiote – starts mechanical, gradually becomes organic.
- **Filters overlays:** Heat map (red‑green), necrosis simulation (grey/black scars), stress view (yellow highlights).

### 5.2 Main Screen Layout
```
+--------------------------------------------------+
|  [Status] Oct 19  3:45 AM   [STEP] [STIMULATE]  |
+--------------------------------------------------+
|                                                  |
|  +----------------------+  +------------------+ |
|  | SYMBIOTE VIEW        |  | VITALS & METRICS | |
|  | (diagram with labels)|  | Cycles: 124      | |
|  |   [code editor       |  | Waste: 3%        | |
|  |    embedded]         |  | Stress: 47%      | |
|  +----------------------+  | Faith: 892       | |
|                            +------------------+ |
|  +----------------------+  +------------------+ |
|  | DIAGNOSTIC FILTERS   |  | ASSEMBLY OUTPUT  | |
|  | [ ] Heat Scan        |  | (messages)       | |
|  | [ ] Necrosis Sim     |  +------------------+ |
|  | [ ] Pain Overlay     |                       |
|  +----------------------+                       |
+--------------------------------------------------+
```

### 5.3 The Step / Stimulate Bar
- **STEP** – Execute one instruction, update all visuals. Emits a mechanical “click” or wet heartbeat sound.
- **STIMULATE** – Run full program (or until breakpoint). Triggers a modem‑like screech on failure.

---

## 6. Design Constraints (Fail States)

| Constraint          | Description                                                                                                                                 |
|---------------------|---------------------------------------------------------------------------------------------------------------------------------------------|
| **Instruction Limit** | Max lines of code per symbiote (neural imprint capacity). Exceeding → rejection.                                                           |
| **Cycle Cap**         | The creature must survive a maximum number of cycles (starvation / necrosis).                                                               |
| **Thermal Ceiling**   | Each mechanical node has a heat counter. Looping too many times through same node → overheat → shutdown.                                    |
| **Stress / Pain Floor** | Biological nodes accumulate stress per operation. Stress > 100 → rupture (fail). Can be reduced by `HEAL` or `NUMB` instructions.          |
| **Type Rejection**     | Moving biological data (e.g., `ADRENALINE`) into a mechanical register without a transducer → instant short circuit.                         |
| **Energy Budget**      | Combined mechanical (electricity) and biological (nutrients) consumption. Exceeding either → fail.                                          |

---

## 7. Evaluation Metrics (The Histogram)

After each successful submission, players see a histogram comparing their solution to “Organisation averages” (global player data or scripted curves). Metric names **glitch and change** as the story progresses.

| Early Game (Mechanical) | Late Game (Biological / Horror) | What it measures                                                                                 |
|-------------------------|----------------------------------|--------------------------------------------------------------------------------------------------|
| Clock Cycles            | Agony Duration                   | Total execution time. Lower = faster “processing” of suffering.                                 |
| Memory Footprint        | Shackle Weight                   | Number of lines + nodes used. Lower = more elegant control.                                      |
| Material Waste          | Biomass Discarded                | Percentage of input data lost / destroyed. Lower = efficient torture.                            |
| Energy Output           | Faith / Despair Yield            | Total “faith” generated. Some puzzles require maximising this, not just meeting a threshold.    |
| MTBF                    | Subject Resilience               | How long the system can run before critical failure (see §8). High = sustainable agony engine.  |

---

## 8. Burst vs. Sustain – Long‑Term System Performance

### 8.1 The Problem
If only short‑term metrics matter, players will write code that redlines the creature for a massive faith spike right before it dies. That is a valid *burst* strategy, but the Organisation also needs *sustainable* batteries.

### 8.2 Solution – Two Contract Types

**Contract Type A: “Ignition” (Burst)**
- Goal: Reach a high faith threshold **once**.
- Creature may die after submission.
- Metrics favour cycles and peak faith.

**Contract Type B: “Voyage” (Sustain)**
- Goal: Run the code for **N consecutive cycles** (e.g., 1000) without any node exceeding stress/heat limits.
- Creature must survive indefinitely.
- Metrics favour MTBF and average faith per cycle.

### 8.3 Gameplay Mechanic – Stress Decay & Maintenance Loops
- Biological nodes have a `STRESS` counter (0–100). Each operation increments it.
- `HEAL` or `NUMB` instructions decrement stress, costing energy.
- Players must write **maintenance subroutines** that periodically heal nodes without dropping faith output to zero.
- **Veteran challenge:** Calculate the minimal healing needed to keep stress at 99 – maximum agony without rupture.

### 8.4 Lore Integration
The Prototype Maintainer is exactly this – an automated life‑support system that perpetually balances torment and survival. By mastering sustain puzzles, the player becomes the Architect of the false gods.

---

## 9. Progression & Unlocks

### 9.1 Linear Story Gating
New ISA instructions, node types, and diagnostic filters are unlocked by completing contracts in order. This ensures narrative beats land correctly (e.g., the “Necrosis Simulator” filter only appears after Act II begins).

### 9.2 Optional Meta‑Goals
Each contract has **bronze / silver / gold** thresholds on the histogram. Achieving gold may unlock flavour text, concept art, or “developer commentary” from the Organisation (adding to the horror).

### 9.3 No “Score Grinding” for Main Progression
To avoid frustration, players only need to meet the contract’s minimum constraints to advance. Optimisation is for leaderboards and optional challenges.

---

## 10. Sound & Music Direction

- **Terminal sounds:** Mechanical keyboard clicks, hard drive spin‑up, relay clicks.
- **On failure:** A distorted modem screech or a wet, visceral tearing sound (late game).
- **On success:** A soft, resonant hum (the creature “settling”).
- **Ambient music:** Low, droning industrial pads. Gradually introduces organic heartbeats and breathing.

---

## 11. Technical Appendix (Brief)

- **Target engine:** Unity / Godot (2D with 3D hardware view as flat shaded model).
- **Assembly interpreter:** Custom VM in C# / GDScript. Supports step, breakpoints, and state inspection.
- **Save data:** Player solutions (code + metrics) stored locally; optional online leaderboards.
- **Localisation:** English first; code syntax remains English keywords.

---

## 12. Future Expansion Ideas

- **Sandbox mode:** Design your own symbiote from scratch, share with community.
- **“Corrupted” puzzles:** Randomised mutations force players to rewrite code on the fly.
- **Multi‑node networks:** Multiple creatures interacting – a farm of suffering.

---

*This GDD is a living document. All mechanics are subject to playtesting and iteration.*