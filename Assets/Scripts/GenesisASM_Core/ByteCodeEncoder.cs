using System.Collections.Generic;

namespace GenesisAsm.Core
{
    // Opcode map. 5 bits of opcode + 3 bits of mode flags packed into byte 0.
    //   Slots 0x00-0x0B are Act I.  0x0C-0x0F reserved for JGE/JLE and future Act I.
    //   Slots 0x10-0x1F reserved for Act II (TRANS, GROW, SYNAPSE, XOR, SHL, SHR,
    //                                        HEAL, TOXIN, ANTIDOTE, NUMB, REGEN, BREAK).
    // DO NOT renumber existing slots.
    public enum Opcode : byte
    {
        HALT = 0x00,
        NOP  = 0x01,
        MOV  = 0x02,
        ADD  = 0x03,
        SUB  = 0x04,
        JMP  = 0x05,
        JEQ  = 0x06,
        JNE  = 0x07,
        JGT  = 0x08,
        JLT  = 0x09,
        CALL = 0x0A,
        RET  = 0x0B
    }

    public enum OperandKind
    {
        Register,
        Immediate,
        MemAddress,   // .DATA label or named I/O port
        CodeAddress   // jump / call target
    }

    public class Operand
    {
        public OperandKind Kind;
        public int Value;            // Register: RegisterId.  Immediate: signed 8-bit.  *Address: 14-bit.
        public string SymbolName;    // For diagnostics on unresolved labels.

        public static Operand Reg(RegisterId r) => new Operand { Kind = OperandKind.Register, Value = (int)r };
        public static Operand Imm(int v)        => new Operand { Kind = OperandKind.Immediate, Value = v };
        public static Operand Mem(int a, string n = null) => new Operand { Kind = OperandKind.MemAddress, Value = a, SymbolName = n };
        public static Operand Code(int a, string n = null) => new Operand { Kind = OperandKind.CodeAddress, Value = a, SymbolName = n };
    }

    // Mode-flag bits live in the top 3 bits of the opcode byte.
    // Bit 5 (0x20): operand A is immediate (else register).
    // Bit 6 (0x40): operand B is immediate (else register).
    // Bit 7 (0x80): one operand is a memory address (B for 2-op MOV/ADD/SUB).
    //   For MOV [name], reg this bit is set AND bit 5 is set (A = memory side).
    public static class ModeBits
    {
        public const byte AImm = 0x20;
        public const byte BImm = 0x40;
        public const byte Mem  = 0x80;
    }

    public static class ByteCodeEncoder
    {
        // Returns the byte length of an instruction with the given operand kinds.
        // Mirrors ISA §5; the parser uses this in Pass 1 to advance the location counter
        // without actually emitting bytes.
        public static int Size(Opcode op, IList<Operand> operands)
        {
            switch (op)
            {
                case Opcode.HALT:
                case Opcode.NOP:
                case Opcode.RET:
                    return 1;

                case Opcode.JMP:
                case Opcode.CALL:
                    return 3; // opcode + 2-byte address

                case Opcode.MOV:
                case Opcode.ADD:
                case Opcode.SUB:
                {
                    // 2 operands: dst, src.  dst is always Register; src is Register | Immediate | MemAddress.
                    // MOV-only: dst may also be MemAddress (writing a value back to memory).
                    var src = operands[1];
                    var dst = operands[0];
                    if (dst.Kind == OperandKind.MemAddress) return 4; // opcode + reg(src) + 2-byte addr
                    if (src.Kind == OperandKind.MemAddress) return 4; // opcode + reg(dst) + 2-byte addr
                    if (src.Kind == OperandKind.Immediate)  return 3; // opcode + reg + imm
                    return 2;                                          // opcode + (regA<<4|regB)
                }

                case Opcode.JEQ:
                case Opcode.JNE:
                case Opcode.JGT:
                case Opcode.JLT:
                {
                    // 3 operands: a, b, label.  Phase 1 restricts to: (reg, reg|imm|mem, code).
                    var a = operands[0];
                    var b = operands[1];
                    int n = 1 + 1 + 2; // opcode + regA byte + 2-byte branch target
                    if (b.Kind == OperandKind.Immediate)  n += 1; // imm byte
                    else if (b.Kind == OperandKind.MemAddress) n += 2; // 2-byte mem addr
                    else /* register */                    n += 0; // packed into regA byte's low nibble
                    if (a.Kind == OperandKind.MemAddress)  n += 2; // mem-as-A: 2 extra bytes
                    return n;
                }
            }
            return 1;
        }

        public static void Emit(List<byte> output, Opcode op, IList<Operand> operands)
        {
            switch (op)
            {
                case Opcode.HALT:
                case Opcode.NOP:
                case Opcode.RET:
                    output.Add((byte)op);
                    return;

                case Opcode.JMP:
                case Opcode.CALL:
                    output.Add((byte)op);
                    EmitAddr(output, operands[0].Value);
                    return;

                case Opcode.MOV:
                case Opcode.ADD:
                case Opcode.SUB:
                    EmitTwoOp(output, op, operands[0], operands[1]);
                    return;

                case Opcode.JEQ:
                case Opcode.JNE:
                case Opcode.JGT:
                case Opcode.JLT:
                    EmitBranch(output, op, operands[0], operands[1], operands[2]);
                    return;
            }
        }

        private static void EmitTwoOp(List<byte> output, Opcode op, Operand dst, Operand src)
        {
            if (dst.Kind == OperandKind.MemAddress)
            {
                // MOV [name], reg
                output.Add((byte)((byte)op | ModeBits.Mem | ModeBits.AImm));
                output.Add((byte)(src.Value & 0x0F));
                EmitAddr(output, dst.Value);
                return;
            }

            if (src.Kind == OperandKind.MemAddress)
            {
                // MOV/ADD/SUB reg, [name]
                output.Add((byte)((byte)op | ModeBits.Mem));
                output.Add((byte)(dst.Value & 0x0F));
                EmitAddr(output, src.Value);
                return;
            }

            if (src.Kind == OperandKind.Immediate)
            {
                // MOV/ADD/SUB reg, #imm
                output.Add((byte)((byte)op | ModeBits.BImm));
                output.Add((byte)(dst.Value & 0x0F));
                output.Add((byte)src.Value);
                return;
            }

            // reg, reg
            output.Add((byte)op);
            output.Add((byte)(((dst.Value & 0x0F) << 4) | (src.Value & 0x0F)));
        }

        private static void EmitBranch(List<byte> output, Opcode op, Operand a, Operand b, Operand target)
        {
            byte mode = 0;
            if (a.Kind == OperandKind.MemAddress) mode |= ModeBits.Mem;
            else if (a.Kind == OperandKind.Immediate) mode |= ModeBits.AImm;
            if (b.Kind == OperandKind.MemAddress) mode |= ModeBits.Mem;
            else if (b.Kind == OperandKind.Immediate) mode |= ModeBits.BImm;

            output.Add((byte)((byte)op | mode));

            // Emit operand A.
            if (a.Kind == OperandKind.Register)
            {
                // Pack A's register into the low nibble and reserve high nibble for B-as-register
                // (filled below) or zero (for B=imm/mem).
                int packed = a.Value & 0x0F;
                if (b.Kind == OperandKind.Register) packed |= (b.Value & 0x0F) << 4;
                output.Add((byte)packed);
            }
            else if (a.Kind == OperandKind.MemAddress)
            {
                output.Add(0);
                EmitAddr(output, a.Value);
            }
            else // Immediate (uncommon for A, but legal)
            {
                output.Add((byte)(sbyte)a.Value);
            }

            // Emit operand B (only if it wasn't packed with A).
            if (b.Kind == OperandKind.Immediate && a.Kind == OperandKind.Register)
                output.Add((byte)(sbyte)b.Value);
            else if (b.Kind == OperandKind.MemAddress)
                EmitAddr(output, b.Value);
            else if (b.Kind == OperandKind.Immediate && a.Kind != OperandKind.Register)
                output.Add((byte)(sbyte)b.Value);
            // (reg-reg case already handled above; no extra byte here.)

            // Emit branch target.
            EmitAddr(output, target.Value);
        }

        private static void EmitAddr(List<byte> output, int addr)
        {
            output.Add((byte)(addr & 0xFF));
            output.Add((byte)((addr >> 8) & 0x3F)); // 14-bit max
        }
    }
}
