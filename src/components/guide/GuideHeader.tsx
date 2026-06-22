/** Top navigation bar. The menu button toggles the sidebar; close exits guide. */
function GuideHeader({
  onToggleSidebar,
  onExit,
}: {
  onToggleSidebar: () => void;
  onExit: () => void;
}) {
  return (
    <header className="shrink-0 w-full z-50 flex items-center px-6 h-16 bg-[var(--g-yellow)] border-b-4 border-[var(--g-ink)] shadow-[4px_4px_0px_0px_rgba(0,0,0,1)]">
      <div className="flex items-center justify-between w-full">
        <div className="flex items-center gap-4">
          <button
            type="button"
            onClick={onToggleSidebar}
            aria-label="Toggle sections"
            className="material-symbols-outlined text-[var(--g-ink-soft)] p-2 hover:bg-[var(--g-ink)] hover:text-[var(--g-yellow)] transition-colors active:translate-x-0.5 active:translate-y-0.5"
          >
            menu
          </button>
          <h1 className="g-head text-[32px] uppercase text-[var(--g-ink-soft)] tracking-tight leading-none">
            Employee Manual
          </h1>
        </div>

        <div className="hidden md:flex items-center g-head text-xl uppercase text-[var(--g-ink)]/70 tracking-widest">
          Welcome to the Architect
        </div>

        <button
          type="button"
          onClick={onExit}
          aria-label="Return to terminal"
          className="material-symbols-outlined text-[var(--g-ink-soft)] p-2 hover:bg-[var(--g-ink)] hover:text-[var(--g-yellow)] transition-colors"
        >
          close
        </button>
      </div>
    </header>
  );
}

export default GuideHeader;
