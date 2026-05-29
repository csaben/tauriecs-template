//! Tauri command handlers. They never touch sim state directly — every
//! call goes through the [`SimClient`] trait, which is either a
//! [`sim::local::LocalSim`] (standalone){% if include_remote %} or [`crate::remote::RemoteSim`]
//! (attached to a sim-py-backed server){% endif %}. See `main.rs` for the choice.

use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tauri::State;

use sim::client::{MeshInfo, SimClient, Snapshot};

pub type DynSim = Arc<dyn SimClient + Send + Sync + 'static>;

#[tauri::command]
pub fn load_stl(path: String, sim: State<'_, DynSim>) -> Result<MeshInfo, String> {
    sim.load_stl(path)
}

#[tauri::command]
pub fn step(dt: f32, sim: State<'_, DynSim>) -> Result<Snapshot, String> {
    sim.step(dt)
}

#[tauri::command]
pub fn reset(sim: State<'_, DynSim>) -> Result<Snapshot, String> {
    sim.reset()
}

#[tauri::command]
pub fn set_spawn_rate(per_sec: f32, sim: State<'_, DynSim>) -> Result<(), String> {
    sim.set_spawn_rate(per_sec)
}

#[tauri::command]
pub fn set_speed(speed: f32, sim: State<'_, DynSim>) -> Result<(), String> {
    sim.set_speed(speed)
}

/// PNG of the current top-down view, base64-encoded so JS can drop it
/// straight into a `data:image/png;base64,` URL without binary IPC fuss.
/// PNGs at the 256-ish sizes the 2D toggle uses are small enough that the
/// base64 overhead is irrelevant; if the toggle ever needs to scale up,
/// switch to `tauri::ipc::Response` with raw bytes.
#[tauri::command]
pub fn render(width: u32, height: u32, sim: State<'_, DynSim>) -> Result<String, String> {
    let bytes = sim.render((width, height))?;
    Ok(B64.encode(bytes))
}
