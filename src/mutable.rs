use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Debug, Clone)]
pub struct MutData<T> {
    data: Arc<RwLock<T>>,
}

impl<T> MutData<T> {
    pub fn new(data: T) -> Self {
        Self { data: Arc::new(RwLock::new(data)) }
    }

    pub fn get(&self) -> RwLockReadGuard<T> {
        self.data.read().expect("todo: not panic")
    }

    pub fn try_get(&self) -> Option<RwLockReadGuard<T>> {
        self.data.read().ok()
    }

    pub fn get_mut(&self) -> RwLockWriteGuard<T> {
        self.data.write().expect("todo: not panic")
    }

    pub fn try_get_mut(&self) -> Option<RwLockWriteGuard<T>> {
        self.data.write().ok()
    }
} 