use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Hash, PartialEq, Eq)]
pub struct AccountId(pub String);

#[derive(Default)]
pub struct AccountManager {
    accounts: HashMap<AccountId, Account>
}

impl AccountManager {
    pub fn get_account(&self, account_id: &AccountId) -> Option<&Account> {
        self.accounts.get(account_id)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Account {
    name: String,
    password: String,
}
impl Account {
    pub fn new(name: String, password: String) -> Self {
        Self {
            name, password
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn password(&self) -> &str {
        &self.password
    }
}

