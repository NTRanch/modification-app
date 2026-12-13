# CLAUDE.md — modification-app

Read `AGENTS.md` first — it is the primary instruction file for this
repository. Do not assume another instruction file was auto-loaded.
If anything here conflicts with `AGENTS.md`, surface the conflict
instead of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- Skills discovery: Claude Code skills for this repo, if added, live
  under `.claude/skills/`; none are present in the current tree.
- Memory: durable notes belong under `.agents/memory/` if that
  directory is introduced; check there before re-deriving facts.
- Preferred verification route, per the README: `cargo build`,
  `cargo test`, and `cargo run --bin modapp-smoke` (scripted session;
  prints the smoke line). The test suite exercises the determinism
  trajectory fixture.
- Keep story content as data in `data/modapp-dynamics.ron` over the
  single state-table resolver — no bespoke scene code.
