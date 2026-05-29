use bevy_ecs::prelude::*;
use glam::Vec3;

/// World-space position of an entity.
#[derive(Component, Clone, Copy, Debug)]
pub struct Position(pub Vec3);

/// Marker for a spawned surface sphere (demo). Repurpose or replace with your
/// own marker components — the trait/HUD treat this generically as "agents."
#[derive(Component, Clone, Copy, Debug)]
pub struct Sphere;

/// Surface velocity (direction * speed), tangent to the sphere's current
/// triangle. Magnitude stays constant; only direction changes on crossings
/// and bounces.
#[derive(Component, Clone, Copy, Debug)]
pub struct Velocity(pub Vec3);

/// Index of the mesh triangle the sphere is currently walking on.
#[derive(Component, Clone, Copy, Debug)]
pub struct TriIndex(pub u32);
