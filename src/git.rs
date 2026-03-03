use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct WorktreeInfo {
    pub path: PathBuf,
    pub branch: String,
    #[allow(dead_code)]
    pub head: String,
    #[allow(dead_code)]
    pub is_bare: bool,
    pub file_statuses: Vec<FileStatus>,
    #[allow(dead_code)]
    pub diff_stats: Vec<FileDiffStat>,
    pub total_added: usize,
    pub total_removed: usize,
}

#[derive(Debug, Clone)]
pub struct FileStatus {
    pub code: String,
    #[allow(dead_code)]
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct FileDiffStat {
    #[allow(dead_code)]
    pub path: String,
    pub added: usize,
    pub removed: usize,
}

fn run_git(repo_path: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(["-C", &repo_path.to_string_lossy()])
        .args(args)
        .output()
        .with_context(|| format!("failed to run git {:?}", args))?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn list_worktrees(repo_path: &Path) -> Result<Vec<(PathBuf, String, String, bool)>> {
    let output = run_git(repo_path, &["worktree", "list", "--porcelain"])?;
    let mut worktrees = Vec::new();
    let mut path = PathBuf::new();
    let mut head = String::new();
    let mut branch = String::new();
    let mut is_bare = false;
    let mut has_entry = false;

    for line in output.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            if has_entry {
                worktrees.push((path.clone(), branch.clone(), head.clone(), is_bare));
            }
            path = PathBuf::from(p);
            head.clear();
            branch.clear();
            is_bare = false;
            has_entry = true;
        } else if let Some(h) = line.strip_prefix("HEAD ") {
            head = h[..7.min(h.len())].to_string();
        } else if let Some(b) = line.strip_prefix("branch refs/heads/") {
            branch = b.to_string();
        } else if line == "bare" {
            is_bare = true;
        } else if line == "detached" {
            branch = "(detached)".to_string();
        }
    }
    if has_entry {
        worktrees.push((path, branch, head, is_bare));
    }

    Ok(worktrees)
}

pub fn get_file_statuses(worktree_path: &Path) -> Result<Vec<FileStatus>> {
    let output = run_git(worktree_path, &["status", "--porcelain"])?;
    let statuses = output
        .lines()
        .filter(|l| l.len() >= 3)
        .map(|line| FileStatus {
            code: line[..2].trim().to_string(),
            path: line[3..].to_string(),
        })
        .collect();
    Ok(statuses)
}

pub fn get_diff_stats(worktree_path: &Path) -> Result<Vec<FileDiffStat>> {
    // Diff of tracked modified files (unstaged)
    let unstaged = run_git(worktree_path, &["diff", "--numstat"])?;
    // Diff of staged files
    let staged = run_git(worktree_path, &["diff", "--numstat", "--cached"])?;

    let mut stats: Vec<FileDiffStat> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for line in staged.lines().chain(unstaged.lines()) {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 3 {
            let path = parts[2].to_string();
            if seen.contains(&path) {
                continue;
            }
            seen.insert(path.clone());
            let added = parts[0].parse().unwrap_or(0);
            let removed = parts[1].parse().unwrap_or(0);
            stats.push(FileDiffStat {
                path,
                added,
                removed,
            });
        }
    }

    Ok(stats)
}

pub fn refresh_all(repo_path: &Path) -> Result<Vec<WorktreeInfo>> {
    let worktree_entries = list_worktrees(repo_path)?;
    let mut worktrees = Vec::new();

    for (path, branch, head, is_bare) in worktree_entries {
        if is_bare {
            worktrees.push(WorktreeInfo {
                path,
                branch: "(bare)".to_string(),
                head,
                is_bare,
                file_statuses: Vec::new(),
                diff_stats: Vec::new(),
                total_added: 0,
                total_removed: 0,
            });
            continue;
        }

        let file_statuses = get_file_statuses(&path).unwrap_or_default();
        let diff_stats = get_diff_stats(&path).unwrap_or_default();
        let total_added = diff_stats.iter().map(|d| d.added).sum();
        let total_removed = diff_stats.iter().map(|d| d.removed).sum();

        worktrees.push(WorktreeInfo {
            path,
            branch,
            head,
            is_bare,
            file_statuses,
            diff_stats,
            total_added,
            total_removed,
        });
    }

    Ok(worktrees)
}
