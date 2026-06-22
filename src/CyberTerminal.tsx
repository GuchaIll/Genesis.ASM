import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { compile, formatDiagnostic } from "./api/compiler";
import EmployeeManual from "./components/guide/EmployeeManual";
import "./CyberTerminal.css";

const ART_SRC =
  "https://lh3.googleusercontent.com/aida-public/AB6AXuBjuXISpLffR-k0BPJH5Fh920ses3bKRFPHPlBxxQ5K-_92_pHpAl5xKZzYHbT9A8gB99VZGG4lgRYxHo1oUHNRjiGSvy_oS-xfLkWh3v_EEMvYv6S65Cbw3cChHhEUc8LMclIfslC2A5HmhYRMgkxUdGB9_wKyzlnh_txp2otJ64ew8KuGW3Tz01PrlVntstbg9V7JIxfB4UU07BmRudWcKoB1IGpPv3fTbFshHhcyIAKxlGtcfYR-8mbinJVLHZaCCMONxl6RvNZn";

type Line = { kind: "in" | "out"; text: string };

const BANNER = "RUNNING MONITOR 6B02... TYPE HELP FOR COMMANDS";

function CyberTerminal() {
  const [history, setHistory] = useState<Line[]>([{ kind: "out", text: BANNER }]);
  const [input, setInput] = useState("");
  const [showGuide, setShowGuide] = useState(false);
  const inputRef = useRef<HTMLTextAreaElement>(null);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    console.log("Terminal Interface Initialized...");
  }, []);

  // Keep the latest line in view as output is printed.
  useEffect(() => {
    endRef.current?.scrollIntoView({ block: "end" });
  }, [history]);

  // Grow the input box to fit wrapped lines instead of scrolling.
  function autoGrow(el: HTMLTextAreaElement) {
    el.style.height = "auto";
    el.style.height = `${el.scrollHeight}px`;
  }

  async function submit() {
    const entry = input;
    setInput("");
    if (inputRef.current) autoGrow(inputRef.current);
    if (!entry.trim()) return;
    if (entry.trim().toUpperCase() === "CLEAR") {
      setHistory([]);
      return;
    }
    // Echo the command immediately, then print the backend's response.
    setHistory((prev) => [...prev, { kind: "in", text: entry }]);

    // GUIDE opens the Employee Manual overlay (see components/guide).
    if (entry.trim().toUpperCase() === "GUIDE") {
      setHistory((prev) => [
        ...prev,
        { kind: "out", text: "LAUNCHING EMPLOYEE MANUAL..." },
      ]);
      setShowGuide(true);
      return;
    }

    // COMPILE <asm> routes to the GENESIS.ASM compiler bridge. Use a literal "\n"
    // in the argument to separate source lines, e.g. `COMPILE .CODE\nHALT`.
    if (entry.trim().toUpperCase().startsWith("COMPILE")) {
      await runCompile(entry.trim().slice("COMPILE".length));
      return;
    }

    let result: string;
    try {
      result = await invoke<string>("process_terminal_input", { input: entry });
    } catch (err) {
      result = `?ERROR: ${String(err)}`;
    }
    if (result) {
      setHistory((prev) => [...prev, { kind: "out", text: result }]);
    }
  }

  async function runCompile(rawSource: string) {
    const source = rawSource.replace(/\\n/g, "\n").trim();
    if (!source) {
      setHistory((prev) => [...prev, { kind: "out", text: "?COMPILE: no source (usage: COMPILE .CODE\\nHALT)" }]);
      return;
    }
    try {
      const { ok, diagnostics } = await compile(source);
      const lines =
        diagnostics.length === 0
          ? [ok ? "OK: 0 DIAGNOSTICS" : "DONE"]
          : diagnostics.map(formatDiagnostic);
      lines.push(ok ? "COMPILE OK" : "COMPILE FAILED");
      setHistory((prev) => [...prev, ...lines.map((text) => ({ kind: "out" as const, text }))]);
    } catch (err) {
      setHistory((prev) => [...prev, { kind: "out", text: `?ERROR: ${String(err)}` }]);
    }
  }

  // The Employee Manual takes over the full screen until dismissed.
  if (showGuide) {
    return <EmployeeManual onExit={() => setShowGuide(false)} />;
  }

  return (
    <div className="flex flex-col h-screen p-4 md:p-8">
      {/* Visual Overlays */}
      <div className="scanlines"></div>
      <div className="crt-overlay"></div>

      {/* MainHeader */}
      <header className="w-full flex justify-between items-start border-b border-green-900/50 pb-2 mb-6 glow-text text-xs md:text-sm">
        <div className="flex flex-col">
          <span>MONITOR FOR 6B02 1.4</span>
          <span className="text-[10px] opacity-60">TSC ASSEMBLER</span>
        </div>
        <div className="text-right flex flex-col">
          <span>9-14-80</span>
          <span>PAGE 2</span>
        </div>
      </header>

      {/* ContentContainer */}
      <main className="flex flex-1 overflow-hidden gap-8">
        {/* LEFT: Sigil/Artwork */}
        <section className="hidden lg:flex w-1/3 items-center justify-center relative">
          <img
            alt="Organic Bio-tech Sigil"
            className="bio-tech-art max-h-full object-contain"
            src={ART_SRC}
          />
        </section>

        {/* RIGHT: Code Area */}
        <section className="flex-1 overflow-y-auto pr-4 scrollbar-hide text-[11px] md:text-[13px] leading-relaxed">
          <div className="glow-text">
            {/* Init Section */}
            <div className="mb-6">
              <div className="opacity-50">C000 8E 00 70 START LDS #STACK</div>
              <div className="opacity-50">C000 00 00 00 BEGIN MONITOR</div>
              <div className="mt-4 text-green-300">
                ******************************************
              </div>
              <div className="text-green-300">
                * FUNCTION: INITA - Initialize ACIA
              </div>
              <div className="text-green-300">* INPUT: none</div>
              <div className="text-green-300">* OUTPUT: none</div>
              <div className="text-green-300">* CALLS: none</div>
              <div className="text-green-300">* DESTROYS: acc A</div>
              <div className="text-green-300">
                ******************************************
              </div>
              <div className="grid grid-cols-12 gap-1 mt-2">
                <span className="col-span-1 opacity-50">0013</span>
                <span className="col-span-2">RESETA</span>
                <span className="col-span-2">EQU</span>
                <span className="col-span-7">$00010011</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1 border border-green-500/30 p-1">
                <span className="col-span-1">C003</span>
                <span className="col-span-2 font-bold">86 13</span>
                <span className="col-span-2 text-white">INITA</span>
                <span className="col-span-2">LDA A</span>
                <span className="col-span-2">#RESETA</span>
                <span className="col-span-3 opacity-70">RESET ACIA</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1">
                <span className="col-span-1 opacity-50">C005</span>
                <span className="col-span-2">B7 80 04</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">STA A</span>
                <span className="col-span-5">ACIA</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1">
                <span className="col-span-1 opacity-50">C008</span>
                <span className="col-span-2">86 11</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">LDA A</span>
                <span className="col-span-2">#CTLREG</span>
                <span className="col-span-3 opacity-70">SET 8 BITS AND 2 STOP</span>
              </div>
            </div>

            {/* Character Input Section */}
            <div className="mb-6">
              <div className="text-green-300">
                ******************************************
              </div>
              <div className="text-green-300">
                * FUNCTION: INCH - Input character
              </div>
              <div className="text-green-300">* INPUT: none</div>
              <div className="text-green-300">* OUTPUT: char in acc A</div>
              <div className="text-green-300">* DESTROYS: acc A</div>
              <div className="text-green-300">* CALLS: none</div>
              <div className="text-green-300">
                * DESCRIPTION: Gets 1 character from terminal
              </div>
              <div className="text-green-300">
                ******************************************
              </div>
              <div className="grid grid-cols-12 gap-1 mt-2">
                <span className="col-span-1 opacity-50">C010</span>
                <span className="col-span-2">B6 80 04</span>
                <span className="col-span-2">INCH</span>
                <span className="col-span-2">LDA A</span>
                <span className="col-span-2">ACIA</span>
                <span className="col-span-3 opacity-70">GET STATUS</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1">
                <span className="col-span-1 opacity-50">C013</span>
                <span className="col-span-2">47</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">ASR A</span>
                <span className="col-span-5 opacity-70">
                  SHIFT RDRF FLAG INTO CARRY
                </span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1">
                <span className="col-span-1 opacity-50">C014</span>
                <span className="col-span-2">24 FA</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">BCC</span>
                <span className="col-span-5">INCH</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1">
                <span className="col-span-1 opacity-50">C016</span>
                <span className="col-span-2">B6 80 05</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">LDA A</span>
                <span className="col-span-5 text-white">ACIA+1</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1 border border-green-500/30 p-1">
                <span className="col-span-1 opacity-50">C019</span>
                <span className="col-span-2">84 7F</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">AND A</span>
                <span className="col-span-2">#$7F</span>
                <span className="col-span-3 opacity-70">MASK PARITY</span>
              </div>
              <div className="grid grid-cols-12 gap-1 mt-1">
                <span className="col-span-1 opacity-50">C01B</span>
                <span className="col-span-2">7E C0 79</span>
                <span className="col-span-2"></span>
                <span className="col-span-2">JMP</span>
                <span className="col-span-2">OUTCH</span>
                <span className="col-span-3 opacity-70">ECHO &amp; RTS</span>
              </div>
            </div>

            {/* Interactive terminal: output log + live input */}
            <div
              className="mt-8"
              onClick={() => inputRef.current?.focus()}
            >
              {history.map((line, i) => (
                <div
                  key={i}
                  className={
                    line.kind === "in" ? "flex" : "opacity-70 pl-[6.5rem]"
                  }
                >
                  {line.kind === "in" && (
                    <span className="opacity-50 mr-4 shrink-0">SYS_PROMPT:</span>
                  )}
                  <span className="whitespace-pre-wrap break-all">
                    {line.text}
                  </span>
                </div>
              ))}

              <div className="flex items-start">
                <span className="opacity-50 mr-4 shrink-0">SYS_PROMPT:</span>
                <textarea
                  ref={inputRef}
                  rows={1}
                  value={input}
                  onChange={(e) => {
                    setInput(e.target.value);
                    autoGrow(e.target);
                  }}
                  onKeyDown={(e) => {
                    // Enter submits; Shift+Enter inserts a newline.
                    if (e.key === "Enter" && !e.shiftKey) {
                      e.preventDefault();
                      submit();
                    }
                  }}
                  autoFocus
                  spellCheck={false}
                  autoComplete="off"
                  aria-label="Terminal command input"
                  className="terminal-input flex-1"
                />
              </div>
              <div ref={endRef}></div>
            </div>
          </div>
        </section>
      </main>

      {/* FooterStatus */}
      <footer className="mt-auto border-t border-green-900/50 pt-2 flex justify-between items-center text-[10px] glow-text">
        <div className="flex gap-4">
          <span>CPU: 6B02</span>
          <span className="hidden md:inline">FREQ: 1.4MHz</span>
          <span className="text-green-500/80">STATE: ACTIVE</span>
        </div>
        <div className="flex items-center gap-2">
          <div className="w-2 h-2 bg-green-500 animate-pulse"></div>
          <span>MADE BY CHL-TRM</span>
        </div>
      </footer>
    </div>
  );
}

export default CyberTerminal;
