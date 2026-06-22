import { useState } from "react";
import MenuButton from "./components/MenuButton";
import "./MainMenu.css";

const BG_SRC =
  "https://lh3.googleusercontent.com/aida-public/AB6AXuD6ka3KGdZhQrBeLARiJFkQIFoxu-Xdd9H6WHKbtY-Z5qrS26rwe3Uk-2IaBBK9jYNsS6Jjgn8Z984d8ihrlll8MX7GYd7IrBwFY-1EmQOs7DhP1KWF8CtzW0iH4Pvzu8zsCldLsaAblpZ86x6it4iSEDbPMT9J8wjzu89jkP8cFFmfnvXTvVoWKvIn2CTvJm202qjitauFbyezxA0o5DG86fkBgy0rRzuGae2aN8C-4mzoac5SeeifL3gIeZvyMESsHJJIjtfNABNb";

type MenuAction = "init" | "noop" | "quit";

const MENU_ITEMS: { label: string; action: MenuAction }[] = [
  { label: "[ NEW_INIT ]", action: "init" },
  { label: "[ LOAD_BUFFER ]", action: "noop" },
  { label: "[ SYNC_PARAMS ]", action: "noop" },
  { label: "[ TERMINATE ]", action: "quit" },
];

// Close the Tauri window to quit the app. In the web build (no Tauri runtime)
// the dynamic import / IPC call fails harmlessly, so there is nothing to quit.
async function quitApplication() {
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().close();
  } catch {
    /* no Tauri runtime — ignore */
  }
}

const LOG_LINES = [
  "[ 14:02:11 ] INITIALIZING CORE PROTOCOLS...",
  "[ 14:02:12 ] HANDSHAKE SUCCESSFUL WITH SATELLITE_LINK_01",
  "[ 14:02:15 ] CALIBRATING ION DRIVE THRUSTERS...",
  "[ 14:02:18 ] POWER CYCLE COMPLETE. ALL SYSTEMS NOMINAL.",
  "[ 14:02:22 ] CACHE FLUSHED: 14KB JUNK DATA REMOVED.",
  "[ 14:02:25 ] TEMPERATURE STABILIZED AT 32.4°C.",
  "[ 14:02:28 ] SCANNING SECTOR 7G FOR ANOMALIES...",
  "[ 14:02:30 ] NO THREATS DETECTED IN IMMEDIATE PROXIMITY.",
  "[ 14:02:35 ] OPTIMIZED SCHEDULING ALGORITHM ACTIVE.",
  "[ 14:02:41 ] ESTABLISHING SECURE CONNECTION TUNNEL...",
  "[ 14:02:44 ] ENCRYPTION LAYER 4 ENGAGED.",
  "[ 14:02:50 ] WAITING FOR OPERATOR INPUT...",
];

function MainMenu({ onEnter }: { onEnter: () => void }) {
  const [active, setActive] = useState(0);
  const [glitching, setGlitching] = useState(false);

  function select(index: number) {
    setActive(index);
    const { action } = MENU_ITEMS[index];

    if (action === "init") {
      // Brief invert glitch on selection, then hand off to the monitor screen.
      setGlitching(true);
      setTimeout(() => {
        setGlitching(false);
        onEnter();
      }, 140);
    } else if (action === "quit") {
      quitApplication();
    }
    // "noop" actions (LOAD_BUFFER / SYNC_PARAMS) do nothing for now.
  }

  return (
    <div className={`menu-screen${glitching ? " is-glitching" : ""}`}>
      {/* Darkened background */}
      <img className="menu-bg" src={BG_SRC} alt="" aria-hidden="true" />

      {/* CRT & atmospheric overlays */}
      <div className="menu-fisheye" />
      <div className="menu-scan-bar" />
      <div className="menu-crt-overlay" />
      <div className="menu-stardust" />

      {/* Content */}
      <main className="relative z-[120] p-margin h-screen overflow-y-auto">
        <div className="grid grid-cols-12 gap-12 h-full max-w-7xl mx-auto items-start pt-12">
          {/* Left: Menu panel */}
          <div className="col-span-4 flex flex-col gap-12">
            <div className="flex flex-col gap-2">
              <h1 className="font-headline-lg text-[24px] uppercase text-primary-fixed tracking-[0.2em] menu-pixel-text menu-flicker">
                genesis.asm
              </h1>
              <span className="font-code-sm text-code-sm text-secondary-fixed opacity-40">
                SYSTEM INTERFACE // V2.1.0-STABLE
              </span>
            </div>

            <nav className="flex flex-col gap-3">
              {MENU_ITEMS.map((item, i) => (
                <MenuButton
                  key={item.label}
                  label={item.label}
                  active={i === active}
                  onClick={() => select(i)}
                />
              ))}
            </nav>
          </div>

          {/* Right: Streaming logs */}
          <div className="col-span-8 flex flex-col gap-4 overflow-hidden">
            <div className="flex flex-col gap-2 font-code-sm text-code-sm text-on-surface-variant/40 leading-relaxed">
              {LOG_LINES.map((line) => (
                <div key={line}>{line}</div>
              ))}
              <div className="animate-pulse text-on-surface-variant/60">
                [ 14:02:55 ] LISTENING FOR NEW_INIT COMMAND_
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>
  );
}

export default MainMenu;
