mod app;
mod git;
mod ui;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyEventKind, MouseEventKind},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::prelude::CrosstermBackend;
use ratatui::Terminal;

use app::{Action, AppState};

const TICK_RATE: Duration = Duration::from_secs(3);
const POLL_RATE: Duration = Duration::from_millis(100);

#[derive(Parser)]
#[command(name = "wtop", about = "TUI monitor for dedicated git worktrees")]
struct Cli {
    /// Path to the git repository (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Resolve to absolute path
    let repo_path = cli
        .path
        .canonicalize()
        .with_context(|| format!("invalid path: {}", cli.path.display()))?;

    // Install panic hook that restores terminal
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        original_hook(panic_info);
    }));

    setup_terminal()?;
    let result = run(repo_path);
    restore_terminal()?;

    result
}

fn setup_terminal() -> Result<()> {
    terminal::enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    io::stdout().execute(crossterm::event::EnableMouseCapture)?;
    Ok(())
}

fn restore_terminal() -> Result<()> {
    io::stdout().execute(crossterm::event::DisableMouseCapture)?;
    io::stdout().execute(LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}

fn run(repo_path: PathBuf) -> Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut app = AppState::new(repo_path);

    loop {
        // Draw
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        // Poll for input
        if event::poll(POLL_RATE)? {
            match event::read()? {
                Event::Key(key) => {
                    // Crossterm fires Press and Release on some platforms; only handle Press
                    if key.kind == KeyEventKind::Press {
                        match app.handle_key(key) {
                            Action::Quit => break,
                            Action::None => {}
                        }
                    }
                }
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollDown => {
                        app.move_selection(1);
                    }
                    MouseEventKind::ScrollUp => {
                        app.move_selection(-1);
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        // Auto-refresh on tick
        if app.last_refresh.elapsed() >= TICK_RATE {
            app.refresh();
        }
    }

    Ok(())
}
