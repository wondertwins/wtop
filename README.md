# 🌳 wtop

A `htop`-style TUI for monitoring your dedicated git worktrees.

## 😤 The Problem

When you're running Docker containers, dev servers, or other long-lived processes tied to a git checkout, the standard worktree workflow falls apart. Every time you create a new worktree for a branch, you have to:

- 🐳 Spin up new containers
- ⏳ Wait for builds and installs
- 🔧 Reconfigure URLs and ports
- 💥 Tear it all down when you're done

This is slow, repetitive, and breaks your flow.

## 💡 The Dedicated Worktree Approach

Instead of creating and destroying worktrees constantly, keep a small set of **dedicated worktrees** with a fixed purpose:

| Worktree | Purpose |
|----------|---------|
| `main` | 🏠 Always tracks `main` — your stable reference |
| `feature-1` | 🚀 Active feature work — just switch branches when you move on |
| `feature-2` | 🔀 Second feature slot for parallel work |
| `pr-review` | 👀 Checking out PRs to review without touching your feature work |

Each worktree keeps its Docker containers, mounted volumes, and URLs alive. When you start a new feature, you don't create a new worktree — you just `git switch` inside an existing one. No container restarts, no rebuilds, no reconfiguration. ✨

## 📊 What wtop Does

`wtop` gives you a single dashboard to monitor all of your dedicated worktrees at a glance:

- 🔀 Which branch each worktree is on
- ✅ Dirty/clean status with file-level breakdown
- ➕➖ Lines added/removed across staged and unstaged changes
- 🔄 Auto-refreshes every 3 seconds

## 📦 Install

```sh
cargo install --path .
```

## 🚀 Usage

```sh
wtop              # monitor worktrees for the current repo
wtop /path/to/repo  # monitor a specific repo
```

## ⌨️ Keybindings

| Key | Action |
|-----|--------|
| `q` | 🚪 Quit |
| `j` / `k` | ⬆️⬇️ Navigate up/down |
| `g` / `G` | ⏫⏬ Jump to top/bottom |
| `r` | 🔄 Manual refresh |
