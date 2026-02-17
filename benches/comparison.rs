//! Benchmark suite comparing revm and PolkaVM execution performance

use alloy_primitives::U256;
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use evm_polkavm_bench::{
    contracts::{self, WarpContract},
    evm_runner::RevmExecutor,
    polkavm_runner::PolkaVmExecutor,
};

/// Benchmark arithmetic operations on revm
fn bench_revm_arithmetic(c: &mut Criterion) {
    let mut group = c.benchmark_group("arithmetic/revm");
    
    // Load bytecode
    let bytecode = match contracts::load_evm_bytecode(WarpContract::Arithmetic) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping revm arithmetic benchmark: {}", e);
            return;
        }
    };

    // Benchmark compute function
    group.bench_function("compute", |b| {
        let mut executor = RevmExecutor::new();
        executor.deploy(bytecode.clone()).unwrap();
        let calldata = contracts::arithmetic::encode_compute(
            U256::from(12345),
            U256::from(6789),
        );
        
        b.iter(|| {
            executor.call(black_box(calldata.clone())).unwrap()
        });
    });

    // Benchmark computeMany with different iteration counts
    for iterations in [100u64, 500, 1000] {
        group.throughput(Throughput::Elements(iterations));
        group.bench_with_input(
            BenchmarkId::new("computeMany", iterations),
            &iterations,
            |b, &iters| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::arithmetic::encode_compute_many(U256::from(iters));
                
                b.iter(|| {
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark loop operations on revm
fn bench_revm_loop(c: &mut Criterion) {
    let mut group = c.benchmark_group("loop/revm");
    
    let bytecode = match contracts::load_evm_bytecode(WarpContract::Loop) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping revm loop benchmark: {}", e);
            return;
        }
    };

    // Simple loop benchmarks
    for n in [100u64, 500, 1000] {
        group.throughput(Throughput::Elements(n));
        group.bench_with_input(
            BenchmarkId::new("simpleLoop", n),
            &n,
            |b, &n| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::loop_contract::encode_simple_loop(U256::from(n));
                
                b.iter(|| {
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    // Nested loop benchmarks (smaller N due to O(n^2))
    for n in [10u64, 20, 50] {
        group.throughput(Throughput::Elements(n * n));
        group.bench_with_input(
            BenchmarkId::new("nestedLoop", n),
            &n,
            |b, &n| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::loop_contract::encode_nested_loop(U256::from(n));
                
                b.iter(|| {
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark storage operations on revm
fn bench_revm_storage(c: &mut Criterion) {
    let mut group = c.benchmark_group("storage/revm");
    
    let bytecode = match contracts::load_evm_bytecode(WarpContract::Storage) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping revm storage benchmark: {}", e);
            return;
        }
    };

    // Write sequential benchmarks
    for count in [10u64, 50, 100] {
        group.throughput(Throughput::Elements(count));
        group.bench_with_input(
            BenchmarkId::new("writeSequential", count),
            &count,
            |b, &count| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::storage::encode_write_sequential(U256::from(count));
                
                b.iter(|| {
                    executor.reset_storage();
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    // Write-read interleaved benchmarks
    for iterations in [10u64, 20, 50] {
        group.throughput(Throughput::Elements(iterations * 2)); // read + write
        group.bench_with_input(
            BenchmarkId::new("writeRead", iterations),
            &iterations,
            |b, &iterations| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::storage::encode_write_read(U256::from(iterations));
                
                b.iter(|| {
                    executor.reset_storage();
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark arithmetic operations on PolkaVM
fn bench_polkavm_arithmetic(c: &mut Criterion) {
    let mut group = c.benchmark_group("arithmetic/polkavm");
    
    let bytecode = match contracts::load_polkavm_bytecode(WarpContract::Arithmetic) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping PolkaVM arithmetic benchmark: {}", e);
            return;
        }
    };

    let mut executor = match PolkaVmExecutor::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create PolkaVM executor: {}", e);
            return;
        }
    };

    let module = match executor.load_module(&bytecode) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to load PolkaVM module: {}", e);
            return;
        }
    };

    // Benchmark compute function
    group.bench_function("compute", |b| {
        let calldata = contracts::arithmetic::encode_compute(
            U256::from(12345),
            U256::from(6789),
        );
        
        b.iter(|| {
            executor.call_with_data(
                black_box(&module),
                black_box(&calldata),
            ).unwrap()
        });
    });

    // Benchmark computeMany
    for iterations in [100u64, 500, 1000] {
        group.throughput(Throughput::Elements(iterations));
        group.bench_with_input(
            BenchmarkId::new("computeMany", iterations),
            &iterations,
            |b, &iters| {
                let calldata = contracts::arithmetic::encode_compute_many(U256::from(iters));
                
                b.iter(|| {
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark loop operations on PolkaVM
fn bench_polkavm_loop(c: &mut Criterion) {
    let mut group = c.benchmark_group("loop/polkavm");
    
    let bytecode = match contracts::load_polkavm_bytecode(WarpContract::Loop) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping PolkaVM loop benchmark: {}", e);
            return;
        }
    };

    let mut executor = match PolkaVmExecutor::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create PolkaVM executor: {}", e);
            return;
        }
    };

    let module = match executor.load_module(&bytecode) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to load PolkaVM module: {}", e);
            return;
        }
    };

    // Simple loop benchmarks
    for n in [100u64, 500, 1000] {
        group.throughput(Throughput::Elements(n));
        group.bench_with_input(
            BenchmarkId::new("simpleLoop", n),
            &n,
            |b, &n| {
                let calldata = contracts::loop_contract::encode_simple_loop(U256::from(n));
                
                b.iter(|| {
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    // Nested loop benchmarks
    for n in [10u64, 20, 50] {
        group.throughput(Throughput::Elements(n * n));
        group.bench_with_input(
            BenchmarkId::new("nestedLoop", n),
            &n,
            |b, &n| {
                let calldata = contracts::loop_contract::encode_nested_loop(U256::from(n));
                
                b.iter(|| {
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark storage operations on PolkaVM
fn bench_polkavm_storage(c: &mut Criterion) {
    let mut group = c.benchmark_group("storage/polkavm");
    
    let bytecode = match contracts::load_polkavm_bytecode(WarpContract::Storage) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping PolkaVM storage benchmark: {}", e);
            return;
        }
    };

    let mut executor = match PolkaVmExecutor::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create PolkaVM executor: {}", e);
            return;
        }
    };

    let module = match executor.load_module(&bytecode) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to load PolkaVM module: {}", e);
            return;
        }
    };

    // Write sequential benchmarks
    for count in [10u64, 50, 100] {
        group.throughput(Throughput::Elements(count));
        group.bench_with_input(
            BenchmarkId::new("writeSequential", count),
            &count,
            |b, &count| {
                let calldata = contracts::storage::encode_write_sequential(U256::from(count));
                
                b.iter(|| {
                    executor.reset_storage();
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    // Write-read interleaved benchmarks
    for iterations in [10u64, 20, 50] {
        group.throughput(Throughput::Elements(iterations * 2));
        group.bench_with_input(
            BenchmarkId::new("writeRead", iterations),
            &iterations,
            |b, &iterations| {
                let calldata = contracts::storage::encode_write_read(U256::from(iterations));
                
                b.iter(|| {
                    executor.reset_storage();
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark keccak256 operations on revm
fn bench_revm_keccak(c: &mut Criterion) {
    let mut group = c.benchmark_group("keccak/revm");
    
    let bytecode = match contracts::load_evm_bytecode(WarpContract::Keccak256) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping revm keccak benchmark: {}", e);
            return;
        }
    };

    // Benchmark hashMany with different iteration counts
    for iterations in [10u64, 100, 500, 1000] {
        group.throughput(Throughput::Elements(iterations));
        group.bench_with_input(
            BenchmarkId::new("hashMany", iterations),
            &iterations,
            |b, &iters| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::keccak256::encode_hash_many(U256::from(iters));
                
                b.iter(|| {
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    // Benchmark hashVariableSize with different data sizes
    for size in [32u64, 128, 512, 1024] {
        group.bench_with_input(
            BenchmarkId::new("hashVariableSize", size),
            &size,
            |b, &size| {
                let mut executor = RevmExecutor::new();
                executor.deploy(bytecode.clone()).unwrap();
                let calldata = contracts::keccak256::encode_hash_variable_size(U256::from(size));
                
                b.iter(|| {
                    executor.call(black_box(calldata.clone())).unwrap()
                });
            },
        );
    }

    group.finish();
}

/// Benchmark keccak256 operations on PolkaVM
fn bench_polkavm_keccak(c: &mut Criterion) {
    let mut group = c.benchmark_group("keccak/polkavm");
    
    let bytecode = match contracts::load_polkavm_bytecode(WarpContract::Keccak256) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Skipping PolkaVM keccak benchmark: {}", e);
            return;
        }
    };

    let mut executor = match PolkaVmExecutor::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create PolkaVM executor: {}", e);
            return;
        }
    };

    let module = match executor.load_module(&bytecode) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to load PolkaVM module: {}", e);
            return;
        }
    };

    // Benchmark hashMany with different iteration counts
    for iterations in [10u64, 100, 500, 1000] {
        group.throughput(Throughput::Elements(iterations));
        group.bench_with_input(
            BenchmarkId::new("hashMany", iterations),
            &iterations,
            |b, &iters| {
                let calldata = contracts::keccak256::encode_hash_many(U256::from(iters));
                
                b.iter(|| {
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    // Benchmark hashVariableSize with different data sizes
    for size in [32u64, 128, 512, 1024] {
        group.bench_with_input(
            BenchmarkId::new("hashVariableSize", size),
            &size,
            |b, &size| {
                let calldata = contracts::keccak256::encode_hash_variable_size(U256::from(size));
                
                b.iter(|| {
                    executor.call_with_data(
                        black_box(&module),
                        black_box(&calldata),
                    ).unwrap()
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    revm_benches,
    bench_revm_arithmetic,
    bench_revm_loop,
    bench_revm_storage,
    bench_revm_keccak,
);

criterion_group!(
    polkavm_benches,
    bench_polkavm_arithmetic,
    bench_polkavm_loop,
    bench_polkavm_storage,
    bench_polkavm_keccak,
);

criterion_main!(revm_benches, polkavm_benches);
