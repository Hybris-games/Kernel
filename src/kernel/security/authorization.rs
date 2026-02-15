use crate::kernel::error::kernel_error::KernelError;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
use crate::kernel::transaction::transaction_code::TransactionCode;
use std::collections::HashMap;
use std::sync::RwLock;

#[derive(Clone, Debug)]
pub struct AuthorizationObject {
    pub object: String,
    pub fields: HashMap<String, Vec<String>>,
}

#[derive(Clone, Debug)]
pub struct PermissionProfile {
    auth_objects: Vec<AuthorizationObject>,
}

pub struct Authorization {
    user_permissions: RwLock<HashMap<String, PermissionProfile>>,
}

impl Authorization {
    pub fn new() -> Self {
        Authorization {
            user_permissions: RwLock::new(HashMap::new()),
        }
    }

    pub fn assign_profile(&self, username: String, profile: PermissionProfile) {
        let mut perms = self.user_permissions.write().unwrap();
        perms.insert(username, profile);
    }

    // Checks if a user has permission for a tcode, simulating SAP auth check.
    pub fn check_permission(&self, username: &str, tcode: &TransactionCode) -> Result<(), KernelError> {
        let perms = self.user_permissions.read().unwrap();
        if let Some(profile) = perms.get(username) {
            let required_object = Self::get_required_auth_object(tcode);
            if profile.auth_objects.iter().any(|obj| obj.object == required_object.object &&
                obj.fields.get("ACTVT").map_or(false, |acts| acts.contains(&required_object.fields["ACTVT"][0]))) {
                Ok(())
            } else {
                Err(KernelError::SecurityError("Missing authorization".to_string()))
            }
        } else {
            Err(KernelError::SecurityError("No permissions assigned".to_string()))
        }
    }

    fn get_required_auth_object(tcode: &TransactionCode) -> AuthorizationObject {
        match tcode {
            TransactionCode::VA01 => AuthorizationObject {
                object: "V_VBAK_VKO".to_string(),
                fields: [("ACTVT".to_string(), vec!["01".to_string()])].iter().cloned().collect(),
            },
            // Add others similarly
            _ => AuthorizationObject {
                object: "GENERIC".to_string(),
                fields: [("ACTVT".to_string(), vec!["03".to_string()])].iter().cloned().collect(),
            },
        }
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;