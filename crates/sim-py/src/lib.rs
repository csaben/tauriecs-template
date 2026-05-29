//! Python bindings for the `sim` crate via PyO3.
//!
//! This is a thin adapter — the same role `src-tauri/src/commands.rs` plays
//! for Tauri. `sim` stays pure (no PyO3); this crate wraps `SimState` in a
//! `#[pyclass]` and exposes the same façade the IPC layer does:
//! `load_stl` / `step` / `reset` / `set_spawn_rate` / `set_speed` / `render`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use sim::resources::MeshData;
use sim::sim_render;
use sim::SimState;

/// Geometry returned by [`Sim::load_stl`]. Includes the full vertex /
/// index arrays so a downstream consumer (renderer, HTTP bridge, etc.) can
/// rebuild the geometry without re-parsing the STL.
#[pyclass(get_all)]
struct MeshInfo {
    triangle_count: usize,
    /// Flat vertex positions: `[x0, y0, z0, x1, y1, z1, ...]`.
    vertices: Vec<f32>,
    /// Triangle vertex indices: 3 per face, flat.
    indices: Vec<u32>,
    min: [f32; 3],
    max: [f32; 3],
}

/// Per-step simulation state, mirroring the Tauri IPC snapshot.
#[pyclass(get_all)]
struct Snapshot {
    tick: u64,
    sphere_count: usize,
    mesh_loaded: bool,
    /// Entity world positions, `[x, y, z]`. Empty unless something is
    /// spawning `Sphere`-tagged entities (the demo, or your own systems).
    spheres: Vec<[f32; 3]>,
}

/// Headless simulation handle wrapping [`sim::SimState`].
#[pyclass]
struct Sim {
    inner: SimState,
}

impl Sim {
    fn snapshot(&mut self) -> Snapshot {
        let spheres = self.inner.sphere_positions();
        Snapshot {
            tick: self.inner.tick(),
            sphere_count: spheres.len(),
            mesh_loaded: self.inner.mesh_loaded(),
            spheres,
        }
    }
}

#[pymethods]
impl Sim {
    #[new]
    fn new() -> Self {
        Self {
            inner: SimState::new(),
        }
    }

    /// Parse an STL, install it as the active mesh (clearing entities), and
    /// return its geometry summary. Raises `ValueError` on parse/IO failure.
    fn load_stl(&mut self, path: String) -> PyResult<MeshInfo> {
        let mesh = sim::mesh::stl::load_stl_file(&path).map_err(|e| PyValueError::new_err(e))?;
        let triangle_count = mesh.triangles.len();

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
        let indices: Vec<u32> = mesh.triangles.iter().flatten().copied().collect();

        self.inner.set_mesh(mesh);
        Ok(MeshInfo {
            triangle_count,
            vertices,
            indices,
            min,
            max,
        })
    }

    /// Advance the simulation by `dt` seconds and return the new snapshot.
    fn step(&mut self, dt: f32) -> Snapshot {
        self.inner.step(dt);
        self.snapshot()
    }

    /// Drop all entities, keeping the loaded mesh.
    fn reset(&mut self) -> Snapshot {
        self.inner.reset();
        self.snapshot()
    }

    fn set_spawn_rate(&mut self, per_sec: f32) {
        self.inner.set_spawn_rate(per_sec);
    }

    fn set_speed(&mut self, speed: f32) {
        self.inner.set_speed(speed);
    }

    /// Rasterize the current state as a PNG (top-down view). Returns raw
    /// PNG bytes — wrap with `BytesIO` or hand to `PIL.Image.open` directly.
    /// Raises `ValueError` if no mesh is loaded.
    fn render<'py>(&mut self, py: Python<'py>, width: u32, height: u32) -> PyResult<Bound<'py, PyBytes>> {
        let (vertices, indices, bounds) = {
            let mesh = self.inner.world.resource::<MeshData>();
            if !mesh.loaded {
                return Err(PyValueError::new_err("no mesh loaded"));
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
        let entities = self.inner.sphere_positions();
        let png = sim_render::render_topdown(&vertices, &indices, bounds, &entities, (width, height))
            .map_err(PyValueError::new_err)?;
        Ok(PyBytes::new(py, &png))
    }
}

#[pymodule]
fn sim_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Sim>()?;
    m.add_class::<Snapshot>()?;
    m.add_class::<MeshInfo>()?;
    Ok(())
}
