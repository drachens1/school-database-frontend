use tauri::State;
use crate::{accounts_manager::Account, system_manager::SystemManager};


#[tauri::command]
pub async fn login(state: State<'_, SystemManager, account: Account>) -> Result<String, String> {

}

#[tauri::command]
pub async fn signup(state: State<'_, SystemManager>, account: Account) -> Result<String, String> {

}

#[tauri::command]
pub async fn delete_account(state: State<'_, SystemManager>, name: String) -> Result<String, String> {

}

#[tauri::command]
pub async fn disable_account(state: State<'_, SystemManager>, name: String) -> Result<String, String> {

}

#[tauri::command]
pub async fn enable_account(state: State<'_, SystemManager>, name: String) -> Result<String, String> {
    state.with_sys(|sys| {
        sys.database_manager.with_current_database_mut_or(|current_db| {
            Ok("bob".to_string())
        }, || {
            Ok("jrnentw".to_string())
        })
    })
}


