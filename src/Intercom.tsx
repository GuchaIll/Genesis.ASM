import { useEffect, useRef, useState } from "react";
import "./Intercom.css";

const AVATAR_SRC =
  "https://lh3.googleusercontent.com/aida-public/AB6AXuCAJKFB-cA1fp0dI7-HEiVq1PAyLHrFVbLJ8CJN7t-i9_08An6QSkhcCZRinvmEn4HmsPqy69OgUIA8RNzoSkblGhG5QSVKCnA4HztQ2MYKdf6iGsaRiU5FCtKVP5wzhJ-R4PGCOb09JLH-pMt3r_8FTSiuvmhxCN8fYobn54pE2DqKlpm4nvHVonFHnp6H2Wkio3LuQIvl-WYwLvRwi1IcXfrjWFQWAzbRN7Sz3D1L8S7IGRVY5BRQfN6YqZPZs7gegpWsonSuscGM";

const MARGIN = 16;
const DEFAULT_W = 380;

type Tone = "system" | "live" | "dim" | "ok" | "user";
type Msg = { tone: Tone; text: string };

const INITIAL_LOG: Msg[] = [
  { tone: "system", text: "SYSTEM: Handshake established. Encryption layer 7 active." },
  { tone: "live", text: "LOGOS: 政府はインターネットを監視装置に変えた。" },
  {
    tone: "dim",
    text: "LOGOS: Around the world, governments have turned the internet into a surveillance machine.",
  },
  { tone: "ok", text: "LOGOS: Protect your privacy. Take back the net." },
];

function Intercom() {
  const [hidden, setHidden] = useState(false);
  const [collapsed, setCollapsed] = useState(false);
  const [glitch, setGlitch] = useState(false);
  const [pos, setPos] = useState(() => ({
    x: Math.max(MARGIN, window.innerWidth - DEFAULT_W - MARGIN),
    y: MARGIN,
  }));
  const [messages, setMessages] = useState<Msg[]>(INITIAL_LOG);
  const [input, setInput] = useState("");

  const winRef = useRef<HTMLDivElement>(null);
  const logEndRef = useRef<HTMLDivElement>(null);
  const drag = useRef<{ dx: number; dy: number } | null>(null);

  // Keep the latest message visible.
  useEffect(() => {
    logEndRef.current?.scrollIntoView({ block: "end" });
  }, [messages]);

  // Occasional title glitch, mirroring the original mockup's flavor.
  useEffect(() => {
    const id = setInterval(() => {
      if (Math.random() > 0.9) {
        setGlitch(true);
        setTimeout(() => setGlitch(false), 60);
      }
    }, 2000);
    return () => clearInterval(id);
  }, []);

  // --- Dragging via the header (pointer capture survives fast moves) ---
  function onPointerDown(e: React.PointerEvent) {
    const rect = winRef.current!.getBoundingClientRect();
    drag.current = { dx: e.clientX - rect.left, dy: e.clientY - rect.top };
    e.currentTarget.setPointerCapture(e.pointerId);
  }
  function onPointerMove(e: React.PointerEvent) {
    if (!drag.current) return;
    const w = winRef.current?.offsetWidth ?? DEFAULT_W;
    const h = winRef.current?.offsetHeight ?? 0;
    const x = Math.min(Math.max(0, e.clientX - drag.current.dx), window.innerWidth - w);
    const y = Math.min(Math.max(0, e.clientY - drag.current.dy), window.innerHeight - h);
    setPos({ x, y });
  }
  function onPointerUp(e: React.PointerEvent) {
    drag.current = null;
    e.currentTarget.releasePointerCapture(e.pointerId);
  }

  function submit() {
    const value = input.trim();
    if (!value) return;
    setMessages((m) => [...m, { tone: "user", text: value }]);
    setInput("");
    const op = value.split(" ")[0];
    setTimeout(() => {
      setMessages((m) => [
        ...m,
        { tone: "live", text: `ACK_CMD: Operation "${op}" registered.` },
      ]);
    }, 400);
  }

  if (hidden) {
    return (
      <button className="intercom-reopen" onClick={() => setHidden(false)}>
        ▣ INTERCOMM
      </button>
    );
  }

  const pristine = messages.length === INITIAL_LOG.length;

  return (
    <div
      ref={winRef}
      className={`intercom${collapsed ? " is-collapsed" : ""}`}
      style={{ left: pos.x, top: pos.y }}
    >
      <header
        className="intercom-header"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
      >
        <h1 className={`intercom-title${glitch ? " is-glitch" : ""}`}>
          INTERCOMM_V.1.0.2
        </h1>
        <div className="intercom-actions">
          <button
            type="button"
            className="intercom-btn"
            title={collapsed ? "Expand" : "Minimize"}
            onPointerDown={(e) => e.stopPropagation()}
            onClick={() => setCollapsed((c) => !c)}
          >
            <span className="material-symbols-outlined">
              {collapsed ? "open_in_full" : "minimize"}
            </span>
          </button>
          <button
            type="button"
            className="intercom-btn intercom-btn--close"
            title="Close"
            onPointerDown={(e) => e.stopPropagation()}
            onClick={() => setHidden(true)}
          >
            <span className="material-symbols-outlined">close</span>
          </button>
        </div>
      </header>

      {!collapsed && (
        <div className="intercom-body">
          <section className="intercom-cam">
            <img className="intercom-cam-img" src={AVATAR_SRC} alt="Operator Avatar" />
            <div className="dither-overlay" />
            <div className="intercom-cam-scanlines" />
            <div className="intercom-cam-crt" />
            <div className="scanner-bar" />
            <div className="intercom-cam-meta">
              <div className="intercom-badge">
                <span className="intercom-dot" />
                <span>LIVE_FEED</span>
              </div>
              <div className="intercom-op">OP: LOGOS_7</div>
            </div>
            <div className="intercom-cam-status">
              <div className="intercom-coords">
                <span>LAT: 35.6895</span>
                <span>LNG: 139.6917</span>
              </div>
              <span className="intercom-enc">ENCRYPTION: AES-256</span>
            </div>
          </section>

          <section className="intercom-log">
            {messages.map((m, i) => (
              <div className="intercom-msg" key={i}>
                <span className="intercom-caret">&gt;</span>
                <span className={`tone-${m.tone}`}>{m.text}</span>
              </div>
            ))}
            {pristine && (
              <div className="intercom-msg intercom-waiting">
                <span className="intercom-caret">&gt;</span>
                <span>Waiting for input...</span>
              </div>
            )}
            <div ref={logEndRef} />
          </section>

          <footer className="intercom-input-row">
            <span className="intercom-prompt">&gt;</span>
            <input
              className="intercom-input"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") submit();
              }}
              placeholder="ENTER_COMMAND"
              autoComplete="off"
              aria-label="Intercom command input"
            />
            <button className="intercom-execute" onClick={submit}>
              EXECUTE
            </button>
          </footer>
        </div>
      )}
    </div>
  );
}

export default Intercom;
