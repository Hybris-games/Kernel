// src/kernel/transaction/registry.rs
use crate::kernel::transaction::transaction::Transaction;
use crate::kernel::transaction::transaction_code::TransactionCode;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// TransactionRegistry maintains a registry of transactions for validation and management.
pub struct TransactionRegistry {
    transactions: Arc<Mutex<HashMap<Uuid, Transaction>>>,
    codes: Arc<Mutex<HashSet<TransactionCode>>>,
}

impl TransactionRegistry {
    pub fn new() -> Self {
        TransactionRegistry {
            transactions: Arc::new(Mutex::new(HashMap::new())),
            codes: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub fn register(&self, tx: Transaction) -> Uuid {
        let id = Uuid::new_v4();
        let mut txs = self.transactions.lock().unwrap();
        txs.insert(id, tx.clone());
        let mut codes = self.codes.lock().unwrap();
        codes.insert(tx.code);
        id
    }

    pub fn exists(&self, tcode: &TransactionCode) -> bool {
        let codes = self.codes.lock().unwrap();
        codes.contains(tcode)
    }

    pub fn get(&self, id: Uuid) -> Option<Transaction> {
        let txs = self.transactions.lock().unwrap();
        txs.get(&id).cloned()
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;