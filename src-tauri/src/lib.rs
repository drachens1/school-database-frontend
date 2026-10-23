use crate::{system_manager::SystemManager};
use crate::database_commands::{disconnect_from_database, ping, connect_to_database};
use crate::account_commands::{login, signup, delete_account, disable_account, enable_account};

pub mod database;
pub mod command_response_parser;
pub mod accounts_manager;
pub mod database_manager;
pub mod system_manager;
pub mod account_commands;
pub mod database_commands;
pub mod get_database_state;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(SystemManager::default())
        .invoke_handler(tauri::generate_handler![
            connect_to_database, disconnect_from_database, ping,
            login, signup, delete_account, disable_account, 
            enable_account
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
