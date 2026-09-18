use crate::{accounts_manager::AccountId, database::Database};

pub struct DatabaseManager {
    pub databases: Vec<Database>,
    pub current_connection: Option<Database>,
}
impl DatabaseManager {

}

impl Default for DatabaseManager {
    fn default() -> Self {
        Self { databases: Default::default(), current_connection: Default::default() }
    }
}

pub struct DatabaseData {
    name: String,
    ip: String,
}
