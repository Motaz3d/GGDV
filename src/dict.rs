//! **DICT** — دليل المعرّفات: يربط مفتاح الدفع بحساب لدى بنك مشارك.

use std::collections::HashMap;

use crate::key::PixKey;

/// مرجع حساب بنكي.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRef {
    /// معرّف البنك (ISPB-مثل).
    pub bank: String,
    /// الفرع.
    pub branch: String,
    /// رقم الحساب.
    pub account: String,
}

impl AccountRef {
    pub fn new(bank: &str, branch: &str, account: &str) -> Self {
        AccountRef {
            bank: bank.to_string(),
            branch: branch.to_string(),
            account: account.to_string(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DictError {
    AlreadyRegistered,
    NotFound,
}

/// دليل المفاتيح: لا يخزّن أموالًا، فقط يربط المفتاح بالحساب.
#[derive(Default)]
pub struct Directory {
    entries: HashMap<PixKey, AccountRef>,
}

impl Directory {
    pub fn new() -> Self {
        Directory { entries: HashMap::new() }
    }

    pub fn register(&mut self, key: PixKey, account: AccountRef) -> Result<(), DictError> {
        if self.entries.contains_key(&key) {
            return Err(DictError::AlreadyRegistered);
        }
        self.entries.insert(key, account);
        Ok(())
    }

    pub fn resolve(&self, key: &PixKey) -> Option<&AccountRef> {
        self.entries.get(key)
    }

    pub fn remove(&mut self, key: &PixKey) -> Option<AccountRef> {
        self.entries.remove(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
