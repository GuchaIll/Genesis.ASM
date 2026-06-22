import type { ProcedureStep as Step } from "../guideData";

/** One numbered workflow card with its verification checkbox. */
function ProcedureStep({ step }: { step: Step }) {
  return (
    <div className="flex-1 w-full md:w-auto">
      <div className="p-4 border-4 border-[var(--g-ink)] bg-[var(--g-c-high)] flex flex-col gap-3 hover:bg-[var(--g-yellow)] transition-colors relative">
        <div className="absolute -top-3 -left-3 bg-[var(--g-ink)] text-[var(--g-paper)] px-2 g-mono text-xs">
          {step.n}
        </div>
        <h4 className="g-head text-xl uppercase">{step.title}</h4>
        <label className="flex items-center gap-2 g-mono text-[10px] font-bold uppercase cursor-pointer">
          <input
            type="checkbox"
            className="w-4 h-4 border-2 border-[var(--g-ink)] rounded-none text-[var(--g-ink)] focus:ring-0 cursor-pointer"
          />
          {step.check}
        </label>
      </div>
    </div>
  );
}

export default ProcedureStep;
