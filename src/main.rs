use ratatui::{DefaultTerminal, Frame};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyModifiers, KeyEvent, KeyEventKind};
use ratatui::layout::{Layout, Direction, Constraint};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::text::{Line, Span};
use std::collections::VecDeque;
use crate::environment::ENVIRONMENT;

mod cache;
mod environment;

struct AppState {
    messages: VecDeque<String>,
    dev_log: VecDeque<String>,
    input_buffer: String,
}

impl AppState {
    fn new() -> Self {
        let mut messages = VecDeque::new();
        let mut dev_log = VecDeque::new();

        messages.push_back("Welcome to SpeedCode".to_string());
        dev_log.push_back(if ENVIRONMENT.development {
            "Development mode active".to_string()
        } else {
            "Production mode active".to_string()
        });



        AppState { messages, dev_log, input_buffer: "".to_string() }
    }

    fn add_message(&mut self, msg: String) {
        self.messages.push_back(msg);
        if self.messages.len() > 100 {
            self.messages.pop_front();
        }
    }

    fn add_dev_log(&mut self, msg: String) {
        self.dev_log.push_back(msg);
        if self.dev_log.len() > 50 {
            self.dev_log.pop_front();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
    let mut app_state = AppState::new();

    loop {
        terminal.draw(|frame| render(frame, &app_state))?;

        if let Event::Key(key) = event::read()? {
            // Solo procesar eventos de Press, ignorar Release y Repeat
            if key.kind == KeyEventKind::Press {
                if manage_keymap(&mut app_state, key) {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn manage_keymap(app_state: &mut AppState, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app_state.add_dev_log("Exiting application (Ctrl+C)".to_string());
            true
        }
        KeyCode::Char(c)  if key.modifiers.is_empty() => {
            app_state.input_buffer.push(c);
            false
        },
        _ => {
            false
        },
    }
}

fn render(frame: &mut Frame, app_state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(50),
        ])
        .split(frame.area());

    render_development_panel(frame, chunks[0], app_state);
    render_messages_panel(frame, chunks[1], app_state);
}

fn render_development_panel(frame: &mut Frame, area: ratatui::layout::Rect, app_state: &AppState) {

    let dev_log_lines: Vec<Line> = app_state.dev_log
        .iter()
        .map(|msg| {
            Line::from(vec![
                Span::styled(
                    "► ",
                    ratatui::style::Style::default()
                        .fg(ratatui::style::Color::Cyan),
                ),
                Span::raw(msg),
            ])
        })
        .collect();

    let dev_paragraph = Paragraph::new(dev_log_lines)
        .style(ratatui::style::Style::default()
            .fg(ratatui::style::Color::White));

    frame.render_widget(dev_paragraph, area);
}

fn render_messages_panel(frame: &mut Frame, area: ratatui::layout::Rect, app_state: &AppState) {
    let block = Block::default()
        .title(" Current Input ")
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded);

    let input_text = if app_state.input_buffer.is_empty() {
        "Type something...".to_string()
    } else {
        app_state.input_buffer.clone()
    };

    let input_paragraph = Paragraph::new(input_text)
        .block(block)
        .style(ratatui::style::Style::default()
            .fg(ratatui::style::Color::Yellow));

    frame.render_widget(input_paragraph, area);
}

fn update_messages(app_state: &mut AppState) {

}