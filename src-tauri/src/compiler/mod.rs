pub mod lexer;
pub mod shared;
pub mod virtual_machine;
pub mod contract;
pub mod symbol_table;

// NOTE: ast, hardware, parser, static_analysis are still incomplete/non-compiling
// and are intentionally not declared here yet. In particular `parser` depends on the
// not-yet-built AST (Step 1) — see the issue catalogue at the top of parser/parser.rs.
// Add them back as each is brought up to a compiling state.
