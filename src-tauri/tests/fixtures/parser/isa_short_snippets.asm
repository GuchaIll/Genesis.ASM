; Short parser fixtures derived from src/compiler/shared/isa.rs.
; Split on lines beginning with "; CASE:" and parse each block independently.

; CASE: minimal_data_and_code
.DATA
VALUE #5
.CODE
MOV M, #1
HALT

; CASE: label_only_line
.CODE
LOOP:
HALT

; CASE: label_and_instruction_same_line
.CODE
LOOP: ADD M1, M

; CASE: memory_symbol_operand
.DATA
PORT #0
.CODE
MOV M, [PORT]

; CASE: control_flow_label_target
.CODE
START:
JEQ M, M1, START

; CASE: call_and_return
.CODE
CALL WORK
HALT
WORK:
RET

; CASE: empty_data_then_code
.DATA
.CODE
NOP
HALT

; CASE: act_two_bioseg
.BIOSEG
CELL #1
.CODE
TRANS M, B0
REGEN
BREAK

; CASE: multiple_labels_same_line
.CODE
ENTRY: LOOP: MOV M2, #7

; CASE: malformed_missing_operand
.CODE
MOV M,
HALT

; CASE: malformed_unterminated_bracket
.CODE
MOV M, [PORT
HALT

; CASE: malformed_bare_identifier
.CODE
MOVE M, #1
HALT

; CASE: malformed_trailing_comma
.CODE
ADD M1, M,
HALT
