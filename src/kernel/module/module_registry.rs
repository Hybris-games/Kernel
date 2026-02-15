use crate::kernel::transaction::transaction_code::TransactionCode;
use crate::kernel::module::module::Module;
use crate::kernel::module::module_context::ModuleContext;
use crate::kernel::error::kernel_error::KernelError;
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::runtime::Runtime;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct ModuleRegistry {
    modules: Mutex<HashMap<TransactionCode, Box<dyn Module>>>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        ModuleRegistry {
            modules: Mutex::new(HashMap::new()),
        }
    }

    pub fn register(&self, tcode: TransactionCode, module: Box<dyn Module>) {
        let mut modules = self.modules.lock().unwrap();
        modules.insert(tcode, module);
    }

    pub fn execute_module_for_tcode(&self, tcode: &TransactionCode) -> Result<(), KernelError> {
        let modules = self.modules.lock().unwrap();
        if let Some(module) = modules.get(tcode) {
            let context = ModuleContext::new();
            let rt = Runtime::new().map_err(|e| KernelError::ExecutionError(e.to_string()))?;
            rt.block_on(module.execute(&context))
        } else {
            Err(KernelError::ModuleError("Module not registered".to_string()))
        }
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;