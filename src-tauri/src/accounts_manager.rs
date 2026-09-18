use std::collections::HashMap;

#[derive(Hash, PartialEq, Eq)]
pub struct AccountId(pub String);

pub struct AccountManager {
    accounts: HashMap<AccountId, Account>
}

impl Default for AccountManager {
    fn default() -> Self {
        Self { accounts: Default::default() }
    }
}
impl AccountManager {
    pub fn get_account(&self, account_id: &AccountId) -> Option<&Account> {
        self.accounts.get(account_id)
    }
}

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

