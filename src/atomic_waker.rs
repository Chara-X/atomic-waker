use std::{sync, task};
/// [atomic_waker::AtomicWaker]
pub struct AtomicWaker(sync::Mutex<Option<task::Waker>>);
impl AtomicWaker {
    /// [atomic_waker::AtomicWaker::new]
    pub const fn new() -> AtomicWaker {
        Self(sync::Mutex::new(None))
    }
    /// [atomic_waker::AtomicWaker::register]
    pub fn register(&self, waker: &task::Waker) {
        self.0.lock().unwrap().replace(waker.clone());
    }
    /// [atomic_waker::AtomicWaker::wake]
    pub fn wake(&self) {
        if let Some(waker) = self.take() {
            waker.wake();
        }
    }
    /// [atomic_waker::AtomicWaker::take]
    pub fn take(&self) -> Option<task::Waker> {
        self.0.lock().unwrap().take()
    }
}
