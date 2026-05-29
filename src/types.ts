// Mirror of the Rust IPC contract (src-tauri/src/commands.rs).
// Keep these in sync with the `#[derive(Serialize)]` structs there
// (and with crates/sim/src/client.rs which now owns the canonical shapes).

/** Per-frame simulation state. Entity positions cross the IPC boundary every step. */
export interface Snapshot {
  tick: number;
  /** Entity world positions, [x, y, z]. Empty when no entities are spawned. */
  spheres: [number, number, number][];
  meshLoaded: boolean;
}

/** Mesh geometry, sent once per load so the webview can build a BufferGeometry. */
export interface MeshInfo {
  /** Flat vertex positions: [x0,y0,z0, x1,y1,z1, ...]. */
  vertices: number[];
  /** Triangle indices into `vertices` (3 per face). */
  indices: number[];
  /** Axis-aligned bounds: [min, max]. */
  bounds: [[number, number, number], [number, number, number]];
  triangleCount: number;
}
