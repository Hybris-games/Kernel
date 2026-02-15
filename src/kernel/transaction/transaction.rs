use crate::kernel::transaction::transaction_code::TransactionCode;
use crate::kernel::transaction::state::TransactionState;
use crate::kernel::transaction::execution::TransactionExecution;
use crate::kernel::error::kernel_error::KernelError;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// Transaction encapsulates a single modular transaction with state and execution logic.
pub struct Transaction {
    code: TransactionCode,
    state: TransactionState,
    execution: TransactionExecution,
}

impl Transaction {
    pub fn new(code: TransactionCode) -> Self {
        Transaction {
            code,
            state: TransactionState::Pending,
            execution: TransactionExecution::new(),
        }
    }

    pub fn execute(&mut self) -> Result<(), KernelError> {
        self.state = TransactionState::Executing;
        self.execution.run(&self.code)?;
        self.state = TransactionState::Completed;
        Ok(())
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;