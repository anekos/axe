# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

`axe` is a Rust CLI tool that watches files for modifications and re-runs a specified command when changes are detected. It uses the `patrol` crate (from a git dependency) for file watching and `argparse` for CLI argument parsing.

## Build Commands

- `cargo build` — debug build
- `cargo build --release --features notification` — release build with desktop notifications (libnotify)
- `cargo build --release` — release build without notifications
- `cargo test` — run tests
- `cargo clippy` — lint (pre-commit hook runs both test and clippy via cargo-husky)
- `cross build --release --target x86_64-unknown-linux-musl` — static musl build
- `nix build` / `nix develop` — Nix flake support available

## Architecture

The binary is a single-threaded event loop with a spawned signal handler thread:

- **`main.rs`** — Entry point. Sets up signal handling (SIGTERM/SIGQUIT/SIGINT) in the main thread and spawns the file-watching loop in a separate thread. The `Process` struct is shared between threads to allow signal-based termination of child processes.
- **`args.rs`** — Parses CLI arguments. Handles the `--` separator between watch targets and command line. Supports `%` (changed file), `%N` (Nth target), and `%%` (literal %) placeholders in commands.
- **`app.rs`** — Core event loop. Receives file change events from `patrol`, constructs and spawns commands via `setsid` (process group leader), and manages sync vs async execution modes.
- **`process.rs`** — Thread-safe wrapper (`Arc<Mutex>`) around a child process PID. Handles killing process groups with configurable signals (SIGTERM default, SIGKILL via `--kill`).
- **`types.rs`** — `AppOption` (parsed CLI options) and `Part` enum (command template parts: literal, changed-file placeholder, positional placeholder).
- **`errors.rs`** — `AppError` enum using `thiserror`.
- **`display.rs`** — Colored terminal output using `deco` crate. Shows timestamps, elapsed time, status codes, and separator lines.

## Key Design Details

- Child processes are launched via `setsid` so they run in their own process group, enabling group-wide signal delivery on termination (`kill(-pid, signal)`).
- The `notification` feature flag is optional and gates `libnotify` integration. It is not included in the default feature set.
- The `patrol` dependency is pinned to a specific git revision.
