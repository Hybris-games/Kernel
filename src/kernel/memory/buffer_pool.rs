// src/kernel/memory/buffer_pool.rs
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// BufferPool manages a reusable pool of buffers for efficient memory allocation.
pub struct BufferPool {
    buffers: Arc<Mutex<VecDeque<Vec<u8>>>>,
    buffer_size: usize,
    max_buffers: usize,
}

impl BufferPool {
    pub fn new(buffer_size: usize, max_buffers: usize) -> Self {
        BufferPool {
            buffers: Arc::new(Mutex::new(VecDeque::new())),
            buffer_size,
            max_buffers,
        }
    }

    pub fn allocate(&self) -> Vec<u8> {
        let mut buffers = self.buffers.lock().unwrap();
        if let Some(buf) = buffers.pop_front() {
            buf
        } else {
            vec![0; self.buffer_size]
        }
    }

    pub fn release(&self, mut buf: Vec<u8>) {
        buf.clear();
        let mut buffers = self.buffers.lock().unwrap();
        if buffers.len() < self.max_buffers {
            buffers.push_back(buf);
        }
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;