use crate::kernel::module::module_context::ModuleContext;
use crate::kernel::error::kernel_error::KernelError;
use async_trait::async_trait;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

#[async_trait]
pub trait Module: Send + Sync {
    async fn execute(&self, context: &ModuleContext) -> Result<(), KernelError>;
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;