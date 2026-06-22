/** One `$ command` line in the terminal log. */
function CommandLine({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex gap-4">
      <span className="text-white opacity-50">$</span>
      <span>{children}</span>
    </div>
  );
}

/** The indented `>` response block under a command. */
function ResponseBlock({ lines }: { lines: string[] }) {
  return (
    <div className="pl-8 text-white/70">
      {lines.map((line, i) => (
        <span key={i}>
          &gt; {line}
          <br />
        </span>
      ))}
    </div>
  );
}

/** "Instruction Set" — a faux terminal session log on dark stock. */
function InstructionSetTab() {
  return (
    <div className="border-4 border-[var(--g-ink)] brutalist-card bg-[var(--g-ink)] text-[var(--g-yellow)] p-8 g-mono">
      <div className="flex justify-between items-center mb-6 border-b border-[var(--g-yellow)]/30 pb-4">
        <h3 className="text-xl font-bold">TERMINAL COMMANDS [LOG_09]</h3>
        <span className="bg-[var(--g-yellow)] text-[var(--g-ink)] px-2 text-xs font-bold">
          ACTIVE_USER: OVERSEER
        </span>
      </div>

      <div className="space-y-4">
        <CommandLine>QUERY_DATABASE --TARGET="PERSONNEL_RECORDS"</CommandLine>
        <ResponseBlock
          lines={[
            "SEARCHING...",
            "4,502 ENTRIES FOUND.",
            "ACCESS DENIED: REQUIRES LEVEL 5 CLEARANCE.",
          ]}
        />
        <CommandLine>FLUSH_SYSTEM_CACHE --FORCE</CommandLine>
        <ResponseBlock
          lines={["CACHE CLEARED (8.4GB).", "SYSTEM LATENCY REDUCED BY 14%."]}
        />
        <div className="flex gap-4">
          <span className="text-white opacity-50">$</span>
          <span className="animate-pulse">_</span>
        </div>
      </div>
    </div>
  );
}

export default InstructionSetTab;
