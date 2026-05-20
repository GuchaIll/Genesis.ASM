using System;
using System.Collections.Generic;

namespace GenesisAsm.Core
{
    public class VM
    {

        public VMState State { get; private set; }
    

        //Loading assembled bytecode into the VM and executing it

        public void LoadProgram(AssemblyResult assemblyResult)
        {
            // Load the bytecode into the VM's memory
        }

        // Executing the next instruction in the loaded bytecode, returning the execution step result (e.g., success, halt, error)
        public ExecutionStep Step(){
            // Execute the next instruction in the loaded bytecode
            return null;
        }

        // Executing the loaded bytecode, run continously until a halt instruction is encountered or an error occurs

        public void Execute()
        {
            // Execute the loaded bytecode
        }

        // Resetting the VM state, including memory and registers
        public void Reset()
        {
            // Reset the VM state to allow loading and executing a new program
        }

        //Events from input triggers
        public event Action<ExecutionStep> OnExecutionStep; //Event triggered after each execution step, providing the step result
        public event Action OnProgramHalt; //Event triggered when the program halts successfully
        public event Action<FailureType> OnExecutionError; //Event triggered when an execution error occurs, providing the error type
        
        //managing breakpoints for debugging
        public void SetBreakpoint(int lineNumber)
        {
            // Set a breakpoint at the specified source line number
        }
        public void ClearBreakpoint(int lineNumber)
        {
            // Clear the breakpoint at the specified source line number
        }

    }

    public enum FailureType {
        InvalidInstruction, //The instruction is not recognized or supported by the VM
        MemoryAccessViolation, //The instruction attempts to access memory outside of the allowed range
        StackOverflow, //The instruction causes the stack to exceed its maximum size
        DivisionByZero, //The instruction attempts to divide by zero
        InvalidRegisterAccess, //The instruction attempts to access a register that does not exist
        UninitializedMemoryAccess, //The instruction attempts to read from memory that has not been initialized
        Other //Any other type of execution failure not covered by the above categories
    }
}