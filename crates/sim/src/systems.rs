//! Demo systems: surface-spawning spheres that walk a triangle mesh.
//! Replace with your own systems — `tick_time` lives in `lib.rs` so the
//! schedule has a baseline system regardless of demo opt-out.

use std::f32::consts::TAU;

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::components::{Position, Sphere, TriIndex, Velocity};
use super::resources::{MeshData, MotionConfig, SimTime, SpawnConfig};
use super::sampling::sample_surface;
use super::walk::{advance, MeshRef};

/// Spawn spheres on the mesh surface based on the configured rate, each with a
/// random surface-tangent heading at the configured speed.
///
/// The accumulator carries the fractional remainder so that, e.g., 1.5/s
/// spawns one sphere most frames and two occasionally, averaging correctly.
pub fn spawn_sphere(
    mut commands: Commands,
    time: Res<SimTime>,
    mesh: Res<MeshData>,
    motion: Res<MotionConfig>,
    mut cfg: ResMut<SpawnConfig>,
) {
    if !mesh.loaded || cfg.per_sec <= 0.0 {
        return;
    }

    cfg.accumulator += time.dt * cfg.per_sec;

    // Cap per-step spawns so a long pause (huge dt) can't spawn thousands at once.
    let mut budget = 256;
    let mut rng = rand::thread_rng();
    while cfg.accumulator >= 1.0 && budget > 0 {
        cfg.accumulator -= 1.0;
        budget -= 1;

        let (tri, pos) = sample_surface(&mesh, &mut rng);
        let vel = random_tangent(&mesh, tri, motion.speed, &mut rng);
        commands.spawn((Sphere, Position(pos), Velocity(vel), TriIndex(tri as u32)));
    }
}

/// Walk every sphere along the mesh surface for this step's dt, unfolding
/// across shared edges and bouncing off boundary edges.
pub fn move_spheres(
    time: Res<SimTime>,
    mesh: Res<MeshData>,
    motion: Res<MotionConfig>,
    mut q: Query<(&mut Position, &mut Velocity, &mut TriIndex), With<Sphere>>,
) {
    if !mesh.loaded || time.dt <= 0.0 || motion.speed <= 0.0 {
        return;
    }

    let mref = MeshRef {
        verts: &mesh.vertices,
        tris: &mesh.triangles,
        adj: &mesh.adjacency,
    };
    let distance = motion.speed * time.dt;

    for (mut pos, mut vel, mut tri) in q.iter_mut() {
        let dir = vel.0.normalize_or_zero();
        if dir == Vec3::ZERO {
            continue;
        }
        let (nt, np, nd) = advance(&mref, tri.0 as usize, pos.0, dir, distance);
        pos.0 = np;
        tri.0 = nt as u32;
        vel.0 = nd * motion.speed; // constant speed, new heading
    }
}

/// A random unit-ish velocity tangent to triangle `tri`, scaled to `speed`.
fn random_tangent(mesh: &MeshData, tri: usize, speed: f32, rng: &mut impl rand::Rng) -> Vec3 {
    let [i0, i1, i2] = mesh.triangles[tri];
    let a = mesh.vertices[i0 as usize];
    let b = mesh.vertices[i1 as usize];
    let c = mesh.vertices[i2 as usize];
    let n = (b - a).cross(c - a).normalize_or_zero();

    // Tangent basis in the triangle plane.
    let mut t1 = (b - a).normalize_or_zero();
    if t1 == Vec3::ZERO {
        t1 = Vec3::X;
    }
    let t2 = n.cross(t1).normalize_or_zero();

    let angle = rng.gen::<f32>() * TAU;
    let dir = (t1 * angle.cos() + t2 * angle.sin()).normalize_or_zero();
    dir * speed
}
