//! In-process [`SimClient`] backed by a single [`SimState`] behind a `Mutex`.
//!
//! This is what the Tauri binary uses when no `SIM_REMOTE` is configured:
//! the same shape as a direct-mutex command surface, just behind the trait
//! so it can be swapped for an HTTP-backed implementation.

use std::sync::Mutex;

use crate::client::{MeshInfo, SimClient, Snapshot};
use crate::mesh::stl::load_stl_file;
use crate::SimState;

#[cfg(feature = "render")]
use crate::components::{Position, Sphere};
#[cfg(feature = "render")]
use crate::resources::MeshData;
#[cfg(feature = "render")]
use bevy_ecs::prelude::With;

pub struct LocalSim {
    state: Mutex<SimState>,
}

impl LocalSim {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(SimState::new()),
        }
    }
}

impl Default for LocalSim {
    fn default() -> Self {
        Self::new()
    }
}

impl SimClient for LocalSim {
    fn load_stl(&self, path: String) -> Result<MeshInfo, String> {
        let mesh = load_stl_file(&path)?;
        let info = MeshInfo::from_mesh(&mesh);
        let mut s = self.state.lock().map_err(|_| "sim lock poisoned")?;
        s.set_mesh(mesh);
        Ok(info)
    }

    fn step(&self, dt: f32) -> Result<Snapshot, String> {
        let mut s = self.state.lock().map_err(|_| "sim lock poisoned")?;
        s.step(dt);
        Ok(Snapshot {
            tick: s.tick(),
            mesh_loaded: s.mesh_loaded(),
            spheres: s.sphere_positions(),
        })
    }

    fn reset(&self) -> Result<Snapshot, String> {
        let mut s = self.state.lock().map_err(|_| "sim lock poisoned")?;
        s.reset();
        Ok(Snapshot {
            tick: s.tick(),
            mesh_loaded: s.mesh_loaded(),
            spheres: s.sphere_positions(),
        })
    }

    fn set_spawn_rate(&self, per_sec: f32) -> Result<(), String> {
        let mut s = self.state.lock().map_err(|_| "sim lock poisoned")?;
        s.set_spawn_rate(per_sec);
        Ok(())
    }

    fn set_speed(&self, speed: f32) -> Result<(), String> {
        let mut s = self.state.lock().map_err(|_| "sim lock poisoned")?;
        s.set_speed(speed);
        Ok(())
    }

    #[cfg(feature = "render")]
    fn render(&self, dims: (u32, u32)) -> Result<Vec<u8>, String> {
        let mut s = self.state.lock().map_err(|_| "sim lock poisoned")?;
        let (vertices, indices, bounds) = {
            let mesh = s.world.resource::<MeshData>();
            if !mesh.loaded {
                return Err("no mesh loaded".to_string());
            }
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
            let indices: Vec<u32> = mesh.triangles.iter().flatten().copied().collect();
            (vertices, indices, [min, max])
        };
        let entities: Vec<[f32; 3]> = {
            let mut q = s.world.query_filtered::<&Position, With<Sphere>>();
            q.iter(&s.world).map(|p| p.0.to_array()).collect()
        };
        sim_render::render_topdown(&vertices, &indices, bounds, &entities, dims)
    }

    #[cfg(not(feature = "render"))]
    fn render(&self, _dims: (u32, u32)) -> Result<Vec<u8>, String> {
        Err("sim built without `render` feature".to_string())
    }
}
