import { useState } from "react";
import "./EmployeeManual.css";
import { DEFAULT_TAB, SECTIONS, type TabId } from "./guideData";
import GuideHeader from "./GuideHeader";
import GuideSidebar from "./GuideSidebar";
import GuideRightSidebar from "./GuideRightSidebar";
import HazardStripes from "./primitives/HazardStripes";
import ProcedureTab from "./tabs/ProcedureTab";
import HardwareTab from "./tabs/HardwareTab";
import InstructionSetTab from "./tabs/InstructionSetTab";
import HandbookTab from "./tabs/HandbookTab";
import DebugTab from "./tabs/DebugTab";
import BugReportTab from "./tabs/BugReportTab";

/** Maps each section id to the panel that renders it. */
const TAB_PANELS: Record<TabId, () => JSX.Element> = {
  procedure: ProcedureTab,
  hardware: HardwareTab,
  "instruction-set": InstructionSetTab,
  handbook: HandbookTab,
  debug: DebugTab,
  "bug-report": BugReportTab,
};

/**
 * The Employee Manual screen — launched by the terminal's `guide` command.
 *
 * Owns the only two pieces of shared UI state (which tab is active, whether the
 * sidebar is open); every panel below is a pure presentational component driven
 * by `guideData`. `onExit` returns control to the terminal.
 */
function EmployeeManual({ onExit }: { onExit: () => void }) {
  const [active, setActive] = useState<TabId>(DEFAULT_TAB);
  const [sidebarOpen, setSidebarOpen] = useState(true);

  const section = SECTIONS.find((s) => s.id === active) ?? SECTIONS[0];
  const ActivePanel = TAB_PANELS[active];

  return (
    <div className="guide-root g-mono">
      <div className="guide-noise" />

      <GuideHeader
        onToggleSidebar={() => setSidebarOpen((o) => !o)}
        onExit={onExit}
      />

      <div className="flex flex-1 min-h-0">
        <div className="hidden lg:flex">
          <GuideSidebar active={active} onSelect={setActive} open={sidebarOpen} />
        </div>

        <main className="flex-1 overflow-y-auto p-8 flex flex-col xl:flex-row gap-8">
          <div className="flex-1 flex flex-col items-center min-w-0">
            {/* Section header: hazard rule + title + SEC_ID badge */}
            <div className="w-full max-w-6xl mb-12">
              <HazardStripes className="h-6 w-full border-4 border-[var(--g-ink)] mb-4" />
              <div className="flex flex-col md:flex-row justify-between items-baseline gap-4 border-b-4 border-[var(--g-ink)] pb-4">
                <h2 className="g-head text-[64px] uppercase leading-none">
                  {section.title}
                </h2>
                <div className="bg-[var(--g-ink)] text-[var(--g-yellow)] g-mono px-4 py-2 text-xl font-bold uppercase">
                  SEC_ID: 2024-B
                </div>
              </div>
            </div>

            {/* Active panel */}
            <div className="w-full max-w-6xl">
              <ActivePanel />
            </div>
          </div>

          <GuideRightSidebar />
        </main>
      </div>
    </div>
  );
}

export default EmployeeManual;
