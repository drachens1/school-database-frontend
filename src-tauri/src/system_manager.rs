use std::sync::{Arc};
use tokio::sync::Mutex;
use crate::{accounts_manager::AccountManager, database::DatabaseManager};

#[derive(Default)]
pub struct SystemManager {
    pub system_managers: Arc<Mutex<SystemManagers>>,
}
impl SystemManager {
    pub async fn with_sys<T>(&self, sys_fn: impl FnOnce(&SystemManagers) -> T) -> T {
        let sys_man = self.system_managers.lock().await;
        sys_fn(&sys_man)
    }

    pub async fn with_sys_mut<T>(&self, sys_fn: impl FnOnce(&mut SystemManagers) -> T) -> T {
        let mut sys_man = self.system_managers.lock().await;
        sys_fn(&mut sys_man)
    }
}

#[derive(Default)]
pub struct SystemManagers {
    pub database_manager: DatabaseManager,
    pub accounts_manager: AccountManager,
}
