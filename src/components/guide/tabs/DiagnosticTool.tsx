import { useState } from "react";
import type { DiagnosticTool as Tool } from "../guideData";

/**
 * Collapsible diagnostic-tool card. The source markup showed a static chevron;
 * here it's a real accordion — clicking toggles the description and rotates the
 * chevron — which is the natural React reading of that affordance.
 */
function DiagnosticTool({ tool }: { tool: Tool }) {
  const [open, setOpen] = useState(false);

  return (
    <div
      className="border-4 border-[var(--g-ink)] bg-[var(--g-paper)] p-4 brutalist-card hover:bg-[var(--g-yellow)]/10 transition-colors cursor-pointer"
      onClick={() => setOpen((o) => !o)}
    >
      <div className="flex justify-between items-center">
        <h5 className="g-head text-xl uppercase">{tool.title}</h5>
        <span
          className={`material-symbols-outlined transition-transform ${
            open ? "rotate-180" : ""
          }`}
        >
          expand_more
        </span>
      </div>
      {open && <p className="text-base text-[var(--g-ink)]/80 mt-2">{tool.desc}</p>}
    </div>
  );
}

export default DiagnosticTool;
