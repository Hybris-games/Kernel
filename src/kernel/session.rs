use uuid::Uuid;
use ring::digest::{Context as DigestContext, SHA256};
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct Session {
    id: Uuid,
    user: String,
    hash: Vec<u8>,
}

impl Session {
    pub fn new() -> Self {
        let id = Uuid::new_v4();
        let mut context = DigestContext::new(&SHA256);
        context.update(id.as_bytes());
        let hash = context.finish().as_ref().to_vec();
        Session {
            id,
            user: "anonymous".to_string(),
            hash,
        }
    }

    pub fn from_hash(hash: Vec<u8>) -> Self {
        Session {
            id: Uuid::nil(),
            user: "hashed".to_string(),
            hash,
        }
    }

    pub fn set_user(&mut self, user: String) {
        self.user = user;
        let mut context = DigestContext::new(&SHA256);
        context.update(self.id.as_bytes());
        context.update(self.user.as_bytes());
        self.hash = context.finish().as_ref().to_vec();
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn hash(&self) -> &Vec<u8> {
        &self.hash
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;