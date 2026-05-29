//! Geodesic surface walking: move a point in a straight line across a triangle
//! mesh at constant speed, crossing shared edges by unfolding the direction
//! into the neighbor triangle, and reflecting off boundary edges (bounce).
//!
//! Pure functions, unit-tested below — no ECS or I/O.

use glam::Vec3;

/// Borrowed view of the mesh connectivity needed to walk the surface.
pub struct MeshRef<'a> {
    pub verts: &'a [Vec3],
    pub tris: &'a [[u32; 3]],
    /// `adj[t][k]` = neighbor across edge k of triangle t, or -1 if boundary.
    pub adj: &'a [[i32; 3]],
}

impl MeshRef<'_> {
    fn tri(&self, t: usize) -> (Vec3, Vec3, Vec3) {
        let f = self.tris[t];
        (
            self.verts[f[0] as usize],
            self.verts[f[1] as usize],
            self.verts[f[2] as usize],
        )
    }
}

fn normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    (b - a).cross(c - a).normalize_or_zero()
}

// How far past an edge to nudge toward the (new) triangle centroid, so the
// next iteration sees the point strictly inside and doesn't re-detect the
// edge it just crossed.
const NUDGE: f32 = 1e-3;
// Cap edge crossings per step to bound work and guard numerical corner cases.
const MAX_CROSSINGS: usize = 32;

/// Advance `pos` (on triangle `tri`) along unit `dir` for `distance`, staying
/// on the surface. Returns the new `(triangle, position, unit direction)`.
///
/// `dir` is reprojected into each triangle's plane as it goes; at a shared
/// edge it unfolds into the neighbor, and at a boundary edge it reflects.
pub fn advance(
    mesh: &MeshRef,
    mut tri: usize,
    mut pos: Vec3,
    mut dir: Vec3,
    distance: f32,
) -> (usize, Vec3, Vec3) {
    if !dir.is_finite() || dir.length_squared() < 1e-12 || distance <= 0.0 {
        return (tri, pos, dir);
    }

    let mut budget = distance;

    for _ in 0..MAX_CROSSINGS {
        if budget <= 1e-9 {
            break;
        }

        let (a, b, c) = mesh.tri(tri);
        let n = normal(a, b, c);
        if n.length_squared() < 1e-12 {
            break; // degenerate triangle
        }

        // Keep the direction tangent to this triangle.
        dir = dir - n * dir.dot(n);
        let dl = dir.length();
        if dl < 1e-9 {
            break;
        }
        dir /= dl;

        // Find the first edge the ray exits through.
        let verts = [a, b, c];
        let mut best_s = f32::INFINITY;
        let mut best_k = usize::MAX;
        for k in 0..3 {
            let va = verts[k];
            let vb = verts[(k + 1) % 3];
            let outward = (vb - va).cross(n).normalize_or_zero(); // in-plane, points out
            if outward.length_squared() < 1e-12 {
                continue;
            }
            let denom = dir.dot(outward);
            if denom <= 1e-9 {
                continue; // not heading out through this edge
            }
            let s = -(pos - va).dot(outward) / denom; // dist to edge line
            if s >= -1e-5 && s < best_s {
                best_s = s;
                best_k = k;
            }
        }

        if best_k == usize::MAX {
            // No outgoing edge (shouldn't happen for a point inside); just move.
            pos += dir * budget;
            break;
        }

        if best_s >= budget {
            pos += dir * budget; // exit is beyond our budget: finish inside
            break;
        }

        // Travel to the edge and spend that distance.
        let step = best_s.max(0.0);
        pos += dir * step;
        budget -= step;

        let va = verts[best_k];
        let vb = verts[(best_k + 1) % 3];
        let edge_dir = (vb - va).normalize_or_zero();
        let neighbor = mesh.adj[tri][best_k];

        if neighbor < 0 {
            // Boundary edge: reflect the direction about the edge line (bounce).
            let along = dir.dot(edge_dir);
            dir = (2.0 * along * edge_dir - dir).normalize_or_zero();
            let centroid = (a + b + c) / 3.0;
            pos += (centroid - pos) * NUDGE;
        } else {
            // Shared edge: unfold the direction into the neighbor's plane.
            let nt = neighbor as usize;
            let (na, nb, nc) = mesh.tri(nt);
            let nn = normal(na, nb, nc);

            let along = dir.dot(edge_dir);
            let perp_mag = (dir - along * edge_dir).length();

            // In-plane perpendicular of the neighbor, pointing into it.
            let mut into = nn.cross(edge_dir).normalize_or_zero();
            let centroid = (na + nb + nc) / 3.0;
            let mid = (va + vb) * 0.5;
            if (centroid - mid).dot(into) < 0.0 {
                into = -into;
            }

            dir = (along * edge_dir + perp_mag * into).normalize_or_zero();
            tri = nt;
            pos += (centroid - pos) * NUDGE;
        }

        if dir.length_squared() < 1e-12 {
            break;
        }
    }

    (tri, pos, dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unit square in the z=0 plane split into two triangles along the
    /// diagonal v0(0,0)-v2(1,1).
    fn flat_square() -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<[i32; 3]>) {
        let verts = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let tris = vec![[0, 1, 2], [0, 2, 3]];
        // shared edge v0-v2: tri0 edge k2 (v2->v0), tri1 edge k0 (v0->v2)
        let adj = vec![[-1, -1, 1], [0, -1, -1]];
        (verts, tris, adj)
    }

    fn coplanar(mesh: &MeshRef, tri: usize, p: Vec3) -> f32 {
        let (a, b, c) = mesh.tri(tri);
        let n = normal(a, b, c);
        (p - a).dot(n).abs()
    }

    fn in_unit_square(p: Vec3) -> bool {
        p.x >= -1e-3 && p.x <= 1.0 + 1e-3 && p.y >= -1e-3 && p.y <= 1.0 + 1e-3
    }

    #[test]
    fn bounces_off_boundary() {
        let (v, t, a) = flat_square();
        let mesh = MeshRef { verts: &v, tris: &t, adj: &a };
        // Start in tri0, head +x toward the right boundary edge (x=1).
        let (mut tri, mut pos, mut dir) = (0, Vec3::new(0.2, 0.1, 0.0), Vec3::X);
        let mut reversed = false;
        for _ in 0..50 {
            (tri, pos, dir) = advance(&mesh, tri, pos, dir, 0.1);
            assert!(in_unit_square(pos), "left the square: {pos:?}");
            assert!(pos.z.abs() < 1e-3, "left the plane: {pos:?}");
            if dir.x < 0.0 {
                reversed = true;
            }
        }
        assert!(reversed, "never bounced back from the +x wall");
    }

    #[test]
    fn crosses_internal_edge_onto_neighbor() {
        let (v, t, a) = flat_square();
        let mesh = MeshRef { verts: &v, tris: &t, adj: &a };
        // In tri0 (lower-right), head up-left across the diagonal into tri1.
        let (tri, pos, _dir) = advance(
            &mesh,
            0,
            Vec3::new(0.8, 0.2, 0.0),
            Vec3::new(-1.0, 1.0, 0.0).normalize(),
            0.6,
        );
        assert_eq!(tri, 1, "should have walked onto triangle 1");
        assert!(coplanar(&mesh, tri, pos) < 1e-3);
        assert!(in_unit_square(pos));
    }

    /// Two triangles sharing the y-axis edge, the second folded up 45°.
    fn tent() -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<[i32; 3]>) {
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let verts = vec![
            Vec3::new(0.0, 0.0, 0.0), // 0 ridge
            Vec3::new(0.0, 1.0, 0.0), // 1 ridge
            Vec3::new(1.0, 0.5, 0.0), // 2 flat side (+x, z=0)
            Vec3::new(-s, 0.5, s),    // 3 folded-up side
        ];
        let tris = vec![[0, 1, 2], [1, 0, 3]];
        // shared ridge edge v0-v1: tri0 edge k0 (v0->v1), tri1 edge k0 (v1->v0)
        let adj = vec![[1, -1, -1], [0, -1, -1]];
        (verts, tris, adj)
    }

    #[test]
    fn stays_on_surface_across_a_fold() {
        let (v, t, a) = tent();
        let mesh = MeshRef { verts: &v, tris: &t, adj: &a };
        // Start on the flat side, walk toward the ridge and over it.
        let (mut tri, mut pos, mut dir) = (0, Vec3::new(0.6, 0.5, 0.0), -Vec3::X);
        let mut crossed = false;
        for _ in 0..40 {
            (tri, pos, dir) = advance(&mesh, tri, pos, dir, 0.05);
            // Invariant: always coplanar with whatever triangle we're on.
            assert!(coplanar(&mesh, tri, pos) < 1e-3, "off-surface on tri {tri}: {pos:?}");
            if tri == 1 {
                crossed = true;
            }
        }
        assert!(crossed, "never crossed the ridge onto the folded triangle");
    }
}
