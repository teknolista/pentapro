//! Minimal interactive dashboard (I9 S7) using crossterm.
//!
//! Renders the existing dashboard text in an alternate screen with scrolling
//! and clean terminal restoration. The non-TTY path stays static.

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{Event, KeyCode, KeyEvent, KeyModifiers, read},
    execute,
    terminal::{
        self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};
use std::io::{self, Write};

pub fn run(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    if let Err(error) = execute!(stdout, EnterAlternateScreen, Hide) {
        let _ = disable_raw_mode();
        return Err(error);
    }
    let result = event_loop(&mut stdout, text);
    let _ = execute!(stdout, Show, LeaveAlternateScreen);
    let _ = disable_raw_mode();
    result
}

fn event_loop(stdout: &mut io::Stdout, text: &str) -> io::Result<()> {
    let lines: Vec<&str> = text.lines().collect();
    let mut offset = 0usize;
    loop {
        let (_, rows) = terminal::size().unwrap_or((80, 24));
        let height = usize::from(rows.saturating_sub(1)).max(1);
        if offset + height > lines.len() {
            offset = lines.len().saturating_sub(height);
        }
        execute!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;
        let mut frame = String::new();
        for line in lines.iter().skip(offset).take(height) {
            frame.push_str(line);
            frame.push_str("\r\n");
        }
        stdout.write_all(frame.as_bytes())?;
        stdout.flush()?;
        match read()? {
            Event::Key(KeyEvent {
                code, modifiers, ..
            }) => match code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => break,
                KeyCode::Up | KeyCode::Char('k') => {
                    offset = offset.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if offset + height < lines.len() {
                        offset += 1;
                    }
                }
                KeyCode::PageUp => offset = offset.saturating_sub(height),
                KeyCode::PageDown => {
                    offset = (offset + height).min(lines.len().saturating_sub(height));
                }
                KeyCode::Home => offset = 0,
                KeyCode::End => offset = lines.len().saturating_sub(height),
                _ => {}
            },
            Event::Resize(_, _) => {}
            _ => {}
        }
    }
    Ok(())
}
