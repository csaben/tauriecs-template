# {{project-name}}

{{description}}

A bevy_ecs simulation behind a Tauri shell, with three.js (react-three-fiber)
for the 3D view and a tiny-skia top-down rasterizer for the 2D view. The sim
backend is swappable: in-process by default, or attached to a Python-owned
sim over HTTP when you opt into the remote pathway.

## Architecture

```
┌─────────────────────────────────────────┐
│  Webview (React + r3f)                   │
│  - 3D: <Canvas> renders mesh + entities  │
│  - 2D: <img> polls render() @ 8 Hz       │
│  - useFrame -> invoke('step')            │
└──────────────┬───────────────────────────┘
               │ Tauri IPC (JSON)
┌──────────────▼───────────────────────────┐
│  Rust backend (src-tauri)                │
│  - SimClient trait                       │
│  - LocalSim  (in-process bevy_ecs world) │
│  - RemoteSim (HTTP, optional)            │
└──────────────────────────────────────────┘
```

Crates:
- `crates/sim` — headless bevy_ecs world, STL loader, schedule, the `SimClient`
  trait + wire types.
- `crates/sim-render` — tiny-skia top-down rasterizer. No coupling to `sim`;
  takes raw vertex/index/entity arrays, returns PNG bytes.
- `src-tauri` — Tauri shell that picks `LocalSim` or `RemoteSim` at startup.
{% if include_remote %}- `crates/sim-py` — PyO3 bindings exposing the same `Sim` surface to Python.
- `scripts/sim_server.py` — Flask app that owns a `sim_py.Sim` and serves the
  HTTP endpoints `RemoteSim` consumes.
{% endif %}

## Running

Prereqs: Node, Rust, and (Windows) the WebView2 runtime.

```sh
npm install
npm run tauri dev
```

The HUD has a `View: 3D / 2D` toggle. 3D is r3f; 2D polls the Rust rasterizer
at 8 Hz and shows the PNG.
{% if include_remote %}
### Two-process mode (Tauri attached to a Python-owned sim)

```powershell
# One-time: build the sim_py extension and place it where the server can import it
cd crates/sim-py
cargo build --release
Copy-Item target\release\sim_py.dll ..\..\scripts\sim_py.pyd

pip install -U flask

# Terminal 1 — Python owns the canonical sim
cd <project-root>
python scripts\sim_server.py --port 8080

# Terminal 2 — Tauri attaches as a viewer / controller
$env:SIM_REMOTE = 'http://127.0.0.1:8080'
npm run tauri dev
```

Look for `[sim] remote backend -> http://127.0.0.1:8080` on stderr — that's
Tauri confirming it picked `RemoteSim`. The Flask log shows the per-frame
`POST /step` traffic.
{% endif %}

## Adding a new sim method

The contract lives in {% if include_remote %}several{% else %}two{% endif %} places — keep them in lockstep:

1. `crates/sim/src/client.rs` — add the method to the `SimClient` trait and a
   wire type if needed.
2. `crates/sim/src/local.rs` — implement it for `LocalSim`.{% if include_remote %}
3. `src-tauri/src/remote.rs` + `scripts/sim_server.py` — add the HTTP
   client call and matching Flask route. If you skip the route, remote mode
   silently breaks for that method.
4. If the method needs the rasterizer, expose it through `crates/sim-py/src/lib.rs`
   too so the `/render`-style server route can call it.{% endif %}

## Replacing the demo with your own systems
{% if include_demo %}
The sphere-walk demo lives in:
- `crates/sim/src/{systems,sampling,walk}.rs` — `spawn_sphere`, `move_spheres`, helpers
- `crates/sim/src/components.rs` — `Sphere`, `Velocity`, `TriIndex`
- `crates/sim/src/lib.rs` — the demo's schedule entries inside `SimState::new`
- `src/components/Spheres.tsx` — the r3f InstancedMesh for the entities

Delete or rewrite those files when you're ready. Keep `Position`,
`tick_time`, `SimState`, `MeshData`, and the rest of the scaffolding —
they're generic.
{% else %}
You opted out of the sphere demo at template generation time. The schedule
has only `tick_time` registered; add your own systems in
`crates/sim/src/lib.rs` (`SimState::new`). The HUD already has a `Load STL`
button and the 3D/2D view toggle — wire your own UI affordances in
`src/components/Hud.tsx` once your systems are in place.
{% endif %}

## On the Terrain trait

There isn't one. The scaffolding is triangle-mesh-shaped (STL loader,
`MeshData`, triangle adjacency for surface walking). If you want a grid or
hex backend, write it as a separate module and decide whether a `Terrain`
trait is worth introducing **after** you have a second working impl —
abstracting from one example produces a trait shaped like that example's
bones, not a real abstraction. The natural extension point is
`crates/sim/src/mesh/` (rename / add siblings).
