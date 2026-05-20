using System.Collections.Generic;

namespace GenesisAsm.Core {

    //global entry point for the assembler
    public static class Assembler {

        //assemble source code into bytecodes, return assembly result: bytecode + diagnostics
        public static AssemblyResult Assemble(string source, AssemblyOptions options) {
            return null;
        }

        //Validate source code without assembling
        public static AssemblyResult Validate(string source) {
            return null;
        }

        //Preloading contract symbols before assembly, to speed up the assembly process
        public static void PreloadContractSymbols(Dictionary<string, int> contractSymbols) {
                
        } 
       
    
    }

    //Assembly configuration
    public class AssemblyOptions {

        public int MaxInstructionCount { get; set; } = 1000; //default max instruction count
        public bool EnableTypeChecking { get; set; } = true; //enable type checking by default
        public bool GenerateDebugInfo { get; set; } = false; //disable debug info by default
        public string EntryPoint { get; set; } = "main"; //default entry point

    }

    //Assembly result
    public class AssemblyResult {

        public byte[] Bytecode { get; set; } //assembled bytecode
        public int InstructionCount { get; set; } //number of instructions in the assembled bytecode
        public int BytecodeSize { get; set; } //size of the assembled bytecode in bytes
        public Dictionary<string, int> SymbolTable { get; set; } //Labels and their corresponding bytecode offsets

        public List<AssemblyDiagnostic> Diagnostics { get; set; } //assembly diagnostics (errors/warnings)
        public DebugInfo Debug { get; set; } //debug info mapping source lines to bytecode offsets

    }

    public enum DiagnosticSeverity {
        Error,
        Warning,
        Info
    }

    public class AssemblyDiagnostic {
        public DiagnosticSeverity Severity { get; set; } //error, warning, info
        public int Line { get; set; } //source line number where the diagnostic occurred
        public int Column { get; set; } //source column number where the diagnostic occurred
        public string Message { get; set; } //diagnostic message describing the issue
        public string Code { get; set; } //optional diagnostic code for categorization
    }

    //Debug information for source level stepping
    public class DebugInfo {

        public Dictionary<int, int> LineToOffset { get; set; } //mapping from source line numbers to bytecode offsets
        public Dictionary<int, int> OffsetToLine { get; set; } //mapping from bytecode offsets to source line numbers

    }
}


