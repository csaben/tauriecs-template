import { useCallback, useEffect, useRef, useState } from "react";
import Scene from "./components/Scene";
import Hud from "./components/Hud";
import type { ViewMode } from "./components/Hud";
import TopdownView from "./components/TopdownView";
import { loadStl, pickStlFile, reset, setSpawnRate, setSpeed } from "./hooks/useSim";
import type { MeshInfo, Snapshot } from "./types";

const EMPTY_SNAPSHOT: Snapshot = { tick: 0, spheres: [], meshLoaded: false };

// Dev convenience: auto-load this mesh on startup so the app opens to
// something. Set to a real path on your machine for a faster inner loop.
const DEFAULT_STL: string | null = null;

/** Bounding-box diagonal in world units — used to scale speed to mesh size. */
function meshDiagonal(info: MeshInfo): number {
  const [min, max] = info.bounds;
  return Math.hypot(max[0] - min[0], max[1] - min[1], max[2] - min[2]);
}

export default function App() {
  const [mesh, setMesh] = useState<MeshInfo | null>(null);
  // Bumped on each load so <Bounds> in the Scene re-frames the camera.
  const [meshKey, setMeshKey] = useState(0);
  const [snapshot, setSnapshot] = useState<Snapshot>(EMPTY_SNAPSHOT);
  const [paused, setPaused] = useState(false);
  const [rate, setRate] = useState(1);
  // Speed as a percent of mesh size / sec (matches the backend's 8% default).
  const [speedPct, setSpeedPct] = useState(8);
  const speedPctRef = useRef(8);
  const [busy, setBusy] = useState(false);
  const [viewMode, setViewMode] = useState<ViewMode>("3d");

  const loadPath = useCallback(async (path: string, quiet = false) => {
    setBusy(true);
    try {
      const info = await loadStl(path);
      setMesh(info);
      setMeshKey((k) => k + 1);
      // Keep backend speed in sync with the slider for the new mesh's scale.
      void setSpeed((speedPctRef.current / 100) * meshDiagonal(info));
      // Loading resets the sim (drops entities, keeps mesh).
      setSnapshot({ tick: 0, spheres: [], meshLoaded: true });
    } catch (e) {
      console.error("load_stl failed:", e);
      if (!quiet) alert(`Failed to load STL:\n${e}`);
    } finally {
      setBusy(false);
    }
  }, []);

  // Attempt the default mesh once on mount (StrictMode double-invoke guarded).
  const autoLoaded = useRef(false);
  useEffect(() => {
    if (autoLoaded.current || !DEFAULT_STL) return;
    autoLoaded.current = true;
    void loadPath(DEFAULT_STL, true);
  }, [loadPath]);

  const handleLoad = useCallback(async () => {
    const path = await pickStlFile();
    if (!path) return;
    await loadPath(path);
  }, [loadPath]);

  const handleReset = useCallback(async () => {
    const snap = await reset();
    setSnapshot(snap);
  }, []);

  const handleRate = useCallback((perSec: number) => {
    setRate(perSec);
    void setSpawnRate(perSec);
  }, []);

  const handleSpeed = useCallback(
    (pct: number) => {
      setSpeedPct(pct);
      speedPctRef.current = pct;
      if (mesh) void setSpeed((pct / 100) * meshDiagonal(mesh));
    },
    [mesh]
  );

  return (
    <div className="app">
      <div className="canvas-wrap">
        {/* Scene stays mounted in both modes so the step loop keeps driving
            the sim — the 2D overlay just covers the canvas when active. */}
        <Scene
          mesh={mesh}
          meshKey={meshKey}
          spheres={snapshot.spheres}
          paused={paused || !mesh}
          onSnapshot={setSnapshot}
        />
        <TopdownView active={viewMode === "2d" && !!mesh} />
      </div>
      <Hud
        meshLoaded={!!mesh}
        busy={busy}
        paused={paused}
        rate={rate}
        speedPct={speedPct}
        sphereCount={snapshot.spheres.length}
        tick={snapshot.tick}
        triangleCount={mesh?.triangleCount ?? 0}
        viewMode={viewMode}
        onLoad={handleLoad}
        onTogglePause={() => setPaused((p) => !p)}
        onReset={handleReset}
        onRateChange={handleRate}
        onSpeedChange={handleSpeed}
        onToggleView={() => setViewMode((m) => (m === "3d" ? "2d" : "3d"))}
      />
    </div>
  );
}
