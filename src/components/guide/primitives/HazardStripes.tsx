import type { ReactNode } from "react";

/**
 * Diagonal black/yellow hazard tape. Height/extra classes are caller-controlled;
 * children (e.g. an inline badge) render on top of the stripes.
 */
function HazardStripes({
  className = "",
  children,
}: {
  className?: string;
  children?: ReactNode;
}) {
  return <div className={`hazard-stripes ${className}`}>{children}</div>;
}

export default HazardStripes;
