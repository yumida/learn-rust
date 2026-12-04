---
name: learn-rust-handover
description: Use when working in the LearnRust repo.
version: 1.0.0
author: Hermes Agent
license: MIT
platforms: [windows]
metadata:
  hermes:
    tags: [rust, education, playground, axum, sqlite, handover]
---

# LearnRust handover skill

Use when the user asks you to work in the LearnRust repo. Full human handover:
`docs/HANDOVER.md` (repo root). This file is the operating manual; verify with real
commands before reporting done.

## When to Use

- Any request in `C:\Projects\AI\LearnRust`: onboarding modules, playground samples,
  the TaskBoard app, tests, Windows Rust/Node tooling, git/PR workflow, adding
  samples or modules, or documentation/handover.

## Hard constraints

- Default: modify files only. Do NOT commit, push, open a PR, or merge unless the user
  explicitly says so. The user reviews the diff and runs e2e.
- Respond in Indonesian, terse/imperative; no pleasantries. Technical identifiers stay English.
- Never guess credentials or commit tokens/secrets. If auth fails, report and ask.
- Verify by execution. Never claim done without build/test/sample/run output. Report pass/total.
- Worktree is shared/volatile; check `git status` before edits. Don't reformat unrelated files.
- YAGNI; deletion over addition; keep dependency count minimal.

## Repo map

- 01-08: learning modules. Root Cargo workspace includes 01-08. Most have
  README/Cargo.toml/src/main.rs; 02/03/08 have exercises.
- 09-advanced: 12 std-only samples in `samples/` + `notes.json`; no Cargo.toml;
  served by web-compiler via `GET /samples/09`.
- 10-final-app: standalone crate/workspace (axum + rusqlite bundled), lib+bin, 4 tests, README.
- web-compiler: Node static/rustc runner on 127.0.0.1:7878; 30 samples (18 embedded + 12 from 09).
- shared/: run_exercise.sh, compile.sh.
- Root README; docs/HANDOVER.md; agents/learn-rust/SKILL.md.

## Environment (Windows)

- rustc/cargo 1.100.1. PATH may need
  `export PATH="/c/Users/Engineer/.cargo/bin:$PATH"`.
- MSVC Build Tools installed; rusqlite bundled builds (slow first time).
- python3 missing; use node/curl.
- Native tools don't get MSYS `/c/...` translation: use `C:/...` for rustc/cargo/node
  args; `/tmp` may be invalid for native tools.
- CRLF autocrlf warnings are normal. Junk `nul` files can break `git add`; remove them.
- Ignored: `target/**`, `08-final-project/dependencies/`, `todos.json`, `*.db`,
  `web-compiler/nul`.

## Commands

- Playground:
  - `cd web-compiler && node server.js` (background); open http://127.0.0.1:7878/
  - `curl -s http://127.0.0.1:7878/samples/09` → 12 entries.
  - Restart after server.js edits; port conflict → netstat/taskkill.
- 09 sample:
  - `rustc --edition 2021 -O -o C:/path/x.exe 09-advanced/samples/x.rs && C:/path/x.exe`
  - or POST `{code}` to `/run`.
- App:
  - `cd 10-final-app && cargo test` (4 passed)
  - `cargo run` (SQLite taskboard.db); `set TASK_DB=memory`; `BIND=127.0.0.1:3000`.
- Modules:
  - `bash shared/run_exercise.sh 01-foundations` or `cargo run --manifest-path ...`
  - root workspace 01-08; 09 is not a Cargo project; 10 is standalone.

## Adding a 09 sample

1. `09-advanced/samples/NN-name.rs`: std-only, no stdin/external files, deterministic,
   <5s, clear output, header comment.
2. Add an entry to notes.json: `file`, `name`, `title`, `notes` (3-6 Indonesian bullets).
3. Verify: `curl /samples/09` count; POST each code to `/run` (0 exit); browser dropdown
   count = 18 + N, notes render, run output.
4. Update the 09-advanced README table and root README if needed.

No crates in playground; framework/database/package examples belong in 10 or a standalone
Cargo project.

## Adding a learning module

- Small std module: `NN-name/` with Cargo.toml, README.md, src/main.rs, exercises/ if
  needed; add to root members. No empty members (need src/main.rs or src/lib.rs).
- Heavy-crate app: standalone crate with its own `[workspace]` (like 10); document
  run/test separately.
- Each module needs a README with theory, syntax comparison, run instructions, exercises.

## 10-final-app conventions

- Layers: domain (private fields, TaskId, Status, TaskDraft, TaskFilter,
  Entity/Auditable, TaskExt), repo (trait + Memory/Sqlite), service (generic
  TaskService<R>, stats), stats (Mutex), web (axum DTOs/handlers/AppError), main
  (wire/serve).
- Add endpoint: DTO/handler in web.rs, route, test in tests/taskboard.rs; keep
  400/404/500 mapping.
- rusqlite uses i64 for IDs (u64 has no ToSql/FromSql): convert `as i64` / `as u64`.
- Never hold a Mutex guard and call a method that locks the same mutex again (deadlock;
  the old sqlite update_status bug). Query within the same guard or release first.
- Axum 0.8: `/tasks/{id}`, State, Query, Json, Router::with_state.
- 10 has its own `[workspace]`; build/test from its directory.

## Git/PR

- Upstream has an initial README commit; local main was rebased onto it. Direct upstream
  push may 403; fork remote + feature branch + PR is the workflow.
- Current: PR #1 open/mergeable; branch add-playground-and-app; local main tracks the
  fork branch. Update by `git push` (after rebase/merge origin/main as needed). No force
  push; no merge/commit unless asked.
- .gitignore: target, 08 vendor, todos.json, *.db, web-compiler/nul. Don't commit artifacts.
- If `git add` fails on `nul`, remove the file and retry.

## Verification gates

- Docs-only: check every local link/path exists; commands match repo; no stale counts.
- Playground: 30 samples; new sample compiles/runs via /run; notes present; browser updates.
- 09: compile+run each sample; report OK/total.
- 10: cargo test 4/4, cargo build; optionally run server and curl endpoints.
- Modules: build/run touched module; workspace change → cargo check --workspace.
- Git: clean/intentional status, no secrets/artifacts; if PR requested, report URL and
  verification; no merge unless asked.

## Handover checklist

- Fresh clone: install Rust + MSVC + Node; start playground (30 samples); run
  cargo test/run in 10; run one module; read docs/HANDOVER.md and this skill.
- For 08 fresh clone: dependencies/ is gitignored; cargo vendor or adjust
  .cargo/config for an online build.
- If upstream changes: fetch/rebase onto origin/main, resolve README conflicts, push
  branch, update PR.
