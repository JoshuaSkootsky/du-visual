use crate::scan::format_size;
use crate::tui::Tui;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
    Frame,
};

#[derive(Debug, Clone)]
pub struct UIState {
    pub scroll_offset: usize,
    pub progress: f32,
}

pub fn render_tui(frame: &mut Frame, tui: &mut Tui) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(frame.area());

    render_header(frame, chunks[0], tui);
    render_content(frame, chunks[1], tui);
    render_footer(frame, chunks[2], tui);
}

fn render_header(frame: &mut Frame, area: Rect, tui: &Tui) {
    let title: String = if tui.is_scanning {
        "Scanning...".to_string()
    } else {
        format!("Disk Usage - {}", format_size(tui.total_size))
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

    let progress_gauge = Gauge::default()
        .block(block)
        .gauge_style(
            Style::default()
                .fg(Color::Cyan)
                .bg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .percent(tui.ui_state.progress as u16);

    frame.render_widget(progress_gauge, area);
}

fn render_content(frame: &mut Frame, area: Rect, tui: &mut Tui) {
    if tui.entries.is_empty() {
        let block = Block::default()
            .title("No entries")
            .borders(Borders::ALL);
        let para = Paragraph::new("Scanning directory...").block(block);
        frame.render_widget(para, area);
        return;
    }

    let visible = tui.get_visible_entries();
    let items: Vec<ListItem> = visible
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let prefix = if tui.expanded_dirs.contains(&entry.path) {
                "[-] "
            } else if entry.is_dir {
                "[+] "
            } else {
                "    "
            };

            let indent = "  ".repeat(entry.depth);
            let size_str = format_size(entry.calculate_size());
            let line = format!("{}{}{} {}", indent, prefix, entry.name, size_str);

            let style = if i == tui.selected_index {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(if entry.is_dir { Color::Green } else { Color::White })
            };

            ListItem::new(Line::from(Span::styled(line, style)))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Entries"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    frame.render_widget(list, area);
}

fn render_footer(frame: &mut Frame, area: Rect, _tui: &Tui) {
    let controls = "[J/K] Move  [L] Expand  [H] Collapse  [Q] Quit";

    let help = Paragraph::new(controls)
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center);

    frame.render_widget(help, area);
}