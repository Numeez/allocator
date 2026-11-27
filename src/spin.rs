use std::{
    cell::UnsafeCell,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicBool, Ordering},
};

pub struct SpinLock<T> {
    flag: AtomicBool,
    data: UnsafeCell<T>,
}

pub struct SpinLockGuard<'a, T> {
    lock: &'a SpinLock<T>,
}
impl<T> Drop for SpinLockGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.flag.store(false, Ordering::Release);
    }
}

impl<T> Deref for SpinLockGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.lock.data.get() }
    }
}
impl<T> DerefMut for SpinLockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> SpinLock<T> {
    pub const fn new(data: T) -> Self {
        Self {
            flag: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }
    pub fn lock(&self) -> SpinLockGuard<'_, T> {
        loop {
            if self
                .flag
                .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
            {
                return SpinLockGuard { lock: self };
            }
            std::hint::spin_loop();
        }
    }
}

unsafe impl<T: Send> Sync for SpinLock<T> {}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test_spin_lock() {
        static COUNTER: SpinLock<u64> = SpinLock::new(0);
        let mut result = vec![];
        for _ in 0..4 {
            let thread = std::thread::spawn(|| {
                for _ in 0..100_000 {
                    let mut guard = COUNTER.lock();
                    *guard += 1;
                }
            });
            result.push(thread);
        }
        for handle in result {
            handle.join().unwrap();
        }
        assert_eq!(*COUNTER.lock(), 400_000)
    }
}
