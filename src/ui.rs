use std::collections::HashMap;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Row, Table},
    Frame,
};

use crate::app::AppState;
use crate::git::WorktreeInfo;

// btop-inspired palette
const CYAN: Color = Color::Cyan;
const DARK_GRAY: Color = Color::DarkGray;
const GREEN: Color = Color::Green;
const RED: Color = Color::Red;
const YELLOW: Color = Color::Yellow;
const SELECTED_BG: Color = Color::Rgb(40, 44, 52);
const BAR_BG: Color = Color::Rgb(30, 30, 46);

pub fn render(frame: &mut Frame, app: &mut AppState) {
    let outer = frame.area();

    // Vertical: header(1) | body | footer(1)
    let v_layout = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(outer);

    render_header(frame, v_layout[0], app);
    render_body(frame, v_layout[1], app);
    render_footer(frame, v_layout[2]);
}

fn render_header(frame: &mut Frame, area: Rect, app: &AppState) {
    let count = app.worktrees.len();
    let elapsed = app.seconds_since_refresh();

    let title = Span::styled(" Worktree Status ", Style::default().fg(CYAN).add_modifier(Modifier::BOLD));
    let right = Span::styled(
        format!(" {} worktree{} | refreshed {}s ago ", count, if count == 1 { "" } else { "s" }, elapsed),
        Style::default().fg(DARK_GRAY),
    );

    // Pad the middle
    let pad_len = area.width as usize - title.width() - right.width();
    let pad = " ".repeat(pad_len.max(0));

    let line = Line::from(vec![title, Span::raw(pad), right]);
    let header = Paragraph::new(line).style(Style::default().bg(BAR_BG));
    frame.render_widget(header, area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let hints = Line::from(vec![
        Span::styled(" q", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(": quit  ", Style::default().fg(DARK_GRAY)),
        Span::styled("j/k", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(": navigate  ", Style::default().fg(DARK_GRAY)),
        Span::styled("r", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(": refresh  ", Style::default().fg(DARK_GRAY)),
        Span::styled("g/G", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(": top/bottom", Style::default().fg(DARK_GRAY)),
    ]);
    let footer = Paragraph::new(hints).style(Style::default().bg(BAR_BG));
    frame.render_widget(footer, area);
}

fn render_body(frame: &mut Frame, area: Rect, app: &mut AppState) {
    if let Some(err) = &app.error {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(RED))
            .title(" Error ");
        let msg = Paragraph::new(err.as_str())
            .style(Style::default().fg(RED))
            .block(block);
        frame.render_widget(msg, area);
        return;
    }

    if app.worktrees.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DARK_GRAY))
            .title(" Worktrees ");
        let msg = Paragraph::new("No worktrees found.")
            .style(Style::default().fg(DARK_GRAY))
            .block(block);
        frame.render_widget(msg, area);
        return;
    }

    render_table(frame, area, app);
}

fn render_table(frame: &mut Frame, area: Rect, app: &mut AppState) {
    let selected = app.table_state.selected();

    let rows: Vec<Row> = app
        .worktrees
        .iter()
        .enumerate()
        .map(|(i, wt)| {
            let is_selected = selected == Some(i);
            let base_style = if is_selected {
                Style::default().fg(CYAN).bg(SELECTED_BG).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let indicator = if is_selected { "▸ " } else { "  " };
            let name = wt.path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let name_cell = Line::from(Span::styled(
                format!("{}{}", indicator, name),
                base_style,
            ));

            let branch_cell = Line::from(Span::styled(
                wt.branch.clone(),
                base_style,
            ));

            let status_cell = status_summary(wt, is_selected);

            let diff_cell = diff_summary(wt, is_selected);

            let path_style = if is_selected {
                base_style
            } else {
                Style::default().fg(DARK_GRAY)
            };
            let path_cell = Line::from(Span::styled(
                abbreviated_path(&wt.path),
                path_style,
            ));

            Row::new(vec![name_cell, branch_cell, status_cell, diff_cell, path_cell])
                .style(if is_selected {
                    Style::default().bg(SELECTED_BG)
                } else {
                    Style::default()
                })
        })
        .collect();

    let header = Row::new(vec![
        Line::from(Span::styled("Worktree", Style::default().fg(CYAN).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("Branch", Style::default().fg(CYAN).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("Status", Style::default().fg(CYAN).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("+/-", Style::default().fg(CYAN).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("Path", Style::default().fg(CYAN).add_modifier(Modifier::BOLD))),
    ])
    .style(Style::default().bg(BAR_BG))
    .bottom_margin(0);

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(16),
            Constraint::Percentage(34),
            Constraint::Percentage(12),
            Constraint::Percentage(10),
            Constraint::Percentage(28),
        ],
    )
    .header(header)
    .row_highlight_style(Style::default().bg(SELECTED_BG))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(CYAN))
            .title(Span::styled(
                " Worktrees ",
                Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
            )),
    );

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

/// Build a compact status summary like `M2 A1 ??1` or green "clean".
fn status_summary(wt: &WorktreeInfo, is_selected: bool) -> Line<'static> {
    if wt.file_statuses.is_empty() {
        let style = if is_selected {
            Style::default().fg(CYAN).bg(SELECTED_BG).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(GREEN)
        };
        return Line::from(Span::styled("clean", style));
    }

    // Count occurrences of each status code
    let mut counts: HashMap<String, usize> = HashMap::new();
    // Preserve insertion order with a vec
    let mut order: Vec<String> = Vec::new();
    for fs in &wt.file_statuses {
        let count = counts.entry(fs.code.clone()).or_insert(0);
        if *count == 0 {
            order.push(fs.code.clone());
        }
        *count += 1;
    }

    let mut spans: Vec<Span<'static>> = Vec::new();
    for (i, code) in order.iter().enumerate() {
        let count = counts[code];
        let color = if is_selected {
            CYAN
        } else {
            match code.as_str() {
                "M" | "MM" => YELLOW,
                "A" => GREEN,
                "D" => RED,
                "??" => DARK_GRAY,
                "R" => Color::Magenta,
                _ => Color::White,
            }
        };
        let style = if is_selected {
            Style::default().fg(color).bg(SELECTED_BG).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(color).add_modifier(Modifier::BOLD)
        };
        if i > 0 {
            spans.push(Span::styled(
                " ",
                if is_selected {
                    Style::default().bg(SELECTED_BG)
                } else {
                    Style::default()
                },
            ));
        }
        spans.push(Span::styled(format!("{}{}", code, count), style));
    }

    Line::from(spans)
}

/// Build a colored `+N / -N` string, or empty if no changes.
fn diff_summary(wt: &WorktreeInfo, is_selected: bool) -> Line<'static> {
    if wt.total_added == 0 && wt.total_removed == 0 {
        return Line::from(Span::styled(
            "",
            if is_selected {
                Style::default().bg(SELECTED_BG)
            } else {
                Style::default()
            },
        ));
    }

    let add_style = if is_selected {
        Style::default().fg(CYAN).bg(SELECTED_BG).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(GREEN).add_modifier(Modifier::BOLD)
    };
    let sep_style = if is_selected {
        Style::default().fg(CYAN).bg(SELECTED_BG)
    } else {
        Style::default().fg(DARK_GRAY)
    };
    let rm_style = if is_selected {
        Style::default().fg(CYAN).bg(SELECTED_BG).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(RED).add_modifier(Modifier::BOLD)
    };

    Line::from(vec![
        Span::styled(format!("+{}", wt.total_added), add_style),
        Span::styled(" / ", sep_style),
        Span::styled(format!("-{}", wt.total_removed), rm_style),
    ])
}

fn abbreviated_path(path: &std::path::Path) -> String {
    if let Some(home) = dirs_or_home() {
        if let Ok(stripped) = path.strip_prefix(&home) {
            return format!("~/{}", stripped.display());
        }
    }
    // Fallback: just show the last component
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}

fn dirs_or_home() -> Option<std::path::PathBuf> {
    std::env::var("HOME").ok().map(std::path::PathBuf::from)
}
