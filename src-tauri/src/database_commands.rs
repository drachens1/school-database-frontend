use crate::{database::Database, system_manager::SystemManager};
use tauri::State;

#[tauri::command]
pub async fn connect_to_database(state: State<'_, SystemManager>) -> Result<String, String> {
    let mut sys = state.system_managers.lock().await;

    sys.database_manager.set_database(Database::connect().await.map_err(|e| format!("Failed to connect to database: {e}"))?);
    
    Ok("Connected".to_string())
}

#[tauri::command]
pub async fn disconnect_from_database(state: State<'_, SystemManager>) -> Result<String, String> {
    state.with_sys_mut(|sys| {
        sys.database_manager.unset_database();
    }).await;

    Ok("Disconnected".to_string())
}

#[tauri::command]
pub async fn ping(state: State<'_, SystemManager>) -> Result<String, String> {
    let mut sys = state.system_managers.lock().await;

    if let Some(database) = sys.database_manager.current_database_mut() {
        let response = database
            .send_command("PING;")
            .await
            .map_err(|e| format!("Command failed: {e}"))?;

        serde_json::to_string(&response)
            .map_err(|e| format!("Failed to convert to json: {e}"))
    } else {
        Err("Not connected to the database".to_string())
    }
}

