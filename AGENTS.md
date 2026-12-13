# AGENTS.md — modification-app

## What this repo is

`modification-app` — the `torogao-modapp` crate. A clean-room,
from-measurement reimplementation of the systems of the
**Modification App** (build 0.12.3; Godot 4.7.1), built for the
Torogao remake programme by Nice Thoughts Ranch. No assets, text, or
code from the studied game are included: the story structure and
tuning in `data/modapp-dynamics.ron` were measured from the original
build (via GDRE decompilation records) and rebuilt as estate-authored
data and Rust systems.

License: BSD 2-Clause (see `LICENSE`). Version 0.5.0 — procedure
alignment: this crate adopts the amended `local-remake-a-game`
procedure (the Phase 2 amendments of 2026-12-02); version stamp only,
no dynamics or behaviour changes at that stamp.

## Layout

- `src/` — the crate's Rust code; `src/main.rs` is the
  `modapp-smoke` binary.
- `data/modapp-dynamics.ron` — the measured story structure and tuning.
- `tests/` — the test suite (it exercises the trajectory fixture).
- `docs/PHORGE-PLAN.md` — plan document in `docs/`.
- `Cargo.toml` — single-crate workspace manifest.
- `flake.nix` / `flake.lock` — reproducible dev environment (fleet pin).

## What the crate models

- A phone-hub story DAG of 39 nodes, with menus gated by level, time
  slot, and flags, resolved by a per-node state-table resolver.
- A four-slot day clock; a node may only start at its exact slot, and
  starting it consumes the rest of the day.
- The gated TP economy and per-node state deltas: content as data over
  one resolver, never bespoke scene code.

## Build / test / run

```sh
cargo build
cargo test
cargo run --bin modapp-smoke   # scripted session; prints the smoke line
```

Manifest facts: package `torogao-modapp`, workspace package edition
2024, `rust-version = "1.85"`, version 0.5.0, license BSD-2-Clause,
resolver 3; dependencies `ron = "0.8"` and `serde` (workspace).

## Conventions

- Dual-target law: the programme ships every title on native Linux
  **and** Android from this one crate plus its data file. Platform
  shells bind to the crate; systems and data live here only.
- Determinism: a fixed input stream replays to a fixed trajectory
  hash, exercised by the test suite; the same hash must match on
  Linux and Android (the programme's S7 gate).
- Content stays data over the one resolver — never bespoke scene code.

## Agent memory and skills

- Durable agent notes belong under `.agents/memory/` if that
  directory is introduced; check there before re-deriving facts.
- Repo-local skills, if added, live in the conventional skills slots
  (`.agents/skills/` for generic agents, `.claude/skills/` for
  Claude Code); none are present in the current tree.
