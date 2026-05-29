use bevy_ecs::prelude::*;
use glam::Vec3;

/// Time state for the current step. `dt` is overwritten each `step(dt)` call.
#[derive(Resource, Default)]
pub struct SimTime {
    pub dt: f32,
    pub elapsed: f32,
}

/// Monotonic step counter.
#[derive(Resource, Default)]
pub struct Tick(pub u64);

/// How fast entities spawn, plus a fractional accumulator so non-integer
/// rates spawn correctly across frames.
#[derive(Resource)]
pub struct SpawnConfig {
    pub per_sec: f32,
    pub accumulator: f32,
}

impl Default for SpawnConfig {
    fn default() -> Self {
        Self {
            per_sec: 1.0,
            accumulator: 0.0,
        }
    }
}

/// Constant surface speed for entities, in world units per second.
/// Set relative to mesh size when a mesh loads (see `SimState::set_mesh`).
#[derive(Resource, Default)]
pub struct MotionConfig {
    pub speed: f32,
}

/// The loaded mesh, prepared for area-weighted surface sampling and surface
/// walking.
///
/// `cum_areas` is the cumulative (prefix-sum) triangle area array, so a
/// uniform draw in `[0, total_area)` maps to a triangle via `partition_point`.
///
/// `adjacency[t][k]` is the triangle index sharing edge `k` of triangle `t`
/// (edge 0 = v0->v1, 1 = v1->v2, 2 = v2->v0), or `-1` for a boundary edge.
#[derive(Resource, Default)]
pub struct MeshData {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    pub cum_areas: Vec<f32>,
    pub total_area: f32,
    pub adjacency: Vec<[i32; 3]>,
    /// Bounding-box diagonal length, used to scale motion speed to the mesh.
    pub diag: f32,
    pub loaded: bool,
}
