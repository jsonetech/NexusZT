#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hermes;
mod process;

use hermes::hermes_gateway_attach;
use process::{gateway_process_status, start_gateway, stop_gateway, GatewayProcessState};
use tauri::{Manager, RunEvent};

fn main() {
    let app = tauri::Builder::default()
        .manage(GatewayProcessState::default())
        .invoke_handler(tauri::generate_handler![
            gateway_process_status,
            start_gateway,
            stop_gateway,
            hermes_gateway_attach
        ])
        .build(tauri::generate_context!())
        .expect("error while building NEXUS-ZT Desktop");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<GatewayProcessState>() {
                state.stop_inner();
            }
        }
    });
}
