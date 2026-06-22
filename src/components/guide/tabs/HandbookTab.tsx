import { POLICIES, type Policy } from "../guideData";

/** A single policy: title block beside its body copy. */
function PolicyCard({ policy }: { policy: Policy }) {
  return (
    <div className="w-full border-4 border-[var(--g-ink)] brutalist-card p-6 bg-[var(--g-paper)] flex flex-col md:flex-row gap-6 items-start">
      <div className="min-w-[200px]">
        <h4 className="g-head text-xl border-b-2 border-[var(--g-ink)] pb-2 uppercase">
          {policy.title}
        </h4>
      </div>
      <p className="text-base flex-1">{policy.body}</p>
    </div>
  );
}

/** "Handbook" — the stack of employee policies. */
function HandbookTab() {
  return (
    <div className="flex flex-col gap-6 w-full">
      {POLICIES.map((policy) => (
        <PolicyCard key={policy.title} policy={policy} />
      ))}
    </div>
  );
}

export default HandbookTab;
