import { SECTIONS, type TabId } from "./guideData";

/** Left navigation. The active section is highlighted in yellow with ink rules. */
function GuideSidebar({
  active,
  onSelect,
  open,
}: {
  active: TabId;
  onSelect: (id: TabId) => void;
  open: boolean;
}) {
  return (
    <aside
      className={`${
        open ? "flex" : "hidden"
      } shrink-0 flex-col border-r-4 border-[var(--g-ink)] bg-[var(--g-c-high)] shadow-[8px_0px_0px_0px_rgba(0,0,0,1)] w-64 z-40`}
    >
      <div className="p-6 border-b-4 border-[var(--g-ink)] bg-[var(--g-ink)] text-[var(--g-yellow)]">
        <h2 className="g-head text-[32px] leading-none">Manual Sections</h2>
      </div>

      <nav className="flex-1 overflow-y-auto">
        {SECTIONS.map((section) => {
          const isActive = section.id === active;
          return (
            <button
              key={section.id}
              type="button"
              onClick={() => onSelect(section.id)}
              className={`w-full text-left py-4 px-6 border-b-2 border-[var(--g-ink)]/10 flex items-center gap-4 transition-all uppercase text-lg ${
                isActive
                  ? "bg-[var(--g-yellow-soft)] text-[var(--g-ink-soft)] font-bold border-t-2 border-b-2 border-t-[var(--g-ink)] border-b-[var(--g-ink)]"
                  : "text-[var(--g-ink)] hover:bg-[var(--g-c-highest)]"
              }`}
            >
              <span className="material-symbols-outlined">{section.icon}</span>
              {section.label}
            </button>
          );
        })}
      </nav>

      <div className="p-4 border-t-4 border-[var(--g-ink)] bg-[var(--g-dim)]">
        <div className="bg-[var(--g-ink)] text-[var(--g-paper)] p-4 flex flex-col gap-1">
          <span className="g-mono text-[10px] opacity-70">CURRENT CLEARANCE</span>
          <span className="g-mono text-sm font-bold">LEVEL 4 - OVERSEER</span>
        </div>
      </div>
    </aside>
  );
}

export default GuideSidebar;
