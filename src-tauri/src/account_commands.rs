use tauri::State;
use crate::{accounts_manager::Account, system_manager::SystemManager};


#[tauri::command]
pub async fn login(state: State<'_, SystemManager>, account: Account) -> Result<String, String> {
   let mut sys = state.system_managers.lock().await;

    if let Some(database) = sys.database_manager.current_database_mut() {
        let response = database
            .try_new_login(&account)
            .await;

        serde_json::to_string(&response)
            .map_err(|e| format!("Failed to convert to json: {e}"))
    } else {
        Err("Not connected to the database".to_string())
    }

}

#[tauri::command]
pub async fn signup(state: State<'_, SystemManager>, account: Account) -> Result<String, String> {
   let mut sys = state.system_managers.lock().await;

    if let Some(database) = sys.database_manager.current_database_mut() {
        let response = database
            .try_signup(&account)
            .await;

        serde_json::to_string(&response)
            .map_err(|e| format!("Failed to convert to json: {e}"))
    } else {
        Err("Not connected to the database".to_string())
    }

}

#[tauri::command]
pub async fn delete_account(state: State<'_, SystemManager>, name: String) -> Result<String, String> {
    let mut sys = state.system_managers.lock().await;

    if let Some(database) = sys.database_manager.current_database_mut() {
        let response = database
            .delete(&name)
            .await;

        serde_json::to_string(&response)
            .map_err(|e| format!("Failed to convert to json: {e}"))
    } else {
        Err("Not connected to the database".to_string())
    }

}

#[tauri::command]
pub async fn disable_account(state: State<'_, SystemManager>, name: String) -> Result<String, String> {
    let mut sys = state.system_managers.lock().await;

    if let Some(database) = sys.database_manager.current_database_mut() {
        let response = database
            .disable(&name)
            .await;

        serde_json::to_string(&response)
            .map_err(|e| format!("Failed to convert to json: {e}"))
    } else {
        Err("Not connected to the database".to_string())
    }
}

#[tauri::command]
pub async fn enable_account(state: State<'_, SystemManager>, name: String) -> Result<String, String> {
    let mut sys = state.system_managers.lock().await;

    if let Some(database) = sys.database_manager.current_database_mut() {
        let response = database
            .enable(&name)
            .await;

        serde_json::to_string(&response)
            .map_err(|e| format!("Failed to convert to json: {e}"))
    } else {
        Err("Not connected to the database".to_string())
    }
}


