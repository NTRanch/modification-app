# Benchmarks

Machine: primo, 13th Gen Intel Core i7-13620H, 16 threads, 62 GiB RAM; cargo 1.100.0 (Arch rust 1:1.100.0-1).
Harness: hand-rolled on `std::time` (`benches/hot_paths.rs`, `harness = false`), zero new dependencies. Benches run in the bench (release) profile; examples run in the dev profile.
Load caveat: primo was under heavy multi-lane load when these numbers were measured (2026-11-27 night). Treat every number as a baseline, not a peak figure.


Workload definitions (deterministic day loop over the measured dynamics tables: four Morning nodes, a room move, four Afternoon nodes — 8 node plays per run; the crate has no fixture module, so the loop is built directly on the public `Game` surface):

- `day_loop`: one full two-path day loop, repeated 201 times.
- `twin_run_determinism`: two day loops plus a final-state hash compare.

Measured (2026-11-27):

- day_loop: 201 reps in 126.0 ms — **626.9 µs/rep**
- twin_run_determinism: 2 loops in 1.01 ms, hashes equal

Example (`examples/headless_run.rs`): `steps=8 hash=6c3cd0b1b02d4664`, identical on re-run.
