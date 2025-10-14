use std::sync::{Arc, Barrier};

pub fn barrier_benchmark(iter: usize, threads: usize) {
    let barrier = Arc::new(Barrier::new(threads));
    let mut handles = vec![];

    for _ in 0..threads {
        let c = Arc::clone(&barrier);
        handles.push(std::thread::spawn(move || {
            for _ in 0..iter {
                c.wait();
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
}

// pub fn condvar_signal_benchmark(iter: usize, threads: usize) {
    
// }

