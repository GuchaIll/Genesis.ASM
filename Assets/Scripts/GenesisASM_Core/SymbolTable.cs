using System.Collections.Generic;

namespace GenesisAsm.Core
{
    public enum SymbolKind
    {
        CodeLabel,
        DataLabel,
        InputPort,
        OutputPort,
        BioLabel
    }

    public enum RegisterId
    {
        M = 0,
        M1 = 1,
        M2 = 2,
        E = 3,
        T = 4,
        // Reserved for Act II
        M3 = 5,
        B0 = 6,
        B1 = 7,
        B2 = 8,
        B3 = 9,
        HM = 10,
        P = 11,
        F = 12,
        MU = 13
    }

    public class Symbol
    {
        public string Name;
        public SymbolKind Kind;
        public int Address;
        public int SourceLine;
    }

    public class SymbolTable
    {
        private readonly Dictionary<string, Symbol> _byName = new Dictionary<string, Symbol>();

        public bool TryGet(string name, out Symbol symbol) => _byName.TryGetValue(name, out symbol);
        public bool Contains(string name) => _byName.ContainsKey(name);
        public IEnumerable<Symbol> All => _byName.Values;

        public Symbol Define(string name, SymbolKind kind, int address, int sourceLine)
        {
            if (_byName.ContainsKey(name)) return null;
            var s = new Symbol { Name = name, Kind = kind, Address = address, SourceLine = sourceLine };
            _byName[name] = s;
            return s;
        }

        public void Inject(string name, SymbolKind kind, int address)
        {
            _byName[name] = new Symbol { Name = name, Kind = kind, Address = address, SourceLine = -1 };
        }

        public Dictionary<string, int> ToFlat()
        {
            var d = new Dictionary<string, int>(_byName.Count);
            foreach (var kv in _byName) d[kv.Key] = kv.Value.Address;
            return d;
        }

        public static bool TryParseRegister(string name, out RegisterId reg)
        {
            switch (name)
            {
                case "M":  reg = RegisterId.M;  return true;
                case "M1": reg = RegisterId.M1; return true;
                case "M2": reg = RegisterId.M2; return true;
                case "E":  reg = RegisterId.E;  return true;
                case "T":  reg = RegisterId.T;  return true;
                default:   reg = RegisterId.M;  return false;
            }
        }
    }

    public static class AddressSpace
    {
        public const int MechRamBase = 0x0000;
        public const int MechRamEnd  = 0x00FF;
        public const int BioRamBase  = 0x0100;
        public const int BioRamEnd   = 0x01FF;
        public const int PortBase    = 0x3F00;
        public const int PortEnd     = 0x3FFF;

        public static bool IsMechRam(int a) => a >= MechRamBase && a <= MechRamEnd;
        public static bool IsBioRam(int a)  => a >= BioRamBase  && a <= BioRamEnd;
        public static bool IsPort(int a)    => a >= PortBase    && a <= PortEnd;
        public static int PortIndex(int a)  => a - PortBase;
    }
}
