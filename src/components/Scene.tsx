import { useMemo, useRef } from "react";
import { Canvas, useFrame } from "@react-three/fiber";
import { Bounds, OrbitControls } from "@react-three/drei";
import Mesh from "./Mesh";{% if include_demo %}
import Spheres from "./Spheres";{% endif %}
import { step } from "../hooks/useSim";
import type { MeshInfo, Snapshot } from "../types";

// r3f camera props as a const. Inlining as a JSX double-brace would clash
// with the template generator's Liquid output syntax, so we hoist to a name.
const CAMERA_PROPS = {
  position: [3, 3, 3] as [number, number, number],
  near: 0.01,
  far: 10000,
};

interface SceneProps {
  mesh: MeshInfo | null;
  meshKey: number;
  spheres: [number, number, number][];
  paused: boolean;
  onSnapshot: (s: Snapshot) => void;
}

/**
 * Drives the sim from the render loop. Each frame (unless paused) it ships the
 * frame's dt to Rust and applies the returned snapshot. The inFlight guard
 * prevents IPC pileup if a step ever outlasts a frame.
 */
function SimDriver({
  paused,
  onSnapshot,
}: {
  paused: boolean;
  onSnapshot: (s: Snapshot) => void;
}) {
  const inFlight = useRef(false);
  useFrame((_, dt) => {
    if (paused || inFlight.current) return;
    inFlight.current = true;
    step(dt)
      .then(onSnapshot)
      .catch((e) => console.error("step failed:", e))
      .finally(() => {
        inFlight.current = false;
      });
  });
  return null;
}

export default function Scene({
  mesh,
  meshKey,
  spheres,
  paused,
  onSnapshot,
}: SceneProps) {
  {% if include_demo %}// Scale the spheres relative to the mesh so they read at any model size.
  const sphereRadius = useMemo(() => {
    if (!mesh) return 1;
    const [min, max] = mesh.bounds;
    const diag = Math.hypot(max[0] - min[0], max[1] - min[1], max[2] - min[2]);
    return Math.max(diag * 0.01, 1e-4);
  }, [mesh]);{% else %}// Demo-only `spheres` prop is ignored here; keep destructure for type stability.
  void spheres;{% endif %}

  return (
    <Canvas camera={CAMERA_PROPS}>
      <color attach="background" args={["#1a1a1f"]} />
      <ambientLight intensity={0.6} />
      <directionalLight position={[5, 10, 7]} intensity={1.2} />
      <directionalLight position={[-5, -3, -7]} intensity={0.4} />

      {mesh && (
        <Bounds key={meshKey} fit clip observe margin={1.3}>
          <Mesh mesh={mesh} />
        </Bounds>
      )}
{% if include_demo %}
      <Spheres positions={spheres} radius={sphereRadius} />
{% endif %}
      <SimDriver paused={paused} onSnapshot={onSnapshot} />
      <OrbitControls makeDefault dampingFactor={0.15} />
    </Canvas>
  );
}
