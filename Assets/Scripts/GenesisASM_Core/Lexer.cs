using System.Collections.Generic;

namespace GenesisAsm.Core
{
    public enum TokenType
    {
        Mnemonic,
        Register,
        Immediate,
        Identifier,
        LabelDef,
        Directive,
        LBracket,
        RBracket,
        Comma,
        Newline,
        EndOfFile
    }

    public class Token
    {
        public TokenType Type;
        public string Value;
        public int IntValue;
        public int Line;
        public int Column;
    }

    public class Lexer
    {
        private static readonly HashSet<string> Mnemonics = new HashSet<string>
        {
            "MOV", "ADD", "SUB", "JMP", "JEQ", "JNE", "JGT", "JLT",
            "CALL", "RET", "HALT", "NOP"
        };

        private static readonly HashSet<string> Registers = new HashSet<string>
        {
            "M", "M1", "M2", "E", "T"
        };

        private static readonly HashSet<string> Directives = new HashSet<string>
        {
            ".DATA", ".CODE"
        };

        private readonly List<AssemblyDiagnostic> _diagnostics;
        private string _src;
        private int _pos;
        private int _line;
        private int _col;

        public Lexer(List<AssemblyDiagnostic> diagnostics)
        {
            _diagnostics = diagnostics;
        }

        public List<Token> Tokenize(string source)
        {
            _src = source ?? string.Empty;
            _pos = 0;
            _line = 1;
            _col = 1;

            var tokens = new List<Token>();
            while (_pos < _src.Length)
            {
                char c = _src[_pos];

                if (c == ' ' || c == '\t' || c == '\r')
                {
                    Advance();
                    continue;
                }

                if (c == '\n')
                {
                    tokens.Add(MakeToken(TokenType.Newline, "\\n", 0));
                    Advance();
                    _line++;
                    _col = 1;
                    continue;
                }

                if (c == ';')
                {
                    while (_pos < _src.Length && _src[_pos] != '\n') Advance();
                    continue;
                }

                if (c == ',') { tokens.Add(MakeToken(TokenType.Comma, ",", 0)); Advance(); continue; }
                if (c == '[') { tokens.Add(MakeToken(TokenType.LBracket, "[", 0)); Advance(); continue; }
                if (c == ']') { tokens.Add(MakeToken(TokenType.RBracket, "]", 0)); Advance(); continue; }

                if (c == '#') { tokens.Add(ReadImmediate()); continue; }
                if (c == '.') { tokens.Add(ReadDirective()); continue; }

                if (IsIdentStart(c)) { tokens.Add(ReadIdentifierOrLabel()); continue; }

                Diag(DiagnosticSeverity.Error, "LEX001", $"Unexpected character '{c}'");
                Advance();
            }

            tokens.Add(MakeToken(TokenType.EndOfFile, string.Empty, 0));
            return tokens;
        }

        private Token ReadImmediate()
        {
            int startCol = _col;
            Advance();
            int sign = 1;
            if (_pos < _src.Length && (_src[_pos] == '-' || _src[_pos] == '+'))
            {
                if (_src[_pos] == '-') sign = -1;
                Advance();
            }

            if (_pos < _src.Length && _src[_pos] == '0' && _pos + 1 < _src.Length &&
                (_src[_pos + 1] == 'x' || _src[_pos + 1] == 'X'))
            {
                Diag(DiagnosticSeverity.Error, "LEX002",
                    "Hex literals are not permitted in Act I. Use decimal (e.g. #42).");
                while (_pos < _src.Length && IsIdentBody(_src[_pos])) Advance();
                return new Token { Type = TokenType.Immediate, Value = "#?", IntValue = 0, Line = _line, Column = startCol };
            }

            int v = 0;
            int digits = 0;
            while (_pos < _src.Length && _src[_pos] >= '0' && _src[_pos] <= '9')
            {
                v = v * 10 + (_src[_pos] - '0');
                Advance();
                digits++;
            }

            if (digits == 0)
            {
                Diag(DiagnosticSeverity.Error, "LEX003", "Immediate '#' must be followed by a decimal number");
            }

            v *= sign;
            if (v < -128 || v > 127)
            {
                Diag(DiagnosticSeverity.Error, "LEX004", $"Immediate {v} is out of range (-128..127)");
            }

            return new Token
            {
                Type = TokenType.Immediate,
                Value = "#" + v.ToString(),
                IntValue = v,
                Line = _line,
                Column = startCol
            };
        }

        private Token ReadDirective()
        {
            int startCol = _col;
            int start = _pos;
            Advance();
            while (_pos < _src.Length && IsIdentBody(_src[_pos])) Advance();
            string text = _src.Substring(start, _pos - start).ToUpperInvariant();
            if (!Directives.Contains(text))
            {
                Diag(DiagnosticSeverity.Error, "LEX005", $"Unknown directive '{text}'");
            }
            return new Token { Type = TokenType.Directive, Value = text, Line = _line, Column = startCol };
        }

        private Token ReadIdentifierOrLabel()
        {
            int startCol = _col;
            int start = _pos;
            while (_pos < _src.Length && IsIdentBody(_src[_pos])) Advance();
            string text = _src.Substring(start, _pos - start);
            string upper = text.ToUpperInvariant();

            if (_pos < _src.Length && _src[_pos] == ':')
            {
                Advance();
                return new Token { Type = TokenType.LabelDef, Value = text, Line = _line, Column = startCol };
            }

            if (Mnemonics.Contains(upper))
                return new Token { Type = TokenType.Mnemonic, Value = upper, Line = _line, Column = startCol };
            if (Registers.Contains(upper))
                return new Token { Type = TokenType.Register, Value = upper, Line = _line, Column = startCol };

            return new Token { Type = TokenType.Identifier, Value = text, Line = _line, Column = startCol };
        }

        private void Advance()
        {
            _pos++;
            _col++;
        }

        private Token MakeToken(TokenType t, string v, int iv)
        {
            return new Token { Type = t, Value = v, IntValue = iv, Line = _line, Column = _col };
        }

        private void Diag(DiagnosticSeverity sev, string code, string msg)
        {
            _diagnostics.Add(new AssemblyDiagnostic
            {
                Severity = sev,
                Line = _line,
                Column = _col,
                Code = code,
                Message = msg
            });
        }

        private static bool IsIdentStart(char c) => (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || c == '_';
        private static bool IsIdentBody(char c) => IsIdentStart(c) || (c >= '0' && c <= '9');
    }
}
