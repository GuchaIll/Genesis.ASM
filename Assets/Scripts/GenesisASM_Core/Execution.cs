using System.Collections.Generic;

namespace GenesisAsm.Core
{
    public class ExecutionStep {
        public string Deassembly { get; set; } //human-readable instruction representation for debugging MOV M0, M1
        public int Cycle { get; set; } //number of cycles taken by this instruction
        public int PC { get; set; } //program counter after executing this instruction
        public int SourceLine { get; set; } //source line number corresponding to this instruction, for debugging
        public Dictionary<string, int> RegisterChanges { get; set; } //register changes caused by this instruction, e.g., {"R0": 5, "R1": 10}
        public List<ComponentAccess> ComponentAccesses { get; set; } //list of component accesses caused by this instruction, e.g., reading/writing memory or I/O ports
    }

    public enum AccessType {
        Read,
        Write
    }

    public enum ComponentType {
        MechRegister, 
        BioRegister, 
        MechRam, 
        BioRam, 
        MechCache,
        BioCache,
        Transducer
    }

    public class ComponentAccess {
        public ComponentType ComponentType { get; set; } //type of the accessed component
        public AccessType AccessType { get; set; } //read or write
        public int Address { get; set; } //address of the accessed component
        public int Value { get; set; } //value read from or written to the component
    }
}