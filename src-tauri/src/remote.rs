//! [`SimClient`] implementation that proxies to a sim-py-backed HTTP server.
//!
//! Selected when `SIM_REMOTE` is set at process start (see `main.rs`). The
//! wire shapes match `sim::client::{MeshInfo, Snapshot}` exactly — same
//! camelCase JSON in both directions, served by `scripts/sim_server.py`.

use std::io::Read;
use std::time::Duration;

use serde::de::DeserializeOwned;

use sim::client::{MeshInfo, SimClient, Snapshot};

pub struct RemoteSim {
    base_url: String,
    agent: ureq::Agent,
}

impl RemoteSim {
    pub fn new(base_url: String) -> Self {
        let agent = ureq::AgentBuilder::new()
            // step() is on the per-frame path; keep timeouts short so a
            // dead server fails fast rather than freezing the UI thread.
            .timeout(Duration::from_secs(5))
            .build();
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            agent,
        }
    }

    fn post<R: DeserializeOwned>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<R, String> {
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .agent
            .post(&url)
            .send_json(body)
            .map_err(|e| format!("POST {path}: {e}"))?;
        resp.into_json::<R>()
            .map_err(|e| format!("decode {path}: {e}"))
    }
}

impl SimClient for RemoteSim {
    fn load_stl(&self, path: String) -> Result<MeshInfo, String> {
        self.post("/load_stl", serde_json::json!({ "path": path }))
    }

    fn step(&self, dt: f32) -> Result<Snapshot, String> {
        self.post("/step", serde_json::json!({ "dt": dt }))
    }

    fn reset(&self) -> Result<Snapshot, String> {
        self.post("/reset", serde_json::json!({}))
    }

    fn set_spawn_rate(&self, per_sec: f32) -> Result<(), String> {
        let _: serde_json::Value =
            self.post("/set_spawn_rate", serde_json::json!({ "perSec": per_sec }))?;
        Ok(())
    }

    fn set_speed(&self, speed: f32) -> Result<(), String> {
        let _: serde_json::Value =
            self.post("/set_speed", serde_json::json!({ "speed": speed }))?;
        Ok(())
    }

    fn render(&self, dims: (u32, u32)) -> Result<Vec<u8>, String> {
        let url = format!("{}/render", self.base_url);
        let resp = self
            .agent
            .post(&url)
            .send_json(serde_json::json!({ "width": dims.0, "height": dims.1 }))
            .map_err(|e| format!("POST /render: {e}"))?;
        let mut bytes: Vec<u8> = Vec::new();
        resp.into_reader()
            .read_to_end(&mut bytes)
            .map_err(|e| format!("/render body: {e}"))?;
        Ok(bytes)
    }
}
