use std::{
    collections::HashMap,
    sync::{Arc, Mutex, RwLock},
};

use dashmap::DashMap;
use rayon::prelude::*;

// item insert tests
pub fn hashmap_simple(r_max: usize) {
    let mut benchmap = HashMap::new();
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
}

pub fn hashmap_prealloc(r_max: usize) {
    let mut benchmap = HashMap::with_capacity(r_max);
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
}

pub fn dashmap_simple(r_max: usize) {
    let benchmap = DashMap::new();
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
}

pub fn dashmap_prealloc(r_max: usize) {
    let benchmap = DashMap::with_capacity(r_max);
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
}

pub fn hashmap_threaded(r_max: usize) {
    let benchmap = Arc::new(Mutex::new(HashMap::new()));

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.lock().unwrap().insert(i, i);
    });
}

pub fn hashmap_threaded_rwlock(r_max: usize) {
    let benchmap = Arc::new(RwLock::new(HashMap::new()));

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.write().unwrap().insert(i, i);
    });
}

pub fn dashmap_threaded(r_max: usize) {
    let benchmap = DashMap::new();

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.insert(i, i);
    });
}

pub fn hashmap_range_query_simple(r_max: usize) {
    let mut benchmap = HashMap::new();
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
    let _ = benchmap
        .iter()
        .filter(|(k, _)| *k > &(r_max / 2))
        .map(|(_, v)| *v)
        .sum::<usize>();
}

pub fn hashmap_range_query_prealloc(r_max: usize) {
    let mut benchmap = HashMap::with_capacity(r_max);
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
    let _ = benchmap
        .iter()
        .filter(|(k, _)| *k > &(r_max / 2))
        .map(|(_, v)| *v)
        .sum::<usize>();
}

pub fn dashmap_range_query_simple(r_max: usize) {
    let benchmap = DashMap::new();
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
    let _ = benchmap
        .iter()
        .filter(|k| *k.key() > r_max / 2)
        .map(|v| *v.value())
        .sum::<usize>();
}

pub fn dashmap_range_query_prealloc(r_max: usize) {
    let benchmap = DashMap::with_capacity(r_max);
    for num in 0..r_max {
        benchmap.insert(num, num);
    }
    let _ = benchmap
        .iter()
        .filter(|k| *k.key() > r_max / 2)
        .map(|v| *v.value())
        .sum::<usize>();
}

pub fn hashmap_threaded_rwlock_read(r_max: usize) {
    let benchmap = Arc::new(RwLock::new(HashMap::new()));

    (0..r_max).into_par_iter().for_each(|i| {
        let mut map = benchmap.write().unwrap();
        map.insert(i, i);
    });

    (0..r_max).into_par_iter().for_each(|i| {
        let map = benchmap.read().unwrap();
        if let Some(&v) = map.get(&i) {
            if v > r_max / 2 {
                //
            }
        }
    });
}

pub fn hashmap_threaded_mutex_read(r_max: usize) {
    let benchmap = Arc::new(Mutex::new(HashMap::new()));

    (0..r_max).into_par_iter().for_each(|i| {
        let mut map = benchmap.lock().unwrap();
        map.insert(i, i);
    });

    (0..r_max).into_par_iter().for_each(|i| {
        let map = benchmap.lock().unwrap();
        if let Some(&v) = map.get(&i) {
            if v > r_max / 2 {
                //
            }
        }
    });
}

pub fn dashmap_threaded_read(r_max: usize) {
    let benchmap = Arc::new(DashMap::new());

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.insert(i, i);
    });

    (0..r_max).into_par_iter().for_each(|i| {
        if let Some(v) = benchmap.get(&i) {
            if *v > r_max / 2 {
                //
            }
        }
    });
}

pub fn hashmap_delete_threaded(r_max: usize) {
    let benchmap = Arc::new(Mutex::new(
        (0..r_max).map(|i| (i, i)).collect::<HashMap<_, _>>(),
    ));

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.lock().unwrap().remove(&i);
    });
}

pub fn hashmap_delete_threaded_rwlock(r_max: usize) {
    let benchmap = RwLock::new((0..r_max).map(|i| (i, i)).collect::<HashMap<_, _>>());

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.write().unwrap().remove(&i);
    });
}

pub fn dashmap_delete_threaded(r_max: usize) {
    let benchmap = DashMap::new();
    for i in 0..r_max {
        benchmap.insert(i, i);
    }

    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.remove(&i);
    });
}

// Dashmap is slower here

pub fn hashmap_threaded_rwlock_read_iter(r_max: usize) {
    let benchmap = Arc::new(RwLock::new(HashMap::new()));
    (0..r_max).into_par_iter().for_each(|i| {
        let mut map = benchmap.write().unwrap();
        map.insert(i, i);
    });
    (0..r_max).into_par_iter().for_each(|_| {
        let map = benchmap.read().unwrap();
        let _ = map.iter().filter(|(k, _)| *k > &(r_max / 2)).count();
    });
}
pub fn hashmap_threaded_mutex_read_iter(r_max: usize) {
    let benchmap = Arc::new(Mutex::new(HashMap::new()));
    (0..r_max).into_par_iter().for_each(|i| {
        let mut map = benchmap.lock().unwrap();
        map.insert(i, i);
    });
    (0..r_max).into_par_iter().for_each(|_| {
        let map = benchmap.lock().unwrap();
        let _ = map.iter().filter(|(k, _)| *k > &(r_max / 2)).count();
    });
}
pub fn dashmap_threaded_read_iter(r_max: usize) {
    let benchmap = Arc::new(DashMap::new());
    (0..r_max).into_par_iter().for_each(|i| {
        benchmap.insert(i, i);
    });
    (0..r_max).into_par_iter().for_each(|_| {
        let _ = benchmap.iter().filter(|k| *k.key() > (r_max / 2)).count();
    });
}
