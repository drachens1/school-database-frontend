use tauri::State;
use tokio::net::TcpStream;
use tokio::sync::Mutex;

#[derive(Default)]
pub struct DatabaseManager {
    pub current_database: Mutex<Option<Database>>
}

pub struct Database {
    pub stream: TcpStream,
}
impl Database {
    pub async fn connect() -> Result<Self, String> {
        let stream = TcpStream::connect("127.0.0.01:8080").await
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
