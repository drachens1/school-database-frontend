use std::sync::Mutex;

use school_database_common::command_response::CommandResponse;
use tauri::State;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::accounts_manager::{Account, AccountId, AccountManager};
use crate::command_response_parser::CommandResponseParser;

#[derive(Default)]
pub struct DatabaseManager {
    pub current_database: Mutex<Option<Database>>
}

impl DatabaseManager {
    pub fn with_current_database_or<T>(&self, f: impl FnOnce(&Database) -> T, r : impl FnOnce() -> T) -> T {
        let current_db = self.current_database.lock().unwrap();
        if let Some(db) = current_db.as_ref() {
            f(db)
        } else {
            r()
        }
    }
    
    pub fn with_current_database_mut_or<T>(&self, f: impl FnOnce(&mut Database) -> T, r : impl FnOnce() -> T) -> T {
        let mut current_db = self.current_database.lock().unwrap();
        if let Some(db) = current_db.as_mut() {
            f(db)
        } else {
            r()
        }
    }
}

pub struct Database {
    pub stream: TcpStream,
    pub account: Option<AccountId>,
}
impl Database {
    pub async fn try_new_login(&self, account: &Account) -> bool {
        let res = self.send_command(&format!("AUTH USER \"{}\" WITH \"{}\";", account.name(), account.password())).await;
        match res {
            Ok(r) => r==CommandResponse::Authorised,
            Err(e) => false,
        }
    }

    pub async fn try_signup(&self, account: &Account) -> bool {
        let res = self.send_command(&format!("CREATE USER \"{}\" WITH \"{}\";", account.name(), account.password())).await;
        match res {
            Ok(r) => r==CommandResponse::Authorised,
            Err(e) => false,
        }
    }

    pub async fn try_login(&self, account_manager: &AccountManager) -> bool {
        if let Some(account_id) = &self.account && let Some(account) = account_manager.get_account(account_id) {
            self.try_new_login(account).await
        } else {
            false
        }
    }

    pub async fn disable(&self, account_name: &str) -> bool {
        let res = self.send_command(&format!("DISABLE \"{}\";", account_name)).await;
        match res {
            Ok(r) => r==CommandResponse::Authorised,
            Err(e) => false,
        }
    }

    pub async fn enable(&self, account_name: &str) -> bool {
        let res = self.send_command(&format!("ENABLE \"{}\";", account_name)).await;
        match res {
            Ok(r) => r==CommandResponse::Authorised,
            Err(e) => false,
        }
    }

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

