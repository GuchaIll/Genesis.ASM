//! Single source of truth for the app's Tauri commands.
//!
//! Both runtime entry points (`bevy.rs` and `wgpu.rs`) register the exact same
//! command set via [`register`], so the IPC surface can never drift between them.
//! Keep the browser-side mock (`src/tauri-mock/core.ts`) in sync with this file.

use std::sync::atomic::Ordering;

use serde::Serialize;

use crate::compiler::lexer::lexer::Lexer;
use crate::compiler::parser::parser::parse;
use crate::compiler::semantic::resolver::resolve_program;
use crate::compiler::shared::diagnostic::{AssemblyDiagnostic, DiagnosticSeverity};
use crate::tauri_plugin::AVERAGE_FRAME_RATE;

// ---------------------------------------------------------------------------
// Compiler bridge
// ---------------------------------------------------------------------------

/// One diagnostic, flattened for the frontend. `severity`/`stage` are plain
/// strings so the TypeScript side consumes them without an enum mapping.
#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticDto {
    pub message: String,
    pub line: usize,
    pub column: usize,
    /// `"error" | "warning" | "info"`.
    pub severity: String,
    /// Which pass produced it: `"lex" | "parse" | "resolve"`.
    pub stage: String,
}

impl DiagnosticDto {
    fn from_diagnostic(d: &AssemblyDiagnostic, stage: &str) -> Self {
        let severity = match d.severity {
            DiagnosticSeverity::Error => "error",
            DiagnosticSeverity::Warning => "warning",
            DiagnosticSeverity::Info => "info",
        };
        DiagnosticDto {
            message: d.message.clone(),
            line: d.line,
            column: d.column,
            severity: severity.to_string(),
            stage: stage.to_string(),
        }
    }
}

/// Result of a compile request: `ok` is true only when no error-severity
/// diagnostic was produced across every pass.
#[derive(Debug, Clone, Serialize)]
pub struct CompileResponse {
    pub ok: bool,
    pub diagnostics: Vec<DiagnosticDto>,
}

/// Run the front-end pipeline (lex → parse → resolve) over `source` and return
/// every diagnostic. No bytecode is produced yet — this is the diagnostics-only
/// bridge so the editor/terminal can surface errors live.
#[tauri::command]
pub fn compile(source: String) -> CompileResponse {
    let mut lexer = Lexer::new();
    let tokens = lexer.tokenize(&source);

    let mut parsed = parse(&tokens);
    let resolution = resolve_program(&mut parsed.program);

    let mut diagnostics = Vec::new();
    diagnostics.extend(
        lexer
            .diagnostics
            .iter()
            .map(|d| DiagnosticDto::from_diagnostic(d, "lex")),
    );
    diagnostics.extend(
        parsed
            .errors
            .iter()
            .map(|d| DiagnosticDto::from_diagnostic(d, "parse")),
    );
    diagnostics.extend(
        resolution
            .errors
            .iter()
            .map(|d| DiagnosticDto::from_diagnostic(d, "resolve")),
    );

    let ok = diagnostics.iter().all(|d| d.severity != "error");
    CompileResponse { ok, diagnostics }
}

// ---------------------------------------------------------------------------
// Existing commands (previously duplicated across bevy.rs / wgpu.rs)
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust-Bevy App!", name)
}

#[tauri::command]
pub fn get_average_frame_rate() -> usize {
    AVERAGE_FRAME_RATE.load(Ordering::Relaxed)
}

/// Process a line of text submitted from the terminal UI and return the output
/// to print back. Extend the match arms to add new commands.
#[tauri::command]
pub fn process_terminal_input(input: &str) -> String {
    let trimmed = input.trim();
    let cmd = trimmed.to_uppercase();
    match cmd.as_str() {
        "" => String::new(),
        "HELP" => "AVAILABLE: HELP, STATUS, FPS, CLEAR, COMPILE <ASM>, ECHO <TEXT>".to_string(),
        "LS" => "ERROR: LS: No such file or directory".to_string(),
        "CD" => "ERROR: CD: No such file or directory".to_string(),
        "CLEAR" => "".to_string(),
        "STATUS" => "CPU 6B02 @ 1.4MHZ - STATE ACTIVE - ACIA OK".to_string(),
        "FPS" => format!(
            "FRAME RATE: {} FPS",
            AVERAGE_FRAME_RATE.load(Ordering::Relaxed)
        ),
        _ if cmd.starts_with("ECHO ") => trimmed[5..].to_string(),
        _ => format!("?UNKNOWN COMMAND: {}", cmd),
    }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// Attach every app command to a Tauri builder. Call this from each runtime
/// setup instead of hand-listing commands, so the two stay identical.
pub fn register<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        greet,
        get_average_frame_rate,
        process_terminal_input,
        compile,
    ])
}
