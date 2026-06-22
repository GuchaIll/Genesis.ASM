import {
  DEBUG_STEPS,
  DIAGNOSTIC_TOOLS,
  SCAN_PROTOCOLS,
  type ScanProtocol,
} from "../guideData";
import HazardStripes from "../primitives/HazardStripes";
import DiagnosticTool from "./DiagnosticTool";

/** A numbered debug step with the oversized faded index. */
function DebugStep({ n, text }: { n: string; text: string }) {
  return (
    <div className="flex gap-4 p-4 border-2 border-[var(--g-ink)] bg-[var(--g-c-low)]">
      <span className="g-head text-3xl opacity-20">{n}</span>
      <p className="text-lg">{text}</p>
    </div>
  );
}

/** One scan-protocol card, tinted yellow or red by `tone`. */
function ScanProtocolCard({ protocol }: { protocol: ScanProtocol }) {
  const tint =
    protocol.tone === "error" ? "bg-[var(--g-error)]/10" : "bg-[var(--g-yellow)]/10";
  return (
    <div className={`border-4 border-[var(--g-ink)] p-6 ${tint}`}>
      <h4 className="g-head text-xl mb-4 border-b-2 border-[var(--g-ink)] pb-2 uppercase">
        {protocol.title}
      </h4>
      <p className="text-sm mb-4">{protocol.blurb}</p>
      <ul className="g-mono text-xs space-y-2 uppercase">
        {protocol.steps.map((step) => (
          <li key={step}>- {step}</li>
        ))}
      </ul>
    </div>
  );
}

/** "Debug Guide" — protocols, scan cards, and the diagnostic-tools accordion. */
function DebugTab() {
  return (
    <div className="flex flex-col gap-8 w-full">
      {/* Main protocol card */}
      <div className="border-4 border-[var(--g-ink)] brutalist-card bg-[var(--g-paper)] overflow-hidden">
        <HazardStripes className="h-8 w-full border-b-4 border-[var(--g-ink)] flex items-center px-4">
          <span className="bg-[var(--g-ink)] text-[var(--g-yellow)] px-3 py-0.5 g-mono text-[10px] font-bold">
            CRITICAL_SYSTEM_LEVEL
          </span>
        </HazardStripes>

        <div className="p-8">
          <div className="flex items-center gap-4 mb-6">
            <span className="material-symbols-outlined text-4xl text-[var(--g-error)]">
              terminal
            </span>
            <h3 className="g-head text-[32px] uppercase border-b-4 border-[var(--g-ink)]">
              Debug Guide
            </h3>
          </div>

          <div className="space-y-8">
            <div className="space-y-4">
              <h4 className="g-head text-xl uppercase bg-[var(--g-ink)] text-[var(--g-paper)] inline-block px-4 py-1">
                Unexpected Output Protocol
              </h4>
              <div className="grid grid-cols-1 gap-4">
                {DEBUG_STEPS.map((step) => (
                  <DebugStep key={step.n} n={step.n} text={step.text} />
                ))}
              </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              {SCAN_PROTOCOLS.map((protocol) => (
                <ScanProtocolCard key={protocol.title} protocol={protocol} />
              ))}
            </div>
          </div>
        </div>
      </div>

      {/* Diagnostic tools accordion */}
      <div className="space-y-4">
        <h4 className="g-head text-2xl uppercase border-b-4 border-[var(--g-ink)] pb-2">
          Diagnostic Tools
        </h4>
        <div className="space-y-4">
          {DIAGNOSTIC_TOOLS.map((tool) => (
            <DiagnosticTool key={tool.title} tool={tool} />
          ))}
        </div>
      </div>
    </div>
  );
}

export default DebugTab;
