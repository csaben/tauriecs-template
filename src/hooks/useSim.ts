import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { MeshInfo, Snapshot } from "../types";

// Typed wrappers around the Tauri commands. Tauri converts camelCase JS keys
// to the snake_case Rust parameter names automatically.

export const loadStl = (path: string) => invoke<MeshInfo>("load_stl", { path });

export const step = (dt: number) => invoke<Snapshot>("step", { dt });

export const reset = () => invoke<Snapshot>("reset");

export const setSpawnRate = (perSec: number) =>
  invoke<void>("set_spawn_rate", { perSec });

/** Surface speed in world units per second. */
export const setSpeed = (speed: number) => invoke<void>("set_speed", { speed });

/**
 * Server-side rasterized top-down PNG of the current sim state. Returns the
 * base64 PNG body — wrap in `data:image/png;base64,${value}` for an <img>.
 */
export const renderFrame = (width: number, height: number) =>
  invoke<string>("render", { width, height });

/** Open the native file picker filtered to STL files. Returns null if cancelled. */
export async function pickStlFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "STL mesh", extensions: ["stl"] }],
  });
  // With multiple:false the dialog returns a string path or null.
  return typeof selected === "string" ? selected : null;
}
