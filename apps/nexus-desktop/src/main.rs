#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod process;

use commands::{atelier_print_html, atelier_save_text_file, atelier_write_clipboard};
use process::{gateway_process_status, start_gateway, stop_gateway, GatewayProcessState};
use tauri::{Manager, RunEvent};

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(GatewayProcessState::default())
        .invoke_handler(tauri::generate_handler![
            gateway_process_status,
            start_gateway,
            stop_gateway,
            atelier_write_clipboard,
            atelier_save_text_file,
            atelier_print_html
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
