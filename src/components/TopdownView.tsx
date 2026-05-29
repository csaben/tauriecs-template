import { useEffect, useRef, useState } from "react";
import { renderFrame } from "../hooks/useSim";

interface Props {
  /** When false, polling stops (so the toggle hidden case is free). */
  active: boolean;
  /** Square pixel size of the rasterized image. 256 reads well, scales cheap. */
  size?: number;
  /** Polls per second. 8 Hz is plenty for a top-down overview. */
  fps?: number;
}

// Inline styles extracted to consts so JSX uses single-brace `style={X}`.
// The JSX double-brace inline-object pattern would otherwise clash with
// the template generator's Liquid output syntax.
const OVERLAY_STYLE: React.CSSProperties = {
  position: "absolute",
  inset: 0,
  display: "grid",
  placeItems: "center",
  background: "#1a1a1f",
};

const IMG_STYLE: React.CSSProperties = {
  imageRendering: "pixelated",
  width: "min(80vmin, 720px)",
  height: "min(80vmin, 720px)",
  border: "1px solid #33343d",
  borderRadius: 6,
};

const ERROR_STYLE: React.CSSProperties = {
  color: "#f08080",
  maxWidth: 420,
  padding: 16,
  textAlign: "center",
  fontFamily: "monospace",
  fontSize: 12,
};

const WAITING_STYLE: React.CSSProperties = { color: "#9a9ba6" };

/**
 * Polls the Rust `render` command on an interval and shows the result. The
 * canvas (3D view) keeps running underneath — we just cover it with this
 * 2D overlay when the user toggles. The reason we don't render at 60 Hz is
 * that PNG-encoded frames cross Tauri IPC base64'd; 8 Hz is the right
 * fidelity/cost trade for an overview map.
 */
export default function TopdownView({ active, size = 256, fps = 8 }: Props) {
  const [dataUrl, setDataUrl] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Guard so a slow render doesn't pile up interval calls.
  const inFlight = useRef(false);

  useEffect(() => {
    if (!active) return;
    let cancelled = false;
    const tick = async () => {
      if (inFlight.current) return;
      inFlight.current = true;
      try {
        const b64 = await renderFrame(size, size);
        if (cancelled) return;
        setDataUrl(`data:image/png;base64,${b64}`);
        setError(null);
      } catch (e) {
        if (cancelled) return;
        setError(String(e));
      } finally {
        inFlight.current = false;
      }
    };
    void tick();
    const id = window.setInterval(tick, Math.max(1, Math.round(1000 / fps)));
    return () => {
      cancelled = true;
      window.clearInterval(id);
    };
  }, [active, size, fps]);

  if (!active) return null;

  return (
    <div style={OVERLAY_STYLE}>
      {dataUrl ? (
        <img
          src={dataUrl}
          width={size}
          height={size}
          style={IMG_STYLE}
          alt="Top-down view of the sim"
        />
      ) : error ? (
        <div style={ERROR_STYLE}>render failed: {error}</div>
      ) : (
        <div style={WAITING_STYLE}>waiting for first frame…</div>
      )}
    </div>
  );
}
