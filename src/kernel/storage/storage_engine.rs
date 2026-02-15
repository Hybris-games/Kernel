// src/kernel/storage/storage_engine.rs
use crate::kernel::storage::write_ahead_log::WriteAheadLog;
use crate::kernel::storage::storage_transaction::StorageTransaction;
use crate::kernel::error::kernel_error::KernelError;
use std::sync::Arc;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// StorageEngine oversees storage operations with ACID guarantees via WAL.
pub struct StorageEngine {
    wal: Arc<WriteAheadLog>,
    transactions: Arc<Mutex<Vec<StorageTransaction>>>,
}

impl StorageEngine {
    pub fn new() -> Self {
        StorageEngine {
            wal: Arc::new(WriteAheadLog::new()),
            transactions: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn start_transaction(&self) -> StorageTransaction {
        let tx = StorageTransaction::new();
        let mut txs = self.transactions.lock().unwrap();
        txs.push(tx.clone());
        tx
    }

    pub fn commit(&self, tx: &StorageTransaction) -> Result<(), KernelError> {
        self.wal.log(&tx.operations, &tx.hashed_ops)
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;