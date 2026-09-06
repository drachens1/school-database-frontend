use crate::database::DatabaseManager;
use crate::database::{connect_to_database, disconnect_from_database, ping};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
pub mod database;
pub mod command_response_parser;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(DatabaseManager::default())
        .invoke_handler(tauri::generate_handler![
            connect_to_database, disconnect_from_database, ping
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
