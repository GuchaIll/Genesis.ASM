You're completely right, and this is an important catch. Hex addresses in the first puzzle of the first chapter is a non-starter — it's the exact "this game is for programmers only" failure mode the design pillars commit to avoiding. Let me work through both your proposed solutions because they're genuinely different design directions.

## The two approaches you're proposing

**Approach A: Named memory addresses.** Instead of `[0x80]`, the player writes `[counter]` or `[buffer]`. The assembler resolves names to addresses behind the scenes. This is what real assembly languages do via `.data` directives.

**Approach B: More registers.** Just give the player more accumulators so they don't *need* to spill to memory in early puzzles. Memory addressing arrives later as a feature, not a survival mechanism.

Both are valid. They produce different games. Let me argue this out properly because the choice has long arms.

## Argument for Approach B (more registers)

This is the cleaner pedagogical path, and I think it's the right answer for early Chapter 1.

If the player has, say, three or four mechanical registers in their first puzzle, they don't need RAM addressing at all. They can do:

```
    MOV M1, #5         ; counter
LOOP:
    MOV M2, [FOOD]     ; read input
    MOV [WASTE], M2    ; write output
    SUB M1, #1
    TEST M1, >, #0
    TJNZ LOOP
    HALT
```

The player learns: registers hold values, you can have several, operations work between them. No memory yet. Memory becomes a chapter 3 or 4 concept when puzzles outgrow what registers can hold.

This matches the "register expansion across acts" idea you proposed earlier — we'd just be moving the *starting point* of that expansion earlier. The slug starts with 3-4 registers; later chapters introduce stress/heat constraints that make register count meaningful again.

## Argument for Approach A (named addresses)

This is more honest to real assembly and gives the player a richer mental model.

```
    MOV M, #5
LOOP:
    MOV [counter], M
    MOV M, [food_intake]
    MOV [waste_output], M
    MOV M, [counter]
    SUB M, #1
    TEST M, >, #0
    TJNZ LOOP
    HALT
```

The named addresses are *self-documenting*. The player sees `[food_intake]` and understands what it means. There's no cognitive overhead in remembering "what was 0x100 again?" — the name is the documentation.

This works especially well with your slug pedagogy. The biological metaphor *wants* named locations: there's a stomach, an energy store, a waste channel. Forcing the player to use hex for these would be willfully ugly.

## Why I think you actually want both, and how

Here's the synthesis. Take your slug breakdown and use it as the structural argument:

**Stage 1: Basic input → register → output (1 register, no memory)**

Player has only `M`. Puzzle: read food from input, write to output. Three lines of code.

```
    MOV M, [FOOD_INTAKE]
    MOV [WASTE_OUTPUT], M
    HALT
```

`FOOD_INTAKE` and `WASTE_OUTPUT` are **named ports**, not memory addresses. They behave like registers from the player's perspective — you read from them, you write to them. No hex anywhere. The player learns: data goes in, data comes out, the unit "is alive" in the simplest sense.

**Stage 2: Accumulator pattern (introduce E register and energy)**

Player still has only `M`. Puzzle: each unit of food increases an energy counter by 1.

```
LOOP:
    MOV M, [FOOD_INTAKE]
    TEST M, =, #0          ; sentinel: 0 means food stream ended
    TJNZ DONE
    ADD E, #1              ; gain 1 energy per food unit
    JMP LOOP
DONE:
    HALT
```

Wait — but `E` (energy) was supposed to be read-only and decrement automatically. This is the moment to reconsider that design choice.

Actually, I think the right move here is: **`E` is the player-controlled energy register in early chapters**, and only becomes the "automatic energy counter" later when energy budgets matter for survival. In the slug chapter, `E` is just "the energy store." The player explicitly fills it. It's a teaching device that becomes a system constraint later.

This requires a small but important ISA revision. Let me address that explicitly below.

**Stage 3: Full pipeline (introduce M1, M2 — multi-register coordination)**

Now the player gets more registers to handle the full digestion loop. Puzzle: food enters, is processed (incrementing energy), waste is produced and excreted.

```
LOOP:
    MOV M1, [FOOD_INTAKE]      ; M1 holds incoming food
    TEST M1, =, #0
    TJNZ DONE
    ADD E, #1                  ; gain energy from this food
    MOV M2, M1                 ; copy food to waste-processing
    SUB M2, #1                 ; some becomes waste
    MOV [WASTE_OUTPUT], M2     ; excrete waste
    JMP LOOP
DONE:
    HALT
```

Multi-register coordination, but every register has a clear semantic role (food in hand, waste being processed, energy accumulating). The player thinks in *biological terms* and the registers map cleanly to those concepts.

**Stage 4: Memory (introduce RAM via named labels)**

Now the player needs to remember things across iterations — e.g., track the largest food value they've seen so they can output stats at the end.

```
.DATA
    largest: 0                  ; named memory location

.CODE
LOOP:
    MOV M1, [FOOD_INTAKE]
    TEST M1, =, #0
    TJNZ DONE
    TEST M1, >, [largest]
    TJZ SKIP                    ; if not greater, skip update
    MOV [largest], M1           ; new largest
SKIP:
    JMP LOOP
DONE:
    MOV M1, [largest]
    MOV [REPORT_OUTPUT], M1
    HALT
```

Memory is introduced *because the puzzle needs persistent state*. The player learns to declare named variables with `.DATA`. No hex. The `[name]` syntax is consistent whether the name refers to a port or a memory location — from the player's perspective they behave similarly (you read and write through them).

## The ISA revisions this requires

This breakdown is good, but it requires me to revise the ISA spec I gave you. Here are the specific changes:

**Change 1: Named addresses, not hex.**

The player never types a hex address. Memory locations are declared with a `.DATA` directive:

```
.DATA
    counter: 0
    largest: 0
    buffer: 0

.CODE
    MOV M, #5
    MOV [counter], M
```

The assembler maps names to addresses internally. From the player's perspective, memory has names.

**Change 2: Named ports, not magic addresses.**

Input and output ports get reserved names. Instead of `[0x100]` and `[0x101]`, the player uses `[FOOD_INTAKE]` and `[WASTE_OUTPUT]`. These are predefined by each puzzle — the contract briefing tells the player which ports are available.

Different puzzles can have different port names, which is great for narrative — a slug has `[FOOD_INTAKE]` and `[WASTE_OUTPUT]`, while a hallucigenia might have `[LEG_1_SIGNAL]`, `[LEG_2_SIGNAL]`, etc. The port names *are* the worldbuilding.

**Change 3: Register count grows within Chapter 1.**

Instead of starting with `M, B, T, E` and adding more in Chapter 5, start with `M, T, E` (no B yet) and add `M1, M2` during Chapter 1 itself. `B` arrives in Chapter 5 when the bio system unlocks.

The progression becomes:

| Stage | Registers Available | What's Being Taught |
|---|---|---|
| Ch 1 puzzle 1 | M, T, E (3) | Single accumulator, basic I/O |
| Ch 1 puzzle 2 | M, T, E (3) | Loops and counters with single accumulator |
| Ch 1 puzzle 3 | M1, M2, T, E (4) | Multi-register coordination |
| Ch 1 puzzle 4 | M1, M2, T, E (4) | Memory via .DATA directive |
| Ch 2 | M1, M2, M3, T, E (5) | Peripheral addressing, more parallelism |
| Ch 5 | M1-3, B1-3, T, E, H (8) | Biological computation, type system bites |

Notice how unlocking a new register is *itself* a learning moment. The contract briefing for puzzle 3 includes "STANDARD ISSUE: TWO MECHANICAL ACCUMULATORS" as if it's a routine equipment upgrade. The player sees their toolkit grow.

**Change 4: E becomes player-controlled in early chapters.**

In Chapter 1, `E` is just "the energy register" — the player explicitly increments it as the slug digests food. There's no automatic decrement, no budget pressure.

In Chapter 5 (sustain contracts), `E` becomes the global energy budget — every instruction now drains it automatically, and `E` reaching zero is a fail state. The player's mental model of E *shifts* mid-game: it goes from "a register I control" to "a constraint that controls me." This is narratively perfect — it mirrors the player's relationship with the work itself.

## Revised Chapter 1 Puzzle Specifications

Let me redo all four puzzles with these revisions:

### Puzzle 1.1 — "Intake" (Stage 1: Basic I/O)

**Briefing:**
> CALIBRATION 1.1
> The unit is configured with a food intake port and a waste output port. Route incoming material directly to the waste channel. Process 5 cycles to confirm signal integrity.
>
> AVAILABLE REGISTERS: M, T, E
> AVAILABLE PORTS: FOOD_INTAKE (input), WASTE_OUTPUT (output)

**Inputs:** 5 values arriving at `[FOOD_INTAKE]`.
**Expected output:** Same values to `[WASTE_OUTPUT]`.
**Energy budget:** N/A (E is not yet a constraint)
**Cycle cap:** 50
**Code size limit:** 15 lines

**Intended solution (~6 lines):**
```
    MOV M, #5
LOOP:
    MOV M, [FOOD_INTAKE]
    MOV [WASTE_OUTPUT], M
    JMP LOOP    ; (relies on puzzle ending when input exhausted, OR teaches counter pattern in 1.2)
```

Hmm, this exposes a design question: how does the puzzle *end*? Options:

1. Input stream automatically ends and execution halts on next `[FOOD_INTAKE]` read (engine-controlled)
2. Player must write a loop with a counter and explicit termination
3. Input includes a sentinel value (e.g., 0) that signals end

I'd recommend **option 3 with explicit teaching**: the puzzle briefing says "the input stream will end with a zero value — terminate processing when received." This teaches sentinel-based loops, which is a real and useful pattern, and it avoids the "magic engine-controlled halt" feeling.

**Revised intended solution:**
```
LOOP:
    MOV M, [FOOD_INTAKE]
    TEST M, =, #0
    TJNZ DONE
    MOV [WASTE_OUTPUT], M
    JMP LOOP
DONE:
    HALT
```

**Teaches:** MOV, named ports, TEST with equality, conditional jump, HALT. About 7 lines.

### Puzzle 1.2 — "Accumulate Energy" (Stage 2: Counter pattern)

**Briefing:**
> CALIBRATION 1.2
> Configure the unit to extract energy from food. Each unit of food intake should increase the energy register E by 1. When the food stream ends, output the final energy value to the REPORT channel.
>
> AVAILABLE REGISTERS: M, T, E
> AVAILABLE PORTS: FOOD_INTAKE, REPORT_OUTPUT

**Inputs:** Variable-length food stream (3-7 values), ending in 0.
**Expected output:** A single value at `[REPORT_OUTPUT]` representing total energy gained.
**Cycle cap:** 100
**Code size limit:** 15 lines

**Intended solution (~8 lines):**
```
    MOV E, #0           ; start with zero energy
LOOP:
    MOV M, [FOOD_INTAKE]
    TEST M, =, #0
    TJNZ DONE
    ADD E, #1
    JMP LOOP
DONE:
    MOV [REPORT_OUTPUT], E
    HALT
```

**Teaches:** ADD, the accumulator pattern, using E as a player-controlled register.

### Puzzle 1.3 — "Digestion Pipeline" (Stage 3: Multi-register)

**Briefing:**
> CALIBRATION 1.3
> Standard issue: two mechanical accumulators (M1, M2) for parallel processing.
>
> Each food unit must be processed as follows: extract its energy value (food unit's value = energy gained), then produce waste equal to (food value - 1). Output waste to the waste channel. Output total energy to the report channel when complete.
>
> AVAILABLE REGISTERS: M1, M2, T, E
> AVAILABLE PORTS: FOOD_INTAKE, WASTE_OUTPUT, REPORT_OUTPUT

**Inputs:** 5 food values, each between 1 and 10.
**Expected output:** 5 waste values (each = food - 1) to WASTE_OUTPUT, plus total energy to REPORT_OUTPUT.

**Intended solution (~11 lines):**
```
    MOV E, #0
LOOP:
    MOV M1, [FOOD_INTAKE]
    TEST M1, =, #0
    TJNZ DONE
    ADD E, M1               ; gain energy equal to food value
    MOV M2, M1              ; copy to waste-processing
    SUB M2, #1              ; some retained as energy
    MOV [WASTE_OUTPUT], M2  ; excrete the rest
    JMP LOOP
DONE:
    MOV [REPORT_OUTPUT], E
    HALT
```

**Teaches:** Multiple registers with distinct semantic roles, parallel data flow (food in M1, waste in M2, energy in E).

### Puzzle 1.4 — "The Largest Meal" (Stage 4: Memory)

**Briefing:**
> CALIBRATION 1.4
> Standard issue: memory slots for persistent data storage. Declare named storage with the .DATA directive.
>
> Process incoming food, but additionally track the largest single food value received. When the stream ends, output: total energy, and the largest food value seen.
>
> AVAILABLE REGISTERS: M1, M2, T, E
> AVAILABLE MEMORY: declare via .DATA
> AVAILABLE PORTS: FOOD_INTAKE, REPORT_OUTPUT

**Intended solution (~14 lines):**
```
.DATA
    largest: 0

.CODE
    MOV E, #0
LOOP:
    MOV M1, [FOOD_INTAKE]
    TEST M1, =, #0
    TJNZ DONE
    ADD E, M1
    TEST M1, >, [largest]
    TJZ SKIP
    MOV [largest], M1
SKIP:
    JMP LOOP
DONE:
    MOV [REPORT_OUTPUT], E
    MOV M2, [largest]
    MOV [REPORT_OUTPUT], M2
    HALT
```

**Teaches:** `.DATA` directive, memory access via named labels, persistent state across loop iterations.

## What this changes upstream

These revisions are good for the game but they cost something. Specifically:

**More registers means heat/stress mechanics need more careful design later.** With 5+ registers active by Chapter 5, distributing computation across them becomes the optimization frontier. This is *good design* but it's more design to do.

**Named ports per puzzle is more authoring work.** Each puzzle now needs custom port names that feel right for that creature. The hallucigenia in Chapter 2 needs different port names than the slug. This is great for worldbuilding but means each puzzle has more bespoke content.

**The .DATA directive introduces a new syntactic concept.** Players now have to understand the difference between code and data sections. This is real assembly knowledge, which is good, but it's another thing to teach. The Chapter 1 manual needs a clear `.DATA` explanation.

**The E register's role shift (player-controlled → constraint) needs to land narratively.** The moment in Chapter 5 when E stops being something the player writes to and starts draining automatically should be a *narrative beat*, not a quiet mechanical change. The Organization issues a memo: "Effective immediately, energy budgets are tracked centrally. Unit operations now consume from a pre-allocated reserve." This makes the constraint feel imposed, which it is.

## Recommended decision

Go with the revised approach. Specifically:

- Drop hex entirely from the player-facing language
- Use named ports (`[FOOD_INTAKE]`) and named memory (`.DATA largest: 0`)
- Register count grows within Chapter 1 as you described (3 → 4 → 4 with memory)
- E is player-controlled in early chapters, becomes automatic constraint in Chapter 5
- The four-puzzle breakdown you proposed maps cleanly onto a four-stage learning arc

Do you want me to do a full pass updating the Stage 0 deliverables with these revisions — particularly the ISA spec and Chapter 1 puzzle spec — so you have clean documents to work from going into Stage 1?