use std::sync::{Mutex, RwLock};
use crate::{accounts_manager::AccountManager, database::DatabaseManager};

pub struct SystemManager {
    pub system_managers: Mutex<SystemManagers>,
}
impl SystemManager {
    pub fn with_sys<T>(&self, sys_fn: impl FnOnce(&SystemManagers) -> T) -> T {
        let sys_man = self.system_managers.lock().unwrap();
        sys_fn(&sys_man)
    }

    pub fn with_sys_mut<T>(&self, sys_fn: impl FnOnce(&SystemManagers) -> T) -> T {
        let mut sys_man = self.system_managers.lock().unwrap();
        sys_fn(&mut sys_man)
    }
}

pub struct SystemManagers {
    pub database_manager: DatabaseManager,
    pub accounts_manager: AccountManager,
}
