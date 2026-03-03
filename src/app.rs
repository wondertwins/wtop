use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;
use std::path::PathBuf;
use std::time::Instant;

use crate::git::{self, WorktreeInfo};

pub enum Action {
    None,
    Quit,
}

pub struct AppState {
    pub repo_path: PathBuf,
    pub worktrees: Vec<WorktreeInfo>,
    pub table_state: TableState,
    pub last_refresh: Instant,
    pub error: Option<String>,
}

impl AppState {
    pub fn new(repo_path: PathBuf) -> Self {
        let mut state = Self {
            repo_path,
            worktrees: Vec::new(),
            table_state: TableState::default(),
            last_refresh: Instant::now(),
            error: None,
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        match git::refresh_all(&self.repo_path) {
            Ok(worktrees) => {
                self.worktrees = worktrees;
                self.error = None;
                // Clamp selection
                if self.worktrees.is_empty() {
                    self.table_state.select(None);
                } else {
                    let idx = self.table_state.selected().unwrap_or(0);
                    let clamped = idx.min(self.worktrees.len() - 1);
                    self.table_state.select(Some(clamped));
                }
            }
            Err(e) => {
                self.error = Some(e.to_string());
            }
        }
        self.last_refresh = Instant::now();
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Action {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Action::Quit;
        }

        match key.code {
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Char('j') | KeyCode::Down => {
                self.move_selection(1);
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.move_selection(-1);
                Action::None
            }
            KeyCode::Char('g') => {
                if !self.worktrees.is_empty() {
                    self.table_state.select(Some(0));
                }
                Action::None
            }
            KeyCode::Char('G') => {
                if !self.worktrees.is_empty() {
                    self.table_state.select(Some(self.worktrees.len() - 1));
                }
                Action::None
            }
            KeyCode::Char('r') => {
                self.refresh();
                Action::None
            }
            _ => Action::None,
        }
    }

    pub fn move_selection(&mut self, delta: i32) {
        if self.worktrees.is_empty() {
            return;
        }
        let current = self.table_state.selected().unwrap_or(0) as i32;
        let new_idx = (current + delta).clamp(0, self.worktrees.len() as i32 - 1) as usize;
        self.table_state.select(Some(new_idx));
    }

    pub fn seconds_since_refresh(&self) -> u64 {
        self.last_refresh.elapsed().as_secs()
    }
}
