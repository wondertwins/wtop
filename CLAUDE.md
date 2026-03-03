# wtop

A Rust TUI application that monitors dedicated git worktrees in real-time. Built with ratatui and crossterm.

## What it does

Displays a table of all git worktrees for a given repository, showing:
- Worktree name and branch
- File status summary (M/A/D/?? counts, or "clean")
- Diff stats (+added / -removed lines)
- Abbreviated path

Auto-refreshes every 3 seconds. Uses a btop-inspired color scheme (cyan accents, dark background).

## Architecture

```
src/
  main.rs   — Entry point, terminal setup/teardown, event loop (poll 100ms, tick 3s)
  app.rs    — AppState struct, keyboard handling, refresh logic
  git.rs    — Shells out to git CLI for worktree list, status, and diff numstat
  ui.rs     — Ratatui rendering: header bar, worktree table, footer keybinds
```

## Key dependencies

- **ratatui 0.30** — TUI framework
- **crossterm 0.28** — Terminal backend
- **clap 4.5** — CLI argument parsing (derive feature)
- **anyhow** — Error handling

## Build & run

```sh
cargo build
cargo run -- [path-to-repo]   # defaults to current directory
```

## Keybindings

| Key     | Action       |
|---------|--------------|
| q       | Quit         |
| j / Down | Select next  |
| k / Up  | Select prev  |
| g       | Jump to top  |
| G       | Jump to bottom |
| r       | Manual refresh |
| Ctrl+C  | Quit         |

## Git interaction

All git data is gathered by shelling out to the `git` CLI (not libgit2):
- `git worktree list --porcelain` — enumerate worktrees
- `git status --porcelain` — per-worktree file statuses
- `git diff --numstat` + `git diff --numstat --cached` — line-level diff stats

## Conventions

- Rust 2021 edition
- No async runtime — synchronous event loop with `crossterm::event::poll`
- `#[allow(dead_code)]` on struct fields that are collected but not yet displayed (head, is_bare, FileDiffStat.path, FileStatus.path)
- Error display: git errors shown in a red-bordered error panel in the TUI
