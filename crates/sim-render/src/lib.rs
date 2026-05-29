//! Server-side rasterizer for the sim — v1 is a 2D top-down view.
//!
//! Pure tiny-skia, no GPU init, runs anywhere Rust runs. Takes raw mesh +
//! entity-position data (the same shape that crosses the wire in
//! `sim::client::MeshInfo` and `Snapshot`) so this crate has zero coupling
//! to `sim`. Callers (`sim::local::LocalSim`, the optional Python `Sim.render`)
//! extract the arrays and call straight through.
//!
//! Output is PNG bytes. wgpu can slot in behind this same function shape
//! later — caller code is unaffected.

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Render the mesh + entities as an orthographic top-down view (X-Z plane,
/// Y dropped), auto-fit to the mesh bounds with a small margin.
///
/// `vertices` is flat (`[x, y, z, x, y, z, ...]`) and `indices` triangulates
/// it as `[v0, v1, v2, v0, v1, v2, ...]` — same layout as `MeshInfo`.
///
/// `entities` carries world positions; only X and Z are used.
///
/// Returns PNG bytes; the format is fixed for now to keep the wire simple
/// (a future variant can take a `Camera` enum and an output format).
pub fn render_topdown(
    vertices: &[f32],
    indices: &[u32],
    bounds: [[f32; 3]; 2],
    entities: &[[f32; 3]],
    dims: (u32, u32),
) -> Result<Vec<u8>, String> {
    let (width, height) = dims;
    if width == 0 || height == 0 {
        return Err("render dims must be nonzero".into());
    }
    let mut pixmap = Pixmap::new(width, height).ok_or("invalid pixmap dims")?;
    pixmap.fill(Color::from_rgba8(0x1a, 0x1a, 0x1f, 0xff));

    let [min, max] = bounds;
    let world_w = (max[0] - min[0]).max(1e-6);
    let world_h = (max[2] - min[2]).max(1e-6);

    // Auto-fit with a small margin.
    let margin = 8.0_f32;
    let avail_w = (width as f32 - margin * 2.0).max(1.0);
    let avail_h = (height as f32 - margin * 2.0).max(1.0);
    let scale = (avail_w / world_w).min(avail_h / world_h);

    let cx = width as f32 * 0.5;
    let cy = height as f32 * 0.5;
    let world_cx = (min[0] + max[0]) * 0.5;
    let world_cz = (min[2] + max[2]) * 0.5;

    // World (x, z) -> canvas (px, py). Canvas Y grows down; flip so that
    // larger Z draws higher on screen, matching how the r3f camera frames it.
    let project = |wx: f32, wz: f32| -> (f32, f32) {
        let px = cx + (wx - world_cx) * scale;
        let py = cy - (wz - world_cz) * scale;
        (px, py)
    };

    // Mesh: thin outline strokes per triangle. Skip if no mesh.
    if !indices.is_empty() && vertices.len() >= 3 {
        let mut pb = PathBuilder::new();
        let vlen = vertices.len();
        for tri in indices.chunks_exact(3) {
            let i0 = tri[0] as usize * 3;
            let i1 = tri[1] as usize * 3;
            let i2 = tri[2] as usize * 3;
            if i0 + 2 >= vlen || i1 + 2 >= vlen || i2 + 2 >= vlen {
                continue;
            }
            let (ax, ay) = project(vertices[i0], vertices[i0 + 2]);
            let (bx, by) = project(vertices[i1], vertices[i1 + 2]);
            let (cx2, cy2) = project(vertices[i2], vertices[i2 + 2]);
            pb.move_to(ax, ay);
            pb.line_to(bx, by);
            pb.line_to(cx2, cy2);
            pb.close();
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba8(0x70, 0x72, 0x80, 0xff));
            paint.anti_alias = true;
            let mut stroke = Stroke::default();
            stroke.width = 0.6;
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    // Entities: filled circles sized to mesh scale with a min on-screen radius
    // so they read even when the mesh is large in world units.
    if !entities.is_empty() {
        let world_diag = (world_w * world_w + world_h * world_h).sqrt();
        let entity_world_r = (world_diag * 0.01).max(1e-4);
        let entity_px_r = (entity_world_r * scale).max(2.0);

        let mut pb = PathBuilder::new();
        for e in entities {
            let (px, py) = project(e[0], e[2]);
            pb.push_circle(px, py, entity_px_r);
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba8(0xf2, 0xa6, 0x4d, 0xff));
            paint.anti_alias = true;
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    pixmap.encode_png().map_err(|e| format!("png encode: {e}"))
}
