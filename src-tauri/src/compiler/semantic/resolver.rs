use crate::compiler::ast::ast::{OperandKind, Program, SectionItem, SectionKind, SymRef};
use crate::compiler::shared::diagnostic::AssemblyDiagnostic;
use crate::compiler::symbol_table::symbol::SymbolType;
use crate::compiler::symbol_table::symbol_table::SymbolTable;

pub struct ResolutionResult {
    pub symbols: SymbolTable,
    pub errors: Vec<AssemblyDiagnostic>,
}

pub fn resolve_program(program: &mut Program) -> ResolutionResult {
    let mut symbols = SymbolTable::new();
    let mut mech_addr: u16 = 0;
    let mut bio_addr: u16 = 0;
    let mut code_addr: u16 = 0;

    for section in &program.sections {
        match section.kind {
            SectionKind::Data => {
                for item in &section.instructions {
                    if let SectionItem::DataDecl(decl) = item {
                        symbols.define(
                            decl.name.clone(),
                            SymbolType::DataLabel,
                            mech_addr,
                            decl.name_span.line,
                        );
                        mech_addr = mech_addr.saturating_add(1);
                    }
                }
            }
            SectionKind::BioSeg => {
                for item in &section.instructions {
                    if let SectionItem::DataDecl(decl) = item {
                        symbols.define(
                            decl.name.clone(),
                            SymbolType::BioLabel,
                            bio_addr,
                            decl.name_span.line,
                        );
                        bio_addr = bio_addr.saturating_add(1);
                    }
                }
            }
            SectionKind::Code => {
                for item in &section.instructions {
                    if let SectionItem::Stmt(stmt) = item {
                        for label in &stmt.labels {
                            symbols.define(
                                label.name.clone(),
                                SymbolType::CodeLabel,
                                code_addr,
                                label.span.line,
                            );
                        }
                        if stmt.instruction.is_some() {
                            code_addr = code_addr.saturating_add(1);
                        }
                    }
                }
            }
        }
    }

    let mut errors = std::mem::take(&mut symbols.diagnostics);

    for section in &mut program.sections {
        if section.kind != SectionKind::Code {
            continue;
        }

        for item in &mut section.instructions {
            let SectionItem::Stmt(stmt) = item else {
                continue;
            };
            let Some(instruction) = &mut stmt.instruction else {
                continue;
            };

            for operand in &mut instruction.operands {
                match &mut operand.kind {
                    OperandKind::Mem(sym) => resolve_mem_ref(sym, &symbols, &mut errors),
                    OperandKind::Label(sym) => resolve_label_ref(sym, &symbols, &mut errors),
                    _ => {}
                }
            }
        }
    }

    ResolutionResult { symbols, errors }
}

fn resolve_mem_ref(sym: &mut SymRef, symbols: &SymbolTable, errors: &mut Vec<AssemblyDiagnostic>) {
    match symbols.try_get(&sym.name) {
        Some(symbol) => match symbol.value {
            SymbolType::DataLabel | SymbolType::BioLabel | SymbolType::InputPort | SymbolType::OutputPort => {
                sym.resolved = Some(symbol.address);
            }
            SymbolType::CodeLabel => {
                errors.push(AssemblyDiagnostic::error(
                    format!("symbol '{}' is a code label, not a memory/port symbol", sym.name),
                    sym.span.line,
                    sym.span.column,
                ));
            }
        },
        None => errors.push(AssemblyDiagnostic::error(
            format!("undefined memory/port symbol '{}'", sym.name),
            sym.span.line,
            sym.span.column,
        )),
    }
}

fn resolve_label_ref(sym: &mut SymRef, symbols: &SymbolTable, errors: &mut Vec<AssemblyDiagnostic>) {
    match symbols.try_get(&sym.name) {
        Some(symbol) => match symbol.value {
            SymbolType::CodeLabel => {
                sym.resolved = Some(symbol.address);
            }
            _ => errors.push(AssemblyDiagnostic::error(
                format!("symbol '{}' is not a code label", sym.name),
                sym.span.line,
                sym.span.column,
            )),
        },
        None => errors.push(AssemblyDiagnostic::error(
            format!("undefined code label '{}'", sym.name),
            sym.span.line,
            sym.span.column,
        )),
    }
}
