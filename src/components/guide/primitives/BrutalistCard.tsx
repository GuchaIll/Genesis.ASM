import type { ReactNode } from "react";

/**
 * The recurring "brutalist" surface: heavy ink border + hard offset shadow.
 * `interactive` adds the press-into-shadow affordance used by buttons.
 */
function BrutalistCard({
  children,
  className = "",
  interactive = false,
}: {
  children: ReactNode;
  className?: string;
  interactive?: boolean;
}) {
  return (
    <div
      className={`border-4 border-[var(--g-ink)] brutalist-card ${
        interactive ? "btn-interact" : ""
      } ${className}`}
    >
      {children}
    </div>
  );
}

export default BrutalistCard;
