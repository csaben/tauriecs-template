//! Wire contract shared by every consumer of the sim.
//!
//! `SimClient` is the trait every adapter implements: the in-process
//! [`crate::local::LocalSim`] (used by the Tauri binary when no remote is
//! configured){% if include_remote %} and out-of-process clients like a Tauri-side HTTP client
//! pointed at a Python-owned sim{% endif %}.
//!
//! `MeshInfo` and `Snapshot` are `Serialize + Deserialize` with camelCase
//! field names because the same JSON shape crosses the Tauri IPC boundary
//! (Rust -> webview JS){% if include_remote %} AND the HTTP wire (Rust client <-> Python server){% endif %}.
//! Keep them in sync with `src/types.ts` on the frontend.

use serde::{Deserialize, Serialize};

use crate::resources::MeshData;

/// The single surface every sim host exposes. Object-safe: held as
/// `Arc<dyn SimClient + Send + Sync>` by the Tauri binary so the backend
/// (local vs remote) can be chosen at startup.
pub trait SimClient: Send + Sync {
    fn load_stl(&self, path: String) -> Result<MeshInfo, String>;
    fn step(&self, dt: f32) -> Result<Snapshot, String>;
    fn reset(&self) -> Result<Snapshot, String>;
    fn set_spawn_rate(&self, per_sec: f32) -> Result<(), String>;
    fn set_speed(&self, speed: f32) -> Result<(), String>;
    /// Top-down PNG of the current state. v1 is a fixed orthographic top-down
    /// view; a `Camera` parameter will replace `dims`-only once a second
    /// projection lands.
    fn render(&self, dims: (u32, u32)) -> Result<Vec<u8>, String>;
}

/// Per-step state sent to whoever is driving the loop. Entity positions
/// cross the wire every step; the frontend rebuilds the InstancedMesh from
/// them.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub tick: u64,
    pub mesh_loaded: bool,
    pub spheres: Vec<[f32; 3]>,
}

/// Mesh geometry sent once per load so the consumer can build a
/// `BufferGeometry` (webview) or render offscreen (Python).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MeshInfo {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
    pub bounds: [[f32; 3]; 2],
    pub triangle_count: usize,
}

impl MeshInfo {
    pub fn from_mesh(mesh: &MeshData) -> Self {
        let mut vertices = Vec::with_capacity(mesh.vertices.len() * 3);
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for v in &mesh.vertices {
            let a = v.to_array();
            for i in 0..3 {
                vertices.push(a[i]);
                min[i] = min[i].min(a[i]);
                max[i] = max[i].max(a[i]);
            }
        }
        if mesh.vertices.is_empty() {
            min = [0.0; 3];
            max = [0.0; 3];
        }
        let indices = mesh.triangles.iter().flatten().copied().collect();
        Self {
            vertices,
            indices,
            bounds: [min, max],
            triangle_count: mesh.triangles.len(),
        }
    }
}
