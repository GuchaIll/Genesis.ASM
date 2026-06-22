import { useRef, useState } from "react";
import { BUG_STATUSES } from "../guideData";
import HazardStripes from "../primitives/HazardStripes";

const FIELD_CLASS =
  "w-full bg-white border-4 border-[var(--g-ink)] p-4 g-mono text-lg focus:ring-0 focus:bg-[var(--g-yellow)] transition-colors placeholder-[var(--g-ink)]/30";

/**
 * "Bug Report" — a controlled form. On submit it clears the fields and flashes
 * "REPORT LOGGED" on the button for 2s (the source's vanilla-JS behaviour).
 */
function BugReportTab() {
  const [pid, setPid] = useState("");
  const [status, setStatus] = useState("");
  const [description, setDescription] = useState("");
  const [logged, setLogged] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setPid("");
    setStatus("");
    setDescription("");

    setLogged(true);
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => setLogged(false), 2000);
  }

  return (
    <form className="flex flex-col gap-8 w-full" onSubmit={handleSubmit}>
      <div className="border-4 border-[var(--g-ink)] brutalist-card bg-[var(--g-paper)] overflow-hidden">
        <HazardStripes className="h-6 w-full border-b-4 border-[var(--g-ink)]" />

        <div className="p-8 space-y-6">
          <div className="flex flex-col gap-2">
            <label
              className="g-mono text-xs font-bold uppercase tracking-widest text-[var(--g-ink)]/70"
              htmlFor="bug-pid"
            >
              Process ID (PID)
            </label>
            <input
              id="bug-pid"
              type="text"
              required
              value={pid}
              onChange={(e) => setPid(e.target.value)}
              placeholder="e.g. 0x4F2A"
              className={FIELD_CLASS}
            />
          </div>

          <div className="flex flex-col gap-2">
            <label
              className="g-mono text-xs font-bold uppercase tracking-widest text-[var(--g-ink)]/70"
              htmlFor="bug-status"
            >
              Current Status
            </label>
            <select
              id="bug-status"
              required
              value={status}
              onChange={(e) => setStatus(e.target.value)}
              className={`${FIELD_CLASS} guide-select cursor-pointer`}
            >
              <option value="" disabled>
                SELECT STATUS...
              </option>
              {BUG_STATUSES.map((s) => (
                <option key={s.value} value={s.value}>
                  {s.label.toUpperCase()}
                </option>
              ))}
            </select>
          </div>

          <div className="flex flex-col gap-2">
            <label
              className="g-mono text-xs font-bold uppercase tracking-widest text-[var(--g-ink)]/70"
              htmlFor="bug-description"
            >
              Anomaly Description
            </label>
            <textarea
              id="bug-description"
              required
              rows={4}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="DESCRIBE THE SYSTEM ANOMALY..."
              className={`${FIELD_CLASS} resize-none`}
            />
          </div>
        </div>
      </div>

      <button
        type="submit"
        className={`self-start px-12 py-4 g-head text-2xl transition-colors brutalist-card btn-interact uppercase ${
          logged
            ? "bg-green-700 text-white"
            : "bg-[var(--g-ink)] text-[var(--g-yellow)] hover:bg-[var(--g-yellow)] hover:text-[var(--g-ink)]"
        }`}
      >
        {logged ? "Report Logged" : "Submit Report"}
      </button>
    </form>
  );
}

export default BugReportTab;
