#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolType {
    CodeLabel, // the memory address of the instruction that the label points to
    DataLabel, // the memory address of the data that the label points to
    InputPort,  // the input port number for IN instruction
    OutputPort, // the output port number for OUT instruction
    BioLabel,  // the memory address of the BIOS routine that the label points to
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub value: SymbolType,
    pub address: u16, // the memory address associated with the symbol, if applicable
    pub source_line: usize, // the line number in the source code where the symbol is defined, for error reporting

}

