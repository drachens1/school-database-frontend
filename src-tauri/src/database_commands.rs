use tauri::State;

use crate::database_manager::DatabaseManager;


#[tauri::command]
pub async fn connect_to_database(state: State<'_, DatabaseManager>) -> Result<String, String> {
    let mut current_manager = state.current_database.lock().await;

    if current_manager.is_none() {
        *current_manager = Some(Database::connect().await.map_err(|e| format!("Failed to connect to database: {e}"))?)
    }
    Ok("Connected".to_string())
}

#[tauri::command]
pub async fn disconnect_from_database(state: State<'_, DatabaseManager>) -> Result<String, String> {
    let mut current_manager = state.current_database.lock().await;
    
    current_manager.take();
    
    Ok("Disconnected".to_string())
}

#[tauri::command]
pub async fn ping(state: State<'_, DatabaseManager>) -> Result<String, String> {
    let mut current_manager = state.current_database.lock().await;
    
    if let Some(database) = current_manager.as_mut() {
        let response = database.send_command("ping;").await?;
        return serde_json::to_string(&response)
                .map_err(|e| format!("Failed to be turned into json {}", e));
    }
    
    Ok("Disconnected".to_string())
}

