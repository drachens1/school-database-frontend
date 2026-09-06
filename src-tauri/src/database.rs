use school_database_common::command_response::CommandResponse;
use tauri::State;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;

use crate::command_response_parser::CommandResponseParser;

#[derive(Default)]
pub struct DatabaseManager {
    pub current_database: Mutex<Option<Database>>
}

pub struct Database {
    pub stream: TcpStream,
}
impl Database {
    pub async fn send_command(&mut self, command: &str) -> Result<CommandResponse, String> {
        self.stream.write(command.as_bytes()).await
            .map_err(|e| format!("Failed to write {}: {}", command, e))?;

        self.stream.flush().await
            .map_err(|e| format!("Failed to flush command {}, {}", command, e))?;

        let mut response_buffer = [0u8; 4096];
        let returned_read = self.stream.read(&mut response_buffer).await
            .map_err(|e| format!("Failed to read {} with command {}", e, command))?;

        if returned_read == 0 {
            return Err("Connection closed".to_string())
        }

        CommandResponseParser::parse_response(&response_buffer[0..returned_read])
    }

    pub async fn connect() -> Result<Self, String> {
        let stream = TcpStream::connect("127.0.0.1:8080").await
            .expect("Failed to connect");

        Ok(Self {
            stream
        })
    }
}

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
