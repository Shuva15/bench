use crossbeam_channel::{bounded, unbounded};
use rayon::prelude::*;
use std::sync::mpsc;
//use tokio::runtime::Runtime;
//use tokio::sync::{broadcast, mpsc as tokio_mpsc, oneshot};

pub fn std_mpsc_bench(n: usize, msgs: usize) {
    let (tx, rx) = mpsc::channel();

    (0..n).into_par_iter().for_each(|_| {
        for i in 0..msgs {
            tx.send(i).unwrap();
        }
    });

    let mut _sum = 0;
    for _ in 0..n * msgs {
        _sum += rx.recv().unwrap();
    }
}

pub fn crossbeam_unbounded_bench(n: usize, msgs: usize) {
    let (tx, rx) = unbounded();

    (0..n).into_par_iter().for_each(|_| {
        for i in 0..msgs {
            tx.send(i).unwrap();
        }
    });

    let mut _sum = 0;
    for _ in 0..n * msgs {
        _sum += rx.recv().unwrap();
    }
}

pub fn crossbeam_bounded_bench(n: usize, msgs: usize, cap: usize) {
    let (tx, rx) = bounded(cap);

    // Spawn consumer first
    let handle = std::thread::spawn(move || {
        let mut sum = 0;
        for _ in 0..n * msgs {
            sum += rx.recv().unwrap();
        }
        sum
    });

    // Producers in parallel
    (0..n).into_par_iter().for_each(|_| {
        for i in 0..msgs {
            tx.send(i).unwrap();
        }
    });

    let _sum = handle.join().unwrap();
}
