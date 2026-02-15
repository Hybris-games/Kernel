use crate::kernel::error::kernel_error::KernelError;
use ring::digest::{Context as DigestContext, SHA512};
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct Integrity {}

impl Integrity {
    pub fn new() -> Self {
        Integrity {}
    }

    pub fn verify(&self, data: &[u8], checksum: &[u8]) -> Result<(), KernelError> {
        let mut context = DigestContext::new(&SHA512);
        context.update(data);
        let computed = context.finish().as_ref().to_vec();
        if computed == checksum {
            Ok(())
        } else {
            Err(KernelError::IntegrityError("Checksum verification failed".to_string()))
        }
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;