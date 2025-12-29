use crossterm::event::{self, Event, KeyCode};
use ratatui::{prelude::*, widgets::*};
use std::{time::{Duration, Instant}, io};
use notify_rust::Notification;

struct App {
    seconds_remaining: u32,
    running: bool,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    
    let mut app = App { seconds_remaining: 25 * 60, running: true };
    let mut last_tick = Instant::now();

    loop {
        
        terminal.draw(|f| ui(f, &app))?;

        
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break, 
                    KeyCode::Char(' ') => app.running = !app.running, 
                    _ => {}
                }
            }
        }

        
        if app.running && last_tick.elapsed() >= Duration::from_secs(1) {
            if app.seconds_remaining > 0 {
                app.seconds_remaining -= 1;
            } else {
                app.running = false;
                send_done_notification();
            }
            last_tick = Instant::now();
        }
    }

    
    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(terminal.backend_mut(), crossterm::terminal::LeaveAlternateScreen)?;
    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let size = f.size();
    let mins = app.seconds_remaining / 60;
    let secs = app.seconds_remaining % 60;

    let timer_text = format!("{:02}:{:02}", mins, secs);
    let status = if app.running { "RUNNING (Space to Pause)" } else { "PAUSED (Space to Start)" };

    let block = Block::default()
        .title(" Pomodoro Timer ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);

    let paragraph = Paragraph::new(format!("\n\n{}\n\n{}", timer_text, status))
        .block(block)
        .alignment(Alignment::Center)
        .style(Style::default().fg(if app.running { Color::Cyan } else { Color::Yellow }));

    f.render_widget(paragraph, size);
}

fn send_done_notification() {
    let _ = Notification::new()
        .summary("Time's Up!")
        .body("Take a break, you've earned it.")
        .show();
}