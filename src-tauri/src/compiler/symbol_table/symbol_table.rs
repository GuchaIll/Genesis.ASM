
use std::collections::HashMap;
use crate::compiler::shared::diagnostic::{AssemblyDiagnostic, DiagnosticSeverity};
use super::symbol::{Symbol, SymbolType};


pub struct SymbolTable {
    pub symbols: HashMap<String, Symbol>,
    // Errors raised while building the table (duplicate definitions, bad updates).
    // The resolver drains these into the shared diagnostic stream. Owning a Vec
    // mirrors the lexer's established pattern.
    pub diagnostics: Vec<AssemblyDiagnostic>,
}


impl SymbolTable {
    pub fn new() -> SymbolTable {
        SymbolTable {
            symbols: HashMap::new(),
            diagnostics: Vec::new(),
        }
    }

    pub fn define(&mut self, name: String, kind: SymbolType, address: u16, source_line: usize) {
        if self.symbols.contains_key(&name) {
            self.diagnostics.push(AssemblyDiagnostic::new(
                format!("Symbol '{}' is already defined.", name),
                source_line,
                0,
                DiagnosticSeverity::Error,
            ));
            return;
        }
        let symbol = Symbol {
            name: name.clone(),
            value: kind,
            address,
            source_line,
        };
        self.symbols.insert(name, symbol);
    }

    pub fn inject(&mut self, name: String, symbol: Symbol) {
        // This method directly force injecting a symbol into the symbol table, which can be useful for predefined symbols or BIOS routines
        self.symbols.insert(name, symbol);
    }

    /// Look up a symbol by name. Returns `None` if undefined; callers (the resolver)
    /// decide whether an undefined reference is an error and report it with the
    /// reference's own span — lookups themselves stay diagnostic-free.
    pub fn try_get(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.symbols.contains_key(name)
    }

    pub fn export_map(&self) -> Vec<(String, SymbolType, u16)> {
        self.symbols.iter().map(|(name, symbol)| (name.clone(), symbol.value.clone(), symbol.address)).collect()
    }


    pub fn update_address(&mut self, name: &str, new_address: u16) {
        if let Some(symbol) = self.symbols.get_mut(name) {
            symbol.address = new_address;
        } else {
            self.diagnostics.push(AssemblyDiagnostic::new(
                format!("Cannot update address: symbol '{}' is not defined.", name),
                0,
                0,
                DiagnosticSeverity::Error,
            ));
        }
    }



}
