# Benchmarks

Command:

```sh
cargo run --release -p tpt-mathlib-tools --example bench -- <N>
```

Machine: Windows 11, 20 logical threads, Rust 1.100.1, release profile.
Workload: `synth::spine_chain(N)`, a chain of N spine theorems.

| Measurement | N = 200 | N = 1000 |
| --- | --- | --- |
| Graph build | 0.061 ms | 0.188 ms |
| Topological order | 0.017 ms | 0.057 ms |
| Index build | 0.884 ms | 4.043 ms |
| Search, 200 queries | 3.108 ms (0.016 ms/query) | 15.802 ms (0.079 ms/query) |
| Check, sequential | 3.096 ms (0.015 ms/theorem) | 14.171 ms (0.014 ms/theorem) |
| Check, rayon | 1.823 ms (0.009 ms/theorem) | 3.572 ms (0.004 ms/theorem) |
| Speedup (seq / par) | 1.70× | 3.97× |

The bench asserts that the sequential and parallel results agree. These are
single runs on a shared machine. Treat them as indicative, not as a
statistical result. Criterion-based benchmarking is not wired up.
