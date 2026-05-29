export type ViewMode = "3d" | "2d";

interface HudProps {
  meshLoaded: boolean;
  busy: boolean;
  paused: boolean;
  rate: number;
  speedPct: number;
  sphereCount: number;
  tick: number;
  triangleCount: number;
  viewMode: ViewMode;
  onLoad: () => void;
  onTogglePause: () => void;
  onReset: () => void;
  onRateChange: (perSec: number) => void;
  onSpeedChange: (pct: number) => void;
  onToggleView: () => void;
}

const panel: React.CSSProperties = {
  position: "absolute",
  top: 12,
  left: 12,
  display: "flex",
  flexDirection: "column",
  gap: 10,
  padding: "12px 14px",
  background: "rgba(20, 20, 26, 0.82)",
  border: "1px solid #33343d",
  borderRadius: 8,
  color: "#e6e6ea",
  fontSize: 13,
  minWidth: 200,
  userSelect: "none",
};

const button: React.CSSProperties = {
  padding: "6px 12px",
  background: "#2d2f3a",
  border: "1px solid #44464f",
  borderRadius: 6,
  color: "#e6e6ea",
  cursor: "pointer",
  fontSize: 13,
};

// Inline style helpers. Kept as constants / functions returning
// CSSProperties so each callsite is a single-brace `style={X}` — avoids
// the JSX double-brace inline-object pattern, which the template generator
// would otherwise mis-parse as a Liquid output tag.
const s = (o: React.CSSProperties): React.CSSProperties => o;

const TITLE_STYLE = s({ fontSize: 14 });
const ROW_STYLE = s({ display: "flex", gap: 8 });
const LABEL_COL_STYLE = s({ display: "flex", flexDirection: "column", gap: 4 });
const STATS_STYLE = s({ borderTop: "1px solid #33343d", paddingTop: 8, lineHeight: 1.6 });
const DIM_STYLE = s({ color: "#9a9ba6" });

const dimmed = (enabled: boolean): React.CSSProperties => ({
  ...button,
  opacity: enabled ? 1 : 0.5,
});
const flexButton = (enabled: boolean): React.CSSProperties => ({
  ...button,
  flex: 1,
  opacity: enabled ? 1 : 0.5,
});

export default function Hud({
  meshLoaded,
  busy,
  paused,
  rate,
  speedPct,
  sphereCount,
  tick,
  triangleCount,
  viewMode,
  onLoad,
  onTogglePause,
  onReset,
  onRateChange,
  onSpeedChange,
  onToggleView,
}: HudProps) {
  {% if include_demo == false %}// Demo opt-out at template generation time: these props are unused.
  void rate; void speedPct; void onRateChange; void onSpeedChange;{% endif %}
  return (
    <div style={panel}>
      <strong style={TITLE_STYLE}>{{project-name}}</strong>

      <button style={button} onClick={onLoad} disabled={busy}>
        {busy ? "Loading…" : meshLoaded ? "Load STL…" : "Load STL…"}
      </button>

      <button
        style={dimmed(meshLoaded)}
        onClick={onToggleView}
        disabled={!meshLoaded}
        title="Switch between r3f 3D view and tiny-skia top-down render"
      >
        View: {viewMode === "3d" ? "3D (three.js)" : "2D top-down (Rust)"}
      </button>

      <div style={ROW_STYLE}>
        <button
          style={flexButton(meshLoaded)}
          onClick={onTogglePause}
          disabled={!meshLoaded}
        >
          {paused ? "Resume" : "Pause"}
        </button>
        <button
          style={flexButton(meshLoaded)}
          onClick={onReset}
          disabled={!meshLoaded}
        >
          Reset
        </button>
      </div>
{% if include_demo %}
      <label style={LABEL_COL_STYLE}>
        <span>
          Spawn rate: {rate.toFixed(1)} / s
        </span>
        <input
          type="range"
          min={0}
          max={20}
          step={0.5}
          value={rate}
          onChange={(e) => onRateChange(parseFloat(e.target.value))}
        />
      </label>

      <label style={LABEL_COL_STYLE}>
        <span>Speed: {speedPct.toFixed(0)}% size / s</span>
        <input
          type="range"
          min={0}
          max={40}
          step={1}
          value={speedPct}
          onChange={(e) => onSpeedChange(parseFloat(e.target.value))}
        />
      </label>
{% endif %}
      <div style={STATS_STYLE}>
        <div>Entities: <strong>{sphereCount}</strong></div>
        <div style={DIM_STYLE}>Tick: {tick}</div>
        {meshLoaded && (
          <div style={DIM_STYLE}>Triangles: {triangleCount.toLocaleString()}</div>
        )}
      </div>
    </div>
  );
}
