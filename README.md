# wasm-experiments

Benchmarks, prototypes, and things that did not
work, for Rust -> WASM (2021).

What I am tracking:
- startup cost of a 1 MiB module vs a 100 KiB one
- linear-memory growth vs pre-allocated
- string marshalling: pass-by-pointer + length
  wins every time
- what breaks with `wasm-pack 0.9`

Results go in `results/` as plain text, one file
per run date.
