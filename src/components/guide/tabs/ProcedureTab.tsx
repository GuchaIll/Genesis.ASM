import { Fragment } from "react";
import { PROCEDURE_STEPS } from "../guideData";
import SectionHeading from "../primitives/SectionHeading";
import ProcedureStep from "./ProcedureStep";

/** "Sequential Workflow" — the numbered steps connected by arrows. */
function ProcedureTab() {
  // Steps 01–04 fill the top row; step 05 wraps onto a second row beneath 04.
  const topSteps = PROCEDURE_STEPS.slice(0, 4);
  const lastStep = PROCEDURE_STEPS[4];

  return (
    <div className="border-4 border-[var(--g-ink)] brutalist-card p-8 bg-[var(--g-paper)]">
      <SectionHeading icon="account_tree" title="Sequential Workflow" />

      <div className="flex flex-col gap-4">
        {/* Top row: steps 01–04 */}
        <div className="flex flex-col md:flex-row md:items-center gap-4 md:gap-2">
          {topSteps.map((step, i) => (
            <Fragment key={step.n}>
              <ProcedureStep step={step} />
              {i < topSteps.length - 1 && (
                <span className="material-symbols-outlined text-3xl rotate-90 md:rotate-0">
                  arrow_forward
                </span>
              )}
            </Fragment>
          ))}
        </div>

        {/* Step 05 drops beneath step 04 via a downward arrow. On desktop,
            invisible spacer lanes (3 boxes + 3 arrows) reproduce the top row's
            grid so the visible lane lines up directly under step 04. */}
        <div className="flex md:items-stretch gap-4 md:gap-2">
          {[0, 1, 2].map((k) => (
            <Fragment key={k}>
              <div className="hidden md:block flex-1" aria-hidden="true" />
              <span
                className="hidden md:inline material-symbols-outlined text-3xl invisible"
                aria-hidden="true"
              >
                arrow_forward
              </span>
            </Fragment>
          ))}
          <div className="flex-1 flex flex-col items-center gap-4">
            <span className="material-symbols-outlined text-3xl">arrow_downward</span>
            <ProcedureStep step={lastStep} />
          </div>
        </div>
      </div>

      <div className="mt-12 p-6 border-2 border-dashed border-[var(--g-ink)]/30 bg-[var(--g-c-low)] g-mono text-sm uppercase">
        <p className="mb-2">// Warning: Each step must be completed sequentially.</p>
        <p>// Checklist validation required for next stage access.</p>
      </div>
    </div>
  );
}

export default ProcedureTab;
