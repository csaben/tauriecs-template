# sim-py

PyO3 Python bindings for the `sim` crate — a thin adapter, the Python-side
analog of `src-tauri/src/commands.rs`. `sim` itself stays pure (no PyO3); this
crate is a **detached** cdylib (its own `[workspace]`, excluded from the
repo workspace) so building the Python extension never pulls PyO3 into
`cargo check --workspace`, `tauri dev`, or `cargo test -p sim`.

## Build

Builds against whatever `python` is on PATH (must be a version PyO3 0.28
supports). On Windows the cdylib is `sim_py.dll`; rename/copy it to
`sim_py.pyd` next to the script, then run with the **same** Python:

```sh
cd crates/sim-py
cargo build --release
# Windows
Copy-Item target\release\sim_py.dll ..\..\scripts\sim_py.pyd
# macOS / Linux: copy target/release/libsim_py.{dylib,so} to scripts/sim_py.so
```

## API

```python
import sim_py
sim = sim_py.Sim()
info  = sim.load_stl("path/to/mesh.stl")   # MeshInfo(triangle_count, vertices, indices, min, max)
sim.set_spawn_rate(10.0)                    # entities / sec (config knob)
sim.set_speed(0.5)                          # world units / sec
snap  = sim.step(0.016)                     # Snapshot(tick, sphere_count, mesh_loaded, spheres)
snap  = sim.reset()                         # drop entities, keep mesh
png   = sim.render(256, 256)                # PNG bytes (top-down view)
```

The Tauri side (with `SIM_REMOTE` pointed at `scripts/sim_server.py`) calls
into the *same* methods over HTTP — there's exactly one source of truth for
sim state, and Python owns it in that mode.
