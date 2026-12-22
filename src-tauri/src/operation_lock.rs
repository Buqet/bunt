use std::sync::{Mutex, MutexGuard};

/// Serializes one backend's complete lifecycle transition without sharing locks across backends.
pub(crate) struct OperationLock {
    name: &'static str,
    inner: Mutex<()>,
}

impl OperationLock {
    pub(crate) const fn new(name: &'static str) -> Self {
        Self {
            name,
            inner: Mutex::new(()),
        }
    }

    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, ()>, String> {
        self.inner
            .lock()
            .map_err(|_| format!("Блокировка операций {} повреждена.", self.name))
    }
}

#[cfg(test)]
mod tests {
    use super::OperationLock;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[test]
    fn serializes_lifecycle_operations() {
        let lock = Arc::new(OperationLock::new("test"));
        let active = Arc::new(AtomicUsize::new(0));
        let maximum = Arc::new(AtomicUsize::new(0));
        let workers: Vec<_> = (0..2)
            .map(|_| {
                let lock = Arc::clone(&lock);
                let active = Arc::clone(&active);
                let maximum = Arc::clone(&maximum);
                std::thread::spawn(move || {
                    let _guard = lock.lock().unwrap();
                    let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                    maximum.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    active.fetch_sub(1, Ordering::SeqCst);
                })
            })
            .collect();

        for worker in workers {
            worker.join().unwrap();
        }

        assert_eq!(maximum.load(Ordering::SeqCst), 1);
    }
}
