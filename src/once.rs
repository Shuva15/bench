use std::sync::{Once, OnceLock, LazyLock};
use rayon::*;

// Shared statics
static ONCE: Once = Once::new();
static ONCE_LOCK: OnceLock<Vec<u8>> = OnceLock::new();
static LAZY: LazyLock<Vec<u8>> = LazyLock::new(|| vec![42u8; 1_000_000]);


pub fn once_init_single() {
    ONCE.call_once(|| {
        let _ = vec![0u8; 1_000_000];
    });
}

pub fn once_lock_init_single() {
    let _ = ONCE_LOCK.get_or_init(|| vec![0u8; 1_000_000]);
}

pub fn lazy_lock_init_single() {
    let _ = &*LAZY;
}

pub fn once_concurrent_init(num_threads: usize) {
    scope(|s| {
        for _ in 0..num_threads {
            s.spawn(|_| {
                ONCE.call_once(|| {
                    let _ = vec![0u8; 1_000_000];
                });
            });
        }
    });
}

pub fn once_lock_concurrent_init(num_threads: usize) {
    scope(|s| {
        for _ in 0..num_threads {
            s.spawn(|_| {
                let _ = ONCE_LOCK.get_or_init(|| vec![0u8; 1_000_000]);
            });
        }
    });
}

pub fn lazy_lock_concurrent_init(num_threads: usize) {
    scope(|s| {
        for _ in 0..num_threads {
            s.spawn(|_| {
                let _ = &*LAZY;
            });
        }
    });
}

pub fn once_hot_read_many(num_threads: usize) {
    ONCE.call_once(|| {});
    rayon::scope(|s| {
        for _ in 0..num_threads {
            s.spawn(|_| {
                ONCE.call_once(|| {});
            });
        }
    });
}

pub fn once_lock_hot_read_many(num_threads: usize) {
    let _ = ONCE_LOCK.get_or_init(|| vec![1u8; 1]);
    rayon::scope(|s| {
        for _ in 0..num_threads {
            s.spawn(|_| {
                let _ = ONCE_LOCK.get();
            });
        }
    });
}
