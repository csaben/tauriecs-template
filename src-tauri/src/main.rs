// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;{% if include_remote %}
mod remote;{% endif %}

use std::sync::Arc;

use sim::local::LocalSim;

use commands::DynSim;{% if include_remote %}
use remote::RemoteSim;{% endif %}

fn main() {
{% if include_remote %}    // SIM_REMOTE picks the backend at startup. Empty string = local.
    //   unset / empty           -> in-process sim (standalone flow)
    //   http://host:port        -> attach to a sim-py-backed server
    let sim: DynSim = match std::env::var("SIM_REMOTE").ok().filter(|s| !s.is_empty()) {
        Some(url) => {
            eprintln!("[sim] remote backend -> {url}");
            Arc::new(RemoteSim::new(url))
        }
        None => {
            eprintln!("[sim] local backend");
            Arc::new(LocalSim::new())
        }
    };
{% else %}    // Always in-process. Remote-mode was opted out at template generation time.
    let sim: DynSim = Arc::new(LocalSim::new());
    eprintln!("[sim] local backend");
{% endif %}

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(sim)
        .invoke_handler(tauri::generate_handler![
            commands::load_stl,
            commands::step,
            commands::reset,
            commands::set_spawn_rate,
            commands::set_speed,
            commands::render,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
