use std::sync::{
    Arc, Mutex, RwLock,
    atomic::{AtomicUsize, Ordering},
};
use rayon::prelude::*;


pub fn atomic_increment(r_max: usize) {
    let counter = AtomicUsize::new(0);
    for _ in 0..r_max {
        counter.fetch_add(1, Ordering::Relaxed);
    }
}

pub fn mutex_increment(r_max: usize) {
    let counter = Mutex::new(0);
    for _ in 0..r_max {
        *counter.lock().unwrap() += 1;
    }
}

pub fn rwlock_increment(r_max: usize) {
    let counter = RwLock::new(0);
    for _ in 0..r_max {
        *counter.write().unwrap() += 1;
    }
}

pub fn arc_atomic_threaded(r_max: usize) {
    let counter = Arc::new(AtomicUsize::new(0));
    (0..r_max).into_par_iter().for_each(|_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
}

pub fn arc_mutex_threaded(r_max: usize) {
    let counter = Arc::new(Mutex::new(0));
    (0..r_max).into_par_iter().for_each(|_| {
        *counter.lock().unwrap() += 1;
    });
}
