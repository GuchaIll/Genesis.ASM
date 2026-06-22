/**
 * Browser-side mock of `@tauri-apps/api/core`.
 *
 * When the React UI runs inside Tauri, `invoke()` dispatches to the Rust
 * `#[tauri::command]` handlers registered in `src-tauri/src/bevy.rs`
 * (`generate_handler![greet, get_average_frame_rate, process_terminal_input]`).
 *
 * For local webpack deployment there is no Tauri/Bevy runtime, so this module
 * provides a faithful JS port of those handlers. Webpack aliases
 * `@tauri-apps/api/core` to this file (see webpack.config.js), so the rest of
 * the frontend code is unchanged.
 *
 * Keep this mapping in sync with the Rust commands.
 */

// --- get_average_frame_rate ------------------------------------------------
// In Tauri this returns the Bevy render loop FPS. In the browser we measure the
// real requestAnimationFrame frame rate, which is the equivalent quantity.
let averageFrameRate = 0;
if (typeof window !== "undefined" && typeof requestAnimationFrame !== "undefined") {
  let frameCount = 0;
  let lastSecond = performance.now();
  const tick = () => {
    frameCount += 1;
    const now = performance.now();
    if (now - lastSecond >= 1000) {
      averageFrameRate = frameCount;
      frameCount = 0;
      lastSecond = now;
    }
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

function getAverageFrameRate(): number {
  return averageFrameRate;
}

// --- greet -----------------------------------------------------------------
function greet(name: string): string {
  return `Hello, ${name}! You've been greeted from Rust-Bevy App!`;
}

// --- process_terminal_input ------------------------------------------------
// Mirrors the match arms in `process_terminal_input` in src-tauri/src/bevy.rs.
function processTerminalInput(input: string): string {
  const trimmed = input.trim();
  const cmd = trimmed.toUpperCase();

  switch (cmd) {
    case "":
      return "";
    case "HELP":
      return "AVAILABLE: HELP, STATUS, FPS, CLEAR, ECHO <TEXT>";
    case "LS":
      return "ERROR: LS: No such file or directory";
    case "CD":
      return "ERROR: CD: No such file or directory";
    case "CLEAR":
      return "";
    case "STATUS":
      return "CPU 6B02 @ 1.4MHZ - STATE ACTIVE - ACIA OK";
    case "FPS":
      return `FRAME RATE: ${getAverageFrameRate()} FPS`;
    default:
      // ECHO <TEXT> preserves the original (untrimmed-of-case) text after the space.
      if (cmd.startsWith("ECHO ")) {
        return trimmed.slice(5);
      }
      return `?UNKNOWN COMMAND: ${cmd}`;
  }
}

// --- compile ---------------------------------------------------------------
// The real `compile` command runs the Rust lexer/parser/resolver, which has no
// JS port. In browser preview we return an honest notice rather than pretending
// the source compiled. Under Tauri this is replaced by the real command.
function compile(_source: string): unknown {
  return {
    ok: false,
    diagnostics: [
      {
        message: "Compiler runs only under the Tauri runtime, not browser preview.",
        line: 0,
        column: 0,
        severity: "info",
        stage: "lex",
      },
    ],
  };
}

// --- invoke dispatch -------------------------------------------------------
type CommandArgs = Record<string, unknown> | undefined;

const handlers: Record<string, (args: CommandArgs) => unknown> = {
  get_average_frame_rate: () => getAverageFrameRate(),
  greet: (args) => greet(String(args?.name ?? "")),
  process_terminal_input: (args) => processTerminalInput(String(args?.input ?? "")),
  compile: (args) => compile(String(args?.source ?? "")),
};

export async function invoke<T = unknown>(cmd: string, args?: CommandArgs): Promise<T> {
  const handler = handlers[cmd];
  if (!handler) {
    // Match Tauri's behaviour of rejecting unknown commands.
    return Promise.reject(new Error(`[tauri-mock] command "${cmd}" not found`));
  }
  return Promise.resolve(handler(args) as T);
}

// Stubs for the rest of the `@tauri-apps/api/core` surface, in case other code
// imports them. They are intentionally minimal.
export function convertFileSrc(filePath: string, _protocol = "asset"): string {
  return filePath;
}

export function transformCallback(): number {
  return 0;
}

export const isTauri = false;
