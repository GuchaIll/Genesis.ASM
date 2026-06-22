import HardwareFlipbook from "./HardwareFlipbook";

/** Corner bracket decoration for the schematic viewport. */
function Corner({ position }: { position: string }) {
  return <div className={`absolute w-12 h-12 border-[var(--g-ink)] z-20 ${position}`} />;
}

/** "Hardware" — the 3D schematic viewer plus its spec blurb. */
function HardwareTab() {
  return (
    <div className="flex flex-col w-full">
      <div className="relative w-full aspect-[16/9] flex items-center justify-center mb-16 border-4 border-[var(--g-ink)] bg-[var(--g-c-low)] shadow-[12px_12px_0px_0px_rgba(26,28,27,1)] overflow-hidden">
        <div className="absolute inset-0 w-full h-full">
          <HardwareFlipbook />
        </div>

        {/* Hint overlay */}
        <div className="absolute top-4 left-1/2 -translate-x-1/2 z-10 flex flex-col items-center gap-2 pointer-events-none">
          <span className="material-symbols-outlined text-3xl font-bold animate-bounce">
            swipe
          </span>
          <p className="g-mono text-xs font-bold uppercase tracking-widest bg-[var(--g-ink)] text-[var(--g-paper)] px-4 py-1">
            Drag to rotate schematic
          </p>
        </div>

        {/* Decorative corners */}
        <Corner position="-top-1 -left-1 border-t-8 border-l-8" />
        <Corner position="-top-1 -right-1 border-t-8 border-r-8" />
        <Corner position="-bottom-1 -left-1 border-b-8 border-l-8" />
        <Corner position="-bottom-1 -right-1 border-b-8 border-r-8" />
      </div>

      <div className="p-6 border-4 border-[var(--g-ink)] bg-[var(--g-paper)] brutalist-card">
        <h3 className="g-head text-2xl uppercase mb-4">
          Hardware Component: CORE_ANIM_05
        </h3>
        <p className="text-base text-[var(--g-ink)]/80 leading-relaxed">
          This 3D visualization represents the primary processing core for the
          automated manual generation. Standard operating temperatures should not
          exceed 75&deg;C. Any visual flickering indicates a need for immediate
          recalibration of the optical sensor arrays.
        </p>
      </div>
    </div>
  );
}

export default HardwareTab;
