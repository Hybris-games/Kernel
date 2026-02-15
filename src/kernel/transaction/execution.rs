// src/kernel/transaction/execution.rs
use crate::kernel::transaction::transaction_code::TransactionCode;
use crate::kernel::error::kernel_error::KernelError;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// TransactionExecution manages the runtime execution of modular transactions.
pub struct TransactionExecution {}

impl TransactionExecution {
    pub fn new() -> Self {
        TransactionExecution {}
    }

    pub fn run(&self, code: &TransactionCode) -> Result<(), KernelError> {
        match code {
            TransactionCode::VA01 => Ok(()),  // Modular logic for VA01
            TransactionCode::VA02 => Ok(()),  // Modular logic for VA02
            TransactionCode::VA03 => Ok(()),  // Modular logic for VA03
            TransactionCode::Custom(c) => {
                if c.is_empty() {
                    Err(KernelError::ExecutionError("Empty custom code".to_string()))
                } else {
                    Ok(())
                }
            }
        }
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;