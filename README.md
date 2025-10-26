# hash_finder — Parallel SHA-256 Hash Searcher

A multithreaded Rust program that searches for integers whose SHA-256 hashes end with a specific number of hexadecimal zeros.
This project demonstrates practical **CPU-bound parallelism**, **safe concurrency**, and **graceful synchronization** in Rust.

---

## Overview

`hash_finder` distributes the search space across multiple threads, each hashing a different sequence of integers.
Once the required number of matches (`F`) is found, all threads stop automatically.

It’s a self-contained example of:

- **Work partitioning**
- **Thread coordination with atomic flags**
- **Channel-based result aggregation**
- **Custom thread pool usage**

---

## Features

- Configurable parameters (`-N`, `-F`, `-T`)
- Parallelized SHA-256 hashing
- Safe synchronization (`Arc`, `Mutex`, `AtomicBool`, `mpsc`)
- Graceful shutdown once enough hashes are found
- Logging via `env_logger` (`RUST_LOG=debug` for detailed output)
- Deterministic workload partitioning (no overlaps between threads)

---

## Command-Line Usage

```bash
./hash_finder -N <zeros> -F <count> [-T <threads>]
```

### Parameters

| Flag | Description | Default |
|------|--------------|----------|
| `-N`, `--n` | Number of trailing hexadecimal zeros to match | `1` |
| `-F`, `--f` | Number of valid hashes (pairs) to find | `1` |
| `-T`, `--threads` | Number of threads to use | Half of logical CPU cores |

---

## Example

```bash
./hash_finder -N 3 -F 6
```

### Example Output

```text
2664, "2c42682f8501a1eb74ec04f888c5013ae73fbe3ddae91dfa3bf4ee87e197d000"
6057, "c88c2352dedc2ea5287f4cafe2fb6ee909bcf319bc36ffe4aac15f23b8200000"
9771, "d5866ad8707fbd0f6f06b332948fdbf8cc745bffd6d20aa123c32e19c23fd000"
10918, "3fc62ee84da12260a52da11212704f9d4d4e2d7736f892affc96c8e9e8fda000"
14727, "b16b9a2b9c169304950c16129e2033bb0458d48db1ca9c6e3e806fb6e3022000"
14877, "52c9b407dbdcef832e85799b492dc7abf4d47262941f70a6d9491ae09032e000"
```

All hashes correctly end with three zeros (`000`).

---

## Algorithm

Each thread searches a disjoint sequence of integers:

```
Thread #i → x = i, i + step, i + 2×step, ...
where step = total_threads
```

This guarantees **no overlap** between workers.

### Core Components

| Component | Role |
|------------|------|
| **`ThreadPool`** | Distributes tasks to worker threads |
| **`find_hash`** | Worker routine performing SHA-256 hashing |
| **`stop_flag`** | Shared atomic flag signaling when to stop |
| **`mpsc::channel`** | Transfers results to collector thread |
| **Collector thread** | Gathers valid hashes and triggers stop |

---

## Implementation Details

- **Hashing:**
  Uses the [`sha2`](https://crates.io/crates/sha2) crate (`Sha256`) to hash integer values in little-endian byte order.

- **Concurrency model:**
  - Shared stop flag: `Arc<AtomicBool>`
  - Results channel: `mpsc::channel`
  - Memory ordering: workers use `Acquire`, collector uses `Release`

- **Graceful termination:**
  Collector sets `stop_flag` after `F` results are received.
  Workers exit automatically at the next flag check.

- **Logging:**
  Built with [`log`](https://docs.rs/log) + [`env_logger`](https://docs.rs/env_logger)
  Example:
  ```bash
  RUST_LOG=debug ./hash_finder -N 3 -F 6
  ```

---

## Build & Run

```bash
cargo build --release
./target/release/hash_finder -N 4 -F 10
```

Enable verbose logging:
```bash
RUST_LOG=debug ./target/release/hash_finder -N 4 -F 10
```

---

## Project Structure

```
hash_finder/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs       # CLI, argument parsing, hashing logic
    └── lib.rs        # Custom thread pool (from Rust book example)
```
