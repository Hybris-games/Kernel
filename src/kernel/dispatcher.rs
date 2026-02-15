// src/kernel/dispatcher.rs
use crate::kernel::transaction::transaction_code::TransactionCode;
use crate::kernel::module::module_registry::ModuleRegistry;
use crate::kernel::error::kernel_error::KernelError;
use std::sync::Arc;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct Dispatcher {
    module_registry: Arc<ModuleRegistry>,
}

impl Dispatcher {
    pub fn new() -> Self {
        Dispatcher {
            module_registry: Arc::new(ModuleRegistry::new()),
        }
    }

    pub fn dispatch(&self, tcode: TransactionCode) -> Result<(), KernelError> {
        self.module_registry.execute_module_for_tcode(&tcode)
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;