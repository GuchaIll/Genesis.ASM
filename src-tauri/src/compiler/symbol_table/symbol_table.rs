
use std::collections::HashMap;
use crate::compiler::shared::diagnostic::AssemblyDiagnostic;
use crate::compiler::symbol_table::symbol_type::SymbolType;


pub struct SymbolTable {
    pub symbols: HashMap<String, Symbol>,
}


impl SymbolTable {
    pub fn new() -> SymbolTable {
        SymbolTable {
            symbols: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: String, kind: SymbolType, address: u16, source_line: usize) {
        if self.symbols.contains_key(&name) {
            // Handle duplicate symbol definition error, e.g. by logging a diagnostic
            AssemblyDiagnostic::error(format!("Symbol '{}' is already defined.", name));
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

    pub fn try_get(&self, name: &str) -> Option<&Symbol> {
        if !self.symbols.contains_key(name) {
            // Handle undefined symbol error, e.g. by logging a diagnostic
            AssemblyDiagnostic::error(format!("Symbol '{}' is not defined.", name));
            return None;
        }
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
            // Handle undefined symbol error, e.g. by logging a diagnostic
            AssemblyDiagnostic::error(format!("Symbol '{}' is not defined.", name));
        }
    }



}
