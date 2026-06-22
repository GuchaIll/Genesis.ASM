/**
 * Icon + Anton title with the underline accent used at the top of most panels.
 * `accent` controls the underline color (yellow by default, ink on debug).
 */
function SectionHeading({
  icon,
  title,
  iconClassName = "",
  accent = "var(--g-yellow)",
}: {
  icon: string;
  title: string;
  iconClassName?: string;
  accent?: string;
}) {
  return (
    <div className="flex items-center gap-4 mb-6">
      <span className={`material-symbols-outlined text-4xl ${iconClassName}`}>
        {icon}
      </span>
      <h3
        className="g-head text-[32px] uppercase border-b-4 pb-1"
        style={{ borderColor: accent }}
      >
        {title}
      </h3>
    </div>
  );
}

export default SectionHeading;
