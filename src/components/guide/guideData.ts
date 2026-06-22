/**
 * Static content for the Employee Manual ("guide") screen.
 *
 * Keeping the copy here lets the layout components stay dumb and declarative —
 * they map over these arrays rather than hard-coding repeated markup.
 */

export type TabId =
  | "procedure"
  | "hardware"
  | "instruction-set"
  | "handbook"
  | "debug"
  | "bug-report";

export type Section = {
  id: TabId;
  /** Sidebar label. */
  label: string;
  /** Material Symbols icon name. */
  icon: string;
  /** Heading shown in the main content header. */
  title: string;
};

export const SECTIONS: Section[] = [
  { id: "procedure", label: "Procedure", icon: "account_tree", title: "Procedure" },
  { id: "hardware", label: "Hardware", icon: "memory", title: "Hardware" },
  {
    id: "instruction-set",
    label: "Instruction Set",
    icon: "terminal",
    title: "Instruction Set",
  },
  { id: "handbook", label: "Handbook", icon: "menu_book", title: "Handbook" },
  { id: "debug", label: "Debug", icon: "bug_report", title: "Debug Guide" },
  { id: "bug-report", label: "Bug Report", icon: "report", title: "Bug Report" },
];

export const DEFAULT_TAB: TabId = "debug";

/** Procedure tab — the sequential workflow steps. */
export type ProcedureStep = { n: string; title: string; check: string };

export const PROCEDURE_STEPS: ProcedureStep[] = [
  { n: "01", title: "Read Requirements", check: "Verify all specs" },
  { n: "02", title: "Design", check: "System architecture" },
  { n: "03", title: "Build", check: "Implement code" },
  { n: "04", title: "Run", check: "Execute session" },
  { n: "05", title: "Debug", check: "Resolve anomalies" },
];

/** Handbook tab — employee policies. */
export type Policy = { title: string; body: string };

export const POLICIES: Policy[] = [
  {
    title: "Policy 4.1: Punctuality",
    body: "Employees arriving 0.001 seconds late will be subject to a reduction in nutritional credits. Time is a resource, and waste is a betrayal of the mission.",
  },
  {
    title: "Policy 4.2: Uniform",
    body: "Hazard-striped apparel is mandatory at all times. Failure to comply results in immediate visibility reduction via standard-issue blinding goggles.",
  },
  {
    title: "Policy 4.3: Communication",
    body: "Verbal communication is discouraged. Please use the approved Morse-code-via-blinks protocol for all non-essential department chatter.",
  },
  {
    title: "Policy 4.4: Recreation",
    body: "Recreation is scheduled for Tuesday between 03:00 and 03:05. Silence is the only permitted recreational activity.",
  },
];

/** Debug tab — unexpected-output protocol steps. */
export const DEBUG_STEPS: { n: string; text: string }[] = [
  {
    n: "01",
    text: "Read the error message carefully; check for syntax errors in the logic stream.",
  },
  {
    n: "02",
    text: "Step through the program manually: ensure behavior matches at each line and check register state value for deviations.",
  },
  {
    n: "03",
    text: "Correct the specific line causing the issue. Re-initialize sequence immediately.",
  },
];

/** Debug tab — the two scan protocol cards. */
export type ScanProtocol = {
  title: string;
  blurb: string;
  steps: string[];
  tone: "primary" | "error";
};

export const SCAN_PROTOCOLS: ScanProtocol[] = [
  {
    title: "Heat Scan Protocol",
    blurb: "Procedure for identifying hardware-biological thermal anomalies.",
    steps: [
      "Enable infrared overlay [CTRL+H]",
      "Target suspected biomass",
      "Identify areas of deteriorating flesh",
      "Mark for incineration",
    ],
    tone: "primary",
  },
  {
    title: "Necrosis Scan Protocol",
    blurb:
      "Procedure for detecting deep cellular decay in synthetic-organic interfaces.",
    steps: [
      "Calibrate UV sensor array",
      "Scan depth: 10mm - 50mm",
      "Locate cellular decay patterns",
      "Alert facility coroner immediately",
    ],
    tone: "error",
  },
];

/** Debug tab — diagnostic tools list. */
export type DiagnosticTool = { title: string; desc: string };

export const DIAGNOSTIC_TOOLS: DiagnosticTool[] = [
  {
    title: "State/Register Inspector ('The Probe')",
    desc: "Point at any register, memory cell, or the PC and see its current value. It's just numbers—no oscilloscope literacy required.",
  },
  {
    title: "Step / Run / Breakpoint Control",
    desc: "Step one instruction, run, or run-to-a-marker. Lets you watch state evolve and see where control flow goes wrong.",
  },
  {
    title: "Trace Log / Execution History ('The Tape')",
    desc: "A scrolling record of executed instructions and PC values. Spot wrong branches and infinite loops easily.",
  },
  {
    title: "Pin/Output Monitor",
    desc: "A visual panel of output pins as lights or numbers. Physical and tactile—maps program logic to blinking lights.",
  },
  {
    title: "Watch / Assertion Tool",
    desc: "Mark 'this value should always be X' or 'alert when register 3 changes'. Teaches the habit of forming hypotheses.",
  },
];

/** Right sidebar — emergency contacts. */
export const CONTACTS: { label: string; ext: string }[] = [
  { label: "Facility Ops", ext: "EXT. 004" },
  { label: "Security Brigade", ext: "EXT. 911" },
  { label: "Medical Bay", ext: "EXT. 012" },
];

/** Right sidebar — console commands. */
export const CONSOLE_COMMANDS: string[] = [
  "ACCESS_MANUAL --V4.02",
  "INIT_OVERRIDE_09",
  "FETCH_LOGS_LOCAL",
  "SYSTEM_REBOOT",
];

/** Bug report — status dropdown options. */
export const BUG_STATUSES: { value: string; label: string }[] = [
  { value: "pending", label: "Pending" },
  { value: "in-progress", label: "In_Progress" },
  { value: "critical", label: "Critical" },
  { value: "resolved", label: "Resolved" },
];
