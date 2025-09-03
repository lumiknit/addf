use crate::builder::Builder;
use crate::parse::Formatter;
use crate::push_input_to_builder;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};
use std::{
    io,
    sync::Arc,
    sync::atomic::{AtomicBool, Ordering},
};

pub struct App {
    pub builder: Builder,
    pub input: String,
    pub input_cursor: usize,
    pub should_quit: bool,
    pub continuation_mode: bool,
    pub continued_input: String,
}

impl App {
    pub fn new(builder: Builder) -> Self {
        App {
            builder,
            input: String::new(),
            input_cursor: 0,
            should_quit: false,
            continuation_mode: false,
            continued_input: String::new(),
        }
    }

    pub fn handle_char(&mut self, c: char) {
        self.input.insert(self.input_cursor, c);
        self.input_cursor += 1;
    }

    pub fn handle_backspace(&mut self) {
        if self.input_cursor > 0 {
            self.input.remove(self.input_cursor - 1);
            self.input_cursor -= 1;
        }
    }

    pub fn handle_left(&mut self) {
        if self.input_cursor > 0 {
            self.input_cursor -= 1;
        }
    }

    pub fn handle_right(&mut self) {
        if self.input_cursor < self.input.len() {
            self.input_cursor += 1;
        }
    }

    pub fn handle_enter(&mut self) -> Result<(), String> {
        let trimmed = self.input.trim();

        // Handle empty input
        if trimmed.is_empty() {
            if !self.builder.parser.request.url.is_empty() {
                self.should_quit = true;
                return Ok(());
            }
            self.clear_input();
            return Ok(());
        }

        // Handle special commands
        if trimmed == "exit" || trimmed == "quit" {
            self.should_quit = true;
            return Ok(());
        }

        // Handle line continuation
        if trimmed.ends_with('\\') {
            if !self.continuation_mode {
                self.continuation_mode = true;
                self.continued_input = trimmed[..trimmed.len() - 1].to_string();
                self.continued_input.push(' ');
            } else {
                self.continued_input.push_str(&trimmed[..trimmed.len() - 1]);
                self.continued_input.push(' ');
            }
            self.clear_input();
            return Ok(());
        }

        let final_input = if self.continuation_mode {
            self.continued_input.push_str(trimmed);
            let result = self.continued_input.clone();
            self.continuation_mode = false;
            self.continued_input.clear();
            result
        } else {
            self.input.clone()
        };

        if let Some(immediate) = push_input_to_builder(&mut self.builder, &final_input)? {
            if immediate {
                self.should_quit = true;
                return Ok(());
            }
        }

        self.clear_input();
        Ok(())
    }

    fn clear_input(&mut self) {
        self.input.clear();
        self.input_cursor = 0;
    }

    pub fn format_http_request(&self) -> Text<'_> {
        let request = &self.builder.parser.request;
        let mut lines = Vec::new();

        // Method and URL
        let method = if request.method.is_empty() {
            "GET"
        } else {
            &request.method
        };
        let url = if request.url.is_empty() {
            "<EMPTY>"
        } else {
            &request.url
        };

        let mut url_with_params = url.to_string();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect();
            url_with_params = format!("{}?{}", url_with_params, params.join("&"));
        }

        lines.push(Line::from(vec![
            Span::styled(
                method,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(url_with_params, Style::default().fg(Color::Green)),
        ]));

        lines.push(Line::raw(""));

        // Headers
        if request.headers.is_empty() {
            lines.push(Line::from(Span::styled(
                "<EMPTY HEADERS>",
                Style::default().fg(Color::DarkGray),
            )));
        } else {
            for (key, value) in &request.headers {
                lines.push(Line::from(vec![
                    Span::styled(format!("{}: ", key), Style::default().fg(Color::Yellow)),
                    Span::raw(value),
                ]));
            }
        }

        // Body
        if let Some(body) = &request.body {
            lines.push(Line::raw(""));

            // Try to format JSON
            if let Ok(parsed_json) = serde_json::from_str::<serde_json::Value>(body) {
                if let Ok(formatted) = serde_json::to_string_pretty(&parsed_json) {
                    for line in formatted.lines() {
                        lines.push(Line::raw(line.to_string()));
                    }
                } else {
                    // Fallback to original body
                    for line in body.lines() {
                        lines.push(Line::raw(line.to_string()));
                    }
                }
            } else {
                // Not JSON, display as is
                for line in body.lines() {
                    lines.push(Line::raw(line.to_string()));
                }
            }
        } else if !request.form_data.is_empty() {
            lines.push(Line::from(Span::styled(
                "Form Data:",
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            )));
            for (key, value) in &request.form_data {
                lines.push(Line::from(vec![
                    Span::styled(format!("{}: ", key), Style::default().fg(Color::Yellow)),
                    Span::raw(value),
                ]));
            }
        } else {
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "<EMPTY BODY>",
                Style::default().fg(Color::DarkGray),
            )));
        }

        Text::from(lines)
    }
}

pub fn run_tui(builder: Builder, running: Arc<AtomicBool>) -> Result<(), String> {
    // Setup terminal
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture).map_err(|e| e.to_string())?;
    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend).map_err(|e| e.to_string())?;

    // Create app
    let mut app = App::new(builder);
    let res = run_app(&mut terminal, &mut app, running.clone());

    // Restore terminal
    disable_raw_mode().map_err(|e| e.to_string())?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )
    .map_err(|e| e.to_string())?;
    terminal.show_cursor().map_err(|e| e.to_string())?;

    if let Err(err) = res {
        return Err(err);
    }

    // Handle the final result after exiting TUI
    if !app.should_quit {
        return Ok(());
    }

    // Check if we should exit due to signal
    if !running.load(Ordering::SeqCst) {
        return Ok(());
    }

    // Build and handle result
    let result = app.builder.build()?;

    if app.builder.parser.request.immediate {
        if !app.builder.parser.request.yes {
            // For now, we'll just print and exit - could implement confirmation dialog later
            eprintln!("About to execute:");
            eprintln!("{}", result);
            eprintln!("Execution cancelled (confirmation not implemented in TUI mode yet).");
            return Ok(());
        }

        // Execute command (simplified for now)
        eprintln!("Executing generated command:");
        eprintln!("{}", result);
        return Ok(());
    } else {
        // Output the generated command to stdout after TUI exits
        println!("{}", result);
    }

    Ok(())
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stderr>>,
    app: &mut App,
    running: Arc<AtomicBool>,
) -> Result<(), String> {
    loop {
        if !running.load(Ordering::SeqCst) {
            break;
        }

        terminal.draw(|f| ui(f, app)).map_err(|e| e.to_string())?;

        if app.should_quit {
            break;
        }

        if event::poll(std::time::Duration::from_millis(100)).map_err(|e| e.to_string())? {
            if let Event::Key(key) = event::read().map_err(|e| e.to_string())? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char(c) => app.handle_char(c),
                        KeyCode::Backspace => app.handle_backspace(),
                        KeyCode::Left => app.handle_left(),
                        KeyCode::Right => app.handle_right(),
                        KeyCode::Enter => app.handle_enter()?,
                        KeyCode::Esc => app.should_quit = true,
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)].as_ref())
        .split(f.area());

    // Top panel - HTTP request state
    let request = &app.builder.parser.request;
    let mut flags = Vec::new();

    if request.immediate {
        flags.push("imm");
    }
    if request.yes {
        flags.push("yes");
    }
    match request.format {
        Formatter::JQ => flags.push("jq"),
        Formatter::YQ => flags.push("yq"),
        Formatter::None => {}
    }

    let http_title = if flags.is_empty() {
        "HTTP Request".to_string()
    } else {
        format!("HTTP Request ({})", flags.join(", "))
    };

    let http_block = Block::default()
        .title(http_title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let http_content = app.format_http_request();
    let http_paragraph = Paragraph::new(http_content)
        .block(http_block)
        .wrap(Wrap { trim: true });

    f.render_widget(http_paragraph, chunks[0]);

    // Bottom panel - Input box
    let opened = app.builder.tokenizer.opened();
    let input_title = if app.continuation_mode {
        "Input (continuation)".to_string()
    } else if !opened.is_empty() {
        format!("Input {}...", opened)
    } else {
        "Input".to_string()
    };

    let input_block = Block::default()
        .title(input_title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));

    let input_text = app.input.clone();
    let input_paragraph = Paragraph::new(input_text.as_str()).block(input_block);

    f.render_widget(input_paragraph, chunks[1]);

    // Set cursor position
    let cursor_x = chunks[1].x + app.input_cursor as u16 + 1;
    let cursor_y = chunks[1].y + 1;
    f.set_cursor_position((cursor_x, cursor_y));
}
