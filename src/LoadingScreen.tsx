import { useEffect, useState } from "react";
import logo from "./assets/studio_kyosei.png";
import "./LoadingScreen.css";

const TITLE = "studio kyosei";
const TYPE_SPEED_MS = 150; // delay between letters
const DISPLAY_MS = 3000; // total time the studio splash stays on screen

function LoadingScreen({ onComplete }: { onComplete: () => void }) {
  const [count, setCount] = useState(0); // letters revealed so far
  const [leaving, setLeaving] = useState(false);

  // Reveal one more letter on each tick (finishes well within DISPLAY_MS).
  useEffect(() => {
    if (count >= TITLE.length) return;
    const t = setTimeout(() => setCount((c) => c + 1), TYPE_SPEED_MS);
    return () => clearTimeout(t);
  }, [count]);

  // Hold the splash for a fixed 3s, then fade out and notify the parent.
  useEffect(() => {
    const t = setTimeout(() => setLeaving(true), DISPLAY_MS);
    return () => clearTimeout(t);
  }, []);

  return (
    <div
      className={`loading-screen${leaving ? " is-leaving" : ""}`}
      onTransitionEnd={() => leaving && onComplete()}
    >
      <img src={logo} alt="Studio Kyosei" className="loading-logo" />
      <div className="loading-title">
        {TITLE.slice(0, count)}
        <span className="loading-cursor" />
      </div>
    </div>
  );
}

export default LoadingScreen;
