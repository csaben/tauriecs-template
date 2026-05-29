//! Headless `bevy_ecs` simulation for {{project-name}}.
//!
//! This crate has no dependency on Tauri — it's the pure sim, consumed by
//! the `src-tauri` binary{% if include_remote %} and the `sim-py` adapter{% endif %}.

pub mod client;
pub mod components;
pub mod local;
pub mod mesh;
pub mod resources;{% if include_demo %}
pub mod sampling;
pub mod systems;
pub mod walk;{% endif %}

use bevy_ecs::prelude::*;
use bevy_ecs::schedule::Schedule;

use components::{Position, Sphere};
use resources::{MeshData, MotionConfig, SimTime, SpawnConfig, Tick};{% if include_demo %}
use systems::{move_spheres, spawn_sphere};{% endif %}

#[cfg(feature = "render")]
pub use sim_render;

/// Default surface speed as a fraction of the mesh's bounding diagonal per
/// second. Keeps motion readable regardless of model scale.
const DEFAULT_SPEED_FRAC: f32 = 0.08;

/// Owns the headless bevy_ecs world and the per-step schedule.
///
/// Held behind a `Mutex` in `LocalSim`; commands lock it, mutate, and read
/// back. `World + Schedule` are `Send` because every stored type is.
pub struct SimState {
    pub world: World,
    pub schedule: Schedule,
}

impl SimState {
    pub fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(SimTime::default());
        world.insert_resource(Tick::default());
        world.insert_resource(SpawnConfig::default());
        world.insert_resource(MotionConfig::default());
        world.insert_resource(MeshData::default());

        let mut schedule = Schedule::default();
        schedule.add_systems(tick_time);{% if include_demo %}
        // Demo schedule: walk existing spheres, then spawn new ones so freshly
        // spawned spheres don't also move on their first step. Replace this
        // with your own systems.
        schedule.add_systems((move_spheres, spawn_sphere).chain());{% endif %}

        Self { world, schedule }
    }

    /// Run one simulation step with the given delta time (seconds).
    pub fn step(&mut self, dt: f32) {
        // Guard against NaN / negative / absurd dt coming from the render loop.
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        self.world.resource_mut::<SimTime>().dt = dt;
        self.schedule.run(&mut self.world);
    }

    /// Replace the loaded mesh and clear any existing entities. Resets the
    /// surface speed to a fraction of the new mesh's size.
    pub fn set_mesh(&mut self, mesh: MeshData) {
        let diag = mesh.diag;
        *self.world.resource_mut::<MeshData>() = mesh;
        self.world.resource_mut::<MotionConfig>().speed = diag * DEFAULT_SPEED_FRAC;
        self.reset();
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.world.resource_mut::<MotionConfig>().speed = speed.max(0.0);
    }

    /// Drop all spheres and zero timers, keeping the loaded mesh.
    pub fn reset(&mut self) {
        let entities: Vec<Entity> = {
            let mut q = self.world.query_filtered::<Entity, With<Sphere>>();
            q.iter(&self.world).collect()
        };
        for e in entities {
            self.world.despawn(e);
        }
        self.world.resource_mut::<SpawnConfig>().accumulator = 0.0;
        let mut time = self.world.resource_mut::<SimTime>();
        time.elapsed = 0.0;
        time.dt = 0.0;
        self.world.resource_mut::<Tick>().0 = 0;
    }

    pub fn tick(&self) -> u64 {
        self.world.resource::<Tick>().0
    }

    pub fn mesh_loaded(&self) -> bool {
        self.world.resource::<MeshData>().loaded
    }

    /// Collect current sphere positions for a snapshot. Empty unless the demo
    /// systems (or your own) are spawning `Sphere`-tagged entities.
    pub fn sphere_positions(&mut self) -> Vec<[f32; 3]> {
        let mut q = self.world.query_filtered::<&Position, With<Sphere>>();
        q.iter(&self.world).map(|p| p.0.to_array()).collect()
    }

    pub fn set_spawn_rate(&mut self, per_sec: f32) {
        self.world.resource_mut::<SpawnConfig>().per_sec = per_sec.max(0.0);
    }
}

/// Advance time bookkeeping for this step. Always present so the schedule
/// has at least one system regardless of demo opt-out.
pub fn tick_time(mut time: ResMut<SimTime>, mut tick: ResMut<Tick>) {
    time.elapsed += time.dt;
    tick.0 += 1;
}

impl Default for SimState {
    fn default() -> Self {
        Self::new()
    }
}
