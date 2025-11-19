use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    prelude::Stylize,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use std::{
    error::Error,
    io,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Timer state
#[derive(Clone, Copy, Debug, PartialEq)]
enum TimerState {
    Idle,
    Running,
    Paused,
}

/// Edit mode state
#[derive(Clone, Copy, Debug, PartialEq)]
enum EditMode {
    None,
    WorkTime,
    RestTime,
}

/// App state
struct App {
    work_minutes: u32,
    rest_minutes: u32,
    state: TimerState,
    is_work_session: bool,
    remaining_secs: u32,
    total_secs: u32,
    paused_at: Option<Instant>,
    started_at: Option<Instant>,
    edit_mode: EditMode,
}

impl App {
    fn new() -> Self {
        let work_minutes = 25;
        let total_secs = work_minutes * 60;
        Self {
            work_minutes,
            rest_minutes: 5,
            state: TimerState::Idle,
            is_work_session: true,
            remaining_secs: total_secs,
            total_secs,
            paused_at: None,
            started_at: None,
            edit_mode: EditMode::None,
        }
    }

    fn start(&mut self) {
        if self.state == TimerState::Idle {
            self.state = TimerState::Running;
            self.started_at = Some(Instant::now());
        } else if self.state == TimerState::Paused {
            self.state = TimerState::Running;
            if let Some(paused) = self.paused_at {
                let pause_duration = paused.elapsed();
                self.started_at = self.started_at.map(|t| t + pause_duration);
            }
            self.paused_at = None;
        }
    }

    fn pause(&mut self) {
        if self.state == TimerState::Running {
            self.state = TimerState::Paused;
            self.paused_at = Some(Instant::now());
        }
    }

    fn reset(&mut self) {
        self.state = TimerState::Idle;
        self.is_work_session = true;
        self.total_secs = self.work_minutes * 60;
        self.remaining_secs = self.total_secs;
        self.paused_at = None;
        self.started_at = None;
    }

    fn tick(&mut self) {
        if self.state != TimerState::Running {
            return;
        }

        if let Some(started) = self.started_at {
            let elapsed = started.elapsed().as_secs() as u32;
            if elapsed >= self.total_secs {
                self.is_work_session = !self.is_work_session;
                self.total_secs = if self.is_work_session {
                    self.work_minutes * 60
                } else {
                    self.rest_minutes * 60
                };
                self.remaining_secs = self.total_secs;
                self.started_at = Some(Instant::now());
            } else {
                self.remaining_secs = self.total_secs - elapsed;
            }
        }
    }

    fn format_time(secs: u32) -> String {
        let mins = secs / 60;
        let secs = secs % 60;
        format!("{:02}:{:02}", mins, secs)
    }

    fn render_digit(digit: char) -> [&'static str; 3] {
        match digit {
            '0' => [" _ ", "| |", "|_|"],
            '1' => ["   ", "  |", "  |"],
            '2' => [" _ ", " _|", "|_ "],
            '3' => [" _ ", " _|", " _|"],
            '4' => ["   ", "|_|", "  |"],
            '5' => [" _ ", "|_ ", " _|"],
            '6' => [" _ ", "|_ ", "|_|"],
            '7' => [" _ ", "  |", "  |"],
            '8' => [" _ ", "|_|", "|_|"],
            '9' => [" _ ", "|_|", " _|"],
            ':' => ["   ", " . ", " . "],
            _ => ["   ", "   ", "   "],
        }
    }

    fn start_edit_work(&mut self) {
        if self.state == TimerState::Idle {
            self.edit_mode = EditMode::WorkTime;
        }
    }

    fn start_edit_rest(&mut self) {
        if self.state == TimerState::Idle {
            self.edit_mode = EditMode::RestTime;
        }
    }

    fn finish_edit(&mut self) {
        if self.edit_mode != EditMode::None {
            self.edit_mode = EditMode::None;
            if self.is_work_session {
                self.total_secs = self.work_minutes * 60;
            } else {
                self.total_secs = self.rest_minutes * 60;
            }
            self.remaining_secs = self.total_secs;
        }
    }

    fn increase_edit_value(&mut self) {
        match self.edit_mode {
            EditMode::WorkTime => {
                self.work_minutes = (self.work_minutes + 1).min(99);
            }
            EditMode::RestTime => {
                self.rest_minutes = (self.rest_minutes + 1).min(99);
            }
            EditMode::None => {}
        }
    }

    fn decrease_edit_value(&mut self) {
        match self.edit_mode {
            EditMode::WorkTime => {
                self.work_minutes = self.work_minutes.saturating_sub(1).max(1);
            }
            EditMode::RestTime => {
                self.rest_minutes = self.rest_minutes.saturating_sub(1).max(1);
            }
            EditMode::None => {}
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if !atty::is(atty::Stream::Stdout) {
        eprintln!("Error: This application requires an interactive terminal");
        std::process::exit(1);
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let app = Arc::new(Mutex::new(App::new()));
    let result = run_app(&mut terminal, app).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        println!("{:?}", err);
    }

    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: Arc<Mutex<App>>,
) -> io::Result<()> {
    let mut last_draw = Instant::now();
    let draw_interval = Duration::from_millis(50);

    loop {
        let app_state = app.lock().unwrap();
        if last_draw.elapsed() >= draw_interval {
            terminal.draw(|f| ui(f, &app_state))?;
            last_draw = Instant::now();
        }
        drop(app_state);

        if event::poll(Duration::from_millis(10))?
            && let Event::Key(key) = event::read()?
        {
            let mut app_state = app.lock().unwrap();
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('s') => app_state.start(),
                KeyCode::Char('p') => app_state.pause(),
                KeyCode::Char('r') => app_state.reset(),
                KeyCode::Char('w') => app_state.start_edit_work(),
                KeyCode::Char('e') => app_state.start_edit_rest(),
                KeyCode::Up => app_state.increase_edit_value(),
                KeyCode::Down => app_state.decrease_edit_value(),
                KeyCode::Enter => app_state.finish_edit(),
                KeyCode::Esc => {
                    app_state.edit_mode = EditMode::None;
                }
                _ => {}
            }
        }

        let mut app_state = app.lock().unwrap();
        app_state.tick();
    }

    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Min(20),
                Constraint::Length(4),
            ]
            .as_ref(),
        )
        .split(f.area());

    let title = Paragraph::new("Pomodoro Timer")
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    let time_str = App::format_time(app.remaining_secs);
    let session_type = if app.is_work_session { "Work" } else { "Rest" };
    let state_str = match app.state {
        TimerState::Idle => "Idle",
        TimerState::Running => "Running",
        TimerState::Paused => "Paused",
    };

    // Build 7-segment display for time
    let mut row1 = String::new();
    let mut row2 = String::new();
    let mut row3 = String::new();

    for ch in time_str.chars() {
        let segments = App::render_digit(ch);
        row1.push_str(segments[0]);
        row1.push(' ');
        row2.push_str(segments[1]);
        row2.push(' ');
        row3.push_str(segments[2]);
        row3.push(' ');
    }

    let timer_text = vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            row1,
            ratatui::style::Style::default().cyan().bold(),
        )]),
        Line::from(vec![Span::styled(
            row2,
            ratatui::style::Style::default().cyan().bold(),
        )]),
        Line::from(vec![Span::styled(
            row3,
            ratatui::style::Style::default().cyan().bold(),
        )]),
        Line::from(""),
        Line::from(format!("Session: {} | Status: {}", session_type, state_str)),
        Line::from(format!(
            "Settings: {} min work, {} min rest",
            app.work_minutes, app.rest_minutes
        )),
    ];

    let timer = Paragraph::new(timer_text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(timer, chunks[1]);

    let controls_text = if app.edit_mode == EditMode::None {
        "[s] Start  [p] Pause  [r] Reset  [w] Edit Work  [e] Edit Rest  [q] Quit".to_string()
    } else {
        let field = match app.edit_mode {
            EditMode::WorkTime => format!("Work Time: {} min", app.work_minutes),
            EditMode::RestTime => format!("Rest Time: {} min", app.rest_minutes),
            EditMode::None => String::new(),
        };
        format!("{}  [↑/↓] Change  [Enter] Confirm  [Esc] Cancel", field)
    };

    let controls = Paragraph::new(controls_text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(controls, chunks[2]);
}
