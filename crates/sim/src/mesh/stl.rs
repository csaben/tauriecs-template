use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;

use glam::Vec3;

use crate::resources::MeshData;

/// Parse an STL file (ASCII or binary — `stl_io` detects which) into a
/// `MeshData` ready for surface sampling and frontend rendering.
///
/// Also precomputes the cumulative triangle-area array used for
/// area-weighted sampling.
pub fn load_stl_file(path: &str) -> Result<MeshData, String> {
    let file = File::open(path).map_err(|e| format!("open {path}: {e}"))?;
    let mut reader = BufReader::new(file);
    let mesh = stl_io::read_stl(&mut reader).map_err(|e| format!("parse STL: {e}"))?;

    let vertices: Vec<Vec3> = mesh
        .vertices
        .iter()
        .map(|v| Vec3::new(v[0], v[1], v[2]))
        .collect();

    let triangles: Vec<[u32; 3]> = mesh
        .faces
        .iter()
        .map(|f| {
            [
                f.vertices[0] as u32,
                f.vertices[1] as u32,
                f.vertices[2] as u32,
            ]
        })
        .collect();

    let mut cum_areas = Vec::with_capacity(triangles.len());
    let mut total_area = 0.0f32;
    for t in &triangles {
        let a = vertices[t[0] as usize];
        let b = vertices[t[1] as usize];
        let c = vertices[t[2] as usize];
        let area = (b - a).cross(c - a).length() * 0.5;
        total_area += area;
        cum_areas.push(total_area);
    }

    if triangles.is_empty() {
        return Err("STL contains no triangles".into());
    }

    let adjacency = build_adjacency(&triangles);
    let diag = bounds_diagonal(&vertices);

    Ok(MeshData {
        vertices,
        triangles,
        cum_areas,
        total_area,
        adjacency,
        diag,
        loaded: true,
    })
}

/// For each triangle edge, find the triangle sharing it (or -1 for a boundary).
/// Edge k of a triangle is (v[k] -> v[(k+1)%3]).
fn build_adjacency(triangles: &[[u32; 3]]) -> Vec<[i32; 3]> {
    // undirected edge (min,max) -> the (triangle, edge-index) pairs touching it
    let mut edges: HashMap<(u32, u32), Vec<(usize, usize)>> = HashMap::new();
    for (t, tri) in triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            let key = if a < b { (a, b) } else { (b, a) };
            edges.entry(key).or_default().push((t, k));
        }
    }

    let mut adjacency = vec![[-1i32; 3]; triangles.len()];
    for refs in edges.values() {
        // Exactly two triangles share a manifold edge; others stay boundary (-1).
        if refs.len() == 2 {
            let (t0, k0) = refs[0];
            let (t1, k1) = refs[1];
            adjacency[t0][k0] = t1 as i32;
            adjacency[t1][k1] = t0 as i32;
        }
    }
    adjacency
}

fn bounds_diagonal(vertices: &[Vec3]) -> f32 {
    if vertices.is_empty() {
        return 0.0;
    }
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for v in vertices {
        min = min.min(*v);
        max = max.max(*v);
    }
    (max - min).length()
}
