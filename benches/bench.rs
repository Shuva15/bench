use criterion::{black_box, criterion_group, criterion_main, Criterion};
use bench::*;

const ITER: usize = 9000;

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

fn threaded_read_iter(c: &mut Criterion) {
    let mut group = c.benchmark_group("ThreadedReadIter");
    group.bench_function("hashmap_threaded_rwlock_read_iter", |b| b.iter(|| hashmap_threaded_rwlock_read_iter(ITER)));

    group.bench_function("hashmap_threaded_mutex_read_iter", |b| b.iter(|| hashmap_threaded_mutex_read_iter(ITER)));

    group.bench_function("dashmap_threaded_read_iter", |b| b.iter(|| dashmap_threaded_read_iter(ITER)));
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

criterion_group!(hashmap, hashmap_bench);
criterion_group!(dashmap, dashmap_bench);
criterion_group!(rayon, rayon_bench);
criterion_group!(range, hashmap_bench_range);
criterion_group!(read, threaded_read);
criterion_group!(iter, threaded_read_iter);
criterion_group!(delete, delete_bench);
criterion_group!(sets, bench_sets);
criterion_main!(hashmap, dashmap, rayon, range, read, delete, iter, sets);