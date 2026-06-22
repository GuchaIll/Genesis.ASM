import { useEffect, useRef, useState } from "react";

/**
 * Drag-to-rotate 3D "schematic" — a CSS-3D cuboid that idly auto-spins and can
 * be grabbed to rotate. This is a dependency-free stand-in for the original
 * Three.js WebGL flipbook, keeping the same "DRAG TO ROTATE" interaction
 * without pulling a renderer into the bundle.
 */
function HardwareFlipbook() {
  const [rot, setRot] = useState({ x: -12, y: 18 });
  const [dragging, setDragging] = useState(false);
  // Refs so the rAF loop / pointer handlers read live values without re-binding.
  const rotRef = useRef(rot);
  const draggingRef = useRef(false);
  const last = useRef({ x: 0, y: 0 });

  rotRef.current = rot;

  // Idle auto-spin (paused while dragging), mirroring the original animate().
  useEffect(() => {
    let frame = 0;
    const tick = () => {
      if (!draggingRef.current) {
        setRot((r) => ({ ...r, y: r.y + 0.25 }));
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, []);

  function onPointerDown(e: React.PointerEvent) {
    setDragging(true);
    draggingRef.current = true;
    last.current = { x: e.clientX, y: e.clientY };
    e.currentTarget.setPointerCapture(e.pointerId);
  }

  function onPointerMove(e: React.PointerEvent) {
    if (!draggingRef.current) return;
    const dx = e.clientX - last.current.x;
    const dy = e.clientY - last.current.y;
    last.current = { x: e.clientX, y: e.clientY };
    setRot((r) => ({
      x: Math.max(-80, Math.min(80, r.x - dy * 0.5)),
      y: r.y + dx * 0.5,
    }));
  }

  function endDrag() {
    setDragging(false);
    draggingRef.current = false;
  }

  return (
    <div className="flipbook-scene w-full h-full flex items-center justify-center">
      <div
        className={`flipbook-book ${dragging ? "is-dragging" : "cursor-grab"}`}
        style={{ transform: `rotateX(${rot.x}deg) rotateY(${rot.y}deg)` }}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
      >
        <div className="flipbook-face flipbook-front" />
        <div className="flipbook-face flipbook-back" />
        <div className="flipbook-face flipbook-spine flipbook-left" />
        <div className="flipbook-face flipbook-spine flipbook-right" />
        <div className="flipbook-face flipbook-spine flipbook-top" />
        <div className="flipbook-face flipbook-spine flipbook-bottom" />
      </div>
    </div>
  );
}

export default HardwareFlipbook;
