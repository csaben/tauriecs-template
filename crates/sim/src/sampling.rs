use glam::Vec3;
use rand::Rng;

use super::resources::MeshData;

/// Sample a point uniformly over the mesh surface, returning the chosen
/// triangle index and the point on it.
///
/// Two stages:
/// 1. Pick a triangle with probability proportional to its area (CDF + binary
///    search via `partition_point`).
/// 2. Pick a point uniformly inside that triangle using the standard
///    sqrt-warped barycentric coordinates. Naive barycentric `(u, v, 1-u-v)`
///    biases toward the centroid; the sqrt warp corrects that.
pub fn sample_surface(mesh: &MeshData, rng: &mut impl Rng) -> (usize, Vec3) {
    if mesh.triangles.is_empty() || mesh.total_area <= 0.0 {
        return (0, Vec3::ZERO);
    }

    let target = rng.gen::<f32>() * mesh.total_area;
    let tri = mesh
        .cum_areas
        .partition_point(|&cum| cum < target)
        .min(mesh.triangles.len() - 1);

    let [i0, i1, i2] = mesh.triangles[tri];
    let a = mesh.vertices[i0 as usize];
    let b = mesh.vertices[i1 as usize];
    let c = mesh.vertices[i2 as usize];

    let u: f32 = rng.gen();
    let v: f32 = rng.gen();
    let su = u.sqrt();
    let w0 = 1.0 - su;
    let w1 = su * (1.0 - v);
    let w2 = su * v;

    (tri, a * w0 + b * w1 + c * w2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::MeshData;
    use rand::SeedableRng;

    /// A single triangle in the XY plane: (0,0), (1,0), (0,1). Area = 0.5.
    fn unit_triangle() -> MeshData {
        let vertices = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        MeshData {
            vertices,
            triangles: vec![[0, 1, 2]],
            cum_areas: vec![0.5],
            total_area: 0.5,
            loaded: true,
            ..Default::default()
        }
    }

    #[test]
    fn samples_stay_inside_triangle() {
        let mesh = unit_triangle();
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        for _ in 0..10_000 {
            let (tri, p) = sample_surface(&mesh, &mut rng);
            assert_eq!(tri, 0);
            // Inside the triangle: x>=0, y>=0, x+y<=1, z==0.
            assert!(p.x >= -1e-6 && p.y >= -1e-6, "outside: {p:?}");
            assert!(p.x + p.y <= 1.0 + 1e-6, "outside: {p:?}");
            assert!(p.z.abs() < 1e-6, "off-plane: {p:?}");
        }
    }

    #[test]
    fn mean_approximates_uniform_centroid() {
        // Uniform sampling over this triangle has mean at the centroid (1/3, 1/3).
        let mesh = unit_triangle();
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        let n = 200_000;
        let mut sum = Vec3::ZERO;
        for _ in 0..n {
            sum += sample_surface(&mesh, &mut rng).1;
        }
        let mean = sum / n as f32;
        assert!((mean.x - 1.0 / 3.0).abs() < 0.01, "mean.x={}", mean.x);
        assert!((mean.y - 1.0 / 3.0).abs() < 0.01, "mean.y={}", mean.y);
    }

    #[test]
    fn empty_mesh_returns_origin() {
        let mesh = MeshData::default();
        let mut rng = rand::rngs::StdRng::seed_from_u64(1);
        assert_eq!(sample_surface(&mesh, &mut rng), (0, Vec3::ZERO));
    }
}
