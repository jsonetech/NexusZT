#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod process;

use process::{gateway_process_status, start_gateway, stop_gateway, GatewayProcessState};
use tauri::{Manager, RunEvent};

fn main() {
    let app = tauri::Builder::default()
        .manage(GatewayProcessState::default())
        .invoke_handler(tauri::generate_handler![
            gateway_process_status,
            start_gateway,
            stop_gateway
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
