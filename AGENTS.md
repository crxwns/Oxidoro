# Agent Instructions for Oxidoro

## Build & Test Commands

- **Build**: `cargo build`
- **Run**: `cargo run`
- **Test all**: `cargo test`
- **Test single**: `cargo test <test_name> -- --exact`
- **Check only**: `cargo check`
- **Lint/Format check**: `cargo clippy`
- **Format code**: `cargo fmt`

## Architecture & Structure

- **Project type**: Rust binary TUI pomodoro timer
- **Edition**: 2024 (latest)
- **Main entry point**: `src/main.rs`
- **Build output**: `target/` directory
- **Key components**: 
  - `App` struct: state management (timers, edit modes, session tracking)
  - `EditMode` enum: UI state for customizing work/rest durations
  - `TimerState` enum: Running/Paused/Idle states
  - 7-segment display rendering for large timer visualization
  - `tokio` async runtime for event handling and UI updates
  - `ratatui` for TUI rendering, `crossterm` for terminal control
- **Dependencies**: ratatui, tokio, crossterm, atty

## Code Style Guidelines

- **Language**: Rust 2024 edition
- **Formatting**: Use `cargo fmt` (follows Rust standard conventions)
- **Linting**: Pass `cargo clippy` with no warnings
- **Naming**: Use snake_case for functions/variables, PascalCase for types
- **Error handling**: Use Result<T, E> for fallible operations; prefer `?` operator over unwrap()
- **Comments**: Use `//` for inline, `///` for doc comments on public items
- **Imports**: Organize using `use` statements at file top, avoid wildcard imports
- **No external rules**: No .cursor/rules, CLAUDE.md, or other agent rule files exist

## Feature Highlights

- Default 25/5 pomodoro sessions with customizable durations
- Full pause/resume/reset functionality
- Edit work/rest times with arrow keys ([w] Edit Work, [e] Edit Rest)
- 7-segment display for prominent time visualization
- Auto-switch between work and rest sessions
