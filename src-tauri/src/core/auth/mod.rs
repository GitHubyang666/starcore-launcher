pub mod microsoft;
pub mod offline;

use std::fs;

use crate::config::{write_json_atomic, AppPaths};

pub use offline::{Account, AccountStore};

pub fn load_store(paths: &AppPaths) -> AccountStore {
    let path = paths.accounts_file();
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str::<AccountStore>(&text).unwrap_or_default(),
        Err(_) => AccountStore::default(),
    }
}

pub fn save_store(paths: &AppPaths, store: &AccountStore) -> Result<(), String> {
    write_json_atomic(&paths.accounts_file(), store)
}

pub fn current_account(paths: &AppPaths) -> Option<Account> {
    let store = load_store(paths);
    let id = store.current_id.clone()?;
    store.accounts.into_iter().find(|a| a.id == id)
}
