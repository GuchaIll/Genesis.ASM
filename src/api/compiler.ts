/**
 * Typed bridge to the GENESIS.ASM compiler front-end exposed by the Rust
 * `compile` command (see `src-tauri/src/command.rs`).
 *
 * This is the diagnostics-only stage: it runs lex → parse → resolve and returns
 * every diagnostic. No bytecode is produced yet.
 */
import { invoke } from "@tauri-apps/api/core";

export type DiagnosticSeverity = "error" | "warning" | "info";
export type CompileStage = "lex" | "parse" | "resolve";

/** One diagnostic, mirroring `DiagnosticDto` in `command.rs`. */
export interface Diagnostic {
  message: string;
  line: number;
  column: number;
  severity: DiagnosticSeverity;
  stage: CompileStage;
}

/** Result of a compile request, mirroring `CompileResponse` in `command.rs`. */
export interface CompileResponse {
  /** True only when no error-severity diagnostic was produced. */
  ok: boolean;
  diagnostics: Diagnostic[];
}

/** Compile a GENESIS.ASM source string and return its diagnostics. */
export function compile(source: string): Promise<CompileResponse> {
  return invoke<CompileResponse>("compile", { source });
}

/** Format a single diagnostic as a terminal/console line, e.g.
 *  `[parse] 3:5 error: expected an operand after ','`. */
export function formatDiagnostic(d: Diagnostic): string {
  return `[${d.stage}] ${d.line}:${d.column} ${d.severity}: ${d.message}`;
}
