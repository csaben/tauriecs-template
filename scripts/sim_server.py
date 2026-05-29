"""HTTP server exposing a sim_py.Sim instance over the SimClient wire contract.

Run alongside the built `sim_py` extension; then point Tauri at it:

    python scripts/sim_server.py --port 8080
    # in another terminal:
    SIM_REMOTE=http://127.0.0.1:8080 npm run tauri dev   # bash
    $env:SIM_REMOTE='http://127.0.0.1:8080'; npm run tauri dev   # PowerShell

The endpoint shapes match `sim::client::{MeshInfo, Snapshot}` 1:1 (camelCase
JSON). When LLM/MCP support arrives it sits next to this server, mutating
the same `Sim` instance — no extra hop, no state drift.
"""

import argparse
import threading

from flask import Flask, Response, jsonify, request

import sim_py

app = Flask(__name__)
sim = sim_py.Sim()
# Flask's dev server is multi-threaded by default; serialize sim access so
# the bevy_ecs world (held in PyO3 across the FFI boundary) sees one
# mutation at a time.
lock = threading.Lock()


def _snapshot_json(snap):
    return dict(
        tick=snap.tick,
        meshLoaded=snap.mesh_loaded,
        spheres=[list(p) for p in snap.spheres],
    )


@app.post("/load_stl")
def load_stl():
    path = request.get_json(force=True)["path"]
    try:
        with lock:
            info = sim.load_stl(path)
    except ValueError as e:
        return jsonify(error=str(e)), 400
    return jsonify(
        vertices=list(info.vertices),
        indices=list(info.indices),
        bounds=[list(info.min), list(info.max)],
        triangleCount=info.triangle_count,
    )


@app.post("/step")
def step():
    dt = float(request.get_json(force=True)["dt"])
    with lock:
        snap = sim.step(dt)
    return jsonify(_snapshot_json(snap))


@app.post("/reset")
def reset():
    with lock:
        snap = sim.reset()
    return jsonify(_snapshot_json(snap))


@app.post("/set_spawn_rate")
def set_spawn_rate():
    per_sec = float(request.get_json(force=True)["perSec"])
    with lock:
        sim.set_spawn_rate(per_sec)
    return jsonify({})


@app.post("/set_speed")
def set_speed():
    speed = float(request.get_json(force=True)["speed"])
    with lock:
        sim.set_speed(speed)
    return jsonify({})


@app.post("/render")
def render():
    payload = request.get_json(force=True)
    width = int(payload["width"])
    height = int(payload["height"])
    try:
        with lock:
            png_bytes = sim.render(width, height)
    except ValueError as e:
        return jsonify(error=str(e)), 400
    # Raw PNG so RemoteSim can stuff it straight into a base64 data URL
    # without re-parsing JSON. The Tauri command base64-encodes either way.
    return Response(png_bytes, mimetype="image/png")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8080)
    args = parser.parse_args()
    print(f"[sim_server] sim_py.Sim ready; listening on http://{args.host}:{args.port}")
    app.run(host=args.host, port=args.port, threaded=True)


if __name__ == "__main__":
    main()
