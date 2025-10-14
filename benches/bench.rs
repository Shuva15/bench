use criterion::{black_box, criterion_group, criterion_main, Criterion};
use bench::locks::*;
use bench::atomic::*;
use bench::once::*;
use bench::channel::*;
use bench::condition::*;

const ITER: usize = 1000;
const N_THREADS: usize = 8;
const MESSAGES: usize = 100_000;

fn hashmap_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("HashMap");
    group.bench_function("hashmap_simple", |b| b.iter(|| hashmap_simple(black_box(ITER))));

    group.bench_function("hashmap_prealloc", |b| b.iter(|| hashmap_prealloc(black_box(ITER))));
    group.finish();
}

fn dashmap_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("DashMap");
    group.bench_function("dashmap_simple", |b| b.iter(|| dashmap_simple(ITER)));

    group.bench_function("dashmap_prealloc", |b| b.iter(|| dashmap_prealloc(ITER)));
    group.finish();
}

fn rayon_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("Rayon");
    group.bench_function("hashmap_threaded_arc_mutex", |b| {
        b.iter(|| hashmap_threaded(ITER))
    });
    group.bench_function("hashmap_threaded_rwlock", |b| {
        b.iter(|| hashmap_threaded_rwlock(ITER))
    });
    group.bench_function("dashmap_threaded", |b| b.iter(|| dashmap_threaded(ITER)));
    group.finish();
}

fn hashmap_bench_range(c: &mut Criterion) {
    let mut group = c.benchmark_group("HashMapRangeQuery");
    group.bench_function("hashmap_range_query_simple", |b| b.iter(|| hashmap_range_query_simple(ITER)));

    group.bench_function("hashmap_range_query_prealloc", |b| b.iter(|| hashmap_range_query_prealloc(ITER)));

    group.bench_function("dashmap_range_query_simple", |b| b.iter(|| dashmap_range_query_simple(ITER)));

    group.bench_function("dashmap_range_query_prealloc", |b| b.iter(|| dashmap_range_query_prealloc(ITER)));
    group.finish();
}

fn threaded_read(c: &mut Criterion) {
    let mut group = c.benchmark_group("ThreadedRead");
    group.bench_function("hashmap_threaded_rwlock_read", |b| b.iter(|| hashmap_threaded_rwlock_read(ITER)));

    group.bench_function("hashmap_threaded_mutex_read", |b| b.iter(|| hashmap_threaded_mutex_read(ITER)));

    group.bench_function("dashmap_threaded_read", |b| b.iter(|| dashmap_threaded_read(ITER)));
    group.finish();
}

fn threaded_read_iter(c: &mut Criterion) {
    let mut group = c.benchmark_group("ThreadedReadIter");
    group.bench_function("hashmap_threaded_rwlock_read_iter", |b| b.iter(|| hashmap_threaded_rwlock_read_iter(ITER)));

    group.bench_function("hashmap_threaded_mutex_read_iter", |b| b.iter(|| hashmap_threaded_mutex_read_iter(ITER)));

    group.bench_function("dashmap_threaded_read_iter", |b| b.iter(|| dashmap_threaded_read_iter(ITER)));
    group.finish();
}

fn delete_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("Deletion");

    group.bench_function("hashmap_delete_threaded_mutex", |b| {
        b.iter(|| hashmap_delete_threaded(ITER))
    });
    group.bench_function("hashmap_delete_threaded_rwlock", |b| {
        b.iter(|| hashmap_delete_threaded_rwlock(ITER))
    });
    group.bench_function("dashmap_delete_threaded", |b| {
        b.iter(|| dashmap_delete_threaded(ITER))
    });

    group.finish();
}



fn bench_sets(c: &mut Criterion) {
    let mut group = c.benchmark_group("Set Benchmarks");

    group.bench_function("HashSet Insert Single", |b| b.iter(|| hashset_insert_single(ITER)));
    group.bench_function("BTreeSet Insert Single", |b| b.iter(|| btreeset_insert_single(ITER)));

    group.bench_function("HashSet Lookup Single", |b| b.iter(|| hashset_lookup_single(ITER)));
    group.bench_function("BTreeSet Lookup Single", |b| b.iter(|| btreeset_lookup_single(ITER)));

    group.bench_function("HashSet Range Query Single", |b| b.iter(|| hashset_range_query_single(ITER)));
    group.bench_function("BTreeSet Range Query Single", |b| b.iter(|| btreeset_range_query_single(ITER)));

    group.bench_function("HashSet Insert Threaded", |b| b.iter(|| hashset_insert_threaded(ITER)));
    group.bench_function("BTreeSet Insert Threaded", |b| b.iter(|| btreeset_insert_threaded(ITER)));

    group.bench_function("HashSet Lookup Threaded", |b| b.iter(|| hashset_lookup_threaded(ITER)));
    group.bench_function("BTreeSet Lookup Threaded", |b| b.iter(|| btreeset_lookup_threaded(ITER)));

    group.finish();
}

fn atomic_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("Atomic vs Locking");

    group.bench_function("atomic_increment", |b| {
        b.iter(|| atomic_increment(black_box(ITER)));
    });

    group.bench_function("mutex_increment", |b| {
        b.iter(|| mutex_increment(black_box(ITER)));
    });

    group.bench_function("rwlock_increment", |b| {
        b.iter(|| rwlock_increment(black_box(ITER)));
    });

    group.bench_function("arc_atomic_threaded", |b| {
        b.iter(|| arc_atomic_threaded(black_box(ITER)));
    });

    group.bench_function("arc_mutex_threaded", |b| {
        b.iter(|| arc_mutex_threaded(black_box(ITER)));
    });

    group.finish();
}

fn once_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("Once Real Benchmarks");

    group.bench_function("Once init single", |b| b.iter(|| once_init_single()));
    group.bench_function("OnceLock init single", |b| b.iter(|| once_lock_init_single()));
    group.bench_function("LazyLock init single", |b| b.iter(|| lazy_lock_init_single()));

    group.bench_function("Once concurrent init", |b| {
        b.iter(|| once_concurrent_init(N_THREADS))
    });
    group.bench_function("OnceLock concurrent init", |b| {
        b.iter(|| once_lock_concurrent_init(N_THREADS))
    });
    group.bench_function("LazyLock concurrent init", |b| {
        b.iter(|| lazy_lock_concurrent_init(N_THREADS))
    });

    group.bench_function("Once hot read", |b| {
        b.iter(|| once_hot_read_many(N_THREADS))
    });
    group.bench_function("OnceLock hot read", |b| {
        b.iter(|| once_lock_hot_read_many(N_THREADS))
    });

    group.finish();
}

fn sync_channels(c: &mut Criterion) {
    let mut group = c.benchmark_group("Sync Channels");

    group.bench_function("std_mpsc", |b| {
        b.iter(|| std_mpsc_bench(black_box(N_THREADS), black_box(MESSAGES)))
    });

    group.bench_function("crossbeam_unbounded", |b| {
        b.iter(|| crossbeam_unbounded_bench(black_box(N_THREADS), black_box(MESSAGES)))
    });

    group.bench_function("crossbeam_bounded", |b| {
        b.iter(|| crossbeam_bounded_bench(black_box(N_THREADS), black_box(MESSAGES), black_box(1024)))
    });

    group.finish();
}

fn barrier_bench_group(c: &mut Criterion) {
    const THREADS: usize = 8;
    let mut group = c.benchmark_group("Barrier");
    group.bench_function("barrier_wait", |b| {
        b.iter(|| barrier_benchmark(black_box(1000), black_box(THREADS)))
    });
    group.finish();
}



criterion_group!(hashmap, hashmap_bench);
criterion_group!(dashmap, dashmap_bench);
criterion_group!(rayon, rayon_bench);
criterion_group!(range, hashmap_bench_range);
criterion_group!(read, threaded_read);
criterion_group!(iter, threaded_read_iter);
criterion_group!(delete, delete_bench);
criterion_group!(sets, bench_sets);
criterion_group!(atomic, atomic_benchmarks);
criterion_group!(once, once_bench);
criterion_group!(sync_c, sync_channels);
criterion_group!(barrier, barrier_bench_group);

criterion_main!(hashmap, dashmap, rayon, range, read, delete, iter, sets, atomic, once, sync_c, barrier);