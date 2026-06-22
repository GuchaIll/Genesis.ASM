/**
 * A single genesis.asm menu entry.
 *
 * Hover behaviour: the button slightly enlarges, shifts 10px to the right and
 * fills with a half-transparent gray — no white outline anywhere.
 */
function MenuButton({
  label,
  active,
  onClick,
}: {
  label: string;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`group flex items-center justify-between w-full px-6 py-4 transition-all duration-150 active:scale-95 focus:outline-none border-none hover:translate-x-[10px] hover:scale-105 hover:bg-gray-500/50 ${
        active ? "bg-gray-500/40 text-on-surface" : "bg-white/5 text-on-surface/80"
      }`}
    >
      <span className="font-code-sm text-[11px] uppercase font-bold tracking-[0.15em]">
        {label}
      </span>
      <span className="material-symbols-outlined text-[18px] opacity-40 group-hover:opacity-100">
        chevron_right
      </span>
    </button>
  );
}

export default MenuButton;
