Stage 1: Basic input → register → output (1 register, no memory)
Player has only M. Puzzle: read food from input, write to output. Three lines of code.
    MOV M, [FOOD_INTAKE]
    MOV [WASTE_OUTPUT], M
    HALT
FOOD_INTAKE and WASTE_OUTPUT are named ports, not memory addresses. They behave like registers from the player's perspective — you read from them, you write to them. No hex anywhere. The player learns: data goes in, data comes out, the unit "is alive" in the simplest sense.
Stage 2: Accumulator pattern (introduce E register and energy)
Player still has only M. Puzzle: each unit of food increases an energy counter by 1.
LOOP:
    MOV M, [FOOD_INTAKE]
    TEST M, =, #0          ; sentinel: 0 means food stream ended
    TJNZ DONE
    ADD E, #1              ; gain 1 energy per food unit
    JMP LOOP
DONE:
    HALT
Wait — but E (energy) was supposed to be read-only and decrement automatically. This is the moment to reconsider that design choice.
Actually, I think the right move here is: E is the player-controlled energy register in early chapters, and only becomes the "automatic energy counter" later when energy budgets matter for survival. In the slug chapter, E is just "the energy store." The player explicitly fills it. It's a teaching device that becomes a system constraint later.
This requires a small but important ISA revision. Let me address that explicitly below.
Stage 3: Full pipeline (introduce M1, M2 — multi-register coordination)
Now the player gets more registers to handle the full digestion loop. Puzzle: food enters, is processed (incrementing energy), waste is produced and excreted.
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
Multi-register coordination, but every register has a clear semantic role (food in hand, waste being processed, energy accumulating). The player thinks in biological terms and the registers map cleanly to those concepts.
Stage 4: Memory (introduce RAM via named labels)
Now the player needs to remember things across iterations — e.g., track the largest food value they've seen so they can output stats at the end.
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
Memory is introduced because the puzzle needs persistent state. The player learns to declare named variables with .DATA. No hex. The [name] syntax is consistent whether the name refers to a port or a memory location — from the player's perspective they behave similarly (you read and write through them).

Have just two jump instructions: unconditional JMP and conditional JIF.
JMP label                    ; unconditional
JIF a, =, b, label           ; jump if a = b
JIF a, !=, b, label          ; jump if a != b
JIF a, >, b, label           ; jump if a > b
JIF a, <, b, label           ; jump if a < b
The operators are mathematical symbols: =, !=, >, <. These are universally readable — anyone who has used a calculator knows them. No mnemonic memorization needed.
The player only learns two instructions for control flow: JMP (unconditional) and JIF (conditional). The variation is in the operator, which is data, not vocabulary.

But here's the thing: assembly programmers will find your entire ISA non-standard. You have a hybrid bio-mechanical type system, instructions like SPLICE and HEAL, narrative-gated unlocks, and a register named H for "humor." This is not real assembly; it's a programming game's assembly-flavored language.
Assembly programmers playing GENESIS.ASM are not coming to revisit x86 nostalgia. They're coming for the puzzle-solving and the world. The actual things that will frustrate them are bad linter feedback, bad debugging tools, or weak optimization metrics — not the conditional jump syntax. As long as the language is internally consistent and expressively complete, the specific spelling of the conditionals won't matter to them after the first hour.
The non-programmers, on the other hand, are blocked at the front door by confusing syntax. The whole game is locked behind their ability to read the first puzzle's solution. Their needs should win this trade.


You're absolutely right. `TEST`/`TJZ`/`TJNZ` is *EXAPUNKS-clean for assembly veterans* and *baffling for everyone else*. The "T" prefix doesn't communicate anything to a newcomer; "TJZ" and "TJNZ" look almost identical at a glance; and the two-step nature (set a flag, then jump based on the flag) is a real assembly concept but it's not how anyone *thinks* about conditionals.

Let me work through the options properly because this is a design choice that gets touched in literally every puzzle the player solves.

## What the player actually wants to express

When someone writes `if food_value > 0 then keep going else stop`, they're thinking in one conceptual unit: *compare and branch*. Real assembly splits this into two instructions because that's how the hardware works (compare sets flags, then jump reads flags). But splitting it is a *machine* convenience, not a *human* one.

For a puzzle game targeting non-programmers, we should ask: which abstraction layer is the right one? There are essentially four reasonable options.

## Option A: Combined compare-and-jump instructions

Each conditional jump includes its own comparison.

```
JEQ a, b, label    ; jump if a equals b
JNE a, b, label    ; jump if a not equal to b
JGT a, b, label    ; jump if a greater than b
JLT a, b, label    ; jump if a less than b
```

Example from Puzzle 1.2:

```
LOOP:
    MOV M, [FOOD_INTAKE]
    JEQ M, #0, DONE
    ADD E, #1
    JMP LOOP
DONE:
    MOV [REPORT_OUTPUT], E
    HALT
```

This reads like a high-level language. The instruction *names itself* — `JEQ` is obviously "jump if equal." A non-programmer can probably guess what `JGT` does on first sight.

**Pros:**
- Self-documenting names
- One line instead of two for every conditional
- The "compare and branch" mental model is preserved as a single unit
- Code is shorter, which matters for the code-size metric

**Cons:**
- More instructions in the ISA (4 conditionals + JMP instead of 2 + TEST)
- Veterans coming from real assembly may find it "wrong" (it's higher-level than real assembly)
- Loses the implicit-T-register pattern that EXAPUNKS uses
- Some patterns are awkward — checking the same value multiple times still requires multiple comparisons

## Option B: Keep TEST, rename the jumps to something readable

Keep the two-instruction pattern but make the names obvious.

```
COMPARE a, b        ; performs comparison, sets internal state
JEQ label           ; jump if last compare was equal
JNE label
JGT label
JLT label
```

Or even more explicit:

```
COMPARE M, #0       ; explicit comparison
JUMP_IF_EQUAL DONE  ; verbose but unmistakable
```

**Pros:**
- Preserves the two-step structure of real assembly (good if you want veterans to feel at home)
- Names are now clear
- Single comparison can drive multiple branches (compare once, branch many times)

**Cons:**
- Still two instructions for one conceptual action
- "JUMP_IF_EQUAL" is verbose; "JEQ" is short but loses the readability win
- The mental overhead of "comparison state lingers between instructions" is still there

## Option C: High-level IF statement

Pivot fully away from assembly conventions and use an explicit `IF`:

```
IF M = 0 GOTO DONE
IF M > 10 GOTO HIGH
```

This is what early BASIC and some teaching languages do.

**Pros:**
- Maximally readable
- Zero assembly knowledge required
- Single line, single concept

**Cons:**
- This is no longer assembly. It's BASIC. The aesthetic argument for the game — *you are writing low-level code for a living machine* — is undermined when conditionals look like 1985 BASIC.
- The cycle cost model becomes confusing: is `IF M = 0 GOTO X` one cycle or two? In real assembly it's clearly two. Here it's ambiguous.
- The lower-level aesthetic of the game (the CRT terminal, the bio-mechanical horror) clashes with high-level syntax.

## Option D: SHENZHEN I/O's approach — conditional prefixes

SHENZHEN I/O uses a fascinating system where comparisons set a `+`/`-` flag, and instructions can be conditionally executed based on that flag.

```
TEQ M 0            ; sets + if equal, - if not equal
+ JMP DONE         ; only executes if + flag set
- ADD E 1          ; only executes if - flag set
```

**Pros:**
- Wildly distinctive
- Once learned, very expressive — *any* instruction can be conditional
- Genuinely teaches a real concept (predicated execution)

**Cons:**
- Wildly unfamiliar to everyone
- Adds a new column to every line of code visually
- The `+`/`-` symbols don't intuitively mean "equal/not-equal"
- High onboarding cost for a feature that mostly affects branches

This is a great system for an expert audience but probably wrong for accessibility-first design.

## My honest recommendation

**Go with Option A: combined compare-and-jump instructions.**

Here's the full revised conditional set:

| Mnemonic | Operation |
|---|---|
| `JMP label` | Unconditional jump |
| `JEQ a, b, label` | Jump if a equals b |
| `JNE a, b, label` | Jump if a not equal to b |
| `JGT a, b, label` | Jump if a greater than b |
| `JLT a, b, label` | Jump if a less than b |
| `JGE a, b, label` | Jump if a greater than or equal to b *(optional)* |
| `JLE a, b, label` | Jump if a less than or equal to b *(optional)* |

This costs you 4-6 instructions vs the 3-instruction `TEST/TJZ/TJNZ` set you had, but each one is *self-explanatory*. A player who has never seen assembly can read `JEQ M, #0, DONE` and parse it as "jump to DONE if M equals zero" on first encounter.

### Why I'm choosing this over the alternatives

**Against Option B (rename TEST/jumps):** The two-instruction pattern is the part that's actually hard to learn, not the names. Renaming `TJZ` to `JEQ` while keeping the separate `COMPARE` instruction means players still have to remember "set up the state, then jump based on the state" — which is the actually-confusing part. Collapsing into one instruction is the win.

**Against Option C (IF GOTO):** It really does break the aesthetic. The game's identity is "this is low-level work on a real machine." `IF` belongs in a higher-level language; the player should feel like they're closer to the metal than that. Also: `IF` carries too much C-family baggage (what about `ELSE`? `ELSEIF`? `END IF`?). Keeping it as a jump preserves clarity that this is a single branch operation.

**Against Option D (conditional prefixes):** Too clever. SHENZHEN I/O can do this because its audience already knows assembly conventions are weird, and the game uses it heavily for puzzle design. Your game's accessibility commitment makes this the wrong tool.

### What about T (the test register)?

If we drop `TEST` and `TJZ`/`TJNZ`, do we still need T as a register?

I'd argue **yes, but for a different reason.** Keep T as a register that's set by overflow on `ADD` and borrow on `SUB`. The player can check it with `JNE T, #0, OVERFLOW_HANDLER` if they want to handle arithmetic edge cases. But T is no longer the primary mechanism for control flow — it's just a special register that arithmetic operations touch.

This is *much* easier to teach: "T gets set to 1 when math overflows. You can check it like any other value." That's one sentence in the manual instead of three paragraphs about test-and-jump semantics.

### The cycle cost question

Should `JEQ M, #0, DONE` cost 1 cycle or 2?

I'd say **1 cycle**, and here's why: the combined form *is* the operation. It's not "compare then jump" implemented as one instruction — it's a single fused operation. The player thinks of it as one thing; it costs one cycle. This is cleaner than trying to model the underlying microarchitecture, which the player doesn't care about anyway.

If you ever want to do interesting things with compare-once-branch-many patterns, you can add a `COMPARE` instruction in a later chapter as an optimization tool for veterans. But it's not needed for the base ISA.

## Revised Puzzle 1.2 with the new conditionals

Here's what the second puzzle looks like with the combined jumps:

```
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

Compare to the old version:

```
    MOV E, #0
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

The new version is one line shorter, and the `JEQ M, #0, DONE` line is immediately readable in a way that `TEST M, =, #0` followed by `TJNZ DONE` simply isn't. The combined form is *also* less error-prone — you can't accidentally use `TJZ` when you meant `TJNZ`, because there's only one instruction for "jump if equal."

## Updated Act I ISA

The full revised instruction set:

| Mnemonic | Operands | Description | Cycles |
|---|---|---|---|
| `MOV` | `dst, src` | Copy src to dst. Types must match. | 1 |
| `ADD` | `dst, src` | dst ← dst + src. Sets T on overflow. | 1 |
| `SUB` | `dst, src` | dst ← dst - src. Sets T on borrow. | 1 |
| `JMP` | `label` | Unconditional jump. | 1 |
| `JEQ` | `a, b, label` | Jump if a equals b. | 1 |
| `JNE` | `a, b, label` | Jump if a not equal to b. | 1 |
| `JGT` | `a, b, label` | Jump if a greater than b. | 1 |
| `JLT` | `a, b, label` | Jump if a less than b. | 1 |
| `CALL` | `label` | Push return address, jump. | 2 |
| `RET` | — | Pop return address, jump. | 2 |
| `HALT` | — | Terminate execution. | 0 |
| `NOP` | — | No operation. | 1 |

Total: **12 instructions.** One more than before, but each one is more legible than what it replaces.
