# EVM vs PolkaVM Benchmark

A Rust benchmark suite comparing the execution performance of [revm](https://github.com/bluealloy/revm) (Ethereum Virtual Machine) and [PolkaVM](https://github.com/paritytech/polkavm) (Polkadot's RISC-V VM) when running identical Solidity smart contracts.

## Overview

This project compiles the same Solidity contracts to both EVM bytecode and PolkaVM (RISC-V) bytecode, then benchmarks their execution side-by-side using [Criterion.rs](https://github.com/bheisler/criterion.rs).

**Key components:**

- **revm** (v19): Rust-native EVM interpreter, executing standard EVM bytecode
- **PolkaVM** (v0.30): RISC-V based VM from Polkadot, executing bytecode compiled by [foundry-polkavm](https://paritytech.github.io/foundry-book-polkadot/)
- **Four test contracts**: Arithmetic, Loop, Storage, and Keccak256 operations
- **Execution model**: PolkaVM runner mirrors [pallet-revive](https://github.com/paritytech/polkadot-sdk/tree/master/substrate/frame/revive) — using `RawInstance` with an interrupt-based syscall dispatch loop
- **Optimization**: Compiler backend with sandbox disabled, pre-built syscall dispatch table for O(1) lookup

## Project Structure

```
evm-polkavm-bench/
├── contracts/
│   ├── src/                        # Solidity source files
│   │   ├── Arithmetic.sol          #   Pure arithmetic operations
│   │   ├── Loop.sol                #   Loop variants (simple, nested, while)
│   │   ├── Storage.sol             #   Storage read/write operations
│   │   └── Keccak256.sol           #   Keccak256 hashing operations
│   └── bytecode/
│       ├── evm/                    # Pre-compiled EVM bytecode (.bin)
│       └── polkavm/                # Pre-compiled PolkaVM bytecode (.polkavm)
├── src/
│   ├── lib.rs                      # Library entry point
│   ├── contracts.rs                # Bytecode loading & ABI encoding
│   ├── evm_runner.rs               # revm executor wrapper
│   └── polkavm_runner.rs           # PolkaVM executor (pallet-revive style)
├── benches/
│   └── comparison.rs               # Criterion benchmark suite
├── scripts/
│   └── compile.sh                  # Unified compilation script
├── Cargo.toml
└── foundry.toml
```

## Prerequisites

- **Rust** (stable, 1.75+)
- **foundry-polkavm** — for compiling Solidity to both EVM and PolkaVM bytecode
  - Install: https://paritytech.github.io/foundry-book-polkadot/

## Compiling Contracts

Pre-compiled bytecode is included in `contracts/bytecode/`. To recompile:

```bash
# Compile both EVM and PolkaVM bytecode
./scripts/compile.sh

# Compile EVM only
./scripts/compile.sh evm

# Compile PolkaVM only
./scripts/compile.sh polkavm
```

The script uses `forge` from foundry-polkavm:
- **EVM**: `forge build` → extracts `deployedBytecode` from JSON artifacts
- **PolkaVM**: `forge build --resolc-compile` → extracts PolkaVM binary from JSON artifacts

## Running Benchmarks

```bash
# Run all benchmarks
cargo bench

# Run specific benchmark group
cargo bench -- "arithmetic"
cargo bench -- "loop"
cargo bench -- "storage"
cargo bench -- "keccak"

# Quick validation (no measurement, just checks benchmarks run)
cargo bench -- --test

# Run unit tests (cross-validates EVM and PolkaVM produce identical output)
cargo test
```

## Benchmark Results

> Measured on Linux (WSL2 Ubuntu 20.04). All times are **median** values from 100 samples.

### 1. Arithmetic Operations

| Benchmark | revm | PolkaVM | Ratio |
|---|---|---|---|
| `compute` (single call) | 14.5 µs | 762 µs | PVM 53x slower |
| `computeMany(100)` | 140 µs | 703 µs | PVM 5.0x slower |
| `computeMany(500)` | 713 µs | 868 µs | PVM 1.2x slower |
| `computeMany(1000)` | 1,216 µs | **1,090 µs** | **PVM 1.1x faster** |

**Per-iteration cost** (isolated from startup overhead using 500→1000 delta):

| | Startup Overhead | Per-Iteration Cost |
|---|---|---|
| revm | ~10 µs | 1.01 µs |
| PolkaVM | ~570 µs | 0.44 µs |

**Finding**: PolkaVM's raw computation is **~2.3x faster** per iteration than revm. At 1000 iterations, PolkaVM already outperforms revm overall.

### 2. Loop Operations

| Benchmark | revm | PolkaVM | Ratio |
|---|---|---|---|
| `simpleLoop(100)` | 23.6 µs | 627 µs | PVM 26.5x slower |
| `simpleLoop(500)` | 87.2 µs | 651 µs | PVM 7.5x slower |
| `simpleLoop(1000)` | 159.1 µs | 647 µs | PVM 4.1x slower |
| `nestedLoop(10)` (100 iters) | 45.0 µs | 634 µs | PVM 14.1x slower |
| `nestedLoop(20)` (400 iters) | 142.4 µs | 641 µs | PVM 4.5x slower |
| `nestedLoop(50)` (2500 iters) | 901 µs | **721 µs** | **PVM 1.25x faster** |

**Per-iteration cost**:

| | Startup Overhead | Per-Iteration Cost |
|---|---|---|
| revm | ~9 µs | 0.144 µs |
| PolkaVM | ~630 µs | 0.038 µs |

**Finding**: PolkaVM executes each loop iteration **3.8x faster** than revm. The crossover point is ~5,800 iterations — beyond that, PolkaVM is faster overall. At `nestedLoop(50)` (2,500 iterations), PolkaVM already wins because the nested loop body is heavier per iteration.

**Why RISC-V loops are faster**: EVM is a stack machine — each comparison requires `PUSH, SWAP, GT, JUMPI` (4 opcodes). RISC-V uses a single `blt` branch instruction. A simple `sum += i` loop body takes ~8-10 EVM opcodes but only 3-4 RISC-V instructions.

### 3. Storage Operations

| Benchmark | revm | PolkaVM | Ratio |
|---|---|---|---|
| `writeSequential(10)` | 28.1 µs | 2,766 µs (2.8 ms) | PVM 98x slower |
| `writeSequential(50)` | 101 µs | 6,590 µs (6.6 ms) | PVM 65x slower |
| `writeSequential(100)` | 187 µs | 8,158 µs (8.2 ms) | PVM 44x slower |
| `writeRead(10)` | 40.5 µs | 3,818 µs (3.8 ms) | PVM 94x slower |
| `writeRead(20)` | 70.8 µs | 6,947 µs (6.9 ms) | PVM 98x slower |
| `writeRead(50)` | 153 µs | 9,973 µs (10.0 ms) | PVM 65x slower |

**Per-operation cost**:

| | Startup Overhead | Per-Write Cost | Per-(Write+Read) Cost |
|---|---|---|---|
| revm | ~10 µs | 1.22 µs | 1.50 µs |
| PolkaVM | ~1,532 µs | 37.6 µs | 119.9 µs |

**Finding**: Storage is PolkaVM's biggest weakness — **31x slower per write, 80x slower per write+read cycle**. Unlike pure computation, this gap does **not** shrink with scale because every storage operation requires a full syscall round-trip.

**Root cause**: Both VMs use in-memory `HashMap` storage. The difference is purely in the access path:

```
revm SSTORE:   interpreter → HashMap::insert (same address space)
PolkaVM:       RISC-V code → ecall interrupt → exit interpreter → symbol lookup
               → read registers → read_memory_into (32B key + 32B value)
               → HashMap::insert → write return register → resume interpreter
```

Each storage syscall crosses the host/guest boundary with ~64 bytes of memory copying.

### 4. Keccak256 Hashing

#### Iterative hashing (`hashMany` — chain-hash the previous result N times)

| Benchmark | revm | PolkaVM | Ratio |
|---|---|---|---|
| `hashMany(10)` | 21.3 µs | 1,442 µs (1.4 ms) | PVM 68x slower |
| `hashMany(100)` | 131 µs | 6,514 µs (6.5 ms) | PVM 50x slower |
| `hashMany(500)` | 564 µs | 15,981 µs (16.0 ms) | PVM 28x slower |
| `hashMany(1000)` | 1,146 µs | 29,630 µs (29.6 ms) | PVM 26x slower |

#### Single hash with variable input size (`hashVariableSize`)

| Data Size | revm | PolkaVM | Ratio |
|---|---|---|---|
| 32 bytes | 19.2 µs | 825 µs | PVM 43x slower |
| 128 bytes | 41.0 µs | 887 µs | PVM 22x slower |
| 512 bytes | 137 µs | 856 µs | PVM 6.3x slower |
| 1024 bytes | 253 µs | 922 µs | PVM 3.6x slower |

**Finding**: Keccak256 performance is dominated by syscall overhead. Each `hash_keccak_256` call in PolkaVM requires a full Ecalli interrupt round-trip including input memory copy from guest to host and output memory copy back. In revm, keccak256 is a native precompile operating in the same address space.

For `hashMany`, the gap shrinks from 68x to 26x as iteration count grows because the per-call startup overhead is amortized over more syscalls. For `hashVariableSize`, the gap shrinks from 43x (32B) to 3.6x (1024B) because the actual hash computation time grows relative to syscall overhead.

## Summary

| Dimension | revm Advantage | PolkaVM Advantage |
|---|---|---|
| Short calls (<1ms) | Very low startup (~10 µs) | — |
| Long computation (>1K iters) | — | RISC-V instructions ~2.3x faster per iteration |
| Storage operations | No isolation overhead, direct HashMap access | — |
| Keccak256 hashing | Native precompile, no boundary crossing | — |
| Architecture | No sandbox = zero boundary cost | RISC-V register machine more efficient than EVM stack machine |

**Bottom line**: PolkaVM has high per-call startup cost (~700 µs) due to instance creation and initialization, but its RISC-V instruction execution is faster than EVM interpretation. For compute-heavy contracts, PolkaVM can outperform revm. For storage-heavy or syscall-heavy contracts (storage, hashing), the host/guest boundary overhead dominates.

## Ethereum Protocol Suitability Analysis for PolkaVM

Based on our benchmark results, we can assess which types of Ethereum protocols would benefit from deployment on PolkaVM versus those that would suffer performance penalties.

### Well-Suited for PolkaVM

These protocol categories are **compute-intensive with minimal syscall usage**, making them ideal for PolkaVM's faster RISC-V instruction execution:

| Protocol Category | Examples | Why It Fits |
|---|---|---|
| **ZK Proof Verifiers** | Tornado Cash Verifier, zkSync proof verification, Groth16/PLONK verifiers | Pure elliptic curve math, no storage, no hashing in hot path |
| **Signature Aggregation** | BLS signature verification, EIP-4337 bundler aggregation | Compute-heavy cryptographic operations |
| **On-chain Game Logic** | Dark Forest, on-chain chess/poker engines | Complex game-tree evaluation, pure computation |
| **Mathematical Libraries** | PRBMath, ABDKMath64x64 | Fixed-point/floating-point arithmetic |
| **Oracle Aggregation** | Chainlink median computation, TWAP calculation | Statistical computation over data arrays |
| **Sorting & Search Algorithms** | On-chain auction settlement, order matching | Loop-heavy algorithmic processing |
| **AI/ML Inference** | On-chain neural network forward pass, decision trees | Matrix multiplication, activation functions |

### Partially Suited for PolkaVM

These protocols have a **mix of computation and storage/syscall operations**. Performance depends on the ratio:

| Protocol Category | Examples | Trade-off |
|---|---|---|
| **Curve StableSwap** | Curve Finance | `get_D()` and `get_y()` iterative algorithms are compute-heavy, but `exchange()` requires balance storage updates |
| **Complex AMM Math** | Balancer weighted pools | Weight calculations are compute-heavy, but swaps touch storage |
| **Merkle Proof Verification** | Airdrop claims, cross-chain bridge verification | Hash path verification is compute-oriented, but claiming writes storage |
| **Account Abstraction** | EIP-4337 wallets | Signature verification is compute-heavy, but nonce/paymaster logic touches storage |

### Not Suited for PolkaVM

These protocols are **storage-intensive or syscall-heavy**, where PolkaVM's boundary overhead would cause significant performance degradation:

| Protocol Category | Examples | Why It Doesn't Fit |
|---|---|---|
| **AMM DEX** | Uniswap V2/V3, SushiSwap | Every swap: 2+ SSTORE (balances), SLOAD (reserves), keccak (pair address) |
| **Lending Protocols** | Aave, Compound | Borrow/repay: multiple SSTORE (collateral, debt, interest rate state) |
| **Token Contracts** | ERC20, ERC777 | `transfer()` = 2x SSTORE (sender - receiver balances) |
| **NFT Marketplaces** | OpenSea Seaport, Blur | ERC721 transfers + order matching = many SSTORE operations |
| **Governance** | OpenZeppelin Governor, Compound Governor | Vote recording = SSTORE per vote, proposal state updates |
| **Vault/Yield Protocols** | Yearn, Convex, ERC-4626 | Deposit/withdraw: share calculation + multiple balance SSTORE |
| **ENS / Name Services** | ENS, Unstoppable Domains | Name resolution = SLOAD-heavy, registration = SSTORE-heavy |

### Design Recommendations

For protocol developers considering PolkaVM deployment:

1. **Separate compute from storage** — Isolate computation-heavy logic into dedicated contracts that can fully leverage PolkaVM's RISC-V speed, while keeping storage operations minimal.
2. **Batch storage operations** — Reduce the number of individual syscalls by batching reads/writes where the contract design allows.
3. **Prefer large compute blocks** — PolkaVM's ~700 µs startup cost is amortized over longer computations. Contracts that perform >1000 iterations of work per call will see the best performance.
4. **Avoid frequent small hashes** — If a contract hashes many small inputs, consider restructuring to hash larger buffers less frequently.

### Why PolkaVM Uses Interpreter Mode

PolkaVM supports JIT compilation, but pallet-revive forces interpreter mode (`BackendKind::Interpreter`) for blockchain execution due to:

1. **Determinism** — All nodes must produce identical results; JIT can vary across CPU architectures
2. **Security** — JIT generates native machine code at runtime, increasing the attack surface
3. **Gas metering** — Synchronous per-instruction gas counting is simpler and more accurate in interpreter mode

## Technical Notes

- **PolkaVM executor** mirrors `pallet-revive` from [polkadot-sdk](https://github.com/paritytech/polkadot-sdk): `RawInstance` + interrupt loop + `Ecalli` syscall dispatch
- **Host functions implemented**: `call_data_size`, `call_data_load`, `call_data_copy`, `seal_return`, `consume_all_gas`, `value_transferred`, `set_immutable_data`, `get_immutable_data`, `get_storage_or_zero`, `set_storage_or_clear`, `hash_keccak_256`, and context stubs
- **Gas limit**: 300M gas for both VMs (configurable in `evm_runner.rs` and `polkavm_runner.rs`)
- **Storage backend**: In-memory `HashMap` for both VMs (no disk I/O)
- **Solidity compiler**: foundry-polkavm (`forge build` for EVM, `forge build --resolc-compile` for PolkaVM)

## License

MIT
