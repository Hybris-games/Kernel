use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

#[derive(Clone, Debug, PartialEq)]
pub enum TransactionState {
    Pending,
    Executing,
    Completed,
    RolledBack,
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;