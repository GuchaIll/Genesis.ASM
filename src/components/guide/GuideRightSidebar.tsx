import { CONSOLE_COMMANDS, CONTACTS } from "./guideData";
import HazardStripes from "./primitives/HazardStripes";

/** Quick-access emergency contacts panel. */
function QuickAccess() {
  return (
    <div className="border-4 border-[var(--g-ink)] brutalist-card bg-[var(--g-yellow)] flex flex-col overflow-hidden">
      <HazardStripes className="h-4 w-full border-b-2 border-[var(--g-ink)]" />
      <div className="p-6 flex flex-col">
        <h3 className="g-head text-[32px] leading-none mb-2">Quick Access</h3>
        <p className="g-mono text-[11px] font-bold leading-tight mb-6">
          MANDATORY EMERGENCY CONTACTS
        </p>
        <div className="space-y-2">
          {CONTACTS.map((contact) => (
            <button
              key={contact.label}
              type="button"
              className="w-full text-left bg-[var(--g-ink)] text-[var(--g-paper)] p-3 g-mono text-sm hover:translate-x-2 transition-transform flex justify-between items-center group uppercase"
            >
              {contact.label}
              <span className="group-hover:text-[var(--g-yellow)] transition-colors">
                {contact.ext}
              </span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}

/** Console-command override panel. */
function ConsoleCommands() {
  return (
    <div className="border-4 border-[var(--g-ink)] brutalist-card bg-[var(--g-yellow)] flex flex-col overflow-hidden">
      <HazardStripes className="h-4 w-full border-b-2 border-[var(--g-ink)]" />
      <div className="p-6 flex-1 flex flex-col">
        <h3 className="g-head text-[32px] leading-none mb-2">Console Commands</h3>
        <p className="g-mono text-[11px] font-bold leading-tight mb-6">
          TERMINAL OVERRIDE INTERFACE
        </p>
        <div className="flex-1 space-y-2">
          {CONSOLE_COMMANDS.map((cmd) => (
            <button
              key={cmd}
              type="button"
              className="w-full text-left bg-[var(--g-ink)] text-[var(--g-yellow)] p-3 g-mono text-sm font-bold hover:translate-x-2 transition-transform flex justify-between items-center uppercase"
            >
              {cmd}
            </button>
          ))}
          <div className="mt-8 p-4 border-2 border-[var(--g-ink)] bg-[var(--g-ink)]/10 g-mono text-[10px] uppercase opacity-50">
            // Monitoring system status...
            <br />
            // Connection secure
            <br />
            // Encryption: AES-256
          </div>
        </div>
      </div>
    </div>
  );
}

/** Right-hand column shown on wide (xl) layouts. */
function GuideRightSidebar() {
  return (
    <aside className="hidden xl:flex flex-col gap-8 w-80 shrink-0">
      <QuickAccess />
      <ConsoleCommands />
    </aside>
  );
}

export default GuideRightSidebar;
