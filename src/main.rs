use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::prelude::Backend;
use ratatui::Terminal;
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

mod cli;
mod scan;
mod tui;
mod ui;

use cli::Cli;
use scan::Scanner;
use tui::Tui;
use clap::Parser;

const TARGET_FRAME_TIME: Duration = Duration::from_millis(50);

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let target: PathBuf = PathBuf::from(&cli.path);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, target, cli.max_depth);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    target: PathBuf,
    max_depth: usize,
) -> Result<(), Box<dyn Error>> where <B as Backend>::Error: 'static {
    let mut tui = Tui::new(target.clone());

    let (tx, rx) = mpsc::channel();
    let _scan_thread = thread::spawn(move || {
        let scanner = Scanner::new(target, max_depth);
        let entries = scanner.scan();
        let total_size = scanner.get_total_size();
        let _ = tx.send((entries, total_size));
    });

    loop {
        let frame_start = Instant::now();
        terminal.draw(|frame| tui.render(frame))?;

        while let Ok((entries, total_size)) = rx.try_recv() {
            tui.finish_scan(entries, total_size);
        }

        if tui.is_complete {
            return run_browse_loop(terminal, &mut tui);
        }

        if event::poll(TARGET_FRAME_TIME)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                        return Ok(());
                    }
                }
            }
        }

        let elapsed = frame_start.elapsed();
        if elapsed < TARGET_FRAME_TIME {
            thread::sleep(TARGET_FRAME_TIME - elapsed);
        }
    }
}

fn run_browse_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    tui: &mut Tui,
) -> Result<(), Box<dyn Error>> where <B as Backend>::Error: 'static {
    loop {
        let frame_start = Instant::now();
        terminal.draw(|frame| tui.render(frame))?;

        if event::poll(TARGET_FRAME_TIME)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Char('j') | KeyCode::Down => tui.move_selection(1),
                        KeyCode::Char('k') | KeyCode::Up => tui.move_selection(-1),
                        KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => tui.expand_selection(),
                        KeyCode::Char('h') | KeyCode::Left => tui.collapse_selection(),
                        KeyCode::Char('g') => tui.goto_top(),
                        KeyCode::Char('G') => tui.goto_bottom(),
                        _ => {}
                    }
                }
            }
        }

        let elapsed = frame_start.elapsed();
        if elapsed < TARGET_FRAME_TIME {
            thread::sleep(TARGET_FRAME_TIME - elapsed);
        }
    }
}